# From a new manual to a strategy forecast

Design, 2027-01-01. Nothing was run for it. **Keep this file away from agents that replay a past season:** it contains results of 2018-2026.
Labels: **[M]** measured or recorded in this project, **[P]** proposal, **[G]** guess. A simulator result marked [M] is true of the simulator, not of real robots.

## Summary for a team captain
1. **Day 0-1: read.** Several agents read the manual separately. Each lists every job a robot could do and every plan three robots could play. Others try to break those plans.
2. **Day 1-2: price on paper.** Write down what each job earns per second and which unknown number would change the answer. Seal a first forecast before any code exists.
3. **Day 2-8: build and measure.** Agents build the game. Students time the five most important actions with a mock-up. Every job on the list must work in the simulator, or be listed as missing.
4. **Day 9-11: force every plan.** Play each plan against each other plan, in about 30 versions of the world with different pass times, contact and accuracy. This gives a map: "under X seconds plan A, above it plan B."
5. **Day 11-17: train.** Evolve coaches for the best few *different* plans and for free play. Then look for the plan that beats the leader.
6. **Day 18-21: decide and seal.** Publish one page: likely plan, conditions, chance of being right, and what to build that is useful in most worlds.
7. **Later: update, never overwrite.** New measurements, reveal videos and events make new versions. Every old forecast is kept and scored.

