# Rebuilt 3: a robot that holds the rival zone

**Status: draft 2027-01-01, in review. Nothing trained.**

**Why.** In 22 of 32 Einstein alliance scores one robot spent at least 85 TELEOP seconds in the rival alliance zone. Our coaches had no such job: their
marking job follows one robot over the field. A handwritten timed version is worth +3 to +4 points untrained. Sources:
`simulation-results/studies/dev/einstein-2026/` and `simulation-results/studies/dev/zone-defense/report.md`.

**Question.** Does a finished coach gain more from practice with this job than from the same practice without it?

## Arms
Both continue a finished joint coach (seeds 31-35) with 60,000 more calls. The trench fix is on everywhere.

| Arm | Job | Start |
| --- | --- | --- |
| Z | offered, two policy rows of its own | `-6/2/8/8`: picks the job when the rival hub is lit and its own is dark, sooner for a slow shooter |
| C | not offered | the old coach. `+paired` uses the random numbers of Z, so both meet the same opponents |

Training seeds 131-135 continue coaches 31-35. Five pairs, 600,000 calls. Only reward: official margin.

Program: commit `bbb70d7`, Windows, SHA-256 `b22079449d6976cdb0172da94bd334a41e69bde7ab8e5e4084b3bbe2f7c2d699`. Queue: `simulation-results/studies/rebuilt-3-zone/run_queue.py`,
four runs at a time with 4 threads each, after Crescendo Test 2.

```
TRIAL26_TRENCH_FIX=1 TRIAL26_ZONE_JOB=1 trial-frozen coach es Z 1KK 60000 +from=sources/coach-sKK.json +zone-start=-6/2/8/8
TRIAL26_TRENCH_FIX=1                    trial-frozen coach es C 1KK 60000 +from=sources/coach-sKK.json +paired
```

## Evaluation
Panel 991000-991399, 400 colour-swapped fixtures, once, after all ten runs. Both settings on. A coach without the rows is never offered the job.

- **Primary:** Z against C of the same pair, direct. Mean over five pairs with a paired t interval, and every pair with its own fixture interval.
- **Second primary:** Z against C with the handwritten timed rule (`climber=z2,o2=`). If Z beats C and not this, the rule explains the gain and learning does not.
- **Supporting:** Z and C each against coach 35, against `manual`, and against the old coach of the pair with the rule on.
- **Behaviour:** seconds in the rival zone, fuel and fouls for both sides. Watch at least three matches, one of them a loss.
- **Reading.** A gain is claimed if the primary interval is above 0. Otherwise the result is "not settled", with the interval. Coaches differed by about 9 points in the
  handwritten test, so five pairs can settle only a gain of roughly 10 points or more.
- **Limits.** The defender's pins and contact are the simulator's own model. Fuel is already 30% above Einstein, and the trench fix raises it.
