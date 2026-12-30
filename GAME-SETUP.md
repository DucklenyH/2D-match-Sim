# Set up a game and find strong strategies

Start with the manual. Aim for late-season playoff play. Every robot should do useful work, drive smoothly and leave room for others.
A robot waiting for a better opportunity should be able to say what it is waiting for, when it will move and why it cannot help elsewhere.

Keep the evidence in `<GAME>.md` and give the team `FIELD-TESTS.md` as soon as the paper estimates are ready.

| Request | Deliver |
| --- | --- |
| Design only | Sections 0–4, then describe the engine and controller in 5–6 precisely enough to build. Commit the design and first field tests. Skip Rust integration, executable checks and later updates. |
| Setup only | Continue through 8. Hand over the playable game, checks and open questions. |
| Find strategies | Continue through 11. Use 12 for an informed comparison. |

Spend time on the choices and assumptions before spending it on training. Training can select and vary plans, AUTO routes and robot decisions only where you give it choices. Hardware stays fixed. A plausible total can hide a missing strategy, two errors that cancel or a bad default that is easy to beat.

## 0. Set the evidence boundary

Record the goal, level of play, cutoff date, dated sources and anything you remember that might influence a choice. Give a reason independent of memory.

- **Blind.** Use the manual, official kickoff material, pre-kickoff sources and the team's own kickoff measurements. Log who measured, when, how and how many trials. A later manual may clarify rules. Note changes and exclude season clues such as revised bonus thresholds from performance estimates.
- Keep season results, robot reveals, match videos, discussions, other branches, prior game reports and results folders closed. After the action inventory, use the example game for code patterns only. Use a fresh results folder for your own work.
- Record outside hints and guide revisions informed by this game. Describe the limits on blindness even if nobody showed you a score. Freeze the blind report before opening any real comparisons.
- **Informed from the start.** Identify the real evidence you used to build the model and reserve independent examples for section 12 where possible.

## 1. Read the rules and draw the field

Record manual revision, file digest and updates. Cite each rule or figure by ID or page, with units. List inherited and omitted rules. If a referenced manual is unavailable, state the provisional size, safety and contact assumptions and which decisions depend on them.

Read the drawings as images. Draw both alliances from above in metres. Mark starts, supplies and preloads, targets and openings, obstacles, clearances, heights and protected areas. For each element check the end and long side for both colours. Check reflection, rotation and exceptions separately. Save your drawing beside the manual view. A fair field can still be wrong. If a drawing is missing, label provisional dimensions and keep the affected conclusions open until verified.

Make a short rules table covering these questions.

- What can each class and human player do in each phase? Include possession, reach, expansion and when classes are declared.
- What earns points, for whom and at what instant? Separate playoff margin from ranking points. Include bonuses, ties, multipliers, buzzer and sensor timing, and what can still be lost.
- Who owns each target, who can trigger it and who benefits or suffers? What fills, tips, locks, clears or resets it? What happens exactly at a tie or limit?
- Where does each piece go after scoring, missing or dropping? Who may recover it or score it again? Trace the return through each opening, machine or person back to a usable supply.
- For each foul, who is protected, what starts and resets the count and what is awarded?

**Open rule questions.** Quote conflicting passages or identify the silence. Give the organizer a concrete question. Choose a provisional reading. Vary one answer at a time on paper, combining only answers that interact. If still consequential and unresolved, keep them selectable in the engine and label runs, saves and replays. Record who settled the question and when. A physical test cannot settle a rule.

## 2. Find the choices before opening engine code

Work from the manual and drawing. Build a single inventory. Group equivalent cells only when legality, timing and consequences agree.

1. Divide the field into zones around sources, targets, corners, walls, obstacles, lanes and rule boundaries. For each alliance and phase mark access and protection.
2. For each piece and state, map each source zone to each destination, target and partner. Include carrying, pushing, rolling, throwing, placing, dropping, handoffs and human moves. Check long moves and useful landing places that score nothing.
3. Trace direct routes and chains using two or three robots, including robots that stay in one area. Where can a handoff land? Who reaches it first? What does the receiver do between deliveries?
4. Include work without a piece, human controls, clearing, preparation, drawing defenders away, guarding and blocking specific passages. For each opposing move find legal denial, theft or reversal and a response.
5. Vary start, route, distance, load, partner, commitment, timing and phase. Include late attacks, giving up a lost contest and changing jobs as supplies run out. For each phase change, look for a repeatable way to prepare resources now and spend them faster later. Treat useful locations on the field as storage wherever legal.

