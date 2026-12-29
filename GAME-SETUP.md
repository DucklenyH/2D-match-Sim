# Add a game and find strong strategies in this simulator

Use Node 24 or later. Keep rules, assumptions and results in a guide like `CRESCENDO.md`.

## 1. Read the manual

Record the season, revision, document digest and applicable updates.
For every fact below, give the page or rule ID, units and interpretation.
Mark estimates and omitted rules explicitly. Never borrow a previous year's thresholds.

- Draw the field in metres. Locate starts, pieces, obstacles, clearances, targets and protected zones.
- Separate control periods, transition delays, scoring windows and the instants when status is judged.
  Label timings and dimensions the manual omits as assumptions.
- Tabulate points by phase, bonuses, caps, multipliers and tie rules. Separate playoff scoring from ranking points.
- Count supplies and preloads. List possession, robot size, movement and human player limits.
- For each foul, note the trigger, protected party, duration, reset condition and award.
- Specify when endgame status is judged, which awards stack and how shared structures score.

## 2. Prove the match engine works first

Follow `crescendo.js`. Export a project with `game.version`, `seed` and six robots (red first).
Model validation on `checkCrescendo`. Reject invalid paths, hardware, loads and policies.
Implement `simulateCrescendo(project, record=true, autoOnly=false, learning=null)` under your own name.
Use seeded randomness and fixed steps. Keep drawing and recording out of game decisions.
Implement movement, collisions, possession, scoring, calls and a working built-in controller.
Return `score`, `bonus`, `results`, `bots`, `frames` and `events`. Expose a piece inventory for tests.
Check the bot statistics read by `lab.ts` in `batch`. Its `summarize` reports red wins only.

Copy the test patterns in `crescendo-tests.mjs`. Add your suite to `package.json` under `scripts.test`.

- Hand-score small cases. In 2024 an AUTO speaker, plain TELEOP speaker and park give 5 + 2 + 1 = 8.
- Test just before, at and after each deadline. Check foul points go to the correct side.
- Add a test-only check at every step that supply, floor, held, airborne, retired and lost pieces add up.
  Track physical pieces separately from scores, because some games return scored pieces to the field.
- Repeat each seed. Recorded and headless matches must agree on scores, results and final robots.
- Swap colours on matched lineups across seeds. Check for systematic station or update-order advantages.
- Log robots trying to move without progress. Replay jams at walls, narrow gaps and contested pickups.
  Distinguish deliberate waiting from broken routes. Test recovery after the obstruction clears.

## 3. Build about ten robot presets

Follow `crescendo-robots.js` (`crescendoRobots` and `crescendoLineup`).
Include fast and slow scorers, a specialist, a passer, a defender, a climber and ordinary partners.
Vary size, acceleration, pickup and aim times, range, accuracy, reliability, AUTO and endgame.
Label every value sourced (give the reference) or estimated (give the reason and plausible range).
With only a manual, treat invented performance as estimated. See `CRESCENDO.md` and `REEFSCAPE.md`.
Check actual cycle times and success rates. Keep hardware and AUTO fixed when comparing TELEOP.

## 4. Give the controller meaningful choices

List distinct scoring targets and timing choices, collection sources, legal steals, denial of supply,
ferrying, receiving, defending a scorer or route, and endgame options where the rules allow them.
Define team plans too. Try two passers feeding a scorer, or a defender protecting a two-robot cycle.
For each action specify its target, start conditions, completion, interruption and fallback.
Mask impossible actions before selection. Test empty hands, full goals, occupied slots and phase changes.
Recheck legality at execution. If nothing is possible, wait or reposition and reconsider.
Follow `crescendoChoice` in `crescendo-policy.js`. Keep action and feature order stable across saves.
Include time, margin, distances, inventory, opponents and each partner's activity and load.
Track incoming pieces, reserved targets and who is free to collect. Use only observable information.

## 5. Connect the game

Use one numeric version throughout. Search for `2024` and `crescendo` to follow these branches.

- In `games.js` add `{year,name,version,project}` to `games` in year order. `gameProject` clones it.
  Update the two catalog checks at the top of `tests.mjs`: the year list, and a year that is still absent.
