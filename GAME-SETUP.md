# Set up a game and find strong strategies

This guide works for any FRC game. It tells an agent how to go from a game manual to a simulator whose
robots, alliances and strategies look like late-season playoffs, and how to notice when they do not.

Use Node 24 or later. Write the rules, assumptions, checks and results in `<GAME>.md`.

**Three failures to avoid.** All can hide behind realistic total scores.

1. *Wrong robots.* Training only changes how robots play. It never changes hardware. If no preset can do
   what top robots do, no amount of training will show it.
2. *Missing choices.* Training only picks from the actions you wrote. If a plan needs an action that does
   not exist, such as waiting for a partner's pass, that plan will look bad and die out. An action that exists in only
   one form, such as a pass that always lands in one place, is missing too. Section 1A prevents this.
3. *Wrong alliances.* Playoff alliances are drafted. Two very good robots play with one much weaker robot.
   Three of the world's best on one team almost never happens, and strategies found that way do not transfer.

So most of the work is in sections 1A and 3 to 7, before training. **Do them in order: list every possible action, then
build, then train.** Do not start a training run while section 1A has an open row.

**What good looks like, in any game:** every robot is always doing something useful, drives smoothly, and keeps out
of the others' way. A strategy can turn out different from the real one. Robots that bump, circle or stand around are
always a fault, so fix that first.

**Work in a fast loop.** Get a simple version running, train 10 generations, watch a few matches, fix the worst thing
you see, repeat. Keep a test only if it would catch a real fault.

## 0. Decide what evidence is allowed

- **Blind:** the manual plus anything published before kickoff. Name the manual revision and the cutoff date.
  A later manual revision is fine for rules, but note what changed. Never open results, videos, robot reveals,
  code or discussion from the season itself, or other branches, result folders and run write-ups (`*-BLIND-RUN.md`) of this repository. Log every source with its date, and list what you may already
  remember about the season. Give each choice a reason that stands without that memory.
- **Informed:** real matches are allowed. Do section 12 as well.

A blind run still aims at the *end* of the season. Do not limit robots to what teams had already built
before kickoff. New games bring new mechanisms, and top teams keep improving until Championship.

This guide quotes 2019, 2022 and 2023 as examples. If you set up one of those games blind, ignore its own figures.

## 1. Read the manual

Record the season, revision, document digest and applicable updates.
For every fact below, give the page or rule ID, units and interpretation.
Mark estimates and omitted rules explicitly. Never borrow a previous year's thresholds.

- Draw the field in metres. Locate starts, pieces, obstacles, clearances, targets and protected zones.
- **Work out how the two halves relate before writing coordinates.** Some fields are mirrored across the centre line
  (the same element is on the same long side for both alliances). Others are rotated by 180° (it is on opposite
  long sides). It changes every season, and single elements can break the pattern. Read it from the manual's top
  view. For each element, list the end and the long side for red *and* for blue.
- Look at the drawings as images, not only at extracted text. Many positions exist only in figures.
- Separate control periods, transition delays, scoring windows and the instants when status is judged.
- Tabulate points by phase, bonuses, multipliers and tie rules. Separate playoff scoring from ranking points.
- Give every target its capacity, and what blocks or unlocks it.
- Follow each piece after it is scored or missed. Does it leave play, return to the field, or go to the
  opponent? Who can use it next, and how often can the same piece score?
- Count supplies and preloads. List possession, robot size, movement and human player limits.
- For each foul, note the trigger, protected party, duration, reset condition and award.
- Specify when endgame status is judged, which awards stack and how shared structures score.

## 1A. List every possible action before you build anything

Do this from the manual and the field drawing alone, before you open or write any engine code. Reading an existing engine
first makes you list what it already does. The question is not "what will teams do?" but "what do the rules and the
field allow?" Do not judge yet. An idea that looks bad still gets a row.

**Build the list from tables, not from memory.** Ideas you think of yourself always leave gaps. Combinations do not.

1. **Zones.** Split the whole field into zones: around each pickup, each target, each corner, the space along each wall,
   the middle, each side of each obstacle, and every area with its own rule. Leave no floor uncovered. For each zone and
   alliance write who may enter, when, what is protected there, and what may be done from it.
2. **Piece journeys.** For each kind of piece list every place and state it can be in: staged, with a human player, on the
   floor in each zone, held, in the air, scored, missed. Then make a table with every zone as a start and every zone,
   target and partner as an end. Fill **every** cell with all the ways to move a piece between the two: carry it, score it,
   throw it, roll or push it, drop it, hand it over, or have a human player send it. Write the distance and the rule that
   allows or forbids it. Do not leave out long moves, moves that score nothing, or moves in several steps.
