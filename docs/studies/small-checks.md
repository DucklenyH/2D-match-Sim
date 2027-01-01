# Small checks on finished coaches

No training. Written 2027-01-01 before either panel was opened.

## A. Does the joint coach's shortlist hide good moves? (Crescendo)
The joint coach looks at 14 options per robot. `FILE!list=N` changes that number for a finished coach and nothing else.

- Panel 986000-986399, 400 colour-swapped fixtures, normal physics.
- Rows: joint coaches s41, s42 (Windows) and s51, s52 (Linux, normal physics), each with `!list=99`, which keeps every option, against itself.
  Then s41 and s42 with `!list=7`, to see whether the measure can show a loss.
- Development pilot, 20 fixtures: 99 gave -0.1 ± 2.4 and -0.8 ± 2.8. A list of 30 was already equal to 99. 7 gave -3.8 ± 2.6 and -0.4 ± 3.4.
- If all four intervals include zero and lie within 2 points, the shortlist costs nothing for coaches like these. It does not say whether
  training with a longer list would learn something else.

## B. Wheel-lock numbers (Rebuilt)
A robot that is scoring under defense locks its wheels. The trigger distance (1.5 m), speed (0.25 m/s) and resistance (4 to 1) are assumptions.

- Question: is there a believable setting in which a defending coach beats the passing one?
- Panel 985000-985399, 400 colour-swapped fixtures. Same setting for both sides.
- Coaches: seed 31 (passes), seed 35 (passes none, defends), old coach 13 (defends about 120 s, trained with the defense bug).
- Rows in every setting: 31 against `manual`, 35 against `manual`, 31 against 35, 31 against old 13.
- Settings: normal; trigger 0.95 and 1.8 m; speed 0.10 and 0.50 m/s; ratio 1 and 9; all three in favor of defense (0.95, 0.10, 1); all three against
  it (1.8, 0.50, 9). Ranges from `dev/realism/calibration-targets.md`.
- If 31 keeps an interval above zero against 35 and 13 everywhere, these numbers do not decide the strategy for finished coaches. If it loses
  anywhere, that setting needs retraining. No coach here was trained in the changed settings, so "defense would not be learned" cannot be concluded.

## Commands
`simulation-results/studies/small-checks/run.sh`, one use of each panel.

## Results, 2027-01-01
Margins with 95% intervals over 400 fixtures. Program commit `7d2d93f`, hashes in `inputs.sha256`.

**A. The shortlist costs nothing for these coaches.** All four intervals include zero and lie within 1 point.

| Coach | Every option against 14 | 7 options against 14 |
| --- | --- | --- |
| s41 | +0.4 ± 0.5 | -5.3 ± 0.6 |
| s42 | -0.4 ± 0.5 | -1.5 ± 0.7 |
| s51 | -0.3 ± 0.5 | |
| s52 | +0.2 ± 0.5 | |

**B. The passing coach wins in every wheel-lock setting.** The numbers change its lead, not the order.

| Setting | 31 against `manual` | 35 against `manual` | 31 against 35 | 31 against old 13 |
| --- | --- | --- | --- | --- |
| Normal | +118.4 | +63.2 | +25.8 | +31.2 |
| Trigger 0.95 m | +118.8 | +70.7 | +18.3 | +23.8 |
| Trigger 1.8 m | +119.1 | +64.8 | +26.8 | +34.4 |
| Speed 0.10 m/s | +118.3 | +62.6 | +26.7 | +31.6 |
| Speed 0.50 m/s | +117.9 | +61.3 | +23.7 | +31.3 |
| Ratio 1 | +118.9 | +66.6 | +20.7 | +28.8 |
| Ratio 9 | +119.3 | +65.3 | +24.6 | +32.6 |
| All in favor of defense | +119.1 | +69.3 | **+16.8** | **+19.2** |
| All against defense | +118.1 | +60.0 | +31.7 | +36.0 |

Every interval is between ±3.7 and ±4.4. The trigger distance matters most. No setting calls for retraining by the rule above. Whether a
coach trained from scratch in the defense-friendly setting would defend more stays open.

## C. Stuck robots with a slower midfield (Crescendo), 2027-01-01
One old test failed at midfield 60%: an untrained controller stood stuck for 6.4 s against a limit of 6 s. Longest stuck time per match, each side against
itself, 400 development matches (641000-641399), commit `ae76aa9`:

| Side | Over 6 s, normal speed | Over 6 s, midfield 60% | Worst, normal / 60% |
| --- | ---: | ---: | --- |
| Untrained | 23 of 400 | 18 of 400 | 33.6 / 19.4 s |
| `cycle` | 0 | 0 | 3.6 / 4.0 s |
| `relay` | 1 | 0 | 12.2 / 4.0 s |
| Trained s41 | 0 | 0 | 2.2 / 3.0 s |
| Trained s51 | 0 | 0 | 4.0 / 2.1 s |

The slower midfield is not the cause. An untrained controller gets stuck at either speed, because it parks robots round each other. The test's 15 matches
just happened to hit one. Trained coaches are not affected, so no driving change is made. The test keeps its limit and is meant for normal physics.

## D. Why joint coaches from scratch miss the amp (Crescendo), 2027-01-01
Development only, `simulation-results/studies/dev/amp-discovery/`. In [Test 1](crescendo-1-followup.md) two of eight joint runs from scratch found the amp. Only those two beat `cycle`.

- **It is a lucky find.** F21 used the amp from about call 10,000 and F22 from about call 30,000. The other six never did. Snapshots against `cycle`, 20 fixtures each.
- **A liking for the amp at the start does not last.** With start values 1, 2 and 3 the coach used it at first and had dropped it after 4,000 calls, like a run without (one run each). At that
  point the speaker cycle is not learned, so the amp only costs time.
- **Pushing it later fails too.** Raising the amp value of five finished coaches by 1 to 4 changed almost nothing. +6 gave at most 1.4 amp notes, and those coaches got 1 to 2.5 points worse. A few amp
  notes cost points. Only the whole habit pays: fill the amp, then shoot in the window.
- **What works:** train independent robots first, then continue as a joint coach. Four of five independent runs from scratch found the amp, and the joint coaches continued from one of
  them are the best we have. [Study 6](crescendo-6-sources.md) tests that recipe on three other sources.

## E. Should AUTO collect while shooting? (Rebuilt), 2027-01-01
60 development fixtures (645000), trench fix on, coach against itself, outputs in `dev/auto-collect/`. The switch covers the whole match, not AUTO alone.

| Turrets fire during collect jobs | 31, AUTO fuel | 34, AUTO fuel | Einstein, 32 alliance scores |
| --- | ---: | ---: | ---: |
| No | 125 | 119 | 142 |
| Yes | 133 | 124 | 142 |

**Decision: yes, a robot that can shoot on the move may collect while shooting in AUTO.** It adds only 4 to 8 fuel, and even then AUTO stays below the real value, so it does not make
AUTO too strong. The Rust trainer already does this. The browser's AUTO editor runs the steps a person wrote, so its Shoot step should keep its meaning. A combined "collect and shoot"
step would be the right addition there. Nothing in the browser was changed.
