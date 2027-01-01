# Retrospective: can we predict the Einstein strategy from kickoff information?

Written 2027-01-01. Read and analysis only. No training or match simulation was run for it.
**[F]** marks a measured or recorded fact. **[J]** marks my judgement. Margins are points per match.

## Summary
- **[F]** The setups get the scoring shape and the rough total right. In 2018, 2022, 2025 and 2026 the total was within about 25% of Einstein.
- **[F]** They miss roles. Champions used a defending robot in 2018, 2022, 2024 and 2026. Every full-time defence plan we tested in the blind 2018, 2024 and 2026 setups *lost* to the standard plan. Only the 2022 paper design named it as a serious option, and only the 2026 run chose a part-time version.
- **[F]** No blind run produced the complete champion strategy of a game where roles differ between robots. The closest full hit is 2025, where all three robots do the same work.
- **[J]** The most common cause of a miss is a wrong or unmeasured number: 9 of 19. A job that was missing or badly built is second: 5 of 19. The search itself is the main cause in only 2.
- **[J]** Training has not yet been shown to predict better than the paper design that precedes it. Paper totals were as close as trained totals. In 2026 training moved away from feeding, which the paper design had right.
- **[F]** Most gains of the last two days came from giving a coach a new job or a hand-written plan. Those jobs were chosen *after* looking at Einstein. They show that the simulator can express the real strategy. They do not show that we would have found it.
- **[F]** "Blind" here means blind to files. Every real game so far lies inside the models' training data. Several builders listed correct memories of the season.
- **[J]** We are close to a useful kickoff tool that lists candidates and key numbers. We are not close to a method that names the dominant strategy. The goal is not refuted either: the decisive test has never been run.

## 1. Scorecard

### How blind was each run?
| Run | Files seen | Memory and later help | Use as evidence |
| --- | --- | --- | --- |
| [2018 Rust][p18] | Manual and drawings only (April revision) | Remembers that the Scale was fought over | Best real-game evidence |
| [2022 paper][d22] | Manual only, end-of-season copy | Lists turreted upper-hub shooters, fast Traversal climbs and "3rd-robot defender" from memory | Weak: the answer was known. Never built |
| [2024 JS][b24] | Manual and guide | Lists fast shooting, far passes, defending third robots, hard traps | Medium. It did *not* follow its memory |
| [2024 Rust, second run][a24] | Corrected after comparison with Einstein | The first run was blind, the second was not | First run only |
| [2024 and 2026 pilots from zero][p26] | File-blind | Author's knowledge reaches October 2026 | Search evidence only |
| [2025 JS][b25] | Manual and a guide just rewritten from 2025 playoffs | Six memories listed. The audit says ["the experiment was not" blind][a25p] | Weak |
| [2026 Rust][p26b] | Manual (May 2026 update) | Lists large hoppers, feeding, turrets, low robots, low climb value | Medium. Again it did not follow all of its memory |
| [JS 2024][cres] and [JS 2025][reef] main simulators, all of [docs/studies][led] | Tuned or directed with Einstein data | Informed | No evidence for prediction |