3. **Chains.** From that table list every route from each source to each target with one, two and three robots. Include routes
   where the robots never leave their own part of the field. For each handover write where the piece can land, who can reach
   it there, whether an opponent can take it, and what the receiver does while waiting.
4. **Robots without a piece.** For every zone: what can a robot usefully do there? Collect, wait, receive, clear, block, guard,
   push a loose piece, draw a defender away, unlock something, or prepare the endgame.
5. **Opponents.** For every opposing action in the list, write each legal way to slow, deny, steal or undo it, and how the other
   side can avoid that.
6. **Time.** Go through the list again for AUTO, each later period, the last 30 seconds and the endgame. Mark which actions change
   in value, become legal or stop being legal. Points often differ between periods, so rank the targets for each period.
7. **Settings.** An action is rarely one thing. For each one list what can be varied: from where, to where, how far, by which
   route, when, how many, and for whom. Each useful setting is a choice training must be able to change.

**AUTO needs its own list.** For every start position list every order of pieces a robot can reach in time, and every target
for each piece. Use AUTO points. A robot should not score in a low-value target when it can use a better one in nearly the
same time. Then write what happens when something goes wrong: a piece is already gone, a pickup or shot misses, a partner is
in the way, the route is blocked. Each case needs a next step: go to another piece, score what it holds, or move to where
TELEOP starts best. A robot must never stand still in AUTO because its plan broke.

**Give every row a verdict.** Put the table in `<GAME>.md` with these columns: action, start zone, end zone, settings, rule,
time and points estimate, verdict. Only three verdicts are allowed:

- *Build.* Name the engine action and the plan or policy setting that will choose it.
- *Impossible.* Quote the rule, or give the size or distance that stops it.
- *Dropped.* Give a calculation showing it is worse than another row **in every situation**. "Teams would not do this" and
  "probably too slow" are not reasons. If it is close or you are unsure, build it.

**Then look for what you missed.** Give a fresh agent only the manual, the field drawing and the instructions in this section.
Do not show it your list or the code. Compare the two lists and settle each difference. Repeat until a new list adds nothing.

Later sections use this table. Section 5 turns each *Build* row into an action. Before training, fill in three more columns:

- **Works:** a forced test showed the action happening from start to finish, with a partner if it needs one.
- **Can be chosen:** at least one starting plan or policy uses it, **and** training can switch it on, off and change its
  settings. An action that exists in the engine but that no plan can reach does not count.
- **Forced result:** the best alliance you can build around it, played against your best other plan. Give it suitable robots and
  settings, with partners doing their half.

An empty cell means you are not ready to train.

## 2. Build a match engine you can trust

Export a project with `game.version`, `seed` and six robots (red first).
Implement `simulate(project, record=true, autoOnly=false, learning=null)`.
Use seeded randomness and fixed steps. Keep drawing and recording out of game decisions.
Implement movement, collisions, possession, scoring, calls and a working built-in controller.
Return `score`, `bonus`, `results`, `bots`, `frames` and `events`. Put every scoring category in `results`.
Check the bot statistics read by `lab.ts` in `batch`. Its `summarize` reports red wins only.

- Give each target its own handling time and success chance. A high or far target is not as easy as a low one.
- Model time as travel plus alignment plus handling. Travel must respect acceleration and turning.
- Let contact cost time. A robot being defended, or sharing a narrow lane, should visibly lose seconds.
- **Make robots plan around moving robots, not only fixed obstacles.** Call `steer` in `traffic.js` between your router
  and your motion step. It predicts where the others will be over the next second and picks a speed and direction that
  miss them. Give it every robot's true velocity, goal and wanted velocity from one snapshot per tick, and say whether
  the field is mirrored or rotated. Pushing robots apart after they touch is not avoidance.
- **Give partners different places to go.** Steering cannot fix two robots sent to one spot. Space the working spots at
  each pickup and target by the real robot width, and give robots without a spot a waiting place off the route.
  `assignSpots` and `queueSpot` in `traffic.js` do this. Call them a few times a second, not every tick.
- A robot must not flee from a defender or let one herd it across the field. After about half a second of being held up,
  let it push past.
- Missed and returned pieces must land somewhere plausible, take time to recover, and sometimes be lost.

To see working examples, open `training-games.js` and follow the imports of any adapter there. A complete
game has files for rules and engine, policy, robots, training adapter, drawing and page text.
Copy code patterns from other games, never their robot numbers or strategy conclusions.

Copy the test patterns of an existing game. Add your suite to `package.json` under `scripts.test`.

- Draw the simulator's field from above and compare it with the manual's top view, element by element, for both
  alliances. Do this before running a match and save the picture. Colour-swap tests cannot find a wrong layout,
  because a wrong field can still be fair. Add a test for the end and long side of each element.
