# Crescendo Test 2: teach an amp coach to pass

**Status: protocol fixed 2026-12-31, before any run.** Amended the same day, still before any run: the 2-relay threshold was
replaced by the blocked-pass comparison. Waits for the trainer patch to pass its tests and a review.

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
- What passing is worth: every coach against itself with passes blocked (`FILE.coach.json!nopass`), same panel.
  "Passing was learned and helps" needs both completed relays and a positive interval here. A count alone is not enough, because
  a completed relay is only a pickup by a teammate, and robots can juggle notes at home.
- Watch one recorded match per pair before accepting a margin.

## What would count
- Interval above zero: the two-stage schedule helps from these two sources.
- Interval includes zero: not settled. Report the width. Four pairs detect roughly 3 points or more.

## Commands
From `rust/seasons/2024`, with `TRIAL_ALL_AMP=1` and no other `TRIAL_` variable set:

```
trial coach learn joint RUN/stage1 61 20000 +from=policies/warm/joint/s41.coach.json +train=passing
trial coach learn joint RUN/stage2 1061 40000 +from=RUN/stage1/s61.coach.json
trial coach learn joint RUN/control 61 60000 +from=policies/warm/joint/s41.coach.json
trial coach report OUT.json 973000 400 A:B ...
```
