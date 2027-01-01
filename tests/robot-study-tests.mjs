import test from 'node:test'
import assert from 'node:assert/strict'
import {createServer} from 'node:http'
import {mkdtemp, rm} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {setTimeout as delay} from 'node:timers/promises'
import {validate} from '../engine.ts'
import {batch} from '../lab.ts'
import {season} from '../season.js'
import {makeStudyRobot, studyProfiles} from '../robot-study-model.js'
import {addStudyRow, annotateStudyRow, createStudyInput, createStudyTally, robotStudyHandler, studyPlan, studyProject, summarizeStudy} from '../robot-study.mjs'
import {fileRunStore, matchSeedRange, simulationRunHandler, simulationRuns} from '../sim-runs.mjs'
import {buildStudyPayload} from '../robot-study-ui.js'

const fast = {id: 'fast', robot: makeStudyRobot({speed: 5})}
const big = {id: 'big', robot: makeStudyRobot({capacity: 25})}
const combo = {id: 'combo', robot: makeStudyRobot({speed: 5, capacity: 25})}
// Four robots including Average need 16 matches per round. One candidate needs 8.
const request = changes => ({candidates: [fast, big, combo], maxMatches: 60, ...changes})
const result = (rp, bonus = [false, false, false]) => ({rp, bonus})
const fakeRow = (seed, red, blue, results = [result(red > blue ? 3 : 0), result(blue > red ? 3 : 0)]) =>
  ({seed, score: [red, blue], results})
const lineupOf = (study, entry, seed) => annotateStudyRow(study, entry, {...fakeRow(seed, 1, 0), index: 0}).study.lineup

test('each round plays every candidate in both scenarios on both colors within the match cap', () => {
  for (const [maxMatches, rounds] of [[16, 1], [31, 1], [32, 2], [119, 7]]) {
    const {entries, study} = createStudyInput(request({maxMatches}))
    assert.deepEqual([study.maxMatches, study.trials, entries.length], [maxMatches, rounds, 16])
    assert.ok(entries.every(entry => entry.count === rounds && entry.seed === study.seed))
  }
  const {entries} = createStudyInput(request())
  const of = id => entries.filter(entry => entry.scenario === id)
  assert.deepEqual(of('qualification').map(entry => [entry.focus, entry.orientation]),
    [0, 1, 2, 3].flatMap(focus => [[focus, 'normal'], [focus, 'swapped']]))
  assert.deepEqual(of('playoff').filter(entry => entry.orientation === 'normal').map(entry => [entry.focus, entry.opponent]),
    [[0, null], [1, null], [2, null], [3, null]])
  // Both scenarios start immediately.
  assert.deepEqual(entries.slice(0, 4).map(entry => entry.scenario), ['qualification', 'qualification', 'playoff', 'playoff'])
})

test('all candidates and colors face the same qualification field for a seed', () => {
  const {entries, study} = createStudyInput(request())
  const qualification = entries.filter(entry => entry.scenario === 'qualification')
  for (let seed = 0; seed < 50; seed++) {
    const fields = qualification.map(entry => {
      const {red, blue} = lineupOf(study, entry, seed)
      const [own, other] = entry.orientation === 'normal' ? [red, blue] : [blue, red]
      assert.equal(own[0], 'candidate:' + study.candidates[entry.focus].id)
      return [own.slice(1), other]
    })
    for (const field of fields) assert.deepEqual(field, fields[0])
  }
  // Lineup identifiers must describe the robots that are actually simulated.
  const robots = {...Object.fromEntries(Object.entries(study.support).map(([key, robot]) => ['profile:' + key, robot])),
    ...Object.fromEntries(study.candidates.map(({id, robot}) => ['candidate:' + id, robot]))}
  for (const entry of entries) for (const seed of [3, 4]) {
    const project = validate(studyProject(study, entry, seed)), {red, blue} = lineupOf(study, entry, seed)
    assert.deepEqual(project.robots, [...red, ...blue].map(key => robots[key]))
    assert.equal(project.seed, seed)
    assert.deepEqual(studyProject(structuredClone(study), entry, seed), project)
  }
})