- Hand-score small cases. Test just before, at and after each deadline.
- Add a test-only check at every step that supply, floor, held, airborne, scored and lost pieces add up.
- Repeat each seed. Recorded and headless matches must agree on scores, results and final robots.
- Swap colours on matched lineups across several hundred seeds. Neither side may have an advantage.
- Run `node contact-check.mjs <version>`. It reports how long partners and opponents touch, where and during which actions,
  and how long robots stand or circle without a result. A stall count misses robots that keep bumping, because they
  are still moving. Partner contact under 1% of TELEOP is reachable without losing score.
- Log robots trying to move without progress. Replay jams at walls, narrow gaps and contested pickups.
  Two robots that block each other must both have a way out, and neither colour may always yield.

## 3. Work out the game on paper first

Fill in this worksheet before you design any robot. It tells you what good play should look like, so you
can recognise when the simulator disagrees. Use the speeds and handling times from the table in section 4.

1. **Real value of each scoring option.** Points, minus what the opponent can gain from it, plus what it
   unlocks, times its success chance. If the piece goes to an opponent, include their success chance. Then follow a miss:
   where does the piece land, who gets it first, and what do they score with it?
2. **Crossovers.** Where two options are close, find the success rate at which the better one flips. Those
   rates are your most important assumptions. Test both sides of each flip. For these, do not simply take the middle value. Use
   the value that fits the level you study, say why, and train with the other side of the flip too if you cannot decide.
3. **Trip times.** For every pickup-to-target pair, distance and travel time at realistic speed.
4. **Ceiling.** Two excellent robots and one average one, whole match: pieces scored, targets filled, points. Compare with
   the capacity of each target, and with how fast pieces come back into play. If the best targets fill up, what is the next best use of time?
5. **Endgame.** Points per second of a climb or similar, including the drive there, against one more cycle.
6. **Ways to divide the work** between two very good robots and one weaker one. Three independent scorers. Two
   scorers and a defender. The weaker robot, or a strong one, feeding one or two finishers. Split by target, or by field area. For each, say what would make it win.
7. **Predictions.** Write down the scoring mix you expect from a typical Einstein alliance and a typical district
   championship alliance, against real opposition, category by category, with a range. Commit it before you
   run any match.

## 4. Build robots that match a late-season playoff field

### Start from what one robot can do

List every job in the game: each pickup source, each target, each handoff, clearing or denial, endgame.
Design your first robot to do **all** the important ones, then check that it is buildable: do the mechanisms fit
the size and height limits together, and can one mechanism serve several jobs, as good robots usually manage?
For each limit you want to add, name the rule, space or physics that forces it. "Doing two things makes
it slow" and "a specialist would be faster" are both guesses. Test all-rounders and specialists against each other.

Past seasons show why. In 2023 the best robots placed both pieces at all heights and balanced, and 67% of
Einstein alliances filled all 27 grid spaces, against 10% at district championships. Many people doubted
full grids were possible even in April. Scoring by top teams rose about 25 to 38% from their first event to
Championship in 2019 and 2023. Kickoff estimates are usually too low and too specialised.

### Use this roster

| Count | Tier | What it can do |
| --- | --- | --- |
| 4 | Elite | Every important job, fast handling, high success. They differ in emphasis: pickup type, speed, best target, climb time, AUTO |
| 2 | Strong | Most jobs, one or two real weaknesses each |
| 4 | Third robot | About the middle of the event's field. Few jobs, slower, less reliable, short AUTO |

Make the four third robots different, because choosing the third robot is a real strategic decision: a plain scorer
that does the easy targets, a feeder or helper, a defender with a tough drive, and one reliable endgame robot.
Elite robots may be specialists if section 7 shows that a specialist earns its place.

### Draft realistic alliances

An alliance is **two robots from the elite and strong tiers plus one third robot**. Playoff data from 2019, 2022 and
2023 (144 alliances, robots ranked by their scoring in qualification) shows why:

| | District championship | Championship division |
| --- | --- | --- |
| Rank of best / second / third robot in the event | 6 / 12 / 26 | 6 / 12 / 27 |
| Second robot's scoring, against the best | 90% | 92% |
| Third robot's scoring, against the best | 71%, mostly 47 to 90% | 77%, mostly 54 to 91% |
| Third robot on the top two seeds | 60% | 68% |
| Three of the event's top eight together | never | 3% |

These figures are medians. The draft runs 1 to 8 and then back 8 to 1, so the top seed gets the best pair and the
weakest third robot.

