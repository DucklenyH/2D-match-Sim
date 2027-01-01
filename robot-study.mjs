import {isDeepStrictEqual} from 'node:util'
import {validate} from './engine.ts'
import {season} from './season.js'
import {studyFieldPools, studyProfiles} from './robot-study-model.js'
import {RequestError, randomMatchSeed, readSubmission, respond, sendJSON} from './sim-runs.mjs'

const endpoint = '/robot-studies'
const baselineId = 'average'
const maxCandidates = 40
const matchLimit = 100_000
const orientations = ['normal', 'swapped']
export const studyScenarios = ['qualification', 'playoff']

// Version 4 is version 3 with a qualification field stream of its own. Saved studies keep their version,
// and with it their fields. Studies saved before versions existed are version 1.
const currentVersion = 4
// In version 3, 0x3c6ef372 is also robot 2's failure stream in match2026.js, so robot 2 only broke down when it was
// drawn as Low. A field stream must differ from every stream in that file.
const fieldStreams = {
  3: {qualification: 0x3c6ef372, playoff: 0xa54ff53a},
  4: {qualification: 0x510e527f, playoff: 0xa54ff53a}
}

function studyVersion({version = 1}) {
  if (!Number.isInteger(version) || version < 1 || version > currentVersion) {
    throw new Error(`Robot study version ${version} is not supported`)
  }
  return version
}

function normalizeRobot(robot) {
  const project = structuredClone(season)
  project.robots[0] = robot
  return validate(project).robots[0]
}

const isText = (value, limit) => typeof value === 'string' && value.trim() !== '' && value.length <= limit

// Each concept plays both colors in both scenarios on the same sampled fields.
const roundSize = lineupSize => 4 * lineupSize

function planEntries({candidates, trials, seed}) {
  const matchups = candidates.flatMap((_, focus) =>
    studyScenarios.map(scenario => ({scenario, focus, opponent: null})))
  const entries = []
  for (const {scenario, focus, opponent} of matchups) {
    for (const orientation of orientations) {
      entries.push({
        entryIndex: entries.length,
        label: `${scenario}: ${candidates[focus].name} vs sampled field (${orientation})`,
        count: trials,
        gameVersion: 2026,
        seed,
        scenario,
        orientation,
        focus,
        opponent
      })
    }
  }
  return entries
}

export function createStudyInput(body, profiles = studyProfiles()) {
  const fail = message => { throw new RequestError(400, message) }
  const {name, mode, candidates, maxMatches} = body ?? {}
  if (name !== undefined && !isText(name, 100)) fail('Study name must be 1 to 100 characters')
  if (mode !== undefined && mode !== 'concepts') fail('New studies compare robot concepts.')
  if (!Array.isArray(candidates) || !candidates.length || candidates.length > maxCandidates) {
    fail(`Provide 1 to ${maxCandidates} candidates`)
  }
  if (!Number.isInteger(maxMatches) || maxMatches < 1 || maxMatches > matchLimit) {
    fail(`Maximum matches must be a whole number from 1 to ${matchLimit}`)
  }

  const support = Object.fromEntries(['low', 'average', 'good'].map(key => [key, normalizeRobot(profiles[key])]))
  const lineup = [{id: baselineId, name: support.average.name, robot: support.average}]
  const ids = new Set()
  for (const [index, candidate] of candidates.entries()) {
    const where = `Candidate ${index + 1}: `
    const {id, robot} = candidate ?? {}
    if (!isText(id, 200)) fail(where + 'provide an id of 1 to 200 characters')
    if (ids.has(id)) fail(where + 'duplicate id ' + id)
    ids.add(id)
    if (candidate.name !== undefined && !isText(candidate.name, 100)) fail(where + 'name must be 1 to 100 characters')
    let normalized
    try {
      normalized = normalizeRobot(robot)
    } catch (error) {
      fail(where + error.message)
    }
    if (id === baselineId) {
      if (!isDeepStrictEqual(normalized, support.average)) fail(where + "id 'average' is reserved for the Average profile")
      continue
    }
    lineup.push({
      id,
      // Variants are usually edited copies that still carry the Average profile's name.
      name: candidate.name ?? (normalized.name === support.average.name ? id : normalized.name),
      robot: normalized
    })
  }
  if (lineup.length < 2) fail('Provide at least one candidate besides Average')

  const matchesPerRound = roundSize(lineup.length)
  if (maxMatches < matchesPerRound) {
    fail(`Maximum matches must be at least ${matchesPerRound} to play one balanced round with ${lineup.length} robots, including Average. Raise the maximum or remove candidates.`)
  }
  const study = {
    version: currentVersion,
    mode: 'concepts',
    fieldPools: structuredClone(studyFieldPools),
    maxMatches,
    trials: Math.floor(maxMatches / matchesPerRound),
    seed: randomMatchSeed(),
    scenarios: [...studyScenarios],
    candidates: lineup,
    support
  }
  return {name: name?.trim() ?? 'Concept study', entries: planEntries(study), study}
}