test('concept slots stay fixed as candidates are added and playoff excludes Low', () => {
  for (const size of [1, 20]) {
    const candidates = Array.from({length: size}, (_, index) => ({...fast, id: 'c' + index}))
    const {entries, study} = createStudyInput(request({candidates, maxMatches: 1000}))
    for (const scenario of study.scenarios) {
      const entry = entries.find(entry => entry.scenario === scenario)
      let low = 0, concepts = 0, lowMajority = 0
      const draws = 2500
      for (let seed = 0; seed < draws; seed++) {
        const {red, blue} = lineupOf(study, entry, seed)
        const field = [...red.slice(1), ...blue]
        const count = field.filter(key => key === 'profile:low').length
        low += count
        lowMajority += Number(count >= 3)
        concepts += field.filter(key => key.startsWith('candidate:')).length
        assert.ok(!field.includes('candidate:average'))
        if (scenario === 'playoff') assert.ok(field.filter(key => key.startsWith('candidate:')).length <= 3)
        const mirrored = lineupOf(study, {...entry, focus: 1, orientation: 'swapped'}, seed)
        assert.deepEqual([...mirrored.blue.slice(1), ...mirrored.red], field)
      }
      const denominator = scenario === 'qualification' ? 59 : 15
      const slots = scenario === 'qualification' ? 7 : 3
      assert.ok(Math.abs(concepts / (5 * draws) - slots / denominator) < .02)
      if (scenario === 'qualification') {
        assert.ok(Math.abs(low / (5 * draws) - 40 / 59) < .025)
        assert.ok(lowMajority / draws > .75)
      } else assert.equal(low, 0)
    }
  }
})

test('new studies only accept concepts', () => {
  assert.throws(() => createStudyInput(request({mode: 'features'})), /robot concepts/)
  const {study} = createStudyInput(request({mode: 'concepts'}))
  assert.equal(study.version, 3)
  assert.ok(study.candidates.every(candidate => !candidate.feature))
})

test('qualification reports RP chances and playoff reports only wins', () => {
  const {entries, study} = createStudyInput(request({candidates: [fast], maxMatches: 12}))
  const tally = createStudyTally(study)
  // The opposing alliance earns every bonus, which must never be credited to the focus robot.
  const opponent = result(6, [true, true, true])
  const outcomes = {
    average: [[10, 50, result(0)], [50, 50, result(2, [true, false, false])]],
    fast: [[90, 50, result(3)], [90, 50, result(5, [true, false, true])]]
  }
  for (const entry of entries) {
    const swapped = entry.orientation === 'swapped'
    if (entry.scenario === 'qualification') {
      const [own, other, earned] = outcomes[study.candidates[entry.focus].id][+swapped]
      const sides = [[own, earned], [other, opponent]]
      if (swapped) sides.reverse()
      addStudyRow(tally, study, entry, fakeRow(7, sides[0][0], sides[1][0], sides.map(side => side[1])))
    } else {
      addStudyRow(tally, study, entry, (entry.focus === 1) === swapped ? fakeRow(7, 80, 100) : fakeRow(7, 100, 80))
    }
  }
  const summary = summarizeStudy(study, tally)
  assert.deepEqual(Object.keys(summary), ['scenarios'])
  const [qualification, playoff] = summary.scenarios
  assert.deepEqual(qualification, {
    id: 'qualification', comparison: 'shared-field',
    rankings: [
      {id: 'fast', name: 'fast', wins: 2, losses: 0, ties: 0, matches: 2, winRate: 1, meanRP: 4, anyRPChance: 1,
        anyBonusRPChance: .5, energizedChance: .5, superchargedChance: 0, traversalChance: .5},
      {id: 'average', name: 'Average', wins: 0, losses: 1, ties: 1, matches: 2, winRate: 0, meanRP: 1, anyRPChance: .5,
        anyBonusRPChance: .5, energizedChance: .5, superchargedChance: 0, traversalChance: 0}
    ]
  })
  assert.deepEqual(playoff, {
    id: 'playoff', comparison: 'shared-field',
    rankings: [
      {id: 'fast', name: 'fast', wins: 2, losses: 0, ties: 0, matches: 2, winRate: 1},
      {id: 'average', name: 'Average', wins: 0, losses: 2, ties: 0, matches: 2, winRate: 0}
    ]
  })
  assert.equal(summarizeStudy(study, createStudyTally(study)).scenarios[0].rankings[0].meanRP, null)
})

