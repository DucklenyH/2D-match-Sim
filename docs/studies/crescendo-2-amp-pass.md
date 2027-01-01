# Crescendo Test 2: teach an amp coach to pass

**Status: amended 2027-01-01 after an independent review, before any full run.** The review found that stage one had no passing to learn
from: the sources and 32 random trial policies never threw a pass. The arms below replace the first plan.
The nudge, commands and frozen program were added at 00:45, again before any full run.

## Question
Starting from a joint coach that already uses the amp, does a stage that trains only the passing weights beat the same number of
extra ordinary calls?

## Arms
`TRIAL_ALL_AMP=1`, all other physics normal, in training and evaluation. S5 and T7 then get an assumed amp (1.4 s, 88%).

| Arm | Start | First 20,000 calls | Last 40,000 calls |
| --- | --- | --- | --- |
| **T** teaching | source plus nudge | only passing weights | everything free |
| **N** nudge only | source plus the same nudge | everything free | everything free |
| **C** control | source | 60,000 in one run, everything free | |

| Pair | Source | Seed of stage one, and of C | Seed of stage two |
| --- | --- | --- | --- |
| 61 | warm/joint s41 | 61 | 1061 |
| 62 | warm/joint s42 | 62 | 1062 |
| 63 | warm/joint s41 | 63 | 1063 |
| 64 | warm/joint s42 | 64 | 1064 |

- **The nudge** raises the starting value of passing just enough that trial policies throw passes. It is the smallest one for which at
  least 60% of 32 trial policies throw at least one pass per match, and the nudged coach loses no more than 6 points to its source.
  The rule was fixed before the grid was played. It is saved in every file.
- T against C answers the question: does the whole teaching schedule beat the same number of ordinary calls?
- T against N shows what the restricted stage adds. Both have the same start, restart and seeds.
- N and T restart their momentum and opponent pool after stage one and C does not. N against C carries that difference.
- The sources trained with seeds 41 and 42. Those seeds would replay their own fixtures, so new ones are used. Stage two has its own
  seed for the same reason.
- Only the official margin is rewarded. All pairs are run whatever the first ones show.

## Evaluation
Panel 973000-973399, 400 colour-swapped fixtures, opened once after all twelve runs are finished.

- Primary: T against C, same pair, direct play. The four values, the mean, and the mean per source.
- The four pairs come from two sources, so they are not four independent cases. The Student t interval (3 degrees of freedom) is given
  with that warning. Every T is also played against every C from the same source.
- T against N in the same way.
- Secondary: each against `cycle`, and each against its source.
- Behaviour per match and side: passes by landing spot, completed relays, stolen passes, amp notes by robot, amplified speaker notes.
- What passing is worth: every coach against itself with passes blocked (`FILE.coach.json!nopass`), same panel.
  "Passing was learned and helps" needs more completed relays than C and a positive interval here. A count alone is not enough, because
  a completed relay is only a pickup by a teammate, and robots can juggle notes at home.
- Watch one recorded match per pair before accepting a margin.

## What would count
- Interval above zero: the two-stage schedule helps from these two sources.
- Interval includes zero: not settled. Report the width. Four pairs detect roughly 3 points or more.

## The chosen nudge
`pass 5, far 3`, added to the value of any pass and to that of a pass thrown from the far half. Development fixtures 610000-619999.

- At least one pass per match in 100% of the trial policies around s41 and 81% around s42. It costs 0.6 and 1.0 points.
- The grid was widened once: the `far` and `pass 7-8` cells were added before the last s42 cell of the first grid was in. That cell
  (relay 4, catch 1, pass 6) then also met the rule. "Smallest" is the smallest sum, ties by the better worst margin.
- **Warning from the 2,000-call pilots (seeds 91, 92):** passes fell from 5.6 to 2.8 and from 2.4 to 2.0 per match, and blocking them
  changed the margin by -0.6 +- 1.5 and +0.5 +- 1.4. Stage one may unlearn passing. That would be a result, not a fault.

## Commands
Program: `trial` from commit `849bf84`, SHA-256 `2900a8baea404630ba69bf0e616bf3f95a2486173b68832ba6eb49836ae93316`, in `simulation-results/studies/crescendo-2-amp-pass/`.
`run_queue.py` there runs everything with `TRIAL_ALL_AMP=1` and no other `TRIAL_` variable, and resumes when started again. For pair 61:

```
S=sources/s41.coach.json
T  trial coach learn joint T1 61 20000 +from=$S +physics=changed +pass=5 +far=3 +train=passing
   trial coach learn joint T2 1061 40000 +from=T1/s61.coach.json
N  trial coach learn joint N1 61 20000 +from=$S +physics=changed +pass=5 +far=3
   trial coach learn joint N2 1061 40000 +from=N1/s61.coach.json
C  trial coach learn joint C 61 60000 +from=$S +physics=changed
   trial coach report OUT.json 973000 400 A:B ...
```
