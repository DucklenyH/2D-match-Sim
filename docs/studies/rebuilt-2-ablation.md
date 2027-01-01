# Rebuilt 2: which change helped

**Status: protocol fixed 2026-12-31, before any run.** Amended the same day, still before any run: the first arm undoes exactly
the turret change. Waits for the trainer switches to pass their tests and a review.

**Question.** The strong coaches came with four changes at once. With the corrected physics kept in every arm, what does each of the
other three add?

| Arm | Moving shots | Decisions | Calls | Seeds |
| --- | --- | --- | ---: | --- |
| Full (already trained, Linux) | yes | joint | 120,000 | 31-35 |
| No collect shots | turret change undone, in training | joint | 120,000 | 31-35 |
| Independent | yes | independent | 120,000 | 31-35 |
| Half budget | yes | joint | 60,000 | 31-35 |

- **What "moving shots" means.** Turrets could already fire while driving in score and sweep jobs before the change. The change added
  hub shots during collect jobs, and aim kept between pickups. `TRIAL26_COLLECT_SHOTS=0` undoes exactly that: 30 of 30 margins match
  the program from before the change. Turning off all firing on the move would remove more than the change added, so it is not an arm.
- This arm is evaluated in normal physics, and once more with the switch off for both sides. The first asks what practice with the
  ability is worth, the second separates it from having the ability.
- The full arm trained on Linux and the others train on Windows. Rounding differs between them. That adds noise, not a known bias.
- Panel 977000-977399, 400 colour-swapped fixtures, opened once after all runs are finished.
- Primary: margin against `manual`, full minus arm, per seed. Mean with a Student t interval over five seeds (4 degrees of freedom).
- Secondary: full against arm in direct play at the same seed. Defense seconds and passes per match.
- The same seed does not make two arms alike in the end: seeds 31-34 dropped defense and 35 did not. Show every seed.

## Commands
`RUN` is a new folder under `simulation-results/studies/rebuilt-2-ablation`. Each command resumes from its journal when repeated.

```
TRIAL26_COLLECT_SHOTS=0 trial coach es RUN/nocollect SEED 120000 +hold=1 +space=1
trial coach es RUN/independent SEED 120000 +hold=1 +space=1 +independent
trial coach es RUN/half SEED 60000 +hold=1 +space=1
```