### 2018 POWER UP: partial to good
Real roles are from [Team 254's recap][w18]. Real points are six alliance scores in [the 2018 comparison][a18]. Trained values are in [the summary file][s18].

| Element | Predicted | Einstein | Grade |
| --- | --- | --- | --- |
| Scale | Take it in AUTO and hold it | Champions kept possession | **Hit** |
| Switches | From 45 s two robots deny the rival Switch, one keeps ours | 148 attacked the rival Switch, cubes on both | **Hit** |
| AUTO | 46 trained, 47 paper | 42 | **Hit** |
| Vault | 30–45 paper, 1 trained (best alliance) | 19. Champions put in only 3–4 cubes | Partial: too high, then too low |
| Defence | Portal block −35 ± 12, third robot defends −31 ± 15 | 2976 defended the portals | **Miss** |
| Climb | 81 trained | 63 | Miss in size |
| Total | 356 paper, 263 average and 298 best trained | 351 | Paper hit, trained low |

### 2022 RAPID REACT: good, but only paper
I graded it for the first time. All 36 Einstein alliance scores are in [the saved breakdowns][j22]. Roles are from [Team 254's recap][w22].

| Element | Predicted | Einstein, all / winners | Grade |
| --- | --- | --- | --- |
| AUTO | 30, 6 cargo | 32.7 / 32.3, 6.8 cargo | **Hit** |
| TELEOP cargo | 34, 92% upper | 32.7 / 35.6, 99% upper | **Hit** |
| Climb | 40, about 2 Traversal + 1 High | 30.3 / 31.3, 1.6–1.8 Traversal, 0.6–0.7 robots without a climb | Miss, 10 too high |
| Roles | 3 scorers *or* 2 + defender, left open | Champions moved 6672, later 3175, to defence | Partial |
| Total | 139 (115–160) | 133.6 / 142.1 | **Hit** |

The builder remembered the shooters, the climb and the defender. This is not proof of deduction.

### 2024 CRESCENDO: partial on scoring, miss on roles
Real values are the 30 scores in [the breakdown file][e24]. Roles are known for the two final matches only.

| Element | Blind JS / first Rust run / pilots from zero | Einstein | Grade |
| --- | --- | --- | --- |
| Main scoring | Shared amp charging, then amplified speaker | 90% of TELEOP speaker notes amplified | **Hit** (JS, Rust). Pilots: amp only in some |
| Passing | None / two-hop relay, 191–195 points / none | One feeder in Final 1, dropped in Final 2 | Miss: absent or far too strong |
| Defence | None: [−12 for a full-time defender][b24] / none / none | 321 defended full time and won | **Miss** |
| AUTO | 33 / 47 / speaker only | 39 | Partial |
| Climb | Yes / yes / none | 1.70 robots on stage, trap in 11 of 30 | Hit / hit / miss |
| Total | 131 / about 190 / – | 130 | Hit / miss |

The losing finalists fed in Final 1. The winners ran two full-field cyclers. So "no passing, two cyclers" was nearer to the champions than our later feeding work suggests.

### 2025 REEFSCAPE: good shape, weak blindness
Values from [the strategy audit][a25s].

| Element | Predicted | Einstein | Grade |
| --- | --- | --- | --- |
| Roles | Three complete scorers, no defender | Same | **Hit** |
| CORAL | L4 first, L2–L4 full, L1 16–22 | L4 first, L1 15 | **Hit** |
| ALGAE | NET 5–6, PROCESSOR 5–6 | NET 8.8, PROCESSOR 0 | **Miss** |
| AUTO | 6.2–6.8 CORAL | 7.9, finals 9.7 | Miss in size |
| Climb | 2.3–2.5 deep | 2.3 | **Hit** |
| Total | 296–307 | 261 | Partial, 15% high |

L2–L4 were already full before training. Training added +5.2 ± 1.7. The hit came mostly from the hand-written controller.

### 2026 REBUILT: partial, in separate pieces
Real values: [32 scores][o26] and [robot tracks][m26]. Predictions: [blind record][p26b] and [judge file][jd26].

| Element | Paper / trained blind run / pilot from zero | Einstein | Grade |
| --- | --- | --- | --- |
| Feed when own hub is dark | Yes / no, 0 passes / seed 101 yes, seed 102 no | Yes, scorers feed | Hit / **miss** / 1 of 2 |
| Defender | "Near zero" / one robot, only while our hub is dark / seed 102 only, by chasing | In 22 of 32 alliances one robot spent at least 85 s in the rival zone | Miss / partial / partial |
| Climb | 59 points / 56 / none | 0 in all 32 | Miss / **miss** / hit |
| Robot type | Hoppers of 22–50, 5–14 per second | 50–80 or more, above 20 per second | **Miss** |
| AUTO fuel | 110 | 142 | Miss in size |
| Total | 670 / 646 / – | 627 | **Hit**, from a different mix |

The correct total hides two errors: climb points that did not exist, and too little fuel.

### Fictional games (no ground truth)
| Game | Result | What it shows |
| --- | --- | --- |
| Crystal Caverns | [+9.2 ± 4.3, agrees with separate human-style analysis][cry] | Works when the strategy is obvious |
| [DunkTank][dt] | Attack the rival tank at 88 s, +52.5 ± 2.0 | The answer depends on one rule reading |
| [Hero Heist][hh] | Two ball robots, +34.9 ± 6.6. Changes sign under another rule reading | Rule readings must be varied |

These are the only runs free of season memory. Nobody can say if the answers are right.

## 2. Why we missed
One main cause per miss. The choice is **[J]**. The evidence is in section 1 and the linked audits.

| # | Miss | Main cause | Also |
| --- | --- | --- | --- |
| 1 | 2018 Vault | Number: 16 cubes on a Scale plate, real about 10, turns near 8 | Mirror opponent hid "leave the Scale" |
| 2 | 2018 climb too high | Number: success rate | Teams' ability |
| 3 | 2018 portal defender | Number: effect of contact on a carrier | Job quality |
| 4 | 2022 climb too high | Number: success rate | Teams' ability |
| 5 | 2024 defender | Number: [contact slowed robots only to 0.67, released after 0.5 s][a24] | |
| 6 | 2024 Rust relay far too strong | Number: 99% of passes received, misses nearly free | No defence against it |
| 7 | 2025 PROCESSOR game | Number: human player 65%, real 90–100% | |
| 8 | 2025 NET too low | Number: NET and human success | Third robot without NET |
| 9 | 2026 climb | Number: fuel per second in the last seconds | Robot type |
| 10 | 2024 JS feeder | Job: receivers waited, [no good landing spot][b24] | |
| 11 | 2024 JS AUTO | Job: AUTO was fixed, not searched | |
| 12 | 2025 AUTO | Job: no overlapping actions, no CORAL on the floor | Placing time |
| 13 | 2026 feeding dropped | Job: [the feeding plan cut its own supply][on] | |
| 14 | 2026 full-match zone holder | Job: only chasing existed | Contact number |
| 15 | 2024 pilots: no climb, amp in some | Search | |
| 16 | 2026 feed and defend never combined | Search | Zone job missing |
| 17 | 2026 large expanding hopper | Robot type | |
| 18 | 2026 AUTO fuel | Robot type: capacity and rate | |
| 19 | 2025 ALGAE "relay" gain | Opponent: [a weak default defender was replaced][a25p] | |

**Count:** number 9, job 5, search 2, robot type 2, score or opponent 1, Einstein limited by teams 0 (possible helper in 2 and 4).

- **[J]** Wrong numbers dominate. Job and number together explain 14 of 19. The border between them is soft, so the exact ratio is not firm.
- **[J]** Defence is the largest single theme: misses 3, 5 and 14 all undervalue it. The error has the same direction in three separate games (2018, 2024, 2026).
- **[J]** Search is probably undercounted. Plans were hand-listed, so the search was rarely asked to invent anything.
- **[J]** Zero for "limited by teams" means not shown. We never compared a prediction with what teams tried and gave up.

## 3. What each study teaches about an unknown game
All used season knowledge: the questions, the robots or the calibration came after Einstein. "At kickoff" asks if the same kind of test is possible without that.

| Study | Main result | Transfers? | At kickoff? | Rule for a new game |
| --- | --- | --- | --- | --- |
| [Crescendo 1][c1] joint or independent | Joint +1.5 to +4.0. From scratch 2 of 8 joint and 4 of 5 independent find the amp | Likely, one simulator | Yes | Train independent first, then joint |
| [Crescendo 2][c2] teach passing | Passing-only stage failed, −5.8 ± 20 | Direction only | Yes | Do not build a teaching stage. Use more seeds |
| [Crescendo 3][c3] defender | Gain from passing shrinks or changes sign at real pace | Yes, as a method | Only with guessed numbers | Judge every plan against a real blocker |
| [Crescendo 4][c4] feeding plan | +8 to +13, one camper −7.1 | The number: no | Yes, if listed | Try each role split by hand before training |
| [Crescendo 5][c5] switch | Worst case −3 against −14 and −18 | Method yes | Yes | Report worst case, not only the average |
| [Crescendo 6][c6] other sources | Joint over source +3, +19, +7 | Supports study 1 | Yes | Use several sources |
| [Crescendo 7][c7] real pace | Running. Panel unopened | – | Needs a pace estimate | None yet |
| [Practice opponents][po] | +0.8 ± 1.8 and −0.3 ± 2.4 | Likely: same in two games | Yes | An opponent does not replace a missing job |
| [Climb][cl] | Crescendo rows +4.1, Rebuilt +1.6 ± 1.3 | No | Yes | Test end-game jobs by hand, they are cheap |
| [Small checks][sc] | Shortlist free, wheel-lock keeps order | Simulator only | Yes | None |
| [Rebuilt 1][r1] seed 31 | +119.5 ± 3.9 over handwritten, about +70 at real pace | No | Yes | A large margin over our own script is not evidence of realism |
| [Rebuilt 2][r2] ablation | Second half of budget +29.6 ± 23.5. Rest unsettled | Weak | Yes | Use 3 or more seeds and watch for plan changes |
| [Rebuilt 3][r3] zone job | +16.2 ± 7.1, a loss if rivals push through | The job: yes. The sign: no | Yes, if someone lists it | Offer "hold an area" in every game |

**Specific to one simulator:** amp as the dividing line, 27 passes as break-even, pass range 9 m, wheel-lock, trench fault, seed 31, all climb values.

**Groundwork that served the goal [J]:** action lists before code, both-colour paired tests, sealed panels, the real-match comparisons, and blind setups kept apart from studies.
**Detours [J]:** tuning JS 2024 and 2025 to real robots, long work on one Rebuilt seed, teaching stages, and small Crescendo checks. They improved simulators of finished games. [Lineages, incubation and a shared foundation][mor] gave no clear gain either.

## 4. Which training parts earned their place
| Part | Effect | Verdict |
| --- | --- | --- |
| A new job in the list | Zone job +16.2 ± 7.1, over its rule +6.5 ± 5.6 | **Earned**, the strongest lever |
| A hand-written plan laid over a coach | Feeding +8 to +13, zone +21 (development), climb +4.1 | **Earned** as a test. Needs someone to name the plan |
| Evolution strategy with two starting habits | DunkTank [+138.9 (110.9–166.9)][mor]. Habits alone +84.7 | **Earned** in a fictional game. Much of it is the habits |
| Joint coach | Crescendo +1.5 to +4.0. Across sources +6.2 ± 6.5. Rebuilt +43 ± 80. None in DunkTank | Earned only as a second stage |
| Several seeds | 1 of 8 Rebuilt coaches never passes. 6 of 8 Crescendo scratch runs miss the amp | **Earned**. One seed can name the wrong strategy |
| Larger budget | Rebuilt +29.6 ± 23.5. DunkTank 120,000 calls: no clear gain | Plausible, varies by game |
| Snapshots | Used for comparison. No study of choosing a better one | Useful tool, gain unproven |
| Practice opponents | No gain in two games | Not earned |
| Teaching stage for passing | 0 of 4 pass | Failed |
| Robot populations | 2018 robots alone +6.2 ± 4.2, plans alone +12.6 ± 5.9 | Small. Never found a new robot type |
| Blind-run training overall | 2018 +12.9, 2024 +12.3, 2025 +5.2, 2026 +7.7 | Real gains over our own start. Not shown to move towards Einstein |

**Passing rarely appears by itself [F].** I counted joint Crescendo coaches continued without a passing nudge in the saved panels. 1 of 25 (C63) passes in volume. One more throws 1–4. From scratch, 1 of 8 passes and it loses by 10.

## 5. How close are we?
**Shown [F]:** a blind setup can be built from a manual, runs clean, and gives a sensible scoring order and total.
**Not shown [J]:** that it names the right roles, that training improves the forecast, or that it works without season memory.

If a game rewards three equal scorers, I expect a good forecast. If it rewards a defender or feeder, I expect the present method to miss at least one key role. That pattern held in each built game with such roles.

Never tested, although the goal depends on it:
1. A forecast written down with roles and probabilities, then graded with no correction in between.
2. A game that no model can remember. The 2027 game is the first.
3. Whether two independent builders reach the same strategy.
4. Whether the simulator forecast beats a paper forecast, or a plain guess by the same model.
5. The defence model against real contact. Its sign decides the third robot's role.
6. The current coach method, used blind from start to finish on a real game.
7. A search that changes robot design and strategy together, with draft and alliance selection.
8. Whether the strongest strategy in the simulator is the one teams converge on by April.

## 6. Five experiments, cheapest first
| # | Experiment | Raises belief if | Lowers belief if |
| --- | --- | --- | --- |
| 1 | **Memory and paper baseline.** Ask the same model for the Einstein strategy from the game name only, then from the manual only. Grade both and our runs on one role list | Our runs beat both | The name alone scores as well. Past hits are then memory |
| 2 | **One defence setting for all seasons.** Add an area-holding job to the blind 2018, 2024, 2025 and 2026 setups. Sweep one shared contact strength | One setting makes a defender pay in 2018, 2024 and 2026 but not in 2025 | No shared setting does. Defence then needs data from each season |
| 3 | **Repeat a blind build three times** with separate builders and the current coach method, no corrections | All name the same roles | Roles change with the builder |
| 4 | **Field measurements.** Time a defended and a free scorer, pass scatter, pickup after a pass. Use old robots and pieces | Ranges are narrow and keep the best plan fixed | The best plan changes inside the measured range |
| 5 | **The 2027 game.** Freeze a role forecast with probabilities within days of kickoff, beside a paper-only forecast. Grade after Einstein | It gets most roles and beats paper | It misses the third robot's role again, or paper is as good |

Experiments 1 and 2 reuse finished work. Experiment 5 is the only direct test, and its forecast cannot be made later.

## 7. Existing write-ups that are wrong or overstated
| Where | Claim | Finding |
| --- | --- | --- |
| [SIM-IDEAS][si], [Crescendo 2][c2] | Passing was found "by itself" or "alone" in 3 of 8 runs | **Wrong.** N62 and N63 started with a passing nudge. Only C63 found it alone: 1 of 4 there, 1 of 25 overall |
| [SIM-IDEAS][si] | Two feeders and a finisher is a plan "real Einstein alliances used" | **Unsupported.** [Division scouting][pd] shows two-feeder alliances. The [annotated finals][f1] show one main feeder, in Final 1 only. Other matches are not annotated |
| [SIM-IDEAS][si] | Zone plan equals the Einstein plan | Overstated. Ours holds only while the rival hub is lit. Real defenders stayed most of TELEOP. Winners and losers had similar defender time (95 and 87 s) |
| [SIM-IDEAS][si] | Joint wins "12 of 12 comparisons" | Overstated. Six seed pairs, each in two physics settings, one source |
| [CRESCENDO][cres], [climb][cl], [FACTS][fa] | 1.80 robots on stage | The [30 saved scores][e24] give 1.70 |
| [2026 comparison][a26], [overnight review][on] | Real fuel 571. Defender role only an opinion | Six scores only. All 32 give 620. Tracks show the role in 22 of 32 |
| [2025 blind record][b25] | The ALGAE relay explains the plan gain | The [audit][a25p] traces it to a losing default defender |
| [2018 record][p18] | `late-switches` wins on average (+13 ± 5) | With trained alliances −3.1 ± 3.3. The record says so later |

Numbers I recomputed or read in raw files and found correct: Rebuilt 2 and 3 tables, Crescendo 1 and 2 tables, 2018 summary, 2026 judge file, 2026 Einstein totals.

**Limits of this review.** The 2018 and 2022 roles rest on one team's account. Six alliance scores stand for 2018. Grades and causes are mine.

[p18]: C:/Users/consp/.t3/worktrees/blind-setups/power-up-2018/POWER-UP-2018.md
[s18]: C:/Users/consp/.t3/worktrees/blind-setups/power-up-2018/simulation-results/power-up-summary.json
[a18]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-2018-blind-design.md
[w18]: https://blog.team254.com/2018cmp/
[d22]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/dryrun-2022.md
[j22]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/playoffs-2019-2022-2023.json
[w22]: https://blog.team254.com/2022cmp/
[b24]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/informed/2024-BLIND-RUN.md
[a24]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-2024-rust.md
[e24]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/studies/dev/einstein-2024/einstein-breakdowns.txt
[f1]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/studies/dev/einstein-2024/web/final1.txt
[pd]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/studies/dev/pass-data/report.md
[b25]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/informed/2025-BLIND-RUN.md
[a25s]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-2025-strategy.md
[a25p]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-2025-process.md
[p26]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/REPORT-2026.md
[p26b]: C:/Users/consp/.t3/worktrees/blind-setups/rebuilt-2026/REBUILT.md
[jd26]: C:/Users/consp/.t3/worktrees/blind-setups/rebuilt-2026/simulation-results/long-01/judge.json
[a26]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-2026-blind-design.md
[o26]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/studies/dev/einstein-2026/official.txt
[m26]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/studies/dev/einstein-2026/defender.txt
[on]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/informed/OVERNIGHT-REVIEW.md
[cry]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/analysis-crystal-strategy.md
[dt]: C:/Users/consp/.t3/worktrees/blind-setups/dunktank/DUNKTANK.md
[hh]: C:/Users/consp/.t3/worktrees/blind-setups/hero-heist/HERO-HEIST.md
[mor]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/coach/night/MORNING.md
[fa]: C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/FACTS.md
[cres]: C:/Users/consp/Projects/2D-match-Sim-studies/CRESCENDO.md
[reef]: C:/Users/consp/Projects/2D-match-Sim-studies/REEFSCAPE.md
[si]: C:/Users/consp/Projects/2D-match-Sim-studies/SIM-IDEAS.md
[led]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/README.md
[c1]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-1-followup.md
[c2]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-2-amp-pass.md
[c3]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-3-defender.md
[c4]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-4-feeding.md
[c5]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-5-switch.md
[c6]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-6-sources.md
[c7]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/crescendo-7-pace.md
[po]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/practice-opponents.md
[cl]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/climb.md
[sc]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/small-checks.md
[r1]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/rebuilt-1-seed31.md
[r2]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/rebuilt-2-ablation.md
[r3]: C:/Users/consp/Projects/2D-match-Sim-studies/docs/studies/rebuilt-3-zone.md
