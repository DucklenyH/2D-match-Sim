# Rebuilt 1: confirm seed 31 on fresh fixtures

**Status: finished 2026-12-31.** The protocol below was committed in `55e13ab` before the panel was opened.

**Question.** Seed 31 was picked as the best of five after seeing scores on 965300-965699. How strong is it on new fixtures?

- Coach: `rust/seasons/2026/policies/turret-joint/train/coach-s31.json`, submitted champion. Seeds 32-35 are played too, so the choice can be checked.
- Opponents: `manual`, and old coaches 11, 12 and 13. Direct play of 31 against 32, 33, 34 and 35.
- Panel 976000-976399, 400 colour-swapped fixtures, once. Default physics.
- Primary: margin of seed 31 against `manual` with its 95% interval over fixtures. Confirmed if the lower end is above +100;
  otherwise report the new value as the estimate. Old value: +115.0 ± 4.0.
- Is seed 31 the best of the five? Report the rank and the paired differences. Old lead over seed 32: 5.9 points.
- This measures one trained coach. It says nothing about how often training gives such a coach.

## Result

**Confirmed: +119.5 ± 3.9 against handwritten** (lower end +115.6). The old panel gave +115.0 ± 4.0. Intervals cover fixtures only.

| Seed | Against handwritten | Seed 31 minus this seed, same fixtures | Seed 31 against it, direct | Passes | Defense, robot-seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| 31 | +119.5 ± 3.9 | | | 354 | 0.2 |
| 32 | +106.4 ± 3.9 | +13.1 ± 5.3 | +2.2 ± 3.6 | 318 | 0 |
| 33 | +106.2 ± 4.2 | +13.4 ± 5.4 | −2.3 ± 3.9 | 330 | 0 |
| 34 | +95.8 ± 3.8 | +23.8 ± 5.2 | +21.2 ± 3.8 | 325 | 0 |
| 35 | +64.6 ± 4.1 | +54.9 ± 5.5 | +25.4 ± 4.0 | 0 | 97 |

Against old coaches 11, 12 and 13: +62.0 ± 3.9, +48.9 ± 4.1, +32.2 ± 3.9.

- Seed 31 is the best of the five against handwritten. In direct play it is level with seeds 32 and 33, so "best coach" holds
  only against that opponent.
- None of the five scores tower points.
- The first attempt stopped after the five handwritten rows because Git Bash did not convert a path. The other seven rows had not
  played a match. They were run once afterwards with the path corrected.

Outputs, command file, log and input hashes: `simulation-results/studies/rebuilt-1-seed31/` (`run.sh`, `run.log`, `inputs.sha256`).
Program: `rust/seasons/2026` at `55e13ab`, built with `cargo build --locked --release -p trial`.

## Do the gains survive at a real scoring pace? (2027-01-01, development fixtures only)
Real Einstein alliances averaged 627 points (406 to 842, 32 scores). Here the trained coaches score about 850 to 890 and `manual` about 760. So the same coaches were
played again in slower settings, without new training. 30 fixtures, seeds 645000-645029, trench fix and equal right of way. Margins against `manual`:

| Setting | `manual` scores | s31 | s32 | s33 | s34 | s35 | s31 with one robot holding the rival zone, against s31 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Normal | 759 | +120 ± 13 | +117 ± 12 | +112 ± 15 | +105 ± 13 | +78 ± 12 | +6 ± 10 |
| Speed 0.5 | 710 | +123 ± 16 | +111 ± 12 | +60 ± 14 | +104 ± 12 | +76 ± 15 | +16 ± 14 |
| Shooting rate 0.6 | 658 | +56 ± 13 | +80 ± 11 | +73 ± 11 | +39 ± 12 | +52 ± 12 | +13 ± 13 |
| Speed 0.7, hit chance -0.15 | **632** | +85 ± 10 | +77 ± 8 | +49 ± 11 | +82 ± 12 | +45 ± 12 | +20 ± 10 |
| Hit chance -0.2 | **610** | +82 ± 13 | +76 ± 13 | +81 ± 12 | +65 ± 11 | +44 ± 10 | +23 ± 12 |

- **All five still win clearly when scores are near the real average.** The margin shrinks roughly from 105 to 70. This is unlike Crescendo passing, whose gain
  disappears at a real pace.
- s31 and s34 are equal within error in most settings, so there is no ground for calling s31 the best coach of this source.
- Holding the rival zone gains at least as much at the slower pace as in the normal game.
- `manual` is a script of this project and not a real alliance.

Script and results: `simulation-results/studies/dev/rebuilt-pace/`.