function randomStream(seed) {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let value = Math.imul(state ^ (state >>> 15), state | 1)
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61)
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296
  }
}

// The field depends only on the study and match seed, so every candidate and color faces the same one.
// The number of non-Low opponents is uniform from zero to three, so Low stays common in large studies.
function sampleField({candidates, support}, seed) {
  const random = randomStream(seed ^ 0x3c6ef372)
  const pick = pool => pool[Math.floor(random() * pool.length)]
  const [low, average, good] = ['low', 'average', 'good'].map(key => ({key: 'profile:' + key, robot: support[key]}))
  // Lineup index 0 is Average, which the profiles already provide.
  const competitive = [average, good, ...candidates.slice(1).map(({id, robot}) => ({key: 'candidate:' + id, robot}))]
  const teammates = Array.from({length: 2}, () => pick([low, ...competitive]))
  const competitiveCount = Math.floor(random() * 4)
  const opponents = Array.from({length: 3}, (_, index) => index < competitiveCount ? pick(competitive) : low)
  for (let index = opponents.length - 1; index > 0; index--) {
    const other = Math.floor(random() * (index + 1))
    ;[opponents[index], opponents[other]] = [opponents[other], opponents[index]]
  }
  return {teammates, opponents}
}

function sampleWeightedField({version, candidates, support, fieldPools}, scenario, seed) {
  const random = randomStream(seed ^ fieldStreams[version][scenario])
  const slots = Object.entries(fieldPools[scenario]).flatMap(([tier, count]) =>
    Array(count - Number(tier === 'concept')).fill(tier))
  // Reserve one concept slot for the focal robot, including the Average benchmark.
  // Each background concept slot draws independently from the submitted designs.
  const robots = Array.from({length: 5}, () => {
    const index = Math.floor(random() * slots.length)
    const tier = slots[index]
    slots[index] = slots.at(-1)
    slots.pop()
    if (tier !== 'concept') return {key: 'profile:' + tier, robot: support[tier]}
    const {id, robot} = candidates[1 + Math.floor(random() * (candidates.length - 1))]
    return {key: 'candidate:' + id, robot}
  })
  return {teammates: robots.slice(0, 2), opponents: robots.slice(2)}
}

// Returns red then blue, each with three {key, robot} slots.
function studyAlliances(study, {scenario, orientation, focus, opponent}, seed) {
  const {candidates, support} = study
  const weighted = studyVersion(study) >= 3
  const candidate = index => ({key: 'candidate:' + candidates[index].id, robot: candidates[index].robot})
  let alliances
  if (weighted || scenario === 'qualification') {
    const {teammates, opponents} = weighted
      ? sampleWeightedField(study, scenario, seed) : sampleField(study, seed)
    alliances = [[candidate(focus), ...teammates], opponents]
  } else {
    const good = {key: 'profile:good', robot: support.good}
    alliances = [focus, opponent].map(index => [candidate(index), good, good])
  }
  return orientation === 'normal' ? alliances : alliances.reverse()
}

// Version 1 studies are no longer created, but saved ones still open with their original lineups and summary.
const savedCompositions = {
  average: {comparison: 'head-to-head', rpKind: 'qualification', teammates: ['average', 'average']},
  weak: {comparison: 'vs-low', rpKind: 'qualification', teammates: ['low', 'low'], opponent: 'low'},
  playoff: {comparison: 'head-to-head', rpKind: 'descriptive', teammates: ['good', 'average']}
}