- In `engine.ts` dispatch `validate` and `simulate` before the demo fallback. Forward `record`.
- In `robots.js` extend `designKeys` and `strategyKeys`. Check `presetOf` preserves AUTO, tuning and policy.
  Clear stale optional fields in `assignDesign`. Test saving, loading and replacing a robot.
- In `server.mjs` add every browser module and asset to `files`. Route `/auto` in the `createServer`
  callback to your simulator with `true,true`. `/config`, `/match` and `/batch` use the shared paths.
- In `field.js` extend `draw` for geometry, loads and flights. Follow `crescendo-view.js` for interpolation.
- In `app.js` add a year predicate like `crescendo`. Wire `field`, `drawReplay`, `paint` and `run`.
  Adapt `unitKey`, `bounds`, `input` and `robotBuilder` including form submission and hidden fields.
  Update `savedAlliances`, `alliancePanel`, `ensureSimRunPanel` and `renderLab` for plans, presets and saves.
  Add the manual page in `render`. Follow `crescendo-ui.js` for clock, status, inventory and lab controls.
- Copy `crescendo-training.js`. Import your adapter into `training-games.js` and append it to `trainingGames`.
  `hasTraining` enables the tab in `nav`. `trainingGame` selects the adapter for server and workers.

Supply `version`, `name`, `project`, `presets()`, `describe(robot)` and `prepareRobot(robot)`.
Return validated copies. Preserve hardware and AUTO. Give `policyKey` and `tuningKey` unique names.
Set `tuningNames` and `defaultTuning` for three controls in [0,1]. Supply `actions` and `featureCount`.
Implement `initialPolicy(random)`, `validPolicy` and `upgradePolicy`. A policy is `{version,episodes:0,weights}`.
`weights` is one flat array, action by action, of `actions.length * featureCount` numbers in [-20,20].
Version the layout. Implement `imitate(robot,tuning,random)` to reproduce the built-in controller as a learned policy.
Bind `simulate`. Call `learning?.onDecision?.(i,{action})` with the robot index and chosen action index.
Provide `boundaries`, `teleopTick`, `phase(frame,tick)`, `clock(tick)` and `replay(frames,tick,mix,selected)`.
Use 0.1-second replay ticks starting at tick 0. Frames hold `score:[red,blue]` and six `bots` with `x,y` in metres and `action`.
Check the TELEOP jump, final frame and video export.

## 6. Check behaviour before a long run

Run `npm test`. Force each action in a legal situation. Assert both the choice and its physical effect.
Compare the first imitated policy with its built-in parent on matched seeds before mutation.
Check passes, pickups, scoring mix, fouls and climbs. Similar totals can hide lost behaviour.
In 2024 a learned strategy built from generic weights cut one robot from 621 passes to 4 at generation 14.
Force one-, two- and three-robot changes against unchanged controls on paired seeds.
Repeat with several partner types and several opponents, including the built-in controller
and a saved champion (or a fixed reference lineup if there is none yet).
In 2024 one ferrier gained about zero and two gained about 12, but only against opponents that never steal.
The same pair lost by about 10 to opponents that took its passes, and won by 6 once their stealing was switched off.
To explain a win or loss, switch off one mechanism at a time and replay the same seeds.
Replay large gains. Fix wins from clipping, duplicate pieces, illegal contact or clock bugs before training.

## 7. Train and watch the run

Start with `trials:36, confidence:1, mutation:8, hallRounds:60, hallWinRate:.55` as in 2024.
In `evolution.js`, `createEvolution` starts the roster. `playTrial` measures a match.
Pair each change with its baseline on the same seed and lineup. Rotate through all six stations.
Require positive mean margin gain of at least one standard error (SE). Mutation scales weight changes.
Noise can clear this threshold. Accepted changes count decisions, not progress against a fixed opponent.

