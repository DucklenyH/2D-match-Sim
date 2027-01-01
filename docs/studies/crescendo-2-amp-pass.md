# Crescendo Test 2: teach an amp coach to pass

**Status: protocol fixed 2026-12-31, before any run.** Waits for the trainer patch to pass its tests and a review.

## Question
Starting from a joint coach that already uses the amp, does a stage that trains only the passing weights beat the same number of
extra ordinary calls?

## Arms
`TRIAL_ALL_AMP=1`, all other physics normal, in training and evaluation. S5 and T7 then get an assumed amp (1.4 s, 88%).

| Pair | Source | Teaching arm | Control arm |
| --- | --- | --- | --- |
| 61 | warm/joint s41 | 20,000 passing-only, seed 61, then 40,000 free, seed 1061 | 60,000 free, seed 61 |
| 62 | warm/joint s42 | 62, then 1062 | 62 |
| 63 | warm/joint s41 | 63, then 1063 | 63 |
| 64 | warm/joint s42 | 64, then 1064 | 64 |

- The sources trained with seeds 41 and 42. Those seeds would replay the sources' own fixtures, so new ones are used.
- Stage two has its own seed. The same one would repeat the fixtures and trial changes of stage one.
- Search settings are the trainer defaults. Only the official margin is rewarded. No bonus for passing.
- All four pairs are run whatever the first two show. There is no early stop on results.
- Known difference besides teaching: the teaching arm restarts its momentum and its pool of past opponents after stage one.
  If teaching wins, a 20,000 + 40,000 control with everything free is needed before crediting the passing stage.

## Evaluation
Panel 973000-973399, 400 colour-swapped fixtures, opened once after all eight runs are finished.

- Primary: teaching against control, same pair, direct play. Mean over the four pairs with a Student t interval (3 degrees of freedom).
- Secondary: each against `cycle`, and each against its source.
- Behaviour per match and side: passes by landing spot, completed relays, stolen passes, amp notes by robot, amplified speaker notes.
- "Passing was learned" means at least 2 completed relays per match. Blocking passes (`!act` or a zeroed pass row) then measures its worth.
- Watch one recorded match per pair before accepting a margin.

## What would count
- Interval above zero: the two-stage schedule helps from these two sources.
- Interval includes zero: not settled. Report the width. Four pairs detect roughly 3 points or more.
