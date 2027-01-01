# Audit of GAME-SETUP.md against the blind game evidence

30 December 2026. Line numbers refer to `GAME-SETUP.md` at commit 4067cd0 (454 lines, about 5,800 words). Nothing was run or edited.

## Verdict
The guide is strong on listing actions and doubtful numbers. Its main weakness is that **later sections forbid or reject strategies that section 2 tells you to find.** Three rules matter most:

1. Line 285 allows a handover only to a partner already on the way. That bans stockpiling, the tactic with the best evidence in the blind games.
2. Lines 99 and 349 rank AUTO by AUTO points only, even if AUTO changes what follows.
3. Lines 321, 345 and 426 change one thing at a time. That cannot find a tactic that only works when several parts change together.

It also asks for one training run and gives intervals that cover match noise only. In the blind games, the spread between training seeds was often much larger.

## Evidence and its limits
| Short name | Source |
| --- | --- |
| R24, R26, RD | `simulation-results/discovery/manager-probes/` `2024-REVIEW.md`, `2026-REVIEW.md`, `DUNK-REVIEW.md` |
| COR | `CORRECTION.md` in the same folder. It replaces the older stockpile numbers in R26 |
| I24, I26, ID | `simulation-results/discovery/incubation/{2024,2026,dunk}/RESULTS.md` |

- These studies trained small policies from zero in separate engines. They did not follow this guide's trainer. **They show what can go wrong, not that this guide caused it.**
- The physics is estimated, so a tactic that wins there is not proven for real robots.
- Findings marked *reading* come from the guide's own text, without support from these studies.
- 2024, 2026 and DunkTank now inform the guide. Under line 45, none of them is a fully blind test of the revised version.

## A. Strategy locks: fix first

### A1. Handovers require a receiver already on the way (line 285; also 265, 342)
**Evidence.** In 2026, manual play sent 207 pieces home per closed window. 154 of them were still there at reopening and gave 98 direct points in the next 25 s (COR). Manual beat the same controller without passing by 130.9 ± 5.7 (R26). Pieces left on the floor for later were the point of the tactic, yet line 342 lists "pieces nobody fetches" as poor execution.

**Replace line 285:**
> - Every handover names its purpose: *direct* (a partner has agreed to fetch it now) or *stock* (left in a chosen place for later). For stock, say who collects it, when, and what opponents can take. Test both kinds.

**In line 342, replace "pieces nobody fetches" with:**
> pieces nobody fetches by the time the plan says

### A2. AUTO is judged by AUTO points alone (lines 99-100, 348-349, 442)
**Evidence.** In 2026 the AUTO winner's target is closed in shifts 1 and 3 (R26). An AUTO result can therefore change the value of later periods. Line 349 marks any other AUTO as a fault.

**Replace lines 348-349 from "Every piece":**
> Judge AUTO by the final match margin, not by AUTO points. Include what its result unlocks, the order of later periods, and where robots and pieces are when it ends. Compare the highest-scoring AUTO with at least one that prepares the next period. Explain every robot that stands still.

**In lines 99-100, replace "the best target for each piece in AUTO points" with:**
> the best target for each piece, counting AUTO points and the effect on later periods

**Replace line 442:**
> - [ ] AUTO was chosen by match margin, carries on when a piece is gone, and has a time budget for each robot.

### A3. Waiting is treated as a fault (lines 20-21, 101, 342)
**Evidence.** Holding a bonus until partners were ready went with 2.69 boosted pieces per window. Learned policies that used the bonus got 1.17 to 1.78 (R24). In 2026 an empty robot could not even choose to wait at home (R26). Line 275 permits standing still only "when nothing else is useful", so the guide contradicts itself.

**Replace line 20 and the first words of line 21:**
> **What good looks like, in any game:** every robot has a current purpose, drives smoothly and keeps out of the others' way. Waiting is a purpose if the plan names what it waits for and when it gives up.

**In line 101, replace "keep working while there is something useful to do" with:**
> always have a current purpose, which may be a planned wait

**In lines 275-276, replace "and standing still when nothing else is useful" with:**
> and waiting, loaded or empty, at a chosen place until a named event or time limit

### A4. One change at a time misses joint tactics (lines 292-293, 321, 345, 426-427)
**Evidence.** A bonus needs loading, holding, pressing and partners ready to score. Lineages with unfinished passing, bonus or endgame tactics trailed by 70 to 95 points and were retired (R24). R24 calls this valley a hypothesis, but the losses are measured. In DunkTank, switching off the learned attack changed the margin by only −2.8 ± 5.2, while the timed, pooled manual attack was worth +20.3 ± 3.4 (RD).