Set `groups:{perGeneration:4,trioShare:.25,complementary:.5}` for four pair or trio proposals.
Groups default off, need at least six robots and leave old saved runs unchanged.
For complementary plans implement `groupProposal(members,random)`. Each member is `{robot,strategy}`.
Return one `{tuning}` or `{policy}` per member in order, or `null`.
Screen on 36 paired trials (gain ≥ 1 SE). Confirm on 36 fresh pairs (≥ 0.5 SE).
Accept or reject the whole plan. Audit on 36 more seeds with each change alone.
Interaction equals group gain minus the sum of individual gains on those seeds.
With ten robots budget 720 solo matches + 288 group screening matches per generation.
Add 72 per confirmation and `72*(2+members)/2` per audit. Compare runs by total matches.
With `enableHall`, `challengeHall` tests the roster every ten generations against the title holder.
At these settings 60 rounds play both colours on identical hardware. Promotion needs 66 wins
in 120 matches and positive total margin. Include separate `hall.matches` in the budget.

Use a free port and an empty results directory. In PowerShell from the repository root run

```powershell
$env:DRIVEBASE_PORT = '4387'
$env:DRIVEBASE_SIMULATION_RESULTS_DIR = Join-Path $PWD 'simulation-results/trial-01'
node server.mjs
```

Run this in a second PowerShell terminal in the same directory.
Replace 2024 with your version. `presets()` supplies full robot objects. Use a short target first.

```powershell
@'
import {trainingGame} from './training-games.js'
const game = trainingGame(2024)
const url = 'http://127.0.0.1:4387/training?game=' + game.version
const until = 10
const response = await fetch(url, {
  method: 'POST', headers: {'Content-Type':'application/json'},
  body: JSON.stringify({action:'start', id:null, robots:game.presets(), until, hallOfFame:true})
})
const start = await response.json()
if (!response.ok || start.error || !start.id) throw Error(start.error || 'Start failed')
for (;;) {
  await new Promise(resolve => setTimeout(resolve, 15000))
  const res = await fetch(url)
  const s = await res.json()
  if (!res.ok || s.error || s.id !== start.id) throw Error(s.error || 'Run changed')
  console.log(s.generation, s.matches, s.savedAt, s.hall?.last)
  if (!s.running) {
    if (s.generation !== until) throw Error('Stopped early')
    break
  }
}
'@ | node --input-type=module
```

A dead server is a failure. Investigate stalled counts. Check the checkpoint before restarting.
`createTraining` in `strategy-training.mjs` requires the current ID. `null` means no prior run.
To continue, GET the run ID and POST `{"action":"resume","id":"<current ID>","until":400}`. Monitor again.
`until` enables parallel trials. Set `DRIVEBASE_TRAINING_WORKERS` before launch to limit workers.

## 8. Judge on unseen seeds

Freeze the founder, champion and latest roster. POST `{action:'replay',id,generation}` for saved robots.
Reserve at least 700 fresh seed pairs per comparison. Play each seed twice, swapping colours.
Use identical hardware and AUTO on both sides. Vary partner mixes and report each matchup.
Report wins, losses and ties. Average the two candidate-side margins within each seed.
Give a 95% range of mean ± 1.96 × sample standard deviation of pair averages / √pair count.
For win share use the same calculation on each pair's fraction won. A margin range crossing zero is inconclusive.
Vary estimated contact, accuracy and delay settings. Replay surprises such as defence always losing.
Report gains that disappear under plausible changes as sensitive to the model.

## 9. Final checklist

- [ ] Rules cited, estimates labelled, tests green, presets and replays round-trip.
- [ ] Every action observed, teamwork tested, no unexplained wins or stuck robots.
- [ ] Save the commit, settings, roster, match budget, seed lists, results and limitations.
- [ ] Report the strongest strategies found in this simulator. Avoid claims about untested plans or real teams.

Common mistakes

- Training before the engine is checked. Evolution finds every loophole.
- Testing a plan only against the weak starting strategy.
- Trusting a robot's name. The 2024 “ferry shooter” almost never passed.
- Quoting the gain that got a change accepted. It is biased upward. Measure again on new seeds.
- Counting accepted changes, or comparing runs by generation when their matches per generation differ.
- Reusing training seeds for the final comparison.
