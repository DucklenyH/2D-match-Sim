# Set up an alliance game for strategy discovery

**Setup builds the world and the skills to act in it. Evolution decides who does what, where, when and with whom.**
A setup is successful when a coach could issue any supported legal instruction and the simulator would carry it
out credibly, even if no trained coach has chosen it yet.

Write the rules, evidence, assumptions and checks in `<GAME>.md`. Deliver `FIELD-TESTS.md` with the setup.
For design only, cover sections 0–4 and specify the engine and controller interfaces in 5–6. For setup only, stop
after section 8. Sections 9–12 describe separate experiments. Keep their results out of the initial setup.

## 0. Decide what evidence is allowed

- **Blind.** Use the manual, official kickoff materials, permitted pre-kickoff information and documented physical
  measurements. Record the cutoff date. Use later revisions only to clarify rules and flag any season clues.
  Avoid season results, discussion, reveals, videos, solutions in other branches and previous run folders.
  Give a blind builder a copy without `docs/informed/`, `docs/archive/`, `research/`, `simulation-results/`,
  any `*-BLIND-RUN.md`, `ARCHITECTURE.md`, `CLEANUP-PROMPT.md`, `SIM-IDEAS.md` or the season's own notes,
  trainers and trained policies. Even the project index describes study outcomes.
  Read unrelated example code only for interface conventions. Record prior knowledge and justify assumptions independently.
- **Informed.** Label any use of season data or previously discovered tactics. See section 12.
- Log the date, source, units and uncertainty of each estimate. A game used to revise the guide cannot independently
  validate that revision as a blind trial.

Use comparable historical hardware and measured physical limits to estimate what teams could build at the requested
competition level. Prior popularity, team roles, score shares and playbooks are not constraints. An unfamiliar legal
capability deserves a feasibility check even if no team has demonstrated it.

## 1. Read the manual

Record season, revision, digest and updates. For every fact give the page or rule ID and the units. Mark estimates and omitted
rules. Never borrow another year's thresholds. If the manual refers to another manual for some rules, list which ones you used.
If a referenced rule is missing, flag it as unresolved and test plausible interpretations separately.

- **Look at the drawings as images**, not only at extracted text. Many positions exist only in figures.
- Draw the field in metres: starts, pieces, obstacles, clear widths and heights, targets with height and opening, protected zones.
- **Work out how the two halves relate before writing coordinates.** Some fields are mirrored across the centre line, others are
  rotated by 180°, and single elements can break the pattern. For each element list the end and the long side for red *and* for blue.
- Tabulate points by phase, bonuses, multipliers and tie rules. Separate playoff points from ranking points.
- For every award and deadline write the exact moment at which it is judged, and whether it can still be lost afterwards.
- Give every target its capacity, and what blocks, unlocks or empties it.
- Follow each piece after it is scored, missed or dropped. Who can use it next, and how often can it score?
  Who returns it, through which opening, after how long, and how much of it can robots really pick up again?
- For points that need a state (owned, balanced, full), write what happens at the exact limits, and what a sensor counts after the buzzer.
- Count supplies and preloads. List possession, robot classes, size, reach and human player limits.
- For each foul note the trigger, protected party, duration, reset and award.
- When passages conflict, cite both, document the default interpretation and include alternatives in section 8G.

**Check the picture.** Draw your field from above, for both alliances, next to the manual's top view. Compare element by element and
save both. A wrong field can still be fair, so no colour-swap test will find it. Repeat this after every change of geometry.

## 2. Inventory capabilities before reading an existing engine

Build a table from the rules and field drawings. Start with the physical ways state can change, independent of their
expected value. Check the table backwards from each destination and, if available, ask an independent reviewer to
build a second inventory from the same permitted evidence.

1. **Space and time.** Partition the field at obstacles, access limits, targets, pickup areas and rule boundaries.
   For each side, start position and period, record who can enter, what they can do, and when this changes.
2. **Piece journeys.** Cross every origin with every destination, including intermediate locations with no recipient.
   Include held, loose, moving, staged and returned pieces. Identify possible carriers, releases, paths, landing
   distributions, later pickups by either side and repeated moves. Group equivalent cases and justify the equivalence.
3. **Other interactions.** Cover movement with and without a load, staying in place, legal contact, obstructions,
   cooperation, human controls and changes to shared field state. Include reversal, loss of progress and recovery.