function savedStudyRobots({candidates, support}, {scenario, orientation, focus, opponent}) {
  const {teammates, opponent: opposition} = savedCompositions[scenario]
  const alliance = robot => [robot, ...teammates.map(key => support[key])]
  const focusAlliance = alliance(candidates[focus].robot)
  const otherAlliance = opponent === null
    ? Array(3).fill(support[opposition])
    : alliance(candidates[opponent].robot)
  return orientation === 'normal' ? [...focusAlliance, ...otherAlliance] : [...otherAlliance, ...focusAlliance]
}

// Projects are rebuilt from the saved lineup so each pairing does not store six robots.
// Without a match seed, this returns the entry's first match.
export function studyProject(study, entry, seed = entry.seed) {
  const robots = studyVersion(study) >= 2
    ? studyAlliances(study, entry, seed).flat().map(({robot}) => robot)
    : savedStudyRobots(study, entry)
  return structuredClone({...season, seed, robots})
}

// Rows carry their study's version from version 4 on. Earlier rows stay as they were saved.
const rowVersion = study => studyVersion(study) >= 4 ? {version: study.version} : {}

export function annotateStudyRow(study, entry, row) {
  const {candidates} = study
  const {scenario, orientation, focus, opponent} = entry
  const ids = [candidates[focus].id, opponent === null ? null : candidates[opponent].id]
  const matchId = JSON.stringify([scenario, ...ids, orientation, row.seed])
  if (orientation === 'swapped') ids.reverse()
  const [red, blue] = ids.map((id, side) => ({
    id,
    score: row.score[side],
    ...(scenario === 'qualification' ? {rp: row.results[side].rp} : {})
  }))
  const [redLineup, blueLineup] = studyAlliances(study, entry, row.seed).map(slots => slots.map(({key}) => key))
  return {
    study: {
      ...rowVersion(study),
      matchId,
      contextId: `${scenario}:${row.seed}`,
      scenario,
      trial: row.index,
      orientation,
      red,
      blue,
      lineup: {red: redLineup, blue: blueLineup}
    }
  }
}

const matchesIn = ({wins, losses, ties}) => wins + losses + ties
const mean = (total, count) => count ? total / count : null
const winRate = tally => mean(tally.wins, matchesIn(tally))

const emptyRecord = () => ({wins: 0, losses: 0, ties: 0})
// Listed in the order of `bonus` in a REBUILT result.
const bonuses = ['energized', 'supercharged', 'traversal']

export function createStudyTally({candidates}) {
  return {
    qualification: candidates.map(() => ({
      ...emptyRecord(), rp: 0, anyRP: 0, anyBonusRP: 0, ...Object.fromEntries(bonuses.map(key => [key, 0]))
    })),
    playoff: candidates.map(() => ({...emptyRecord(), vsAverage: emptyRecord()}))
  }
}

function addOutcome(record, {score}, side) {
  const difference = score[side] - score[1 - side]
  record[difference > 0 ? 'wins' : difference < 0 ? 'losses' : 'ties']++
}

export function addStudyRow(tally, study, {scenario, orientation, focus, opponent}, row) {
  if (row.study && row.study.version !== rowVersion(study).version) {
    throw new Error('This match was played under another robot study version')
  }
  const focusSide = orientation === 'normal' ? 0 : 1
  if (scenario === 'qualification') {
    const record = tally.qualification[focus]
    const {rp, bonus} = row.results[focusSide]
    addOutcome(record, row, focusSide)
    record.rp += rp
    record.anyRP += Number(rp > 0)
    record.anyBonusRP += Number(bonus.some(Boolean))
    bonuses.forEach((key, index) => { record[key] += Number(Boolean(bonus[index])) })
    return
  }
  addOutcome(tally.playoff[focus], row, focusSide)
  if (opponent === null) return
  addOutcome(tally.playoff[opponent], row, 1 - focusSide)
  // Average is always lineup index 0, and pairs are stored in ascending order.
  if (focus === 0) addOutcome(tally.playoff[opponent].vsAverage, row, 1 - focusSide)
}