**What we can claim today:** the search improves plans it is given. **What we cannot claim:** that it has ever predicted an unplayed FRC season.
The first clean chance is close. FIRST lists the [BIOCORE kickoff](https://www.firstinspires.org/programs/frc/game-and-season) for January 9, 2027. Seal forecasts from that day on.

## 1. What the past runs tell this design
| Finding | Design consequence |
| --- | --- |
| Training polishes. Practice opponents gave +0.8 ± 1.8 and -0.3 ± 2.4, a new job gave +16.2 ± 7.1. [M] [practice][prac], [zone][zone] | Spend effort on jobs and plans first. Do not spend it on practice opponents |
| **Good ideas were already on blind lists, then lost later.** The frozen 2026 design lists a robot that shadows the best shooter in every rival window (D1, P8, P9). Its simulator ranked a later plan, "defend while our hub is closed", first at +19.6, but all-match shadowing at -16.8. At Einstein 22 of 32 alliance scores had a robot in the rival zone for 85 s or more. [M] [2026 design][b26], [Einstein 2026][e26] | Listing alone is not enough. Each idea needs an owner, a working version and a forced test. The later trainer could chase one robot, but could not hold the zone |
| The 2024 action list has "two throwers feed one" and a version of it won by +10.0. The later joint coaches tested against Einstein did not use it. [M] [2024 record](../../../../.t3/worktrees/2D-match-Sim/t3-6a759a7b-8461bae41bb38f61/CRESCENDO-BLIND.md), [Einstein 2024][e24]. That list followed user advice, so it is not clean blind evidence | The same: carry the list into every later engine |
| One feeder loses 3, two feeders win 12. [M] [Einstein 2024][e24] | Test whole-alliance plans. One-robot changes can hide a good plan |
| One more second per pass turns +17.9 into -4.1. [M] [Crescendo 2][c2] | Times are inputs to a map, not single numbers |
| A camper beats feeding, cycling beats a camper. [M] [feeding](../studies/crescendo-4-feeding.md), [switch](../studies/crescendo-5-switch.md) | "Dominant" may be a loop. The output must allow a mix and a switch |
| Larger hoppers turn seed 31 from +28 to -23 against seed 35. [M] [Einstein 2026][e26] | Robots and strategy must be reported together |
| The right 2026 total hid two errors: AUTO too low, tower too high. [M] [2026 comparison](../../../2D-match-Sim/simulation-results/realism/analysis-2026-blind-design.md) | Score each part of a forecast, never only the total |

## 2. Stages and timeline
Input types: **K** known from the manual, **T** testable with a mock-up, **H** prior from past seasons, **U** unknowable until played.
Past seasons are allowed for a new game. Results and videos of the new season are not, until the update that names them.

| Time | Do | Inputs | Output and gate |
| --- | --- | --- | --- |
| Before kickoff | Freeze tools, prompts and scoring rules. Dry-run with an old manual | H | Tagged code and a blank forecast form |
| Hours 0-6 | Save manual, drawings and hashes. Two agents extract rules apart. Draw the field for both colours | K | Rule table with page numbers. **Gate 1:** a human settles every difference or marks it open |
| Hours 6-24 | Four job lists, analogies, plan breakers (section 3) | K, H | Job ledger v1 |
| Days 1-2 | Paper prices, flip values, robot archetypes, low/middle/high for every number | K, H | **Forecast F0 sealed.** Top ten measurements |
| Days 2-8 | Mock-up tests and engine build, in parallel | K, T, H | Measured ranges. Every job forced once, red and blue. **Gate 2:** checks A-I of the [guide][guide] |
| Days 9-11 | Force all plans across worlds | K, T, H | Flip map v1. **Gate 3:** a human picks at most eight plan families |
| Days 11-17 | Explore, polish, answer the leader (section 4) | as above | Trained coaches and a "not found" list |
| Days 18-21 | Fresh matches, replay review, writing | as above | **Forecast F1 sealed** |
| Each rule update | Diff the rules, rerun only what depends on them | K | F1.1 if a conclusion moves |
| Prototypes, about weeks 2-6 | Replace guessed times with filmed ones, from own and public prototypes | T | F2. Name the sources |
| Reveal videos | Count archetypes. Do not copy claimed cycle times | T, selected | F3, build-share update |
| First events | Measure cycle times, contact, accuracy and roles | U becomes known | F4, clearly labelled "informed" |

- **K:** points, clock, distances, capacity, supply, fouls, size limits. **T:** roll, bounce, scatter, intake and placing time, human feed rate, jams, fit.
- **H:** drive speed, failure rates, skill growth by April, cost of defence, how complete third robots are.
- **U:** how hard drivers push through a defender, what most teams build, referee practice, which plans become popular.

**Is three weeks realistic?** Two blind games went from first engine commit to a judged final run in about 7-10 hours on one day, with a ready base and a finished design. [M, from commit times: [DunkTank](../../../../.t3/worktrees/blind-setups/dunktank/DUNKTANK.md), [Hero Heist](../../../../.t3/worktrees/blind-setups/hero-heist/HERO-HEIST.md)]
Those runs used the older plan trainer, and faults kept appearing during them. So a week for build and checks is a deliberate safety margin. [G]

## 3. Agents, and where a human decides
| Role | Reads | Delivers | Must not see |
| --- | --- | --- | --- |
| Rule readers, 2 | Manual, drawings, Q&A | Rule table, disputed readings | Each other's table |
| Job readers, 4 | Same, each with one different method | Jobs and plans with rule numbers | Each other, any score estimate |
| Analogist, 1 | Rule table, archive of past games | Jobs that worked in similar games | Job readers' lists |
| Merger, 1 | All lists | Job ledger. Nothing deleted, only marked | - |
| Plan breakers, 3 | One plan each, rules, field | Cheapest legal answer, and what it costs the breaker | Author's defence of the plan |
| Pricer, 1 | Ledger, robot numbers | Paper sums and flip values | Simulator output |
| Hardware reader, 1 | Rules, past mechanisms | Archetypes, build difficulty, ranges | Preferred plan |
| Engine builder, 1 | Rules, ledger | World, skills, switches for each number | Forecasts |
| Checker, 1 | Rules, ledger, program | Independent fixtures, field overlay, forced-job film | Builder's explanation |
| Trainer operator, 1 | Frozen program, protocol | All runs, also failed ones | Right to change physics |
| Judge, 1 | Frozen coaches, fresh seeds | Tables and replay notes | Arm names until scored |
| Forecaster, 1 | Everything above | One-page forecast | - |

**A human decides:** disputed rules, the ranges of deciding numbers, which plan families get training, what can be built, and the sealed probabilities.
Use different model providers for the readers where possible. Agents of one model share blind spots, so four lists are not four independent opinions.
### Making the job list as complete as possible [P]
The four readers use four methods:
1. **Forward:** every piece, from every place to every place, by every carrier.
2. **Backward:** every point and every foul, and all ways to cause, speed up, delay or prevent it.
3. **Space and time:** every zone in every period. Who can stand there, hold it, pass through it or wait there?
4. **Alliance:** every split of three robots over source, middle, goal, rival side and endgame. Include 2+1, 1+1+1 and 3+0, and changes during the match.

Then:
- **Analogies by structure, not by name.** Ask about limited supply, far source, timed bonus, shared target, closed periods and protected zones. Example: a closed period raises "stock up" and "defend now".
- **Breakers** answer each plan with a deny, steal, block, race, copy or ignore plan. Their answer becomes a new job or plan. Repeat until two rounds add nothing that is new in kind.
- **Estimate what is missing.** With two lists of size a and b that share c, the total is roughly a × b / c. Agents think alike, so this is a *lower* limit. A large gap means another round.
- **A person adds ideas last,** and those are labelled. Watching people play the game with boxes on a taped floor is a cheap fifth reader.

**Ledger row:** ID, who, where, when, how long, rule, needed hardware, paper value with range, answer to it, engine switch, forced film, forced value, use by each trained coach, status.
Allowed statuses are *works*, *forbidden*, *cannot be built*, *missing in engine* and *unresolved*. "Looks weak" is not a reason to drop a row.
The 2026 design dropped some rows because of paper sums. [M] [2026 design][b26]
**A job has a shape.** "Chase a robot", "hold an area" and "block a lane" are three jobs. The zone shape was missing from the 2026 trainer.

**This changes a current rule.** The [guide][guide] keeps named plays out of training. Keep that for a *free track*. Add a *taught track* where plans may be offered.
Label every result "found" or "taught". For a team both are useful. For the claim "evolution revealed it", only the first counts.

## 4. Training scheme
### Population
- **Robots [P]:** 12-16 archetypes, from simple to extreme. Each has a build difficulty and a low/middle/high version. Include one complete third robot, one specialist, and one robot that changes shape.
- Today Rebuilt has ten fixed robots [M] [roster](../../rust/seasons/2026/rust/trial/src/roster.rs), and training never changes hardware. Keep that inside a run. Change robots only between runs, or learning and building cannot be told apart.
- **Coaches [P]:** keep an archive by *behaviour*: jobs per robot, place, time of switching. Keep the best of each kind, even when it is behind.
- Do not rebuild the earlier four-island archive search or the protected-lineage trainer. Neither showed a clear gain. [M] [island test](../../../2D-match-Sim/simulation-results/discovery/qd24/RESULTS.md), [lineages](../../../2D-match-Sim/simulation-results/discovery/incubation/2024/RESULTS.md). Here variety comes from **different starting plans**, which the results do support.
### Measured speed
One call is two matches with colours swapped. Times come from the saved run files and queue logs in the [study folder](../../../2D-match-Sim/simulation-results/studies).

| Machine | Crescendo, joint coach, 60,000 calls | Rebuilt, joint coach | With defender and slower pace (Crescendo) |
| --- | --- | --- | --- |
| Linux, 12 threads, one run | 18-22 min, about 93-109 matches/s | 120,000 calls in 40 min, about 100 matches/s | not measured |
| Windows, 16 threads, four runs at once | about 54-59 min for the last runs, about 140 matches/s together | 60,000 calls in 50-64 min for most runs | 40,000 calls in 47-106 min |

Independent Crescendo coaches are faster: about 8 min per 60,000 calls on Linux. [M]
With the PCs busy 60% of the time, both together give about **100 runs of 60,000 calls per day**, or about 50 with heavier physics. [Calculated, for games of this size]
**So computer time is not the main limit.** A whole campaign below is one to three days. Building a correct game is the slow part.
### Campaign for one version of the game [P]
Unit: one 60,000-call run.

| Step | Runs | Units | Share |
| --- | --- | ---: | ---: |
| 0. Force about 30 plans against 6 opponents in 30 worlds, 100 fixtures | 1,080,000 matches, about 4 h at 80/s | 9 | 10% |
| 1. Free play from scratch: half independent robots, half joint. Then joint | 12 seeds × 60,000, then the 4 most *different* × 60,000 | 16 | 17% |
| 2. Taught starts | 8 plan families × 4 seeds × 40,000 | 21 | 22% |
| 3. Answer the leader: new job or plan from the breakers | 4 answers × 3 seeds × 60,000 | 12 | 13% |
| 4. Retrain on both sides of a flip | 3 families × 5 worlds × 2 seeds × 40,000 | 20 | 21% |
| 5. Polish the best of each remaining family | 4 families × 2 seeds × 120,000 | 16 | 17% |

About 94 units. Exploring (steps 0-3) gets about 60%, flips 20%, polish 20%.
- **Why both kinds of start?** In Crescendo independent runs found the amp in 4 of 5 cases, joint runs in 2 of 8. In Rebuilt joint was better: 7 of 8 learned to pass, against 3 of 5. Joint continuation won 12 of 12 comparisons in Crescendo. [M] [ablation][r2], [check D][small], [Crescendo 1](../studies/crescendo-1-followup.md)
- **Why many starts?** The same extra training added 3, 19 and 7 points to three sources. [M] [sources](../studies/crescendo-6-sources.md)
- **Why not stop early?** Useful jobs appeared as late as 30,000 calls, and the best passer jumped between 20,000 and 40,000. [M] [check D][small], [Crescendo 2][c2]
- **Why polish at all?** The second 57,000 training calls added 29.6 ± 23.5 in Rebuilt. [M] [ablation][r2]
### One lucky seed
- Report every seed, the middle one, the best one, and **how often each behaviour appears**. The best seed shows what is possible. The rate shows how hard it is to find.
- If one run finds a behaviour with chance 25%, eight runs miss it 10% of the time and twelve runs 3%. Passing appeared in 3 of 8 runs. [M for the count]
- A winner is confirmed only on fresh matches. Then start three new runs from its *plan*, not its weights. If they work, the plan is good and not only that coach.
### How to see that a strategy was never found
| Signal | Meaning | Action |
| --- | --- | --- |
| Job never offered | Engine gap. Training cannot show it | Build it, or print it on the forecast |
| Forced plan wins, no free coach uses it | **Known but not found** | Teach it, report as taught |
| Forced plan loses only in one weak version | Bad execution or timing | Try at least three timings, two robot choices, and 1 or 2 robots in the job |
| One seed has it and wins | Rare find | Step 2 for that plan |
| Breaker beats the leader, training does not find the answer | False leader | Step 3. This happened with the camper. [M] [practice][prac] |
| No signal at all | Nobody thought of it | Cannot be detected. Say so |

**Exam for the search [P]:** hide one job known to be good and check that the alarms fire. Offer it again and count how many seeds use it.

## 5. Uncertainty: the output is a map
1. Give every number a low, middle and high value, a type (K, T, H, U) and a reason. Write this before seeing who wins.
2. Use paper sums and one-at-a-time changes to keep the 6-10 numbers that can change the order.
3. Draw about 30 worlds that vary them *together*. Add two or three contact models, because the contact model itself is uncertain. In Rebuilt the zone job halves its gain with equal right of way and loses if rivals push through. [M] [zone][zone]
4. In each world play all plans against each other. Solve for the best mix, not only for the highest average. Report the worst opponent too.
5. Add matches near the borders. Then retrain there (step 4), because a coach trained in one world may be poor in another.
6. Write borders with a band: "Feeding wins below A s, cycling above B s, unclear between."

**Which measurement first?** Rank by: chance that the result changes our choice × points lost by the wrong choice ÷ hours of work. [P]
Past cases suggest this starting order: time per transfer, effect of contact, intake rate at real density, roll and recovery after a miss, human feed rate, then climb time. [G]
Students should film at least 20 tries, and note failures and wear. A hand test gives a range, not a robot's speed.

**Calibrate old physics first.** The 2024 Rust game scored 195 against a real Einstein mean of 130, with defence too weak and misses almost free. [M] [2024 comparison](../../../2D-match-Sim/simulation-results/realism/analysis-2024-rust.md)
Use past seasons to set general priors for contact, traffic, failure and human pace. Never tune them to make a favourite plan win.

## 6. What the team receives
**One page, sealed with date, program version and file hash:**

| Field | Made-up example |
| --- | --- |
| Most likely winning plan | Two scorers and one robot that holds the rival zone |
| Chance that the Einstein winner mainly plays it | 45%. Next plan 25%, third 10%, **something not on our list 20%** |
| Conditions | Holds while crossing a defender costs at least 2 s. Otherwise three scorers |
| Best answer to it | Feed over the zone. Costs one scorer |
| Robots needed | Two fast intakes, one heavy and quick robot |
| Chance that such alliances exist | 60%, from build difficulty and past seasons |
| Safe build advice | Fast floor intake helps in 27 of 30 worlds |
| Score ranges | By phase and category, 10-90% |
| Measure next | 1. transfer time 2. push-through time 3. roll after a miss |
| Found or taught, seeds | Taught. 7 of 8 seeds kept it |
| Missing in the engine | Tipping, two rule readings |

**Robots that teams really build.** Report two answers and never mix them:
- **A. Best if built:** the best alliance from all archetypes.
- **B. Likely at Einstein:** draw a field of teams from a build-share forecast, let alliances draft in the real order, then play.

Build shares start from past seasons and difficulty [G] and are updated by prototypes and reveals. A plan that leads in A but needs three rare robots may fail in B.

**Honest claims:** best plan found among those listed; where it flips; what beats it; which measurement matters.
**Not honest:** "proven optimal", exact real scores, "nobody will find better", or calling the spread over seeds the chance of being right.
Give "not on our list" at least 15% and no plan above 70% until three sealed forecasts have been scored. [P, chosen by judgement]

## 7. Backtest: does the method work?
### Leakage
An LLM knows how 2018-2026 were played. Telling it to forget does not work, and it cannot be proven that it did not remember. Use four kinds of test:

| Test | Leak | What it can show |
| --- | --- | --- |
| **Live season, sealed** (BIOCORE) | None, if sealed before evidence | The only real proof. One case per year |
| **Invented games** (DunkTank, Hero Heist, Crystal Caverns) | Low | Whether independent experts choose the same plan. There are no real matches |
| **Changed past games** | Reduced | Change points, distance or a time so that the famous answer should be wrong. An agent that repeats history is caught |
| **Past seasons as played** | High | Errors in engine, map and scoring. *Not* proof of idea finding |

For past seasons:
- Use the kickoff manual where it exists. The 2026 run only had the May revision. [M] [2026 design][b26]
- Give agents an empty folder without memory, git history or web. Titles of notes leaked into earlier runs. [M] [2026 design][b26]
- Before starting, ask the same model what it knows about the season. Save the answer.
- **Compare with the same LLM without a simulator.** Both know the same leaked facts, so the *difference* is what the method adds. Other baselines: the paper sum, "three equal scorers", and last year's role pattern.
- A season that shaped the guide is a practice case. That includes 2024-2026. 2018 and 2022 are cleaner, but models know them too.
### Scoring against Einstein
Two people who have not read the forecast label each Einstein alliance: jobs per robot and phase, switches, and category points. Write the label rules before the season.

| Item | Score |
| --- | --- |
| Plan family of the winner, and of each Einstein alliance | Brier score of the probabilities, with "not listed" as a class |
| Jobs per robot | Share of robot-seconds in the right job |
| Category points and passes | Share inside the 10-90% range, by category |
| Flip statements | After real times are measured: did the side named by the map win? |
| Job list | Share of Einstein jobs that were on the sealed list, in the right *shape* |
| Stage of each miss | not listed / not built / mispriced / not found / not buildable |

The method passes a season if it beats the LLM-only baseline on plan probabilities and lists at least 90% of Einstein jobs. [P]
One season proves little. Say "promising" after two wins and not before. Winning alliances are also not always the best plan, so score all Einstein alliances.
### First concrete test: can the map find the known flip? (Crescendo, no training)
It uses code that exists: [hand-made plans](../../rust/seasons/2024/rust/trial/src/rules.rs) can be laid over a coach, and physics changes by environment variables.
- **Plans:** plain coach, feed `P0/3/20,m`, camp `T`, guard `g`, switch `P0/3/20,m,h`. All ten pairings, on coaches s41 and s42.
- **Worlds, 24:** pass time +0, +1, +2 s; drive speed 1, 0.7; defender model off, centre; landings kind, or roll and bounce 0.5 m.
- **Size:** 20 rows × 24 worlds × 60 fixtures × 2 = 57,600 matches. That is about 10-16 min at 60-100 matches/s, when the PC is free. Expected interval about ± 2.3 points per cell, scaled from ± 0.9 at 400 fixtures.
- **Seal first:** weights of the worlds from the [ranges frozen before the 2024 pilot](../../../2D-match-Sim/simulation-results/discovery/2024/2024.md), the ranking rule, and the labels of Einstein plans.
- **Questions:** Does the method name pass time as the first thing to measure? Does it give a mix of feeding, defending and cycling instead of one winner? Is the map the same on both coaches?
- **Fail:** another input ranks first, or the two coaches disagree on the leader in more than a quarter of the worlds. Then frozen coaches are too weak for maps, and every border needs retraining.
- **Limit:** feeding was added after looking at Einstein, and parts of the grid were already seen. This tests the map machinery, **not** discovery or prediction.

```
# one world, Git Bash, from rust/seasons/2024; reserve the seed range in the study ledger first
MSYS_NO_PATHCONV=1 TRIAL_ALL_AMP=1 TRIAL_PRESSURE=centre TRIAL_SPEED=0.7 TRIAL_THROW=1 TRIAL_ROLL=0.5 TRIAL_BOUNCE=0.5 \
  target/release/trial coach eval world-17.json 646000 60 "rule=P0/3/20,m=policies/warm/joint/s41.coach.json:policies/warm/joint/s41.coach.json"
```

**Second test, before January 9:** give two fresh readers the DunkTank manual and section 3. Compare their lists with the saved action list. It needs no engine and tests the prompts.
**Third test:** BIOCORE, sealed from F0. This is the one that counts.

## 8. Gap list, by value per effort
| # | Gap | State today | Effort [G] |
| ---: | --- | --- | --- |
| 1 | Sealed forecast form, scoring rules, LLM-only baseline | Missing. Earlier predictions exist in different forms | Hours |
| 2 | Job ledger that follows an idea from manual to trained coach | Partly: tables in each design, lost between engines | Hours to a day |
| 3 | Independent readers and breakers with fixed prompts | One second reader was used in 2026. No breakers, no saved prompts | A day |
| 4 | Plan × plan × world runner with map and mix | Parts exist: plans, physics switches, evaluator. Nothing joins them | 1-2 days |
| 5 | Measurement plan tied to the map | Guide asks for tests and examples exist. No real measurement is recorded for a deciding number | A day, plus students |
| 6 | General contact, traffic and human-pace priors | Crescendo defender is provisional. Rebuilt depends on right of way | Days, needs video |
| 7 | One game template with this trainer | [Shared trainer](../../rust/shared/es.rs) works. World, inputs, jobs and plan commands are written again per season | 3-5 days |
| 8 | "Not found" alarms and behaviour archive | Done by hand after the fact | 1-2 days |
| 9 | Robot build shares and draft | Draft code in the older base, fixed roster in the coach trainers | 2-3 days |
| 10 | Coach that switches plans in a match | Hand-written switch is safe, learned one was no better. [M] [ideas](../../SIM-IDEAS.md) | Days, uncertain |
| - | More speed, GPU | Good enough | Not now |

**Works now:** repeatable matches, fresh colour-swapped panels, shared trainer, joint coach, resumable queues on both PCs, careful study records.

**Weakest link, bluntly.** It is not the optimiser and probably not the list. It is **giving each listed idea the right value.** That depends on handling times nobody has timed, a contact model nobody has confirmed, and a
robot program that may play the idea badly. In 2024 and 2026 the right kind of plan was written down and then undervalued, built in another shape, or dropped from the next engine.
More training makes the wrong answer look more certain. The second weakness is that no forecast of an unplayed season has been scored yet.

**Before January 9, do only gaps 1-4, in that order.** Start gap 7 if time remains.

[guide]: ../../GAME-SETUP.md
[prac]: ../studies/practice-opponents.md
[r2]: ../studies/rebuilt-2-ablation.md
[zone]: ../studies/rebuilt-3-zone.md
[c2]: ../studies/crescendo-2-amp-pass.md
[small]: ../studies/small-checks.md
[e24]: ../../../2D-match-Sim/simulation-results/studies/dev/einstein-2024/report.md
[e26]: ../../../2D-match-Sim/simulation-results/studies/dev/einstein-2026/report.md
[b26]: ../../../../.t3/worktrees/blind-setups/rebuilt-2026/REBUILT.md
