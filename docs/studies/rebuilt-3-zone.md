# Rebuilt 3: a robot that holds the rival zone

**Status: fixed 2027-01-01 before any training. Reviewed twice. The reviewer approved the training and asked for the cautious contact rule, used below.**

**Why.** In 22 of 32 Einstein alliance scores one robot spent at least 85 TELEOP seconds in the rival alliance zone. Our coaches had no such job: their
marking job follows one robot over the field. Sources:
`simulation-results/studies/dev/einstein-2026/` and `simulation-results/studies/dev/zone-defense/report.md`.

**What the review found.** The guard froze at the edge of the zone, because the router took the edge for a passage. The earlier "+3 to +4 points" came from
that fault. With the fix, and no training, each coach against itself (60 development fixtures from 642000, trench fix on, outputs in `dev/zone-fix/`):

| The weakest scorer holds the rival zone | 31 | 32 | 33 | 34 | 35 | Mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| While the rival hub is lit | +46 | +50 | +41 | +38 | +18 | **+38.5** |
| All TELEOP | +29 | +32 | +30 | +37 | +11 | +27.6 |
| Rival hub lit and own hub dark | +25 | +32 | +30 | +27 | +4 | +23.3 |
| While lit, but a strong scorer does it | -48 to -50 | -45 to -46 | -35 to -42 | -45 | -50 to -51 | -46 |

Each value is ± 8 to 13. Fuel falls on both sides, from about 850 to 750, closer to Einstein's 620.

**Is that believable?** The second review (`dev/zone-fix/blocking.md`) says partly. In the simulator a rival always gave way to the robot that marks it, and the simulated holder is near a
rival twice as often as real ones (60% against 28% of lit time). With equal right of way the gain falls by half, and if rivals simply push through, it turns into a loss. So
**all arms train with equal right of way** (`TRIAL26_EQUAL_WAY=1`), and the panel is played with both rules. Untrained with equal right of way, 60 development fixtures from 643000 (`dev/equal-way/`):

| The weakest scorer holds the rival zone | 31 | 32 | 33 | 34 | 35 | Mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| While the rival hub is lit | +17 | +23 | +21 | +24 | +21 | **+21.1** |
| All TELEOP | +9 | +18 | +17 | +22 | +9 | +14.9 |
| Rival hub lit and own hub dark | +7 | +27 | +14 | +16 | +12 | +15.2 |
| Start weights `-3/2/8/8` of arm Z | +9 | +16 | +12 | -8 | +2 | +6.2 |

**Question.** Does a finished coach gain more from practice with this job than from the same practice without it?

## Arms
Both continue a finished joint coach (seeds 31-35) with 60,000 more calls. The trench fix and equal right of way are on everywhere.

| Arm | Job | Start |
| --- | --- | --- |
| Z | offered, two policy rows of its own | `-3/2/8/8`: picks the job when its own hub is dark, sooner for a slow shooter. Best mean of ten starts tried where rivals give way |
| C | not offered | the old coach. `+paired` uses the random numbers of Z, so both meet the same opponents |

Training seeds 131-135 continue coaches 31-35. Five pairs, 600,000 calls. Only reward: official margin.

Program: commit `7eb21aa`, Windows, SHA-256 `e0bc92ef806062b3c299222b5975c95cca152551ed3459fd6d1839d9a8c4fad7`. Queue: `simulation-results/studies/rebuilt-3-zone/run_queue.py`,
four runs at a time with 4 threads each, after Crescendo Test 2.

```
TRIAL26_TRENCH_FIX=1 TRIAL26_EQUAL_WAY=1 TRIAL26_ZONE_JOB=1 trial-frozen coach es Z 1KK 60000 +from=sources/coach-sKK.json +zone-start=-3/2/8/8
TRIAL26_TRENCH_FIX=1 TRIAL26_EQUAL_WAY=1                    trial-frozen coach es C 1KK 60000 +from=sources/coach-sKK.json +paired
```

## Evaluation
Panel 991000-991399, 400 colour-swapped fixtures, once, after all ten runs, with equal right of way and again with rivals giving way. A coach without the rows is never offered the job.

- **Primary:** Z against C of the same pair, direct. Mean over five pairs with a paired t interval, and every pair with its own fixture interval.
- **Second primary:** Z against `zone=-3/2/8/8=` laid over C, which is C with the untrained start. Learning is claimed only if this interval is above 0.
- **Third:** Z against C with the best handwritten rule, `climber=z2,o1=`. It shows whether training reaches what the rule already gives.
- **Supporting:** Z and C each against coach 35, against `manual`, and against the old coach of the pair with the rule on.
- **Behaviour:** seconds in the rival zone, seconds in which a rival wants to drive and is blocked, fuel and fouls for both sides. Watch at least three matches, one of them a loss.
- **Reading.** Claims are made with equal right of way. The other rule shows how much depends on it. A claim needs an interval above 0. Otherwise it is "not settled", with the interval. Coaches differ by 10 to 12 points (SD), so the half width is
  about 13 points. A true gain of 10 would be found in about 4 of 10 such studies, 20 in 9 of 10.
- **Limits.** C never practises against a zone holder, so a part of any gain may be that C is unprepared. The defender's pins and contact are the simulator's own model. Fuel is already 30% above Einstein, and the trench fix raises it.