**AUTO gets its own routes.** From every start consider reachable sequences, targets at AUTO values, allowed human actions and partner assignments. Give a next choice after a miss, missing piece, delay or blocked path. Include useful preparation for the next phase.

For each distinct action record source, destination, settings, rule and a provisional verdict.

- **Build** if useful or uncertain. Keep the decision a plan or controller can change.
- **Impossible** needs a rule or physical limit.
- **Drop** only with a calculation showing domination or negligible effect across plausible situations, including enabling a partner or denying points. A sheet without traffic cannot eliminate blocking or defence.

Ask a fresh reviewer for gaps using only this section, the manual and drawing if available. Otherwise trace backwards from the targets. Resolve differences. Group the plausible choices into distinct whole-alliance plans to compare on paper.

## 3. Design the roster and estimate times

Start with a robot that does all important jobs its class permits. Fit it inside the actual envelope at each moment. Try folding, tilting or expanding before claiming a forced tradeoff. Price mechanisms in space, mass, time and reliability. Compare a versatile elite with one that trades a costly side job for the fastest feasible main job. What would it take to empty a full load in half the time?

For three-robot alliances a useful starting roster is four elites with different strengths, two strong robots with weaknesses and four mid-field third picks. Give third picks credible scoring ability and different strengths such as support, defence or finishing. Justify missing mechanisms. Include good and average examples of each legal class. Adapt the mix to the game.

For a playoff draft start with two elite or strong picks and one third pick. For a lower level, try a strong lead robot and estimate that level separately. Use a representative legal trio near the middle of the chosen level as the typical case.

**Estimate in metres and seconds.** For uncertain inputs record low, chosen and high values with a reason. Use one named parameter per assumption. Distinguish physical bounds from guesses. Avoid giving any one robot every favourable extreme.

| Estimate | Derive it from |
| --- | --- |
| Travel | Speed, acceleration, braking, turns, route length and congestion. A short trip may never reach top speed. |
| Handling | Pickup, alignment, aim and release by target. Subtract work possible while driving. Compare floor and station use of the same mechanism. |
| Success | Opening, height, distance, approach and interference. Estimate near and far shots separately. |
| Bulk flow | Intake width, density, storage, feed lanes, speed, piece spacing and jams. |
| Human work | Practised accuracy from the actual position, separately from sustained fetch, turn and feed rate. Include bursts, queues, drops and fatigue. |
| Endgame | Approach, space shared with partners, each stage, failed attempts, recovery time and scoring work displaced. |
| Variation | Driver form, jams and short failures. Distinguish a bad match from independent misses on each attempt. |

## 4. Predict the match on paper

Use the roster and inventory together. For each source and target estimate trip time and expected change in margin per second. Weight success and failure separately, including who gets the piece next, what it unlocks and what opponents gain. For sets and thresholds, compare whole sequences by final margin, including what happens if the set stays incomplete. Compare divisions of work and the best reply to each.

- Budget AUTO in seconds per robot, including overlap, retries and interference. If another piece narrowly misses the deadline, identify the limiting step.
- Budget the whole match for a strong and a typical legal alliance. Predict ranges by phase and scoring category, a physical ceiling and the next useful job after a target fills or a nearby source runs dry.
- For bulk or recycled pieces, balance stocks by zone against pickup, release and return rates under light, normal and heavy losses. Bound output by the slowest sustained stage. Check the people can actually supply the proposed cycles.
- For crowded targets estimate how success, displacement and recovery change as they fill. For contests, estimate how often an early lead can be overturned. For timed windows, work backwards to the last answerable attack. Estimate how much supply sustains the next window at full speed. Compare waiting with a full robot against repeated transfers to a reachable reserve and a final full load.
- Compare finishing, including combined partner manoeuvres, with one more cycle. Include the cost of carrying the mechanism all match.

Find the input value where the preferred plan changes. Include uncertain limits that could reverse even a large lead. If no crossover appears, record the range tried. Change one important input to an absurd value to check the calculation responds correctly.

Now add times and values to the inventory and finalize the verdicts. Commit the inventory, design and predictions **before the first match**. Preserve the original. If the field, rules or hardware change, date a corrected estimate alongside it and use that for comparison.

