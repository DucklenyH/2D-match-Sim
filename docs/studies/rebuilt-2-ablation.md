# Rebuilt 2: which change helped

**Status: finished 2027-01-01.** The second half of the training adds 30 points. The turret change and the joint decisions each look useful, but neither is settled.

Protocol fixed 2026-12-31, amended 2027-01-01 after an independent review, before any run that is used. All runs moved to Linux at 00:38 on 2027-01-01.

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

## Result
Panel 977000-977399, played once. Margin against `manual`, 95% intervals over 400 fixtures.

| Seed | Full | Half the training (snapshot 6) | No collect shots | Independent | Full: defense s, fuel passed |
| --- | ---: | ---: | ---: | ---: | ---: |
| 31 | +117.2 ± 4.1 | +51.6 ± 3.9 | +85.7 ± 3.8 | +84.9 ± 4.1 | 0, 353 |
| 32 | +105.6 ± 3.9 | +81.8 ± 4.0 | +91.2 ± 3.7 | +101.9 ± 4.0 | 0, 319 |
| 33 | +109.9 ± 4.0 | +86.6 ± 3.7 | +99.7 ± 3.8 | **+15.0 ± 3.8** | 0, 334 |
| 34 | +102.4 ± 4.0 | +21.8 ± 3.9 | +93.1 ± 3.6 | **-30.1 ± 4.0** | 0, 325 |
| 35 | +59.0 ± 4.0 | +60.0 ± 4.0 | +72.9 ± 3.8 | +115.2 ± 4.0 | 97, 0 |
| 36 | +90.0 ± 3.8 | +74.7 ± 4.1 | | | 0, 336 |
| 37 | +102.1 ± 3.9 | +90.9 ± 4.0 | | | 0, 334 |
| 38 | +119.0 ± 3.7 | +92.6 ± 3.9 | | | 0, 334 |

| Planned comparison, over seeds | Difference | Settled? |
| --- | ---: | --- |
| Second half of the training (snapshot 12 minus 6) | **+29.6 ± 23.5** | Yes |
| Turret change (full minus no collect shots) | +12.1 ± 18.1 | No |
| The same with the switch off for both sides | -8.4 ± 11.3 | No |
| Joint system (full minus independent) | +43.3 ± 79.6 | No, the independent seeds differ too much |

- **Training longer pays:** seven of eight seeds gain 11 to 81 points, and seed 35 gains nothing.
- **Shooting while collecting** is worth about 12 points, if anything. It is the ability that helps: with it off for both sides, practice with it gives no advantage.
- **Independent robots can be as good (seeds 32 and 35) but fail more often.** Seeds 33 and 34 never learned to pass fuel, and they are the two bad ones. The three others pass about 300.
  Seven of eight joint coaches pass. Seed 35 is the one that does not, and the worst of the eight. **So finding the pass is what separates good from bad seeds**, as in Crescendo. This last point was seen
  after the panel and was not planned.
- In direct play the full coaches beat the no-collect coaches by 16 on average and the independent ones by 37. Seeds 35 and 36 do not beat the no-collect coaches.
- **Practical advice:** joint decisions, full budget, at least three seeds, and drop the seeds that never pass.

Files: `simulation-results/studies/rebuilt-2-ablation/`: `tables.txt` (SHA-256 `fd1230339a5919f0...`), `panel-977000/` with `panel.sha256`, `inputs.sha256`, `score.py`.