test('qualification ranks by mean RP, then win rate', () => {
  const {study} = createStudyInput(request())
  const tally = createStudyTally(study)
  const records = [[10, 0, 30], [0, 10, 40], [5, 5, 40], [9, 1, 20]]
  records.forEach(([wins, losses, rp], design) => Object.assign(tally.qualification[design], {wins, losses, rp}))
  assert.deepEqual(summarizeStudy(study, tally).scenarios[0].rankings.map(row => row.id), ['big', 'fast', 'average', 'combo'])
})

// Saved before studies had a version. The tally has one list per scenario.
function savedStudy() {
  const {low, average, good} = studyProfiles()
  const record = (wins, losses, score, rp) => ({wins, losses, ties: 0, score, rp, bonusRP: 0})
  const none = record(0, 0, 0, 0)
  const headToHead = [
    {all: record(0, 2, 100, 0), direct: none, baseline: none},
    {all: record(2, 0, 200, 6), direct: record(2, 0, 200, 6), baseline: record(0, 2, 100, 0)}
  ]
  const weak = [record(0, 2, 100, 0), record(2, 0, 200, 6)].map(all => ({all, direct: none, baseline: none}))
  return {
    study: {
      mode: 'features', trials: 1, seed: 7, scenarios: ['average', 'weak', 'playoff'], support: {low, average, good},
      candidates: [{id: 'average', name: 'Average', robot: average},
        {id: 'fast', name: 'fast', robot: fast.robot, feature: {key: 'speed', label: 'Drive speed'}}]
    },
    tally: [headToHead, weak, headToHead]
  }
}

test('saved version 1 studies keep their original lineups and pooled summary', () => {
  const {study, tally} = savedStudy()
  const names = (scenario, opponent, orientation) =>
    studyProject(study, {scenario, focus: 0, opponent, orientation, seed: 7}).robots.map(robot => robot.speed === 5 ? 'fast' : robot.name)
  assert.deepEqual(names('average', 1, 'normal'), ['Average', 'Average', 'Average', 'fast', 'Average', 'Average'])
  assert.deepEqual(names('weak', null, 'swapped'), ['Low', 'Low', 'Low', 'Average', 'Low', 'Low'])
  assert.deepEqual(names('playoff', 1, 'normal'), ['Average', 'Good', 'Average', 'fast', 'Good', 'Average'])

  const summary = summarizeStudy(study, tally)
  assert.deepEqual(summary.rankingScenarios, ['average', 'playoff'])
  assert.deepEqual(summary.rankings[0], {
    id: 'fast', name: 'fast', wins: 4, losses: 0, ties: 0, matches: 4,
    winRate: 1, meanRP: 3, meanBonusRP: 0, meanScore: 100, vsAverageWinRate: 1
  })
  assert.deepEqual(summary.features, [{
    key: 'speed', label: 'Drive speed', variantId: 'fast', winRateDelta: 1, rpDelta: 3, matches: 4, basis: 'head-to-head'
  }])
  assert.deepEqual(summary.scenarios.map(({id, comparison, rpKind}) => [id, comparison, rpKind]), [
    ['average', 'head-to-head', 'qualification'], ['weak', 'vs-low', 'qualification'], ['playoff', 'head-to-head', 'descriptive']
  ])
  assert.equal(summary.scenarios[1].features[0].basis, 'paired-vs-low')
})

test('invalid studies are rejected', () => {
  const rejects = (changes, message) => assert.throws(() => createStudyInput(request(changes)), error => error.statusCode === 400 && message.test(error.message))
  rejects({mode: 'other'}, /robot concepts/)
  rejects({candidates: []}, /candidates/)
  rejects({candidates: [fast, fast]}, /duplicate/)
  rejects({candidates: [{id: 'average', robot: fast.robot}]}, /reserved/)
  rejects({candidates: [{id: 'average', robot: studyProfiles().average}]}, /besides Average/)
  rejects({candidates: [{id: 'bad', robot: {}}]}, /Candidate 1/)
  rejects({maxMatches: 15}, /at least 16 .*4 robots/)
  for (const maxMatches of [undefined, 0, 1.5, '60', 100_001]) rejects({maxMatches}, /whole number from 1 to 100000/)
})

