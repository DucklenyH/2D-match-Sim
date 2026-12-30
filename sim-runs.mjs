import {randomInt, randomUUID} from 'node:crypto'
import {createReadStream} from 'node:fs'
import {mkdir, readFile, readdir, rename, writeFile, appendFile} from 'node:fs/promises'
import {join} from 'node:path'
import {pipeline} from 'node:stream/promises'
import {setTimeout as delay} from 'node:timers/promises'
import {fileURLToPath} from 'node:url'
import {validate} from './engine.ts'
import {games} from './games.js'

const endpoint = '/simulation-runs'
const defaultRoot = fileURLToPath(new URL('./simulation-results/', import.meta.url))
const runId = /^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/
export const matchSeedRange = 2147483648
export const randomMatchSeed = () => randomInt(matchSeedRange)
const maxBodyBytes = 8 * 1024 * 1024

async function publishFile(temporary, destination) {
  for (let attempt = 0; ; attempt++) {
    try {
      await rename(temporary, destination)
      return
    } catch (error) {
      // Windows can temporarily block replacement while another process reads a checkpoint.
      if (process.platform !== 'win32' || attempt >= 6 || !['EACCES', 'EPERM', 'EBUSY'].includes(error.code)) throw error
      await delay(10 * 2 ** attempt)
    }
  }
}

export function fileRunStore(root = defaultRoot) {
  const path = (id, name) => join(root, id, name)
  const readJSON = async file => JSON.parse(await readFile(file, 'utf8'))
  const checkpoints = new Map()

  async function withCheckpoint(id, operation) {
    const result = (checkpoints.get(id) ?? Promise.resolve()).then(operation, operation)
    checkpoints.set(id, result)
    try {
      return await result
    } finally {
      if (checkpoints.get(id) === result) checkpoints.delete(id)
    }
  }

  return {
    async create(input, progress) {
      await mkdir(root, {recursive: true})
      await mkdir(join(root, input.id))
      await writeFile(path(input.id, 'results.ndjson'), '', {flush: true})
      await this.save(input.id, progress)
      const temporary = path(input.id, 'input.tmp')
      await writeFile(temporary, JSON.stringify(input) + '\n', {flush: true})
      await publishFile(temporary, path(input.id, 'input.json'))
    },
    async read(id) {
      let input
      try {
        input = await readJSON(path(id, 'input.json'))
      } catch (error) {
        if (error.code === 'ENOENT') return null
        throw error
      }
      const progress = await withCheckpoint(id, () => readJSON(path(id, 'progress.json')))
      return {...input, ...progress}
    },
    async ids() {
      try {
        const paths = await readdir(root, {withFileTypes: true})
        return paths.filter(item => item.isDirectory() && runId.test(item.name)).map(item => item.name)
      } catch (error) {
        if (error.code === 'ENOENT') return []
        throw error
      }
    },
    async save(id, progress, rows = '') {
      // Publish progress only after the corresponding result bytes have been flushed.
      if (rows) await appendFile(path(id, 'results.ndjson'), rows, {flush: true})
      const temporary = path(id, 'progress.tmp')
      await writeFile(temporary, JSON.stringify(progress) + '\n', {flush: true})
      await withCheckpoint(id, () => publishFile(temporary, path(id, 'progress.json')))
    },
    results(id, bytes) {
      return createReadStream(path(id, 'results.ndjson'), {end: bytes - 1})
    }
  }
}

export class RequestError extends Error {
  constructor(statusCode, message) {
    super(message)
    this.statusCode = statusCode
  }
}

export async function readSubmission(req) {
  if (req.headers['content-type']?.split(';', 1)[0].trim().toLowerCase() !== 'application/json') {
    throw new RequestError(415, 'Expected application/json')
  }
  const parts = []
  let bytes = 0
  for await (const part of req.iterator({destroyOnReturn: false})) {
    bytes += part.length
    if (bytes > maxBodyBytes) {
      req.resume()
      throw new RequestError(413, 'Simulation run request exceeds 8 MiB')
    }
    parts.push(part)
  }
  try {
    return JSON.parse(Buffer.concat(parts, bytes).toString('utf8'))
  } catch {
    throw new RequestError(400, 'Invalid JSON')
  }
}