4. **Concurrency.** For every mechanism pair record whether operations can overlap with each other and with driving.
   Test the physical reason for any exclusion. Separate interruptible work, irreversible release and persistent states.
5. **Parameters.** Expose meaningful variation in actor, location, quantity, timing, route, direction and duration.
   If discretizing a continuous choice, show that the grid covers legal extremes, corners and boundary cases.
   Repeat at finer resolution when an outcome depends on it.

For each row record the actor, preconditions, parameters, time, state transition, interruption, failure outcome,
rule citation and supporting measurement. Mark it **available**, **forbidden by rule**, **physically infeasible
for this hardware**, or **unresolved**. Distinguish a penalized action from an impossible one. Enforce actual safety
and rule constraints and simulate fouls that can arise in play. Keep plausible options available under explicit
assumptions. Report any unimplemented option as a coverage gap. Never prune by predicted score, frequency,
lack of an immediate recipient, lack of immediate reward or an assumed better alternative.

The inventory contains operations and legal combinations. Do not supply named multi-step plays, preferred launch
locations, role templates, automatic partner assignments or tactical triggers as training inputs.

## 3. Calculate physical bounds

Work through this section and section 4 together. Save and date the calculations before the first match.

- Budget travel, alignment, mechanism time and overlap for representative short, long and obstructed trips.
  Check every AUTO start against time and reach, including missing pieces and failed pickups.
- Calculate limits from supply, capacity, settling, legal possession, throughput, scoring windows, return
  latency and the match clock. Track where a miss goes and who can reach it. For bulk pieces, track flow
  and density by zone. Include success and failure branches separately.
- Compute category ceilings with their assumptions. Mutually exclusive ceilings cannot simply be added.
  Check each estimate against an extreme input and change one uncertain physical parameter at a time to
  identify sensitive assumptions. Also check coupled limits such as simultaneous intake and release.
- Treat bounds as diagnostics. Do not translate a rate calculation into an action priority, predicted role
  or required scoring mix. If the rules or geometry change, preserve the old sheet and recalculate.
- **Follow the miss.** Value each option with what the opponent gains and what happens after a failure: where the piece lands, who
  reaches it first and what they can score with it. If one piece can score twice because of a miss, that miss rate is deciding.
- **Find deciding numbers.** Where two options are close, compute the value at which the better one flips. Give one robot a better
  value for each limit in turn and rank the gains; a limit worth more than about 2% of a typical score needs justification or a
  reported range. Once matches run, idle the third robot, then also the second: if the third is worth as much as the first, no
  target, route or supply is running out. Explain that or fix it.

## 4. Model hardware and people

Describe each robot by mechanisms, dimensions, motion limits, accuracy, capacity, reliability and simultaneous
capabilities. Check deployed and folded configurations, power and space conflicts and the time to change modes.
For every restriction give the rule, physical interference or measurement behind it. Document hardware tradeoffs
and include plausible alternatives when the evidence is weak.

Build a varied roster from comparable hardware evidence. Follow the manual's alliance size, class, eligibility
and selection rules. Separate legal lineups from statistical assumptions about who appears together. Cover
different combinations of general and specialized equipment where feasible. Do not assign jobs by draft order,
enforce scoring ratios or make an entire mechanism unavailable solely because a robot was picked late.

**Historical calibration.** Prefer measured component data over entire cycle times. The existing guide's
illustrative drive ranges were 12–15 ft/s for average and 15–18 ft/s for elite playoff machines.
Check the provenance, era, surface, rules and available run-up before using them. They are neither caps nor
defaults. Estimate actual trip times from acceleration, turns and distance. Bound release rate by piece size,
feed speed, openings and measured losses. Model accuracy by range, motion and target condition where supported.
Treat human players as physical actors with timing, sight lines, reach, accuracy and practice variation.

For each uncertain number give a low, central and high value with a reason, including conversion to simulator units.
For a number that decides which option wins, use the value that fits the competition level studied, not automatically the middle,
and report the other side of the flip. Playoff human players are usually strong; early guesses of their accuracy tend to be low.

