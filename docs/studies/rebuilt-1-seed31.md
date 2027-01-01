# Rebuilt 1: confirm seed 31 on fresh fixtures

**Status: protocol fixed 2026-12-31, before the panel is opened.**

**Question.** Seed 31 was picked as the best of five after seeing scores on 965300-965699. How strong is it on new fixtures?

- Coach: `rust/seasons/2026/policies/turret-joint/train/coach-s31.json`, submitted champion. Seeds 32-35 are played too, so the choice can be checked.
- Opponents: `manual`, and old coaches 11, 12 and 13. Direct play of 31 against 32, 33, 34 and 35.
- Panel 976000-976399, 400 colour-swapped fixtures, once. Default physics.
- Primary: margin of seed 31 against `manual` with its 95% interval over fixtures. Confirmed if the lower end is above +100;
  otherwise report the new value as the estimate. Old value: +115.0 ± 4.0.
- Is seed 31 the best of the five? Report the rank and the paired differences. Old lead over seed 32: 5.9 points.
- This measures one trained coach. It says nothing about how often training gives such a coach.