**In line 321, replace "one change at a time" with:**
> one *tactic* at a time

**Add after line 322:**
> A tactic is every part that only works together: the preparation, the signal, the partner's half, the timing and the follow-up. Switch it on as one change. Once it works, remove parts to learn which matter. A part that loses alone has not been shown to be weak.

**In lines 426-427, replace "switching one thing at a time" with:**
> switching one tactic at a time, then its parts

**Add to line 293:**
> Give training some mutations that change all parts of a tactic together, next to the small ones.

### A5. One loss switches a habit off (line 344)
**Evidence.** The DunkTank attack above shows that the same habit can be neutral in one plan and useful in another. RD and R26 also warn that removing an action without retraining measures *dependence*, not the action's best value.

**Replace line 344:**
> - **Switch off every built-in role and habit, one at a time,** in at least three different plans. If the score clearly rises in all of them, make it off by default. If it rises in some, make it a plan setting. Keep it available to training either way.

**Replace the first sentence of line 441:**
> No built-in habit loses points in every plan tested.

### A6. The 1% rule can delete enabling actions (lines 110-111, against 77 and 140-141)
A setup action may score nothing itself. Line 140 says never to drop some rows because the sheet says "about zero". Line 110 allows exactly that. *Reading*, consistent with the weak stand-alone value of bonus loading in R24.

**Replace lines 110-111 up to "typical score.":**
> - *Dropped.* Another row is better **in every situation**, or the best complete chain that uses this row is worth less than about 1% of a typical score. Never use the 1% rule for blocking, traffic, preparation or anything else the sheet cannot model.

### A7. The roster contradicts itself and fixes the answer (lines 29, 149-150, 163-177, 445)
- Line 150 calls a third robot "a complete robot that is slower". Line 169 gives it "few jobs". *Reading.*
- Tier counts, the 50 to 80% target and the draft rule come from three past seasons. A game that rewards specialists would be hidden by design.
- Lines 128, 163-177 and 247 assume three robots per alliance. Line 3 promises "any robotics game with alliances".

**Replace the third-robot cell in line 169:**
> About the middle of the event's field. Slower and less reliable, normally able to do every basic job. Make the four differ in emphasis. Include one real specialist as a test, not as the default

**Replace "Aim for a third robot ... only scores." in lines 175-176:**
> As a starting point, let the third robot score 50 to 80% as much as the best one when it only scores. This comes from past games. Test one roster outside that range and report whether the best strategy changes.

**Add to line 163:**
> If the manual sets another alliance size or selection method, follow the manual and adapt the numbers below.

### A8. One plan must suit every line-up (line 385)
The first sentence demands a universal plan. The second allows a specialised one. An average over all line-ups can reject a plan that is best for the alliance able to play it. *Reading.*

**Replace line 385:**
> - Each plan states which line-ups it is for. Test it on those, against the best other plan for the same line-ups. Keep one general plan as the fallback.

### A9. "Attacks more late" is stated as a law (lines 136-137)
**Evidence.** Manual DunkTank attacks landed at a median of 104.6 s and left about 30 s. The learned side then failed to recover: 2 stack points, against 55 when it was not attacked (RD). The right moment depends on the time needed to repair, not on a general rule.

**Replace the last sentence of line 137:**
> For each attack compare the time it needs with the time the opponent needs to repair the damage. Find the best moment by testing early, middle and last-possible starts.

## B. Conclusions the evidence cannot carry

### B1. One training run, and a weak stop rule (lines 413-416, 420-422)
**Evidence.**
- In 2026, two runs at equal length differed by 140 points against manual: −40.0 and −180.5 (`BRIEF.md`). Over five seeds the 95% range of the mean was ± 56 to ± 79. Match noise was at most ± 7.4 (I26).
- With checks 40 generations apart, "no gain for 40 generations" is a single noisy comparison. In DunkTank a continued run gained 21.5 ± 6.9 and accepted its last change at generation 104 of 110 (RD).

**Replace the bold sentence in line 415 and the rest of that paragraph:**
> **Stop when two checks in a row show no gain and their ranges exclude a gain you would care about.** Then look for the cause: wrong mutation size, a missing choice, a full target. Do not say the strategy is found until runs from at least three training seeds, with different starting plans, agree on it.

**Add after line 421:**
> This range covers match noise only. Report each training seed separately, and use the spread between them for any claim about the training method. Use seeds that no earlier check or choice has touched.

