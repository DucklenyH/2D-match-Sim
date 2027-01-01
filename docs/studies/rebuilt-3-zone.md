# Rebuilt 3: a robot that holds the rival zone

**Status: finished 2027-01-01. Coaches that practise holding the rival zone beat coaches with equal practice without it, in five of five pairs: +16.2 ± 7.1.**

**Protocol fixed 2027-01-01 before any training. Reviewed twice. The reviewer approved the training and asked for the cautious contact rule, used below.**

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

## Result
Panel 991000-991399, played once. Fixture intervals for each pair, paired t interval over the five pairs. Equal right of way:

| | 131 | 132 | 133 | 134 | 135 | Over pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Primary: Z against C** | +12.7 ± 3.3 | +14.1 ± 3.2 | +20.2 ± 3.5 | +24.1 ± 3.2 | +10.1 ± 3.7 | **+16.2 ± 7.1** |
| **Second: Z against C with the untrained start** | +9.8 ± 3.4 | +11.0 ± 3.4 | +18.3 ± 3.5 | +14.5 ± 3.1 | +14.8 ± 3.9 | **+13.7 ± 4.2** |
| **Third: Z against C with the handwritten rule** | +6.1 ± 3.9 | +7.6 ± 3.9 | -0.7 ± 4.1 | +7.9 ± 3.8 | +11.6 ± 4.1 | **+6.5 ± 5.6** |
| Z minus C, against the old coach with the rule | +25.3 ± 5.8 | +23.6 ± 5.1 | +26.2 ± 5.6 | +26.0 ± 5.8 | +13.0 ± 5.6 | +22.8 ± 6.9 |
| Z minus C, against coach 35 | +23.0 ± 5.0 | +13.6 ± 4.7 | +25.8 ± 4.9 | +30.2 ± 4.6 | +16.4 ± 5.0 | +21.8 ± 8.5 |
| Z minus C, against `manual` | +5.4 ± 5.2 | +2.1 ± 4.9 | +8.8 ± 5.1 | +10.9 ± 4.5 | -10.5 ± 5.1 | +3.3 ± 10.5 |
| Z against `manual` | +142.6 | +128.3 | +131.4 | +138.3 | +75.0 | +123.1 ± 34.1 |

| Rivals give way to the holder | Over pairs |
| --- | ---: |
| Z against C | +25.0 ± 10.1 |
| Z against C with the untrained start | +16.5 ± 9.0 |
| Z against C with the handwritten rule | -3.2 ± 4.6 |

**All three planned claims hold with equal right of way.** The job helps, practice improves it, and the trained coach is a little better than the handwritten rule on the same coach.
If rivals give way, training and rule are equal.

- **Behaviour:** one robot holds the rival zone for 44 to 49 s per match, mostly in the two long spells in which the rival hub is lit. Fuel passed falls by 40 to 70.
- **The job mainly helps against strong scorers.** Against `manual`, which scores little, it is not settled, and pair 135 loses 10.
- **At a real scoring pace** (development, 40 fixtures, scores near 630 instead of 800; no new training) Z against C is +13.7 ± 7.7 with hit chance -0.2, and +10.2 ± 16.3 with speed 0.7 and hit
  chance -0.15. Against C with the rule the difference is not settled there.
- **Three matches were recorded**, one typical win and two of the worst losses (-76 and -60 as pair margins; one side of each pair was recorded). The holder leaves as soon as the rival hub goes dark, nobody
  stands longer than 1.7 s, and there are no fouls. The losses build up in the periods when the rival hub is lit: the holder does not stop a strong alliance there.

**How far to trust it**
- At Einstein, 22 of 32 alliance scores had a robot in the rival zone for at least 85 TELEOP seconds. Ours stays about half as long. The best plan of real teams and that of the trained coach point the same way.
- In the three recorded matches a rival is within 1.5 m of the holder for 66% to 79% of the time. In real matches it was 28%. So our holder fights more closely than real ones, and contact is the
  simulator's own model. If real scorers push straight through, the untrained job was a loss. **Match video has to settle this.**
- C never met a zone holder in practice. But coaches that did practise against holders lose to Z just as clearly, by 14.1 ± 8.3
  (development, [practice study](practice-opponents.md)). So surprise is not the explanation.

Files: `simulation-results/studies/rebuilt-3-zone/`: `tables-zone.txt` (SHA-256 `efd3ed2eab8519df...`), `panel-zone/` with `panel-zone.sha256`, `inputs.sha256`, `score.py`, `replays/`. Real pace: `../dev/rebuilt-pace/zone.py`.