async function serve(t, simulateMatch) {
  const root = await mkdtemp(join(tmpdir(), 'robot-study-'))
  const start = async () => {
    const runs = simulationRuns({store: fileRunStore(root), simulateMatch, parallelism: 2, studyPlan})
    const handlers = [simulationRunHandler(runs), robotStudyHandler(runs)]
    const server = createServer(async (req, res) => {
      for (const handler of handlers) if (await handler(req, res)) return
      res.writeHead(404).end()
    })
    await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
    t.after(() => server.close())
    const base = `http://127.0.0.1:${server.address().port}`
    const get = async path => (await fetch(base + path)).json()
    const post = (path, body) => fetch(base + path, {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(body)})
    const settled = async path => {
      for (;;) {
        const run = await get(path)
        if (!['queued', 'running'].includes(run.status)) return run
        await delay(10)
      }
    }
    return {root, base, get, post, settled}
  }
  t.after(() => rm(root, {recursive: true, force: true, maxRetries: 5}))
  return start
}

const readRows = async (base, id) => (await (await fetch(`${base}/simulation-runs/${id}/results`)).text()).trim().split('\n').map(line => JSON.parse(line))

test('a study persists rows and summary that survive a restart', async t => {
  const simulated = []
  const start = await serve(t, async (project, seed) => {
    simulated.push({project, seed})
    return batch({...project, seed}, 1)[0]
  })
  const first = await start()
  const response = await first.post('/robot-studies', buildStudyPayload(request({candidates: [fast], maxMatches: 17})))
  assert.equal(response.status, 202)
  const created = await response.json()
  assert.deepEqual([created.version, created.maxMatches, created.total, created.completed, created.completionReason], [3, 17, 16, 0, null])
  const done = await first.settled('/robot-studies/' + created.id)
  assert.deepEqual([done.status, done.completed, done.completionReason], ['completed', 16, 'match-limit'])

  const rows = await readRows(first.base, created.id)
  assert.equal(rows.length, 16)
  assert.equal(new Set(rows.map(row => row.study.matchId)).size, 16)
  assert.deepEqual(rows.map(row => row.study.trial), [...Array(8).fill(0), ...Array(8).fill(1)])
  assert.deepEqual([...new Set(rows.map(row => row.seed))], [created.seed, (created.seed + 1) % matchSeedRange])
  for (const row of rows) {
    const [red, blue] = [row.study.red, row.study.blue]
    if (row.study.scenario === 'playoff') assert.deepEqual([red, blue].map(side => Object.keys(side)), [['id', 'score'], ['id', 'score']])
    else assert.deepEqual([red.rp, blue.rp], row.results.map(({rp}) => rp))
  }

  const second = await start()
  assert.deepEqual(await second.get('/robot-studies/' + created.id), done)
  assert.deepEqual((await second.get('/robot-studies')).runs.map(run => run.id), [created.id])
  const generic = await second.get('/simulation-runs/' + created.id)
  assert.ok(generic.entries.every(entry => entry.completed === 2 && entry.project.robots.length === 6))
  // Every simulated lineup can be rebuilt from the saved row's seed.
  const saved = await fileRunStore(first.root).read(created.id)
  for (const row of rows) {
    const rebuilt = studyProject(saved.study, saved.entries[row.entryIndex], row.seed)
    assert.ok(simulated.some(({project, seed}) => seed === row.seed && JSON.stringify(project) === JSON.stringify(rebuilt)))
    assert.deepEqual(row.study.lineup, lineupOf(saved.study, saved.entries[row.entryIndex], row.seed))
  }
})

test('a version 1 study on disk still opens', async t => {
  const start = await serve(t, () => assert.fail('saved studies must not run'))
  const server = await start()
  const {study, tally} = savedStudy()
  const id = '4379c10a-a6db-479b-9073-bf1360fdb4f7', createdAt = '2026-12-27T00:00:00.000Z'
  const entries = [{entryIndex: 0, label: 'weak', count: 1, gameVersion: 2026, seed: 7, scenario: 'weak', orientation: 'normal', focus: 1, opponent: null}]
  await fileRunStore(server.root).create({schemaVersion: 1, id, name: 'Old study', entries, study, createdAt, total: 1},
    {status: 'completed', completed: 1, resultBytes: 0, updatedAt: createdAt, error: null, tally, completionReason: 'trial-limit'})
  const run = await server.get('/robot-studies/' + id)
  assert.deepEqual([run.version, run.trials, run.completionReason, run.summary.rankings[0].id], [undefined, 1, 'trial-limit', 'fast'])
  assert.deepEqual((await server.get('/simulation-runs/' + id)).entries[0].project.robots.map(robot => robot.name).slice(1), Array(5).fill('Low'))
})

