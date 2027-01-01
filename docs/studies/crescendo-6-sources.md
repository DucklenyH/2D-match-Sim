# Crescendo 6: does continuing work from other source coaches?

**Status: finished 2027-01-01. Continuing helps, but by 3, 19 and 7 points, so the starting coach matters a lot. Joint training beat independent training from all three sources.**

Protocol fixed 2027-01-01, before any run.

**Why.** Every continued coach so far started from one source, independent s21, which was picked after seeing its score. So we cannot say that continuing works in general.

**Questions.** (1) How much does another 60,000 calls add to each of three other coaches? (2) Is joint better than independent there?

| | Source | Against `cycle`, 60 development fixtures (644000) | Seed |
| --- | --- | ---: | ---: |
| | independent es/s11 | -3.0 ± 2.0 | 111 |
| | independent es/s12 | -3.0 ± 2.0 | 112 |
| | independent es/s13 | +2.4 ± 1.7 | 113 |
| for comparison | independent s21, the old source | +11.9 ± 1.4 | |

These are all the older amp-using coaches. None was left out. Each is continued twice with the same seed, normal physics, official margin only:

```
trial coach learn joint       J 111 60000 +from=sources/es11.coach.json +crowd=pair
trial coach learn independent I 111 60000 +from=sources/es11.coach.json
```

Linux, program and folder of the [practice study](practice-opponents.md), after its runs. 360,000 calls.

**Evaluation.** Panel 994000-994399, 400 colour-swapped fixtures, once, after all six runs.
- Primary 1: each continued coach against its own source. Primary 2: J against I of the same source. Three values each, with a paired t interval that will be wide.
- Every coach and source against `cycle`, and every J against s41, s42, s51 and s52: does a weaker start still end below the old source's family?
- Amp notes and passes per match.
- With Test 1, which has the same comparison from s21, this gives four sources. No average over unlike sources is claimed as a general law.

## Result
Panel 994000-994399, played once after all six runs. t interval over only three sources.

| | es11 | es12 | es13 | Over sources |
| --- | ---: | ---: | ---: | ---: |
| **Primary 1: J against its source** | +3.3 ± 0.6 | +18.6 ± 0.9 | +7.1 ± 0.7 | +9.6 ± 19.8 |
| **Primary 1: I against its source** | +0.1 ± 0.6 | +7.2 ± 0.8 | +0.4 ± 0.7 | +2.6 ± 10.0 |
| **Primary 2: J against I** | +3.6 ± 0.6 | +8.8 ± 0.7 | +6.3 ± 0.7 | +6.2 ± 6.5 |
| Source against `cycle` | -3.5 ± 0.7 | +0.4 ± 0.9 | +2.2 ± 0.7 | |
| I against `cycle` | -3.2 ± 0.7 | +6.4 ± 0.7 | +2.3 ± 0.7 | |
| J against `cycle` | -3.2 ± 0.7 | +15.1 ± 0.6 | +8.9 ± 0.7 | |
| J against s41, s42, s51, s52 | -16 to -18 | 0 to +2 | -6 to -9 | |

- **Joint wins in all three**, by 4 to 9 points. Over three sources the interval just includes 0 (-0.3 to 12.7). With [Test 1](crescendo-1-followup.md), where joint won 12 of 12 from the old source, the direction is the same from four sources.
- **Continued independent training did nothing for two of the three sources.**
- **A weak start mostly stays weak.** es11 is still 16 points behind the old family after 60,000 calls. es12 caught up with it. So continue several different starts, not one start with several seeds.
- es11 and both coaches made from it score 7.6 amp notes per match and 7 amplified ones, the others 12 to 14. Using the amp less is what goes with the weak result.
- Nobody passes.

Files: `simulation-results/studies/crescendo-6-sources/`: `tables.txt` (SHA-256 `07200329675f3573...`), `sources-normal.json` (`565353b8d8b2e8d6...`), `inputs.sha256`, `score.py`.