**Do not underbuild.** Training never changes hardware. Kickoff estimates tend to be low and specialised (top teams in 2019 and
2023 scored 25 to 38% more at Championship than at their first event). Design one extreme robot for the main job, include one
elite robot that skips the costliest side job, and try a shape that changes during the match before writing "A or B, not both".
Use one named parameter per quantity. Keep contested rule interpretations separate from numerical uncertainty.

### FIELD-TESTS.md

Write this early enough for a team with real pieces and realistic wooden mock-ups to use it. Prioritize the
five to ten most consequential measurable unknowns, or fewer if fewer matter. Ask only physical questions people
can answer with those materials. Exclude manual lookups, tactical advice, completed-robot trials and full matches.

Consider capacity and displacement at different fill levels, rolling and settling after misses, jams, wear, grip,
clearance, moving targets and human release rates. For each test provide the decision affected, materials and
dimensions, numbered steps, repeats, success criterion, blank recording table, current range and the threshold
worth resolving. Include the date, observers, attempt count and uncertainty of any result. Explain how a hand
measurement transfers to a robot. Update the parameter and dependent checks, recording any remaining uncertainty.

## 5. Build the world and competent executors

Use fixed time steps, seeded randomness and a consistent snapshot for simultaneous decisions. Keep rendering and
recording independent of outcomes. Preserve piece identity and ownership through pickup, release, flight, contact,
misses and returns. Apply awards and penalties at their specified instants, including delayed assessments.

Executors know how to navigate, align, manipulate, aim and complete a requested task within hardware limits.
Account for acceleration, turning, preparation during travel, collisions, delays and failures. Include realistic
error without making the coach learn basic motor skills. Preserve progress and physical state across decisions.
A latched mechanism stays latched until released or physically dislodged unless the rules require active maintenance.

Use actual footprint and clearance to find reachable working positions and routes. Model the cost of congestion
and contact. An executor can avoid a collision, retry the same command within its limits, or report failure.
It cannot change the assigned objective, silently claim a piece for a teammate, abandon a contested target based on
predicted value, or automatically switch modes when a clock, score or inventory threshold is reached.

**Traffic.** Without changing any assignment, executors should use separate working spots and waiting places spaced by real robot
width (`assignSpots` and `queueSpot` in `traffic.js`), push past a defender after a short hold-up instead of fleeing, and never let
two blocked robots or one colour always yield. In an earlier game this kind of change cut partner contact from 18.6% to 0.5%.

## 6. Give one drive coach control of the alliance

The intended unit of evolution is **one manager for the alliance**. The coach issues a coordinated set of instructions
from one team snapshot. Setup supplies the following interface.

| Boundary | Information or responsibility |
| --- | --- |
| Referee | Full physical state, legality, public scores, deadlines and state transitions |
| Observation | What the alliance can know at this instant, with realistic delay, uncertainty and communication rules |
| Capabilities | Each actor's available operations, target parameters, costs, current progress and reason for any exclusion |
| Coach | Joint assignments, commitments, reassignment, timing, contingencies and any permitted human decisions |
| Executors | Carry out each instruction and report progress, completion, interruption or failure |

**Observation parity.** Give learned and comparison controllers the same observation and capability interfaces.
Neither may inspect the world directly. List each input's source, visibility, units, resolution, age and phase limits.
Include observable robot capabilities, partner positions, readiness, inventories and current commitments, visible
opponents and pieces, target states and counts, public clock, score and known rule schedules. If a baseline computes
a quantity from those facts, make its inputs equally accessible to the learner. Check for information lost in
feature compression. Derived physical quantities may be shared. Do not encode recommendations such as which robot
should take a job. Keep random draws, hidden state, opponent plans and actual future outcomes private.

**Coordination.** Before the start, allow legal choices of configuration, initial tasks and contingent instructions.
During AUTO respect the manual's sensing, communication and human intervention limits. If live coordination is
unavailable, execute the learned pre-match plan with only permitted observations. Carry all consequential state
into later phases. In live play, re-evaluate on observable changes and at a documented realistic cadence. Account
for communication and reaction time. Apply the joint decision together. Only enforce genuine joint constraints.
Several robots can pursue the same object if allowed, but only one can possess the same indivisible piece.

A release can target a legal place without an identified receiver. Model landing, later availability and loss.
Waiting and continuing an existing command must be available with or without a load whenever legal. Human controls
belong to their actual actors. Do not bind a team decision to an arbitrary robot slot. When a task fails or a target
disappears, expose the new state and request a fresh decision. Log what actually changed.