- Aim for a third robot that scores 50 to 80% as much as the best one *when it only scores*. Check this in the simulator.
- A third robot adds value by what the two others do not need: leftover targets, feeding, defence, a safe endgame.
  Never give it the elite robots' jobs just because its code can do them.
- Study two levels and report both. **Championship:** the roster above. **District championship:** use the strong tier
  as the best robots, with at most one elite robot per alliance, and a third robot near 60%. Strategies can differ,
  because weaker robots leave more targets open and make defence cheaper.
- Implement the draft as `allianceAllowed(robots)` in the training adapter. It receives three robots and returns true
  for exactly two upper-tier robots and one third robot. Store the tier in a validated robot field. Training and
  championships then use only such alliances. Without it the trainer mixes robots at random.
- Order the presets so the first three and the next three are each a legal alliance. Replays show the first six.
- Keep an all-elite alliance only as a labelled stress test of target limits. Never report it as the best alliance.

### Choose numbers from parts, not from old cycle times

A cycle is travel, alignment, pickup and release. Estimate each part. Old cycle times come from
fields with other distances, so copying them imports the old game's trip length.

| Part | Elite playoff robot | Average playoff robot | Evidence |
| --- | --- | --- | --- |
| Drive speed | 15 to 18 ft/s | 12 to 15 ft/s | Good, from team binders |
| Average speed over a trip | 50 to 70% of top speed, lower on short trips | 40 to 55% | Estimate. Compute it from acceleration |
| Pickup + alignment + release, together | 1.5 to 3 s | 4 to 7 s | Thin. Team 254 shot two balls in under 1.5 s in 2022 |
| Success, placing by contact | .93 to .98 | .85 to .93 | Thin |
| Success, shooting or throwing | .90 to .98 | .60 to .85 | Thin. Team 254 aimed for over 90% |
| Endgame success when tried, simple | .85 to .97 | .50 to .85 | Medium. 93% of Einstein alliances that tried balanced in 2023 |
| Endgame success when tried, hard or in several stages | .70 to .90 | .30 to .70 | Thin. In 2022, 54% of Einstein robots got the top climb and 21% got none |
| Endgame time once there | 1.5 to 5 s, plus 1.5 to 3 s for each further stage | 5 to 12 s | Thin |
| AUTO pieces | As many as time and trips allow at elite handling, minus one | Preload plus one | Good |

**People score too.** If human players throw, place or feed pieces, estimate them like robots, at the level you study. By the
playoffs the best teams have picked their best thrower, who has practised the same few throws from the same spot for months. Ask how
far, how high and how large the target is, and how often a trained person hits it. Early guesses are usually too low. Give
playoff human players the upper value and test the lower one, not the other way round.

For each estimate write a low, middle and high value. Elite robots sit between the middle and high
values, because they are the best handful in the world after months of practice. No robot gets the high value for
everything: give each one its own strengths. Do not slow a robot down only because no earlier robot was as fast.
Run the checks in section 7 with all-middle and all-high elite robots too, and report what changes.
Strong robots sit between the two columns. Third robots use the average column. Contact placing and shooting are
separate rows, so use only those the game has. Late in a match, defence, traffic and partners in the way stop some
robots from even trying the endgame. Let the simulator show that instead of assuming everyone climbs. Check that AUTO routes and starting positions of all three partners fit together:
the third robot often starts out of the way and scores only its preload.

## 5. Give the controller every choice a real team has

Build every *Build* row of the table in section 1A, with its settings. Go through it row by row. As a check, it must include:

- every pickup source and every target as separate actions;
- **both halves of every handoff:** sending a piece, *and* waiting or driving to where it will land;
- clearing, blocking, stealing, guarding a scorer, and guarding a route or pickup, where legal;
- helping a partner: unlocking its target, leaving it the best target, staying out of its lane;
- each endgame option, and holding still when nothing else is useful;
- AUTO as a list of choices that is checked again after every step, not a fixed script. If a piece is gone or a step fails, pick
  the next best piece or target. Two partners must not plan on the same piece.

For each action specify its target, start conditions, completion, interruption and fallback.
Mask impossible actions before selection. Test empty hands, full goals, occupied slots and phase changes.
Recheck legality at execution. If nothing is possible, wait or reposition and reconsider.
Keep action and feature order stable across saves.
Include time, margin, distances, inventory, opponents and each partner's activity and load.
Track incoming pieces and who is free to collect. For opponents use only what a driver could see. Partners may also
share their plans and reserved targets, as real drive teams do.

**Then make the three robots one alliance.** Robots that each pick their own best action do not become a team.

- Keep one shared state per alliance, updated a few times a second: each robot's job, the pieces and spots it has
  claimed, who feeds whom, and what the alliance is saving up for. Use only what a drive team could see or say.