function summarizeQualification(candidates, records) {
  const rows = candidates.map(({id, name}, design) => {
    const record = records[design], matches = matchesIn(record)
    return {
      id, name,
      wins: record.wins, losses: record.losses, ties: record.ties, matches,
      winRate: winRate(record),
      meanRP: mean(record.rp, matches),
      anyRPChance: mean(record.anyRP, matches),
      anyBonusRPChance: mean(record.anyBonusRP, matches),
      energizedChance: mean(record.energized, matches),
      superchargedChance: mean(record.supercharged, matches),
      traversalChance: mean(record.traversal, matches)
    }
  })
  const average = rows[0]
  const features = candidates.flatMap(({id, feature}, design) => {
    if (!feature) return []
    const row = rows[design], ready = row.matches > 0 && average.matches > 0
    return [{
      key: feature.key, label: feature.label, variantId: id,
      winRateDelta: ready ? row.winRate - average.winRate : null,
      rpDelta: ready ? row.meanRP - average.meanRP : null,
      matches: row.matches,
      basis: 'shared-field'
    }]
  })
  return {
    id: 'qualification',
    comparison: 'shared-field',
    rankings: rows.toSorted((a, b) => b.meanRP - a.meanRP || b.winRate - a.winRate),
    features: features.sort((a, b) => b.rpDelta - a.rpDelta || b.winRateDelta - a.winRateDelta)
  }
}

function summarizePlayoff(candidates, records) {
  const rankings = candidates.map(({id, name}, design) => {
    const {vsAverage, ...record} = records[design]
    return {id, name, ...record, matches: matchesIn(record), winRate: winRate(record), vsAverageWinRate: winRate(vsAverage)}
  }).sort((a, b) => b.winRate - a.winRate)
  const features = candidates.flatMap(({id, feature}, design) => {
    if (!feature) return []
    const {vsAverage} = records[design], matches = matchesIn(vsAverage)
    return [{
      key: feature.key, label: feature.label, variantId: id,
      // Average wins exactly the direct matches this design loses.
      winRateDelta: mean(vsAverage.wins - vsAverage.losses, matches),
      matches,
      basis: 'head-to-head'
    }]
  }).sort((a, b) => b.winRateDelta - a.winRateDelta)
  return {id: 'playoff', comparison: 'head-to-head', rankings, features}
}

export function summarizeStudy(study, tally) {
  const version = studyVersion(study)
  if (version === 1) return summarizeSavedStudy(study, tally)
  if (version >= 3) {
    const {features, ...qualification} = summarizeQualification(study.candidates, tally.qualification)
    const rankings = study.candidates.map(({id, name}, index) => {
      const {wins, losses, ties} = tally.playoff[index]
      return {id, name, wins, losses, ties, matches: wins + losses + ties, winRate: winRate(tally.playoff[index])}
    }).sort((a, b) => b.winRate - a.winRate)
    return {scenarios: [qualification, {id: 'playoff', comparison: 'shared-field', rankings}]}
  }
  return {
    scenarios: [
      summarizeQualification(study.candidates, tally.qualification),
      summarizePlayoff(study.candidates, tally.playoff)
    ]
  }
}

function sumTallies(tallies) {
  const sum = {...emptyRecord(), score: 0, rp: 0, bonusRP: 0}
  for (const tally of tallies) for (const key of Object.keys(sum)) sum[key] += tally[key]
  return sum
}

// Version 1 tallies keep each design's matches, its matches against Average, and Average's side of those.
function summarizeSavedStudy({candidates, scenarios}, tally) {
  const combined = (indexes, key) => candidates.map((_, design) => sumTallies(indexes.map(index => tally[index][design][key])))
  function report(indexes, comparison) {
    const [all, direct, baseline] = ['all', 'direct', 'baseline'].map(key => combined(indexes, key))
    const rankings = candidates.map(({id, name}, design) => {
      const result = all[design], matches = matchesIn(result)
      return {
        id, name,
        wins: result.wins, losses: result.losses, ties: result.ties, matches,
        winRate: winRate(result),
        meanRP: mean(result.rp, matches),
        meanBonusRP: mean(result.bonusRP, matches),
        meanScore: mean(result.score, matches),
        vsAverageWinRate: winRate(direct[design])
      }
    }).sort((a, b) => b.winRate - a.winRate || b.meanRP - a.meanRP || b.meanScore - a.meanScore)
    const paired = comparison === 'vs-low'
    const features = candidates.flatMap(({id, feature}, design) => {
      if (!feature) return []
      const variant = paired ? all[design] : direct[design], average = paired ? all[0] : baseline[design]
      const matches = matchesIn(variant), ready = matches > 0 && matchesIn(average) > 0
      return [{
        key: feature.key, label: feature.label, variantId: id,
        winRateDelta: ready ? winRate(variant) - winRate(average) : null,
        rpDelta: ready ? variant.rp / matches - average.rp / matchesIn(average) : null,
        matches,
        basis: paired ? 'paired-vs-low' : 'head-to-head'
      }]
    }).sort((a, b) => b.winRateDelta - a.winRateDelta || b.rpDelta - a.rpDelta)
    return {rankings, features}
  }
  const headToHead = scenarios.filter(scenario => savedCompositions[scenario].comparison === 'head-to-head')
  const rankingScenarios = headToHead.length ? headToHead : scenarios
  return {
    ...report(rankingScenarios.map(scenario => scenarios.indexOf(scenario)), savedCompositions[rankingScenarios[0]].comparison),
    rankingScenarios,
    scenarios: scenarios.map((id, index) => {
      const {comparison, rpKind} = savedCompositions[id]
      return {id, comparison, rpKind, ...report([index], comparison)}
    })
  }
}