If three runs are too costly, the report should say "one run" beside every conclusion.

### B2. Beating the start is a poor headline (lines 413, 424)
**Evidence.** All ten 2026 champions beat zero by hundreds and lost to manual (I26). In DunkTank one policy did 25.9 worse than another against the founder but won their direct match by 27.5 (RD). In 2024 results against the passing controller varied by up to 35 points, because some policies stole its passes (R24).

**Add after line 414:**
> Also play a fixed panel: the strongest hand-written plan for each distinct strategy, kept out of training where possible. Report every opponent separately. An average hides a plan that loses badly to one style.

### B3. Checks without a pass mark (lines 324-329)
"Would a coach accept each line?" cannot fail. **Evidence.** 2026 scored about 740 to 770 per side against a prediction of 270 to 540 (R26). Margins stayed usable, but absolute scores did not. The guide gives no rule for this case.

**Replace the questions in lines 328-329:**
> A category outside its predicted range fails until you find the cause in the engine or correct the sheet with a reason. If you cannot, report margins only and call absolute scores unreliable. Explain every valuable target left unfilled and every low-value option used often. Either can be right.

### B4. Forty seeds cannot settle small effects (lines 321-322, 380-381)
From the reported intervals, 40 pairs would give about ± 2 to 3 points in 2024, ± 12 in 2026 and ± 9 in DunkTank. Line 344 acts on any rise. Line 380 looks for a 1% loss without saying how many matches to play.

**Replace "About 40 seeds ... matters." in lines 321-322:**
> Start with 40 seeds. Before each comparison write the smallest difference that would change a decision, and add seeds until the range is narrower than that. Otherwise write "unresolved".

**Add to line 380 after "against their parent":**
> , pooled over enough matches to see a 1% loss

### B5. Sensitivity covers numbers only (lines 68, 199-200, 351-352)
**Evidence.** A changed guess for pass scatter moved the 2024 relay plan from −18.7 to −11.7 (R24). A smaller hopper moved the DunkTank policy from −64.9 to −104.3. Whether the enemy-tank attack is legal decides most of the late game there (RD). Check G has no place for a doubtful *rule*.

**Replace lines 351-352:**
> **G. What would flip your conclusions.** For the two or three closest decisions, give the value at which the answer changes and whether it is plausible. Play every doubtful rule that a leading plan depends on both ways. At each end, compare the best plans again and let each adjust its settings, because the old winner may only be tuned to the old value.

### B6. Little contact can mean weak contact physics (lines 355-356, 443)
**Evidence.** 2024 had only about 0.25 s of opponent contact per match, which probably understates blocking (R24). The guide would read a low number as good driving. `contact-check.mjs` also recognises defenders by action name (`defen|guard|mark|screen|chok|block`), so a new game with other names is misread.

**Add to line 356:**
> First prove that contact matters: a robot parked in a narrow passage must delay one that needs it, and two robots must not pass through each other. Give defensive actions names the check recognises.

## C. Contradictions and gaps in the method

| # | Lines | Problem | Proposed text |
| --- | --- | --- | --- |
| C1 | 8, 120-121 | "Each part uses the one before it", but section 3 needs numbers from section 4. *Reading* | Line 8: "Each part uses the one before it, except that sections 3 and 4 are done together: rough numbers, paper sums, then better numbers." |
| C2 | 124-125 | The formula is ambiguous. It can multiply the opponent's gain by *your* success chance. *Reading* | "**Expected value:** success chance x (points + what it unlocks − what the opponent then gains) + miss chance x (value of where the piece lands, for you minus for them). Divide by total time." |
| C3 | 278-279 | Points per second right now undervalues preparation. In 2024 a bonus piece earned 1 point and an ordinary one 2 (R24) | Add: "Count points a preparation makes possible later, up to a stated time, only while the rest of that plan is still possible." |
| C4 | 196, 198-199 | Human players get the upper value, which can decide a strategy before testing. *Reading* | "Give playoff human players a value between middle and high. If the best strategy changes between middle and high, report both." |
| C5 | 346 | "One that never runs is a fault" is wrong for a fallback. The 2024 hold counter read zero because it was never logged (R24) | "One that never runs is a fault, unless its trigger never occurred. Force the trigger once to prove that the job and its counter work." |
| C6 | 92 | Lists how to undo an action, but not recovery. This was the clearest DunkTank weakness (RD) | Add: "Then list how the victim recovers, how long that takes, and when it is too late." |
| C7 | 90, 96 | No row for doing two things at once. In 2026 manual spent 108 robot-seconds collecting and firing together. The learned policy spent none (R26) | Add to 96: "Also list which actions can overlap, such as collecting while driving or releasing." |
| C8 | 300-302 | A policy cannot time what it cannot see. DunkTank attacks needed two loads, but robots saw only their own (RD) | Add a column: "**Can be seen:** the policy or plan observes every condition that decides when to start and stop, including the alliance's combined load. Use only what a drive team could know." |
| C9 | 313-314 | A missing `alliancePlans` is ignored silently, and the guide only warns. *Reading* | Add to 374: "that plan tests are counted," |
| C10 | 230, 241-243 | The example and the closing claim ("the first alliance to fill a target has won it") describe one game's answer in a general guide. *Reading* | See D for a neutral version |