- Let jobs change during the match when the situation changes, with some resistance so they do not flip back and forth.
- Hand a piece over only to a partner who has agreed to fetch it. Otherwise the sender drops it and picks it up again.
- For a timed or charged bonus, decide charging, saving and spending together for all three robots. Report the pieces
  held when it starts and the share of its capacity used. A robot that is saving waits clear of its partners' targets.
- Do not start a trip that cannot finish before time runs out.
- Describe all this in a plan: a small JSON object with jobs, when they switch, and bonus policy. The engine gives
  each job to the robot that suits it. Write several clearly different plans. Section 8 trains them.

The built-in controller should compare expected net points per second using the values from section 3,
including what the opponent gains. Give it three settings that shift its priorities.

## 6. Connect the game

Use one numeric version throughout. Search for an existing game's version and name to follow these branches.

- In `games.js` add `{year,name,version,project}` to `games` in year order. `gameProject` clones it.
  Update the two catalog checks at the top of `tests.mjs`: the year list, and a year that is still absent.
- In `engine.ts` dispatch `validate` and `simulate` before the demo fallback. Forward `record`.
- In `robots.js` extend `designKeys` and `strategyKeys`. Check `presetOf` preserves AUTO, tuning and policy.
  Clear stale optional fields in `assignDesign`. Test saving, loading and replacing a robot.
- In `server.mjs` add every browser module and asset to `files`. Route `/auto` in the `createServer`
  callback to your simulator with `true,true`. `/config`, `/match` and `/batch` use the shared paths.
- In `field.js` extend `draw` for geometry, loads and flights. Follow an existing game's drawing file for interpolation.
- In `app.js` add a year predicate like the existing ones. Wire `field`, `drawReplay`, `paint` and `run`.
  Adapt `unitKey`, `bounds`, `input` and `robotBuilder` including form submission and hidden fields.
  Update `savedAlliances`, `alliancePanel`, `ensureSimRunPanel` and `renderLab` for plans, presets and saves.
  Add the manual page in `render`. Follow an existing game's page for clock, status, inventory and lab controls.
- Copy an existing training adapter. Import yours into `training-games.js` and append it to `trainingGames`.
  `hasTraining` enables the tab in `nav`. `trainingGame` selects the adapter for server and workers.

Supply `version`, `name`, `project`, `presets()`, `describe(robot)` and `prepareRobot(robot)`.
Return validated copies. Preserve hardware and AUTO. Give `policyKey` and `tuningKey` unique names.
Set `tuningNames` and `defaultTuning` for three controls in [0,1]. Supply `actions` and `featureCount`.
Implement `initialPolicy(random)`, `validPolicy` and `upgradePolicy`. A policy is `{version,episodes:0,weights}`.
`weights` is one flat array, action by action, of `actions.length * featureCount` numbers in [-20,20].
Version the layout. Implement `imitate(robot,tuning,random)` to reproduce the built-in controller as a learned policy.
Bind `simulate`. Call `learning?.onDecision?.(i,{action})` with the robot index and chosen action index.
Provide `boundaries`, `teleopTick`, `phase(frame,tick)`, `clock(tick)` and `replay(frames,tick,mix,selected)`.
Use 0.1-second replay ticks starting at tick 0. Frames hold `score:[red,blue]` and six `bots` with `x,y` in metres, `action`, `load` and `scored`.
Check the TELEOP jump, final frame and video export (it needs `npm install`). Save a preset, put it in a saved
alliance and load it again.

## 7. Pass the reality checks before training

Run these with the built-in controller. Pair every comparison: same seeds, both colours, one change at a
time, with a 95% range. About 40 seeds are enough for a first look. Use 400 only where the answer is close and matters. Write each result in `<GAME>.md`. A failed check needs a fix or
a written reason, never a tuned total.

**A. Compare the scoring mix, not the total.** Print every scoring category for the best legal
alliance and for a typical one, using the draft rule from section 4. Compare with your ceiling and predictions from section 3. A total can look right while
the way it was earned is wrong. Ask of each category: would a coach accept this?
- Are the most valuable limited targets full or nearly full for the best alliance? If not, find out why. A reason
  can be good, for example a faster target that is worth more per second.
- Is any low-value option used a lot? Find what makes it look cheap.
- Is any option used that hands the opponent something? Recompute its net value at .5, .7 and .9
  opponent success. Teams used such options in 2023 only because they lost nothing by it.

**B. Test the hardware.** For each non-elite limit and each doubtful number, give one robot the better value and
measure the gain. Also raise handling speed and each success chance for one robot. Rank the gains.
- If one change gains more than about 2% of a typical score, that number is deciding your results. For a limit,
  justify it from the rules or physics, or remove it. For an estimate, look for better evidence and report the range.