**What evolves.** Provide scoring rules and an explicit match objective. Let evolution learn which operations to
combine across robots and time. The setup agent may force actions in isolated tests to prove feasibility. Keep
those fixtures, manual opponents and their strategic calculations out of the learned policy, its initialization,
its masks and its reward. See [Drive coach design](DRIVE-COACH.md) for the proposed training architecture.

## 7. Connect the game

For this repository's web app use Node 24 or later. Follow the contracts in [training-games.js](training-games.js)
and the existing game dispatch, catalog, server file list, field drawing, UI and tests. Use one numeric version
throughout. The current web format expects a seeded six-robot project, red first, and
`simulate(project, record=true, autoOnly=false, learning=null)` returning `score`, `bonus`, `results`, `bots`,
`frames` and `events`. Declare format limitations explicitly if the manual differs. Use the steering and working
position helpers in [traffic.js](traffic.js) for movement without handing them strategic authority.

The existing per-robot and `alliancePlans` trainers are comparison paths. Neither proves that a learned coach
is wired in. Check the active controller ID and count actual joint decisions and coach mutations. When using
legacy plans, verify that plan trials ran because missing `alliancePlans` can silently skip them. Record the
observations, candidate IDs, assignment and execution outcome separately. Version the action and observation
schemas and reject incompatible saves. Check replay, phase transitions, final results, comparisons and save/load.
For a headless study, document equivalent runner, trace and serialization checks.

## 8. Verify the setup before training

Use forced commands and small fixtures, including failures, for both alliances. Freeze the tested version and
record inputs, expected outcomes, actual outcomes and open questions. These tests establish what the world permits.
They do not require a trained team to choose a particular action or achieve a particular score.

| Check | Evidence required |
| --- | --- |
| A. Rules and geometry | Match the drawings on both sides. Trigger and narrowly avoid every foul. Test awards just before, at and after deadlines. Recount a full match independently by category. |
| B. Hardware and movement | Verify travel, handling, overlap, capacity, clearance, delays and failed attempts against the physical bounds. A blocked narrow passage delays travel. Robots cannot pass through one another. Check both colors for systematic yielding. |
| C. Event accounting | Reconcile piece histories and counters with event logs, including same-tick pickup and release. Every change appears once. Count requests, starts, interruptions, completions, misses, recoveries and eventual scores separately. |
| D. Observation parity | Run both controller paths on identical snapshots. Compare visible values, timestamps, precision, legal options and mask reasons. Perturb hidden facts while keeping observations fixed. Neither path may respond to the hidden change. |
| E. Reachability | Force every inventory row through the normal command interface. Verify an admissible policy can select it, vary its parameters and stop it. Exercise legal simultaneous actions, delayed pickup by either side, waiting loaded and empty, persistent states and partial failures. |
| F. Timing and recovery | Test every legal start, missing pieces, failed pickups, changing availability, disrupted partners, opponents undoing progress and recovery. Confirm AUTO restrictions and downstream state, including any changes in later scoring windows. |
| G. Uncertainty | Try credible extremes, interacting parameters, realistic reaction delays and alternate readings of disputed rules. Report which conclusions could change. If unresolved, limit the claim to the tested interpretation. |
| H. Replay and reproducibility | Verify seeded repeats with and without recording. Compare side-swapped fixtures, inspect contact, jams, circles and long stops. Distinguish commanded waiting from failed execution. Verify the logger detects forced examples of both. |
| I. Integration | Inspect varied full matches from both colors. Check partner coordination, command latency, score attribution and counter accuracy. Run the applicable test suite and verify the intended control path actually executes. |

**Check any baseline controller before trusting comparisons with it.** Switch off its built-in roles and habits one at a time in
several different plans; one that clearly costs points everywhere should be off by default. When a plan wins, split the gain by
lineup and remove its parts to see which wins. Log how long each job and phase was in force; one that never runs is a fault
unless its trigger never occurred, so force the trigger once.

For the web app run `npm test` and `node contact-check.mjs <version>`. Verify that the contact checker recognizes
the game's actions. Low contact alone cannot validate collision physics. If imitation is used as a comparison,
verify it against its parent on matched seeds. Keep it separate from blind initialization.