test('study submission ignores a client seed', () => {
  const {study} = createStudyInput(request({seed: -1}))
  assert.ok(Number.isInteger(study.seed) && study.seed >= 0 && study.seed < matchSeedRange)
})

test('a stable study stops after complete rounds and persists its actual match count', async t => {
  let calls = 0
  const start = await serve(t, (_, seed) => {
    calls++
    return fakeRow(seed, 10, 20)
  })
  const server = await start()
  const {id} = await (await server.post('/robot-studies', request({candidates: [fast], maxMatches: 245}))).json()
  const run = await server.settled('/robot-studies/' + id)
  assert.deepEqual([run.status, run.completionReason, run.completed, run.total, run.maxMatches], ['completed', 'converged', 192, 240, 245])
  assert.equal(calls, run.completed)
  const rows = await readRows(server.base, id)
  assert.equal(rows.length, run.completed)
  assert.equal(rows.at(-1).study.trial, 23)
  assert.deepEqual((await server.get('/simulation-runs/' + id)).entries.map(entry => entry.completed), Array(8).fill(24))
})

// Each case moves one kind of rate while every other rate stays constant.
for (const [name, simulate] of [
  ['win rates', (_, seed) => fakeRow(seed, seed % 2 ? 20 : 10, seed % 2 ? 10 : 10)],
  ['qualification bonus chances', (_, seed) => {
    const earned = result(1, [seed % 2 === 0, seed % 2 !== 0, false])
    return fakeRow(seed, 10, 10, [earned, earned])
  }]
]) {
  test(`fluctuating ${name} run through the match limit`, async t => {
    const start = await serve(t, simulate)
    const server = await start()
    const {id} = await (await server.post('/robot-studies', request({candidates: [fast], maxMatches: 248}))).json()
    const run = await server.settled('/robot-studies/' + id)
    assert.deepEqual([run.status, run.completionReason, run.completed, run.total], ['completed', 'match-limit', 248, 248])
  })
}

test('a failed match keeps earlier rows and matching totals', async t => {
  let calls = 0
  const start = await serve(t, async (project, seed) => {
    if (++calls === 11) throw Error('worker stopped')
    return fakeRow(seed, 10, 20)
  })
  const server = await start()
  const {id} = await (await server.post('/robot-studies', request({candidates: [fast], maxMatches: 16}))).json()
  const run = await server.settled('/robot-studies/' + id)
  assert.deepEqual([run.status, run.completed, run.error, run.completionReason], ['failed', 10, 'worker stopped', null])
  assert.equal((await readRows(server.base, id)).length, 10)
  const [qualification, playoff] = run.summary.scenarios.map(({rankings}) => rankings.reduce((sum, row) => sum + row.matches, 0))
  assert.equal(qualification + playoff, 10)
})

test('ordinary runs keep entry order, bounded concurrency and stay out of the study list', async t => {
  let running = 0, most = 0
  const start = await serve(t, async (project, seed) => {
    most = Math.max(most, ++running)
    await delay(2)
    running--
    return fakeRow(seed, 1, 0)
  })
  const server = await start()
  const entries = ['a', 'b'].map(label => ({label, count: 3, project: season}))
  const {id} = await (await server.post('/simulation-runs', {entries})).json()
  const run = await server.settled('/simulation-runs/' + id)
  assert.deepEqual([run.status, run.entries.map(entry => entry.completed)], ['completed', [3, 3]])
  assert.deepEqual((await readRows(server.base, id)).map(row => [row.label, row.index, row.runIndex]),
    [['a', 0, 0], ['a', 1, 1], ['a', 2, 2], ['b', 0, 3], ['b', 1, 4], ['b', 2, 5]])
  assert.equal(most, 2)
  assert.deepEqual((await server.get('/robot-studies')).runs, [])
  assert.equal((await fetch(`${server.base}/robot-studies/${id}`)).status, 404)
})