- Faster is always better, so a gain alone is no reason to raise a number. The question is whether a real
  top team could build it.

**C. Count repeats.** Follow single pieces through a match. If one piece scores more often than the rules
make likely, test other landing places, recovery times and losses. When points come from a piece scored a second time after
somebody's miss, that miss rate is deciding your results. Check it before you accept the strategy.

**D. Value the first, second and third robot.** Idle the third robot, then also the second. If the third scorer is worth as
much as the first, nothing is running out: no full targets, no queues, no traffic. Explain it or fix it.

**E. Force every team plan.** Set roles by hand and play each plan from section 3, and each chain from section 1A, against the others.
- Watch one AUTO from every start position. Then take away one planned piece at a time and watch again. The robot must
  carry on with something useful, and every piece must go to the best AUTO target that it can use in time.
- For handoffs, force one sender *and* one receiver. Log who reaches each piece first. If opponents take
  many, check whether a receiver exists, waits in the right place and arrives in time before you blame the plan.
  Test the pair, never the sender alone, and test it against opponents that try to intercept.
- For defence, measure the seconds and points the defended robots lose, separately from the points the
  defender gives up. Let the third robot defend, not an elite one. Try each third robot and each opposing plan. Then sweep how much
  contact slows a robot and report where the answer flips.
- Compare defending with the same robot scoring, and with switching between the two. Count fouls as a cost.
- In 2019 and 2022, about 15% of Championship division alliances had a third robot that scored little in
  qualification, which hints at a defender. In 2023, none did. Neither "always" nor "never" is a safe assumption.

**F. Compare with earlier seasons.** These are ranges to question, not targets to hit.

| Per alliance, playoffs | District champs | Einstein | How to use it |
| --- | --- | --- | --- |
| Pieces scored | 19 to 36 | 26 to 39 | Older games. Short trips allow many more, so rely on your own ceiling |
| Share of pieces by best / second / third robot | 40 / 34 / 26% | similar | From qualification scoring at Championship divisions. With a defender the third falls below 10% |
| Robots with the top endgame result | 45 to 85% | 54 to 88% | High when it is easy or very valuable |
| Points given away in fouls | 2 to 3 | 2 to 6 | Many alliances give away none. If nobody ever does, force a foul and check the call |
| 10th to 90th percentile of score | about 15 to 30% either side of the median | 5 to 25% | Much narrower: check that robots miss, fail and get in each other's way |

**G. List what would flip your conclusions.** For the two or three closest decisions, find the assumption
value at which the answer changes and say whether it is plausible.

Then run `npm test`. Force each action in a legal situation. Assert both the choice and its physical effect.
Compare the first imitated policy with its built-in parent on matched seeds. They must behave the same,
because a learned start built from generic weights can silently lose skills such as passing.
Replay large gains. Fix wins from clipping, duplicate pieces, illegal contact or clock bugs before training.

### Check performance before a long run

Use [the offline benchmark](perf/README.md) for a new game. Include both colors,
a fixed policy lineup and a representative built-in lineup. Measure warmed matches
per second on one thread and across the available cores on an idle machine.
Measure the real paired workload separately, including worker startup, queues,
serialization and checkpoint writes. Record the Node version and active Wasm modules.

Keep the same time steps, physics, random draws, decision order and tie-breaking.
Check full outputs, replays and legacy checkpoint continuation against the previous
version. Avoid replay-only work in headless mode. Share immutable field geometry,
and cache dynamic calculations only while all their inputs are unchanged.
Profile before porting anything to Rust. Keep training acceptance rules versioned.

### Do short test runs before the big one

A wrong field or rule makes every generation worthless, and a long run will happily learn to exploit it.
Finish these steps before any run of 200 generations or more. Use a separate results folder for test runs.

1. **Watch a few matches.** Play 5 to 10 recorded matches from both colors, with varied plans and seeds. In the
   viewer, check these against the manual, not against your own code:
   - Every field element is in the right place, at the right size, on the right alliance's side. Compare the
     drawing with the manual's top view again, because later fixes can move things.
   - Robots start legally, drive around solid objects, and pick up and score where the real mechanism could.
   - Staged pieces, piece supply, human player deliveries, protected zones, period changes and endgame work.
   - Points, bonuses and fouls match a hand count of at least one full match.
2. **Force the rare cases.** Trigger each scoring action, bonus, foul and endgame result once for each color.
   A short run may never reach them by itself.
3. **Run a small batch.** Play about 40 matches. Look for stuck robots, unused actions, scores far from your
   worksheet, and a red or blue advantage when the same alliances swap sides on the same seeds.
