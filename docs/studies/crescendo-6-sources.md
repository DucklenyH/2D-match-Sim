# Crescendo 6: does continuing work from other source coaches?

**Status: protocol fixed 2027-01-01, before any run.**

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