const minimumTrials = 20
const stableCheckpoints = 5
const rateTolerance = 0.003

// Stops once every reported rate stays within the tolerance over consecutive full rounds.
function studyConvergence(matchesPerTrial) {
  const recentRates = []
  return {
    matchesUntilCheck(completed) {
      const trial = Math.max(minimumTrials, Math.floor(completed / matchesPerTrial) + 1)
      return trial * matchesPerTrial - completed
    },
    check(completed, tally) {
      if (completed < minimumTrials * matchesPerTrial || completed % matchesPerTrial !== 0) return false
      // Win, tie and bonus chances determine mean RP, so it needs no separate tolerance.
      const share = (record, keys) => keys.map(key => mean(record[key], matchesIn(record)))
      const rates = [
        ...tally.qualification.flatMap(record => share(record, ['wins', 'ties', 'anyRP', 'anyBonusRP', ...bonuses])),
        ...tally.playoff.flatMap(record => share(record, ['wins'])),
        // Average has no matches against itself.
        ...tally.playoff.slice(1).flatMap(({vsAverage}) =>
          matchesIn(vsAverage) ? share(vsAverage, ['wins', 'losses']) : [])
      ]
      recentRates.push(rates)
      if (recentRates.length > stableCheckpoints) recentRates.shift()
      if (recentRates.length < stableCheckpoints) return false
      return rates.every((_, index) => {
        const values = recentRates.map(checkpoint => checkpoint[index])
        return Math.max(...values) - Math.min(...values) <= rateTolerance + Number.EPSILON
      })
    }
  }
}

// Hooks used by the shared run queue for inputs that contain a saved study.
export const studyPlan = {
  project: studyProject,
  annotate: annotateStudyRow,
  createTally: createStudyTally,
  addRow: addStudyRow,
  convergence: studyConvergence
}

function studyMetadata({study, entries, tally, ...metadata}, detailed) {
  const {candidates, support, ...settings} = study
  return {
    ...metadata,
    ...settings,
    candidates: detailed ? candidates : candidates.map(({robot, ...candidate}) => candidate)
  }
}

export function robotStudyHandler(runs) {
  return async (req, res) => {
    const path = req.url.split('?', 1)[0]
    if (path !== endpoint && !path.startsWith(endpoint + '/')) return false
    await respond(res, async () => {
      if (req.method === 'POST' && path === endpoint) {
        const run = await runs.submit(createStudyInput(await readSubmission(req)))
        res.setHeader('Location', endpoint + '/' + run.id)
        sendJSON(res, 202, studyMetadata(run, true))
      } else if (req.method === 'GET' && path === endpoint) {
        const studies = (await runs.list()).filter(run => run.study)
        sendJSON(res, 200, {runs: studies.map(run => studyMetadata(run, false))})
      } else if (req.method === 'GET') {
        const run = await runs.read(path.slice(endpoint.length + 1))
        if (!run?.study) throw new RequestError(404, 'Robot study not found')
        sendJSON(res, 200, {...studyMetadata(run, true), summary: summarizeStudy(run.study, run.tally)})
      } else {
        throw new RequestError(405, 'Method not allowed')
      }
    })
    return true
  }
}