4. **Check the action table.** Every *Build* row must have all three extra columns from section 1A filled in. Print how often each
   action and setting was used in the small batch. For each one at zero, show the forced test and the plan that can choose it.
5. **Train 5 to 10 generations.** Check that the count advances, the checkpoint saves and reloads, pausing and resuming works,
   and only legal alliances play. Replay a few accepted changes and confirm the gain comes from play that would be legal and
   possible on a real field. So few generations say nothing about which strategy is best.

Fix what you find and repeat the steps it affects. Then start the long run fresh, not from the test run's
checkpoint. If you later find a field or rule error, stop: results from before the fix are invalid.

## 8. Train and watch the run

Start with `trials:36, confidence:1, mutation:8, hallRounds:60, hallWinRate:.55` and 200 to 400 generations.
In `evolution.js`, `createEvolution` starts the roster. `playTrial` measures a match.
Pair each change with its baseline on the same seed and lineup. Rotate through all six stations.
Require positive mean margin gain of at least one standard error (SE). Mutation scales weight changes.
Noise can clear this threshold. Accepted changes count decisions, not progress against a fixed opponent.
With ten robots, one generation is 720 matches. `allianceAllowed` keeps every one of them to legal alliances.

**Train the alliance plan as a unit.** Changing one robot at a time cannot find a plan that needs two or three robots
to change together, because each single step loses. In a toy game with such a plan, single changes gained nothing and
plan training found it with the same number of matches. Add `alliancePlans` to your adapter. `training-games.js` lists
the fields. Every robot of an alliance carries the same plan, so it must work for any legal alliance. `starts()` returns
the plans from section 5, the default first. If it is missing from the adapter, training skips plans without a warning.

After the single-robot changes, each generation runs four plan tests. A test plays the same three robots, opponents,
seeds and colours with both plans: 36 pairs first, then 72 fresh pairs that must gain 1.64 SE. This adds at least 288
matches per generation. Read `plans` in the training status and check that `tried` rises. `gain` comes from fresh
seeds. `screening` is the first look, so never quote it as a gain. `progress` compares the current plan with the first
starting plan on seeds that decided nothing. About 1 in 100 plans that are no better still gets accepted. Give no points
for a plan you expect to win. It must win on score.

Keep `groups:{perGeneration:0,trioShare:.25,complementary:.5}` as well. It leaves the older random group challenges
off, because they have not beaten a run without them at equal match budgets, but lets a robot that switches to a
learned strategy start from its own play through `imitate`. It needs a new run with at least six robots. Test the
unmutated imitation yourself, because training mutates it at once.

**Compare with the built-in robots early,** after the 10-generation test and again near generation 25: same hardware,
same seeds, colours swapped. Stop and look for the cause if there is no gain. Judge by these direct matches, not by the
average score. When both sides learn to block or race each other, average scores fall although the robots play better.

If you later add features, set `savedFeatureCount` so runs saved with the old row length keep that layout.
With `enableHall`, `challengeHall` tests the roster every ten generations against the title holder.
Promotion needs 66 wins in 120 matches and positive total margin. Include `hall.matches` in the budget.

Use a free port and an empty results directory. In PowerShell from the repository root run

```powershell
$env:DRIVEBASE_PORT = '4387'
$env:DRIVEBASE_SIMULATION_RESULTS_DIR = Join-Path $PWD 'simulation-results/trial-01'
node server.mjs
```

Start from a second terminal in the same directory. Replace 2026 with your version. Use a short target for the test run in
section 7, then a new folder and the full target.

```powershell
@'
import {trainingGame} from './training-games.js'
const robots = trainingGame(2026).presets()
const res = await fetch('http://127.0.0.1:4387/training?game=2026', {
  method: 'POST', headers: {'Content-Type':'application/json'},
  body: JSON.stringify({action:'start', id:null, robots, until:10, hallOfFame:true})
})
console.log((await res.json()).id)
'@ | node --input-type=module
```

GET the same URL every 20 seconds. Read `id`, `running`, `generation`, `matches`, `error` and `groups.stats`.
It is finished only when `running` is false and `generation` equals the target.
A dead server is a failure. Investigate stalled counts. Check the checkpoint before restarting.
`createTraining` in `strategy-training.mjs` requires the current ID. `null` means no prior run.
To continue, GET the run ID and POST `{"action":"resume","id":"<current ID>","until":400}`. Monitor again.
`until` enables parallel trials. Set `DRIVEBASE_TRAINING_WORKERS` before launch to limit workers.

## 9. Judge on unseen seeds

