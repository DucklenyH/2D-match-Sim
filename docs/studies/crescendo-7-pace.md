# Crescendo Test 7: training to pass at a real pace

**Status: planned 2027-01-01, queued on Windows behind the Rebuilt queue.** Written before any full run.

## Why
[Test 2](crescendo-2-amp-pass.md) found very strong passing coaches, but at a pace no real alliance has shown. Their gain disappears with one more second per
pass. Here coaches train in the "matched" setting of [Test 3](crescendo-3-defender.md): cyclers and passers both run at a pace seen in real matches.

## Questions
1. Does a coach that passes still do so after practice at a real pace, and is that worth anything?
2. Does a small push towards passing at the start, with everything free to learn, make ordinary practice find passing?

## Arms
`TRIAL_ALL_AMP=1 TRIAL_PRESSURE=centre TRIAL_SPEED=0.7 TRIAL_THROW=1`, joint coach, 40,000 calls, seeds 81 to 84 for each arm.

| Arm | Start | Extra |
| --- | --- | --- |
| **P** | C63, which passes | |
| **K** control | C61, which never passes | |
| **D** | C61 | `+pass=5 +far=3`, the nudge of Test 2. It costs 0.5 ± 0.7 points and gives 0.2 passes per match |

C61 and C63 have the same source, settings and practice, and differ only in their training seed.

## Evaluation
Panel 995000-995399 in matched physics, 400 colour-swapped fixtures, once after all twelve runs. A second table on the same fixtures with normal physics.

- Primary 1: P against K, same seed, direct play. Four values, mean and Student t interval with 3 degrees of freedom. All four P start from one coach, so
  this speaks for that coach and not for passers in general.
- Primary 2: D against K in the same way, and the number of D and K coaches that pass: at least 3 completed relays per match, and ahead of itself with passes blocked.
- Against `cycle`, `dedicated`, the start coach and the feeding plan on K.
- TELEOP notes and passes per match next to real counts: 20 to 29 notes and at most 28 long passes. In P both hops of the chain count as passes, so its first hop from
  the source is the number to compare.

## Commands
Program SHA-256 `54b7c8e9e964c6a6...`, built from commit `4dd9455`. With the pass time off it gives the same results as the Test 2 program.
`simulation-results/studies/crescendo-7-pace/run_queue.py` runs everything and resumes when started again:

```
trial coach learn joint P 81 40000 +from=sources/C63.coach.json +physics=changed
trial coach learn joint K 81 40000 +from=sources/C61.coach.json +physics=changed
trial coach learn joint D 81 40000 +from=sources/C61.coach.json +physics=changed +pass=5 +far=3
```
