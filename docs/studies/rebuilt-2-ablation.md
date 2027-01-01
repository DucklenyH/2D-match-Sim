# Rebuilt 2: which change helped

**Status: protocol fixed 2026-12-31, amended 2027-01-01 after an independent review, before any run that is used. All runs moved to Linux at 00:38 on 2027-01-01.**

**Question.** The strong coaches came with four changes at once. With the corrected physics kept in every arm, what does each of the
other three add?

## Arms

| Arm | Turret change | Decisions | Calls | Seeds | Machine |
| --- | --- | --- | ---: | --- | --- |
| Full | yes | joint | 120,000 | 31-35 | Linux, already trained |
| Full | yes | joint | 120,000 | 36-38 | Linux |
| No collect shots | undone, in training | joint | 120,000 | 31-35 | Linux |
| Independent system | yes | independent | 120,000 | 31-35 | Linux |
| Extra budget | yes | joint | 57,000 of 114,000 training calls | 31-38 | snapshots inside the full runs |

- **Turret change.** Turrets could already fire while driving in score and sweep jobs. The change added hub shots during collect jobs,
  and aim kept between pickups. `TRIAL26_COLLECT_SHOTS=0` undoes exactly that (340 of 340 matches equal the program from before it).
- **Independent system** differs in three ways at once: no pair values, robots choose in turn, and only the robot that is due decides.
  The result is for the whole system, not for the pair values.
- **Extra budget** compares snapshot 6 with snapshot 12 of the same run. Both are unselected centres, so only the second half of the
  training differs. This replaces a separate 60,000-call arm, which would also have changed snapshot spacing, averaging and selection.
- Full seeds 36-38 raise the power. Every arm now trains on the same machine as the finished full runs. Evaluation stays on Windows, as
  for seed 31. One partial Windows run (no-collect s31) was stopped for the move and is not used.

## Evaluation
Panel 977000-977399, 400 colour-swapped fixtures, opened once after all runs are finished.

- **Primary, turret change and decisions:** margin against `manual`. Full (8 seeds) minus arm (5 seeds), Welch t interval over seeds.
- **Primary, budget:** snapshot 12 minus snapshot 6, same seed, paired t interval over 8 seeds.
- **Turret change, second view:** full and no-collect coaches, both with the switch off for both sides. This separates having the ability
  from having practised with it.
- **Checks:** same-seed differences for seeds 31-35; leaving out one seed at a time; every full coach against every arm coach in
  direct play.
- **Style:** defense seconds and passes per match for every seed. Seed 35 kept defense, so an average hides two kinds of coach.
- These are three separate estimates. They do not have to add up to the total gain.

**Power.** The five full coaches spread by about 21 points between seeds, or 10 without seed 35. An arm then needs to be about 25 points
worse to be detected. Smaller effects are reported as not settled, not as zero.

## Commands
On Linux, in `~/.t3/projects/sim-compute/runs/studies-20270101/rebuilt-2`, as user service `rebuilt-2-ablation`. Source commit `175fe67`,
program `trial-frozen` SHA-256 `29331bb8711940aea285047f38b1dae8c89aca5930413e483592e518476270e4`. `run.sh` runs one seed at a time on
12 threads, in the order no-collect, independent, full, and resumes from the journals when started again.

```
TRIAL26_COLLECT_SHOTS=0 trial-frozen coach es nocollect SEED 120000 +hold=1 +space=1
trial-frozen coach es independent SEED 120000 +hold=1 +space=1 +independent
trial-frozen coach es full SEED 120000 +hold=1 +space=1
```