### Give the team FIELD-TESTS.md now

Rank a few uncertainties that could change the recommendation and that students can measure with real pieces and simple mock-ups soon after kickoff. Aim for at most ten. Skip questions answered by the manual and work needing a finished robot or match.

For each give the decision at stake, current range and crossover, materials and dimensions from the drawing, people needed, numbered steps, repetitions, success definition and a blank results table. Examples include sustained human feeds, bounce and recovery, chute jams, clearances and tipping.

For example, build a target at the specified height. Try ten placements each when empty, half full and nearly full, resetting to the same starting load each time. Repeat with untidy loads. Record starting load, attempts, pieces retained after settling and pieces knocked out. Report net additions, including losses. Explain how hand placement bounds robot performance.

For a playable setup, update the priorities from section 8. Link each measurement to its parameter and record the conversion to robot behaviour. Until measured, keep any conclusion that depends on it conditional.

## 5. Build the match engine

Follow [RUST.md](RUST.md) for the tested skeleton, `Game` and `Match` traits, step order and commands. Keep rules in the game crate and drawing in `web/`. Use fixed steps, separate seeded random streams for each robot and kind of chance, cached routes and no replay work when recording is off. Measure speed with `sim benchmark`.

- Enforce reach and legality when acting. Model acceleration, turning and preparation in motion. Preserve piece identity through flight, landing, recovery and return. Respect ownership and delays. Let crowding affect placement and existing pieces where physically plausible.
- Apply awards at the rule's instant. Keep provisional states reversible until then. A failed attempt consumes time and may leave a lower result, a recoverable piece or a blocked partner.
- Steer from one snapshot of velocities with `sim-core/src/traffic.rs`. Share partner goals and infer opponent intent only from visible information. Reserve working spots a robot width apart. Queue outside through routes. Break symmetric ties by seed without permanent colour priority.
- Contact should cost time in proportion to what happens. A touch cannot freeze a robot or send it running away. Let it push through when legal, change approach, take another route or switch jobs. Model sustained blocks, displaced aim, protected areas, pin limits and fouls by either side.

Test scoring, bonuses and foul triggers for both colours, including adjacent legal cases. Check deadlines just before, at and after, conservation of supply, identical results with recording on and off, and identical alliances over swapped colours for AUTO and the full match. Compare actual red minus blue. A forced test should assert the expected outcome from the manual.

## 6. Give the alliance choices

Build the surviving actions from the inventory. For each define when to start, finish, interrupt and fall back. Keep action and feature order stable across saves. The built-in controller should compare expected margin per second, including future opportunities. Avoid arbitrary bonuses for favourite jobs.

- Share claims on pieces and working spots, handoffs, jobs and bonus timing. Use information drivers could observe or communicate. Claim a loose piece once. Send a pass only to a committed receiver with a viable route. Reconsider when the landing area is contested.
- Give each robot useful work when full, empty, blocked or waiting for a timed opening. Compare staging, feeding, denying, switching targets or preparing to finish against waiting. Resist rapid changes of mind. Check whether the trip can still pay before starting it.
- In AUTO allocate starts and pieces together. Recheck after each step and reassign on failure using only information available in AUTO. Allow every legal action and score the sequence at that phase's values.

Represent a plan as small JSON data for roles, locations, quantities, timing, conditional changes, human decisions, AUTO and finishing. Include match-declared classes where applicable. Assign jobs by hardware, independent of station order. Make conflicting conditions explicit. Let any capable robot defend or block a particular lane.

Give each meaningful choice a starting example and a way to vary it. Include unusual combinations that suit only a few rosters. Validate, describe and mutate the settings, including switching tactics off. Show the effective settings in the viewer. Avoid silently substituting a default for incompatible hardware. If fallback is necessary, record the requested plan, actual plan and reason separately.

## 7. Connect the game

Use the registration and page steps in [RUST.md](RUST.md). Keep `Game::VERSION` and `project()` consistent. Change version when behaviour or save semantics change. For alternative rules use separate builds with distinct versions or implement validated variant support through the engine, saves and viewer. An extra project field alone is ignored. Test that an incompatible checkpoint is refused.

