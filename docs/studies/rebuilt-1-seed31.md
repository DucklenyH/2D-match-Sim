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
