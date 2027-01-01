# Crescendo Test 2: teach an amp coach to pass

**Status: finished 2027-01-01. The teaching schedule did not help. Ordinary practice found passing unaided in 1 of 4 runs, and 2 of 4 runs that began with a passing nudge kept it.** (Corrected: this said "by itself in 3 of 8 runs".)

The plan was amended before any full run, after an independent review. The review found that stage one had no passing to learn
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

## Result
Panel 973000-973399 was played once, after all twelve runs were finished. Margins with 95% intervals over the 400 fixtures.

| Pair | T against C | T against N | N against C |
| --- | ---: | ---: | ---: |
| 61 | -0.2 ± 0.7 | -0.5 ± 0.7 | +0.1 ± 0.6 |
| 62 | +1.0 ± 0.6 | -7.2 ± 0.7 | +9.8 ± 0.7 |
| 63 | **-24.6 ± 1.0** | -20.8 ± 0.9 | -9.6 ± 0.9 |
| 64 | +0.6 ± 0.7 | +0.7 ± 0.6 | +0.2 ± 0.6 |
| Mean over pairs | -5.8 ± 20.0 | -6.9 ± 15.7 | +0.1 ± 12.6 |

| Coach | Against `cycle` | Against its source | Against itself without passes | Passes, completed relays, stolen |
| --- | ---: | ---: | ---: | --- |
| C63 | **+42.8 ± 0.9** | +24.5 ± 1.1 | +18.2 ± 1.0 | 68.6, 63.8, 2.9 |
| N63 | +33.9 ± 0.9 | +20.9 ± 0.9 | +14.7 ± 0.8 | 38.9, 33.1, 4.1 |
| N62 | +27.4 ± 0.7 | +9.5 ± 0.7 | +3.9 ± 0.6 | 6.6, 5.7, 0.6 |
| The other nine, range | +18.5 to +20.3 | -0.5 to +1.9 | -0.2 to 0 | none |

- **The passing-only stage did not teach passing.** None of the four T coaches passes. With everything else fixed, no teammate learns to
  collect the pass, so the stage unlearns it. The mean over pairs is not settled, because a single run decides it.
- **Passing was discovered unaided** in one of four C runs. Two of four N runs, which began with a passing nudge, also pass. Each of the three beats every coach that
  does not pass. The average of a few runs says little here. What matters is how often a run finds passing.
- C63 improved in steps: +18 against `cycle` after 20,000 calls, +32 after 35,000 and +39 after 40,000, then flat.
  N63 and N62 were still rising at the end.
- In C63 the slow or feeding robot throws from the source to midfield. A second robot throws on into the wing. The third shoots or uses
  the amp. It is a chain and not juggling.
- Amplified speaker notes per match: 21.2 for C63, 19.7 for N63, 16.7 for N62 and about 15.6 for the rest. S5 and T7 score 1.5 to 2.6 amp notes.

## Is it believable?
Development fixtures 648500-648999, `simulation-results/studies/dev/passers/`. C63 and N63 against C61, a coach of the same source that never passes.

| Physics | C63 | N63 |
| --- | ---: | ---: |
| Normal | +17.9 ± 2.5 | +17.8 ± 2.9 |
| Roll and bounce 0.5 m | +15.1 ± 2.8 | +14.3 ± 2.6 |
| Scatter doubled | +12.0 ± 2.4 | +10.5 ± 2.3 |
| Defender and traffic, centre | +20.4 ± 2.6 | +16.8 ± 2.3 |
| Defender, traffic, roll and bounce | +12.3 ± 2.7 | +10.0 ± 2.8 |
| **One more second for every pass** | **-4.1 ± 2.2** | **0.0 ± 2.1** |
| Two more seconds | -24.8 ± 1.9 | -12.3 ± 1.7 |

**The gain depends on tempo and little else.** The feeder gets and throws a note about every 2.7 s, 40 per match. The most long passes counted for
a real alliance in 250 alliance-matches is 28. With one more second for each pass the hand-made feeding plan throws 29 and its gain over the same coach without it falls from
+11.9 to +2.7. So neither +42.8 nor the earlier feeding gains should be read as what a real alliance would get.

Simulated cyclers are also too fast: C61 scores 33 TELEOP notes against 20 to 29 for real alliances. [Test 3](crescendo-3-defender.md) therefore
has a setting in which both run at a real pace.

## Artifacts
`simulation-results/studies/crescendo-2-amp-pass/`: `panel-973000.json` (SHA-256 `8c431afcc71d8f77a4257564bbda31a773995fe6b50a51135e1ad1f6b54138d8`),
`tables.txt`, `coaches.sha256`, `score.py`, all journals. One match of C63 event by event: `../dev/passers/c63-trace.txt`.