- Implement the draft in `Game::legal`. Arrange the first and second preset trios as legal alliances. Include the contrasting hardware from section 3 in playable presets or controlled variants.
- Check `mutate` changes only learned decisions, `mutate_plan` reaches the settings, and their outputs validate. `baseline` clears learning while keeping hardware **and the assigned plan**. Assign the standard plan explicitly for a full reset.
- In the viewer check a complete replay, phase boundaries, final score breakdown and robot save/load. Check generation comparisons once saves exist.

## 8. Check play before training

Work in short loops with built-in robots. Watch a few matches, fix the biggest fault and retest what depends on it. Keep evidence with the relevant inventory row, estimate or plan. Save raw results with code version, rule variant, roster, plan, seeds and generation.

**Compare fairly.** Change one thing at a time. Use the same fixtures and seeds, swapping colours. Start with about 40 seed pairs. Increase the sample for close decisions that matter. Use section 10 for ranges. These comparisons need a game-specific test or analysis script where the standard commands do not provide the breakdown.

### Watch the work

Run `sim contact --count 40` with several `--project` lineups. Each call measures one matchup, excluding AUTO and the last three seconds. Idle counts omit defenders and docked robots. Use recordings or traces for the rest. Inspect the longest stops, moving jams, circles, repeated decisions, unused loads and missed final trips. Low average partner contact can hide one blocked lineup. Check slow movement and time without progress as well as standing still.

Watch several varied recordings from both colours, including the worst cases. Follow all six robots through AUTO, changes of phase and the last seconds. Remove planned pickups in turn and check the response from each start. For a long wait, try the best alternative job and measure whether the robot can return in time. Keep a deliberate wait when that trade pays. Fix avoidable downtime even if it barely affects points.

Independently count one full replay using the manual. Trace a few pieces through misses and repeated scores. Measure who actually recovers good and bad throws, recovery delay, stolen pieces and sustained human throughput. If misses are almost free, explain the geometry or correct it.

### Reconcile the numbers

Compare typical and strong lineups against the dated predictions by category, spread and phase. Trace discrepancies to trips, attempts, success, capacity, queues and displaced scoring. Check how much each robot contributes by idling it in turn when the division of work is surprising. A large third contribution can come from winning a shared contest.

Keep unexplained gaps visible. A new range fitted to an observed score cannot validate it. Correct a spreadsheet error with a dated reason. Where the physics remains uncertain, report the competing answers below.

### Force the plans and their best replies

- Exercise each built action end to end with its partners. Show that a normal plan can choose it and a mutation can change the relevant setting. Check which phases and jobs actually ran. Investigate dead branches and identical outcomes under different settings.
- For a plan that builds a reserve, follow consecutive windows. Count repeated deliveries, usable stock at opening, local refill and scoring cycles, time away fetching more and stock left over. Try varying the cutoff and retrieval priority together. If robots stop after one load or bypass the reserve, the full tactic is still untested.
- Compare the whole plans with suitable hardware against varied opponents. Include weak, typical and strong lineups separately. A mirror match alone hides tactics for the weaker side. Vary timing and number of robots together when a coordinated attack needs a threshold. Let the opponent adapt.
- Watch a losing plan before rejecting it. Fix poor execution such as an absent receiver. Compare a clear lane, a glancing touch and a committed defender. Measure lost opponent cycles, the defender's forgone work and penalties. If contact barely matters or always wins, inspect the interaction.
- Remove suspect default habits and the leading plan's parts one at a time. Check margin by lineup. Correct a systematically losing default and retain useful situational alternatives. Identify which part earns the lead.

### Challenge the conclusion

Vary the assumptions that produce the lead, including physical limits, opponent response and return rates. Try plausible low and high cases against the closest competing plans on the same fixtures. Where both sides share a physical rule, change it for both. For a hardware upgrade change just that robot. Check that the program actually reaches the changed condition.

If the winner changes, locate the crossover or bracket it. Give a recommendation for each side and update `FIELD-TESTS.md`. If the estimates or sampling uncertainty cannot separate plans, say so. Do not pick a convenient value to declare a winner.

### What to repeat and when to stop

Run `cargo test --release` on the setup you hand over. Fix known rule errors, illegal play, broken choices and avoidable stalls before relying on a result. Hand over unresolved estimates and their consequences explicitly.

