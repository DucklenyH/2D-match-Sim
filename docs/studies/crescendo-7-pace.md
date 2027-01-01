# Crescendo Test 7: training to pass at a real pace

**Status: finished 2027-01-01. A coach that already passes stays far ahead at the slower pace. A small push towards passing taught it to nobody (0 of 4).** The protocol below was written before any full run.

## Why
[Test 2](crescendo-2-amp-pass.md) found very strong passing coaches, but at a pace no real alliance has shown. Their gain disappears with one more second per
pass. Here coaches train in the "matched" setting of [Test 3](crescendo-3-defender.md): cyclers and passers both run at a pace seen in real matches.

## Questions
1. Does a coach that passes still do so after practice at a real pace, and is that worth anything?
2. Does a small push towards passing at the start, with everything free to learn, make ordinary practice find passing?

## Arms
`TRIAL_ALL_AMP=1 TRIAL_PRESSURE=centre TRIAL_SPEED=0.7 TRIAL_THROW=1`, joint coach, 40,000 calls, seeds 81 to 84 for each arm.

| Arm | Start | Extra |
| --- | --- | --- |
| **P** | C63, which passes | |
| **K** control | C61, which never passes | |
| **D** | C61 | `+pass=5 +far=3`, the nudge of Test 2. It costs 0.5 ± 0.7 points and gives 0.2 passes per match |

C61 and C63 have the same source, settings and practice, and differ only in their training seed.

## Evaluation
Panel 995000-995399 in matched physics, 400 colour-swapped fixtures, once after all twelve runs. A second table on the same fixtures with normal physics.

- Primary 1: P against K, same seed, direct play. Four values, mean and Student t interval with 3 degrees of freedom. All four P start from one coach, so
  this speaks for that coach and not for passers in general.
- Primary 2: D against K in the same way, and the number of D and K coaches that pass: at least 3 completed relays per match, and ahead of itself with passes blocked.
- Against `cycle`, `dedicated`, the start coach and the feeding plan on K.
- TELEOP notes and passes per match next to real counts: 20 to 29 notes and at most 28 long passes. In P both hops of the chain count as passes, so its first hop from
  the source is the number to compare.

## Commands
Program SHA-256 `54b7c8e9e964c6a6...`, built from commit `4dd9455`. With the pass time off it gives the same results as the Test 2 program.
`simulation-results/studies/crescendo-7-pace/run_queue.py` runs everything and resumes when started again:

```
trial coach learn joint P 81 40000 +from=sources/C63.coach.json +physics=changed
trial coach learn joint K 81 40000 +from=sources/C61.coach.json +physics=changed
trial coach learn joint D 81 40000 +from=sources/C61.coach.json +physics=changed +pass=5 +far=3
```

## Results
Panel 995000-995399, played once. Single values have 95% intervals over fixtures. The last column is a Student t interval over the four training seeds.

| Matched physics | s81 | s82 | s83 | s84 | Over seeds |
| --- | --- | --- | --- | --- | --- |
| P against K (primary 1) | +20.8 | +19.5 | +16.3 | +20.5 | **+19.3 ± 3.3** |
| D against K (primary 2) | -0.1 | +0.3 | +0.5 | -0.5 | **+0.1 ± 0.7** |
| P against K with the feeding plan | +16.4 | +14.8 | +10.9 | +17.6 | +14.9 ± 4.6 |
| P against its start, C63 | +18.1 | +9.6 | +8.8 | +15.5 | +13.0 ± 7.2 |
| P against itself without passes | +19.7 | +19.9 | +15.6 | +20.3 | +18.9 ± 3.5 |
| P against `cycle` | +43.0 | +31.4 | +27.1 | +39.7 | +35.3 ± 11.7 |
| K against `cycle` | +11.5 | +10.8 | +11.8 | +10.8 | +11.2 ± 0.8 |

- **Passing coaches that pass:** P 4 of 4, K 0 of 4, D 0 of 4. K and D throw no notes at all in matched physics.
- **P passes far more than any real alliance.** Against `cycle`, 44 to 72 passes per match reach a teammate and 31 to 36 TELEOP notes are scored. Real alliances made at most 28 long
  passes and scored 20 to 29 notes. Both hops of a chain count here, so the numbers are not directly comparable, but the note count alone is above the real range. Slower driving and 1 s more per pass did
  not bring the simulator down to real passing.
- **The training is specific to its pace.** In normal physics P loses to its own start by 13.9 ± 15.9, and P against K is +4.4 ± 25.0, from -15 to +23.
- All four P runs start from one coach, so this speaks for that coach.

**What it means for a new game.** Small-step training improves a team play it already has. It did not find that play from a coach without it, even with a push.
That is the reason for the search over whole plans in the next experiment.

Files: `simulation-results/studies/crescendo-7-pace/tables.txt` (SHA-256 `d623fb052467a39b...`), `pace-matched.json`, `pace-normal.json`, `inputs.sha256`.