Freeze the founder, champion and latest roster. POST `{action:'replay',id,generation}` for saved robots.
Play each fresh seed twice, swapping colours. Start with 400 seed pairs and add more until the range is narrow
enough to answer the question.
Use identical hardware and AUTO on both sides. Vary partner mixes and report each matchup.
Average the two candidate-side margins within each seed. Give a 95% range of
mean ± 1.96 × sample standard deviation of pair averages / √pair count. A range crossing zero is inconclusive.

Then find the best **alliance**. Play every legal alliance, two upper-tier robots and one third robot, against the same six varied opponents: the starting line-up, a defending alliance, a feeding alliance
and three other legal ones. Take the best eight by average margin. Play those against each other on fresh seeds
and rank them by wins under the playoff rules, then by margin. Report each matchup, not only the winner.
Also hold a draft: rank robots by average contribution, let eight alliances pick 1 to 8 and back, with small
random changes to the robots so there are enough of them. State which third robot the top seeds should want and why.
Repeat the ranking at the district championship level.

## 10. Repeat the reality checks after training

Training exploits whatever the simulator gets wrong, so repeat section 7 checks A, C and E with the trained robots.

- Compare the best alliance's scoring mix with your predictions and with the start.
- For each behaviour that vanished or took over, find the cause by switching one mechanism at a time.
  "It scores less here" is not a cause.
- If the cause is a missing action, a hardware limit or an engine flaw, fix it and train again. Expect to do
  this at least once. Small training gains next to large hardware gains (7B) mean the robots are the problem.

## 11. Report

For Championship and district championship level, give the best legal alliance, what each robot does through the match,
what the third robot's job is, its scoring mix, and the assumptions it
depends on. Say how it changed during training. Call it the strongest strategy found in this simulator, never
the best possible one. List what you could not check.

- [ ] The simulator's field matches the manual's top view for both alliances.
- [ ] Partners rarely touch, and no robot circles or stands around without a reason.
- [ ] Training tried several alliance plans. List what was tried, accepted and rejected.
- [ ] Short test runs were watched and checked before the long run. List what they found.
- [ ] Rules cited, estimates labelled with low, middle and high values, sources dated.
- [ ] Every trained, tested and reported alliance follows the draft rule. The third robot really is weaker.
- [ ] Every limit on an elite robot has a rule or physics reason.
- [ ] The action table from section 1A is complete: every row has a verdict, and every built row works, can be chosen by training and has a forced result.
- [ ] A second list made without seeing the first added nothing new.
- [ ] Both halves of every handoff exist as actions. Every action was observed.
- [ ] Every AUTO uses the best target for AUTO points and carries on when a piece is gone.
- [ ] Checks A to G written down before training, and A, C and E again after it.
- [ ] No unexplained wins, stuck robots, vanished behaviours or empty high-value targets.
- [ ] Tests green, presets and replays round-trip.
- [ ] Commit, settings, roster, match budget, seeds, results and limits saved.

## 12. When real matches exist

Compare after the blind result is frozen and committed, so the comparison is honest.

- Take playoff score breakdowns from The Blue Alliance for Einstein and several district championships.
  Compare every category, the 10th, 50th and 90th percentiles, and winners against losers.
- Read match analysis for roles: who fed, who defended, how partners split targets.
- For each gap, change one thing in the simulator and measure whether the gap closes. Fix causes. Do not
  tune numbers until the total matches: averages from defended matches can hide weak defence and extra scoring.
- Separate mistakes the checks above should have caught from facts nobody could know at kickoff.
  Add only the first kind to this guide, worded for any game.

## Common mistakes

- Starting to build or train from the ideas that came to mind, instead of going through every zone, piece and target.
- Building an action in one form only, or adding it to the engine without a plan that lets training choose it.
- Writing AUTO as a fixed script that stops when one piece is missing.
- Making every robot a specialist, or charging a robot for being good at two things.
- Putting three top robots on one alliance, or letting the third robot be nearly as good as the first.
- Treating the best robots before kickoff as the limit for the season.
- Accepting a realistic total without checking where the points came from.
- Judging a team plan by changing one robot, or expecting single-robot changes to discover one.
- Checking only for stuck robots. Robots that bump all match are never stuck.
- Sending partners to the same spot and hoping that steering will sort it out.
- Opening a timed bonus while the alliance holds almost nothing.
- Reading a lower average score as worse play without playing the robots against each other.
- Assuming the same success and time at every target.
- Giving championship human players an average person's accuracy.
- Taking the middle of a range for a number that decides which option wins.
- Testing a plan only against the weak starting strategy or only with random partners.
- Trusting a robot's name. Check what it actually does.
- Quoting the gain that got a change accepted. It is biased upward. Measure again on new seeds.
- Comparing runs by generation when their matches per generation differ.