After a change, repeat affected comparisons on the new version. Geometry also needs the picture comparison, changed behaviour needs another look at actual play, and any change that could alter the winner needs the affected plan comparisons and sensitivities. Keep unaffected evidence with its original version and reason it still applies. Mark missing evidence open. After training apply the same rule to changed behaviour and verify the finalists' scoring mix, execution and source of advantage. Restart affected training if the model or available choices changed. Commit the setup.

## 9. Train when requested

The trainer matches plans to each legal trio, tests new plans and changes individual decisions. New mutations get fresh confirmation matches. Switching among existing plans uses accumulated evidence and can be noisy. See [RUST.md](RUST.md) for the mechanics.

Use a short pilot to check legal lineups, checkpoint reload, actual plan use and mutation size. As a starting test, compare about 30 random robot changes with their parent. If the average margin loss exceeds 1% of a typical alliance score, try half the step and compare again. If assignments churn or lose to the standard plan, retest those trios on fresh fixtures before changing selection settings. Compare any adjustment with the original at equal match budgets.

From the repository root in PowerShell, choose unused folders and one writer per folder. Here is a 200-generation example.

```powershell
cargo build --release
target\release\sim.exe train start --until 10 --dir simulation-results\pilot-01 --threads 8
target\release\sim.exe train start --until 200 --dir simulation-results\study-01 --threads 8
```

Check the printed generation against the target. On interruption save the error, inspect the checkpoint and use `train resume` with the same study folder and target. Never resume incompatible rules. To view a saved run use `sim serve --dir simulation-results\study-01` with a free port.

Use the requested budget. Otherwise choose a budget in advance based on cost and coverage. For a long study compare saved generations 10, 50, 100, 150 and 200 as available on a fixed progress panel. Include the standard and a strong starting alternative. The trainer's periodic plan comparison keeps the tested robots fixed and changes only their plan. It cannot measure total learning.

One flat interval is weak evidence. Before extending a study, check whether plausible alternatives have actually played, whether recent changes improve margin against strong opponents and whether a missing choice or noisy assignment explains a plateau. Keep final evaluation seeds separate.

## 10. Judge on unseen seeds

Freeze the start, strongest checkpoint on the progress panel and latest roster. Select finalists before the final test. Keep hardware fixed when measuring learning. Reconstruct each trio with `Team::alliance` or assign the plan indexed by its `trios` row. A saved robot alone can carry a different plan.

- **Direct contest.** Play the candidate against the reference on identical hardware. Swap colours and average the two candidate margins per seed.
- **Against a field.** Replace only the tested side against fixed varied opponents. Subtract reference margin from candidate margin on each fixture, then average the colour swaps. Use this to compare counterstrategies. Label which comparison you ran.

With `sim versus`, pass complete three-robot files, then exchange `--left` and `--right` with the same `--seed` and count. Compute margins from `rows` in the candidate's direction. The summary mean is red's score. Plan-only files leave the project's hardware in place.

Report sample size, wins and mean gain with an approximate 95% interval, `mean ± 1.96 × sample SD / √n`, using independent seed averages. An interval including zero leaves the direction uncertain. The interval covers match sampling. The base trainer repeats the same random sequence for the same setup. Do not use selection or acceptance scores as proof.

**What did training add?** On the same fixtures compare the standard plan, the strongest applicable starting plans selected on development seeds, evolved plans with built-in robots, and those same plans with learned robots. Distinguish assigning existing plans, changing plans and changing robot decisions. Effects from different opponents or baselines do not add.

For a small roster, screen every legal alliance against a varied panel, then play the leading contenders against each other on fresh seeds. Rank by wins then margin, reporting close ties and counterexamples. Explain which third picks help which partners. Simulate a full draft only with enough distinct legal robots.

## 11. Report

In `<GAME>.md` name the strongest strategies found in this simulator, who does what from AUTO to finish, the scoring mix, opponents that change the choice, what training added, what failed and what is still open. Link the existing evidence, settings, commit, match budgets and raw results. Hand over the updated `FIELD-TESTS.md` with the most useful measurement first.

## 12. Compare with real play when authorized

Respect section 0. Match event level, rule revision and sample type. Separate typical play from selected finalists, means from medians and totals from smaller breakdown samples. Compare phases, spread, winners and losers, roles and delays. Change one suspected cause at a time and measure the effect. Preserve the blind record. Distinguish errors detectable at kickoff from facts learned later. Keep real results and game-specific lessons out of shared instructions, code and memory.