function validateSubmission(body) {
  if (!Array.isArray(body?.entries) || !body.entries.length) {
    throw new RequestError(400, 'Provide at least one architecture')
  }
  if (body.name !== undefined && (typeof body.name !== 'string' || !body.name.trim())) {
    throw new RequestError(400, 'Run name must be a nonblank string')
  }
  const seed = randomMatchSeed()
  const entries = body.entries.map((entry, entryIndex) => {
    const {label, project, count} = entry ?? {}
    const gameVersion = project?.game?.version
    try {
      if (typeof label !== 'string' || !label.trim()) throw Error('provide a label')
      if (!Number.isInteger(count) || count < 1 || count > matchSeedRange) throw Error('provide a valid match count')
      if (!games.some(game => game.version === gameVersion)) throw Error('choose an installed game season')
      validate(project)
    } catch (error) {
      throw new RequestError(400, `Architecture ${entryIndex + 1}: ${error.message}`)
    }
    return {entryIndex, label: label.trim(), count, gameVersion, seed, project: {...project, seed}}
  })
  return {name: body.name?.trim() ?? 'Simulation run', entries}
}

export function sendJSON(res, status, data) {
  res.writeHead(status, {'Content-Type': 'application/json; charset=utf-8'})
  res.end(JSON.stringify(data))
}

export async function respond(res, action) {
  try {
    await action()
  } catch (error) {
    if (!res.headersSent && !res.destroyed) sendJSON(res, error.statusCode ?? 500, {error: error.message})
    else res.destroy(error)
  }
}

// Owns the single background queue. A run with a saved study rebuilds its projects through studyPlan.
export function simulationRuns({store = fileRunStore(), simulateMatch, parallelism, studyPlan}) {
  const pending = []
  const active = new Set()
  let running = false

  function publicMetadata(run, wasActive = false) {
    const {resultBytes, ...metadata} = run
    let remaining = run.completed
    metadata.entries = run.entries.map((entry, position) => {
      // Studies play every entry once per round.
      const completed = run.study
        ? Math.floor((run.completed + run.entries.length - 1 - position) / run.entries.length)
        : Math.min(remaining, entry.count)
      remaining -= completed
      return {...entry, completed}
    })
    if ((run.status === 'queued' || run.status === 'running') && !wasActive && !active.has(run.id)) {
      metadata.status = 'interrupted'
      metadata.error = 'The server stopped before this run finished.'
    }
    return metadata
  }

  function* schedule({entries, study}) {
    if (study) {
      for (let index = 0; index < study.trials; index++) for (const entry of entries) yield {entry, index}
    } else {
      for (const entry of entries) for (let index = 0; index < entry.count; index++) yield {entry, index}
    }
  }

  async function execute({input, progress}) {
    const {id, study} = input
    const convergence = study ? studyPlan.convergence(input.entries.length) : null
    async function commit(changes, rows) {
      const next = {...progress, ...changes, updatedAt: new Date().toISOString()}
      await store.save(id, next, rows)
      progress = next
    }
    async function runMatch({entry, index}, runIndex) {
      const {entryIndex, label, gameVersion} = entry
      const seed = (entry.seed + index) % matchSeedRange
      const project = study ? studyPlan.project(study, entry, seed) : entry.project
      const row = {...await simulateMatch(project, seed), entryIndex, label, gameVersion, index, runIndex, seed}
      return study ? {...row, ...studyPlan.annotate(study, entry, row)} : row
    }
    try {
      await commit({status: 'running'})
      const matches = schedule(input)
      while (progress.status === 'running') {
        // Wait for each bounded window and write it in input order regardless of worker finish order.
        const untilCheckpoint = convergence?.matchesUntilCheck(progress.completed) ?? Infinity
        const windowSize = Math.min(study ? parallelism * 4 : parallelism, input.total - progress.completed, untilCheckpoint)
        const window = Array.from({length: windowSize}, () => matches.next().value)
        const results = await Promise.allSettled(window.map((match, offset) => runMatch(match, progress.completed + offset)))
        const failure = results.findIndex(result => result.status === 'rejected')
        const written = failure === -1 ? window.length : failure
        if (written) {
          const rows = results.slice(0, written).map(result => result.value)
          const lines = rows.map(row => JSON.stringify(row) + '\n').join('')
          const completed = progress.completed + written
          const changes = {
            completed,
            resultBytes: progress.resultBytes + Buffer.byteLength(lines),
            status: completed === input.total ? 'completed' : 'running'
          }
          if (study) {
            changes.tally = structuredClone(progress.tally)
            rows.forEach((row, offset) => studyPlan.addRow(changes.tally, study, window[offset].entry, row))
            if (changes.status === 'completed') {
              changes.completionReason = 'match-limit'
            } else if (failure === -1 && convergence.check(completed, changes.tally)) {
              changes.status = 'completed'
              changes.completionReason = 'converged'
            }
          }
          await commit(changes, lines)
        }
        if (failure !== -1) throw results[failure].reason
      }
    } catch (error) {
      try {
        await commit({status: 'failed', error: error?.message ?? String(error)})
      } catch (writeError) {
        console.error(`Could not persist failure for simulation run ${id}`, writeError)
      }
    } finally {
      active.delete(id)
    }
  }

  async function drain() {
    if (running) return
    running = true
    while (pending.length) await execute(pending.shift())
    running = false
  }

  return {
    async submit(body) {
      const id = randomUUID()
      const createdAt = new Date().toISOString()
      const input = {schemaVersion: 1, id, ...body, createdAt, total: body.entries.reduce((sum, entry) => sum + entry.count, 0)}
      const progress = {status: 'queued', completed: 0, resultBytes: 0, updatedAt: createdAt, error: null}
      if (body.study) Object.assign(progress, {completionReason: null, tally: studyPlan.createTally(body.study)})
      active.add(id)
      try {
        await store.create(input, progress)
      } catch (error) {
        active.delete(id)
        throw error
      }
      pending.push({input, progress})
      void drain()
      return publicMetadata({...input, ...progress})
    },
    async list() {
      const runs = []
      for (const id of await store.ids()) {
        const wasActive = active.has(id)
        const run = await store.read(id)
        if (run) runs.push(publicMetadata(run, wasActive))
      }
      return runs.sort((a, b) => b.createdAt.localeCompare(a.createdAt) || b.id.localeCompare(a.id))
    },
    async read(id) {
      if (!runId.test(id)) return null
      const wasActive = active.has(id)
      const run = await store.read(id)
      return run && publicMetadata(run, wasActive)
    },
    async results(id) {
      const run = runId.test(id) && await store.read(id)
      return run ? {run, stream: () => store.results(id, run.resultBytes)} : null
    },
    project: (run, entry) => run.study ? studyPlan.project(run.study, entry) : entry.project
  }
}

