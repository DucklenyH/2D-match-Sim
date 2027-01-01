# Rebuilt 2: which change helped

**Status: protocol fixed 2026-12-31, before any run.** Waits for the trainer switches to pass their tests and a review.

**Question.** The strong coaches came with four changes at once. With the corrected physics kept in every arm, what does each of the
other three add?

| Arm | Moving shots | Decisions | Calls | Seeds |
| --- | --- | --- | ---: | --- |
| Full (already trained, Linux) | yes | joint | 120,000 | 31-35 |
| No moving shots | no, in training | joint | 120,000 | 31-35 |
| Independent | yes | independent | 120,000 | 31-35 |
| Half budget | yes | joint | 60,000 | 31-35 |

- "No moving shots" turns off firing while driving or collecting for both sides in training. It is evaluated in normal physics, and
  once more with the switch off for both sides. The first asks what practice with the ability is worth, the second separates it.
- The full arm trained on Linux and the others train on Windows. Rounding differs between them. That adds noise, not a known bias.
- Panel 977000-977399, 400 colour-swapped fixtures, opened once after all runs are finished.
- Primary: margin against `manual`, full minus arm, per seed. Mean with a Student t interval over five seeds (4 degrees of freedom).
- Secondary: full against arm in direct play at the same seed. Defense seconds and passes per match.
- The same seed does not make two arms alike in the end: seeds 31-34 dropped defense and 35 did not. Show every seed.