## D. Bloat
Section 4 is the longest, at about 1,600 words. `FIELD-TESTS.md` takes about 730 of them. The cuts below save roughly 700 to 900 words by my estimate, about the size of the additions above.

| Lines | Cut |
| --- | --- |
| 204-208 | Merge into two sentences. "As important as the simulator" and the timing are repeated at 17 and 440 |
| 212-220 | Keep the bold questions and shorten the explanations to one clause each |
| 227-234 | Replace the six-row table with one sentence: "Each test gives the question, the decision it changes, materials, steps with repeats and what counts as success, a table to fill in, and the low, used and high value with the flip point." This also removes the game-like example |
| 241-243 | Replace with: "**A target may get harder as it fills.** Model success against fill level, and whether late pieces fall off or push others out. If this is unknown, put it on the test list." |
| 310-314 | Keep one sentence that points to `training-games.js`, plus the `alliancePlans` warning. The field list there is fuller |
| 387-411 | Move the start and resume commands to a script or a separate training page. They are the same for every game |
| 360-365 | Keep, but title it "Past seasons, for comparison only". Leave out the row that has no counterpart in the new game |
| 435-447 | Merge the action, habit and AUTO lines with checks E and F, or say "copy the result of each check" |
| 160-161, 291-292, 198 | Repair broken and overlong lines (up to 236 characters) |

## E. Missing tests
Add these to section 5 or 8. Each is small and would have caught a fault seen in the studies.

| Test | Pass mark | Fault it would catch |
| --- | --- | --- |
| **Counters agree with an event log.** Include a piece picked up and released in one time step | Every pickup, release, score and miss is counted once. Each action, waiting included, raises its own counter when forced | 51% of manual's passes while closed were missed by the first probe (COR). Holding was never logged (R24) |
| **Starts against completions** for every job | Jobs that rarely finish are explained or fixed | 24.9 attack starts for 2.2 completions per match (RD) |
| **A state that must last until the end** survives repeated decisions | A robot that has reached it stays unless the plan releases it | A robot scored an endgame bonus and then dropped, because it had to choose to stay every 0.5 s (R24) |
| **Prepare, wait, release** around a target that opens and closes | A forced plan stores, waits and unloads. Report the stock at opening and the points from it | Learned play stocked less than manual: 104 against 154 (COR) |
| **Combined action** that needs two or more robots | It starts only when the combined load or readiness is enough, and stops cleanly when a partner fails | Attack loads were not pooled (RD) |
| **Recovery** after each successful opposing action | A forced plan repairs the damage if time allows, and otherwise changes to the next best use of time | 2 stack points after a late attack (RD) |
| **Slower decisions and small errors** | The order of the top plans is compared with a realistic reaction delay | 2026 drivers were perfect and decided again every second (R26) |

## F. Keep as it is
- Journey tables and "if you are unsure, build it" (79-88, 111). The studies confirm that search cannot choose a missing action.
- "First watch how well it is carried out" (341-342). DunkTank's weak attack was an execution problem.
- "Give no action a made-up reward" (279) and "give no plan a bonus" (384).
- "A gain that got a change accepted is biased upward" (422).
- Low, middle and high values with flip points (126, 198, 234).

## Suggested order
1. A1 to A5, because they can remove a winning strategy without any warning.
2. B1 to B5, because they decide what may be claimed.
3. The counter, lasting-state and prepare-wait-release tests from E.
4. A6 to A9, B6, C and the remaining tests.
5. The cuts in D, in the same edit, so the guide does not grow.

**Not checked:** the raw JSON, the engines, any replay, and whether the proposed text improves a new blind run. A real test needs a game that has not informed this guide.