export function simulationRunHandler(runs) {
  const summary = ({study, tally, ...run}) => ({...run, entries: run.entries.map(({project, ...entry}) => entry)})
  const detail = run => {
    const {study, tally, ...metadata} = run
    return {...metadata, entries: run.entries.map(entry => ({...entry, project: runs.project(run, entry)}))}
  }

  return async (req, res) => {
    const path = req.url.split('?', 1)[0]
    if (path !== endpoint && !path.startsWith(endpoint + '/')) return false
    await respond(res, async () => {
      if (req.method === 'POST' && path === endpoint) {
        const run = await runs.submit(validateSubmission(await readSubmission(req)))
        res.setHeader('Location', endpoint + '/' + run.id)
        sendJSON(res, 202, detail(run))
      } else if (req.method === 'GET' && path === endpoint) {
        sendJSON(res, 200, {runs: (await runs.list()).map(summary)})
      } else if (req.method === 'GET') {
        const [, , id, action, extra] = path.split('/')
        const missing = () => new RequestError(404, 'Simulation run not found')
        if (extra !== undefined || (action !== undefined && action !== 'results')) throw missing()
        if (action === 'results') {
          const saved = await runs.results(id)
          if (!saved) throw missing()
          const {run, stream} = saved
          const name = run.name.toLowerCase().replace(/[^a-z0-9._-]+/g, '-').replace(/^[.-]+|[.-]+$/g, '').slice(0, 64) || 'simulation-run'
          const suffix = run.status === 'completed' ? '' : '-partial'
          res.writeHead(200, {
            'Content-Type': 'application/x-ndjson; charset=utf-8',
            'Content-Disposition': `attachment; filename="${name}-${id.slice(0, 8)}${suffix}.ndjson"`,
            'Content-Length': run.resultBytes
          })
          if (run.resultBytes) await pipeline(stream(), res)
          else res.end()
        } else {
          const run = await runs.read(id)
          if (!run) throw missing()
          sendJSON(res, 200, detail(run))
        }
      } else {
        throw new RequestError(405, 'Method not allowed')
      }
    })
    return true
  }
}