Fix verified implementation errors and repeat dependent checks. Unexpected play, a low score, an unused action or
a successful unconventional approach alone is no reason to change the simulator. A missing capability, hidden
information leak or mismatch between a command and its execution limits what the experiment can establish.
Record unresolved gaps, preserve the tested revision and hand over the inventory, checks and field tests.

**Setup ends here.** The following sections apply when training or analysis is requested.

## 9. Train the coach

Declare the objective, trainer, population, lineups, opponents, seed lists, budget, stopping rule and smallest
meaningful improvement before running. Use final alliance score margin for the standard comparison. Count AUTO,
later effects, penalties and end states in that outcome. Give no action, role or style a special reward.

- Start with varied **assigned** legal rosters. Match hardware and opponents across methods. Evaluate any learned
  draft separately under the real selection rules. Report performance on unfamiliar eligible lineups.
- Train one alliance controller at a time. Allow small changes and coordinated changes affecting several robots,
  conditions or stages of a decision. Preserve useful skills as optional, testable components. A lineup with
  three copies of a controller cannot by itself establish its value in one position.
- Use common fixtures and swapped colors for selection. Confirm promotions on fresh fixtures. Log ancestry,
  development time, challengers, opponents, decisions and reasons for rejection. Keep fixed test opponents and
  held-out seeds out of selection. Separate exploratory monitoring from final evaluation.
- Smoke-test on a separate run. Verify budget accounting, legal rosters, mutations and recovery from interruption.
  Start the comparison fresh. Charge development and any learned foundation to the declared budget. Report
  wall time, workers and matches. Repeat across independent training seeds, preferably at least five for a
  comparison. Label single runs as demonstrations. A single flat interval does not establish convergence.
- If a rule, observation or execution error affects the result, preserve the original evidence. Correct the
  defect and rerun affected arms on the same revised setup.

Play direct matches against fixed opponents at scheduled checkpoints (unseen seeds, both colours) and **save the raw results and
curves**, not only a summary. Stop when two checks in a row show no gain and their ranges exclude a gain you would care about, then
look for the cause: wrong mutation size, a missing choice or a full target.

For reproducing existing web experiments only, see [legacy trainer commands](LEGACY-TRAINING.md).

## 10. Judge on unseen fixtures

Freeze final policies before evaluation. If selecting a checkpoint, use separate development fixtures. Pair
opponents, rosters, hardware variation and seeds. Play both colors and average signed margins per seed pair.
Report win counts, category totals, effects by opponent and lineup, and raw paired results. Compare against the
untrained founder, previous method and competent fixed opponents with observation parity. Label privileged
comparisons explicitly and exclude them from claims about learning quality.

Use uncertainty across match pairs for a fixed policy and across **independent training seeds** for trainer
comparisons. Give sample sizes and 95% intervals, using paired differences and a small-sample interval where
appropriate. Choose sample sizes for the effect of interest. Call inconclusive results unresolved. Never report
selection gains as independent evidence.

Inspect trajectories and counterfactuals. Test coordinated changes together, then remove individual parts in
several contexts. Disabling an operation measures the current policy's dependence on it. Retrain with matched
resources to estimate the value of having the option. Separate absence, inability to observe, inability to
execute, failed coordination and demonstrated disadvantage. Never remove a legal capability because one team
improved without it. Recheck sensitive assumptions and disputed rules with both sides allowed to adapt.

## 11. Report

Include in `<GAME>.md` the tested revision and commands, source log, field comparison, inventory and exclusions,
hardware ranges, `FIELD-TESTS.md`, observation audit, checks A–I, seeds and budgets, raw evidence and limitations.
For each trained alliance explain assignments, transitions, waiting, failures and recovery throughout the match.
Report what changed relative to the founder, where it helped or hurt, and what remains untested. Identify the
strongest policy found under the stated conditions. Separate roster quality from coaching quality.

## 12. Validate with real matches when permitted

Freeze the blind result before opening season evidence. Compare category distributions, timing, failure rates,
traffic and replayed decisions with real matches. Investigate mismatches using independent measurements and
rule checks. Avoid fitting the simulator to reproduce a particular score or strategy. Label subsequent work
informed and keep the original predictions. Add generalizable checks to this guide without importing a season's solution.
