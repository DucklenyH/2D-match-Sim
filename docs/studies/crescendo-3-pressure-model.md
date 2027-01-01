# Crescendo pressure model: calibration report

Model for [Test 3](crescendo-3-defender.md). Code: `rust/seasons/2024/rust/trial/src/pressure.rs`. Off by default.
Only handwritten `cycle` and `dedicated` (`cycle` with one full-time defender) were played with it. No passing controller was.

## Result
Centre setting, seeds 625000-625199 and 627000-627199, which were not used in fitting. 400 fixtures, each in both colors, 95% intervals.

| Measure | Accept | Centre of range | Achieved | Met |
| --- | --- | --- | --- | --- |
| TELEOP notes, no defender | 20 to 29 | 23.5 | 28.8 ± 0.1 | Yes, at the top edge |
| Notes lost to one defender | 15% to 38% | 27% | 21.2% ± 0.4 | Yes, below the centre |
| Points lost to the defender | 16 to 35 | 25 | 16.3 ± 0.7 | Barely. The interval crosses 16 |
| Delay by the defender, robot-seconds | 15 to 40 | 25 | 69.5 ± 0.8 | **No** |
| Foul points given away | 2 to 12.5 | 6 | 5.4 ± 0.4 | Yes |
| Passes touched, robot in the lane (guess) | 0% to 10% | 3% | about 2% low robot, 4% tall | Yes, by construction |
| Opposing traffic delay in midfield (guess) | 2 to 8 s | 4 s | 5.6 ± 0.2 | Yes |

The delay and the lost notes cannot both be met here. An alliance makes 29 notes in 405 robot-seconds, one per 14. Losing 15% of them
takes about 60 robot-seconds of delay. The setting follows the first two targets, as the protocol says. 69.5 s is 17% of the alliance's
robot time, near the 19% to 30% share the target was derived from, so the target may have been meant per robot. That reading was made
after seeing the result and does not turn the miss into a pass.

| Setting, 200 fresh fixtures each | Low | Centre (first panel) | High |
| --- | --- | --- | --- |
| Notes lost | 14.9% ± 0.5 | 21.3% ± 0.6 | 21.4% ± 0.6 |
| Points lost | 10.8 ± 1.1 | 16.8 ± 0.9 | 16.8 ± 1.0 |
| Delay by the defender | 52.5 ± 1.0 s | 69.5 ± 1.2 s | 70.1 ± 1.2 s |
| Foul points given away | 5.1 ± 0.6 | 5.2 ± 0.5 | 6.4 ± 0.6 |
| Midfield traffic delay | 4.3 ± 0.2 s | 5.5 ± 0.3 s | 6.4 ± 0.4 s |
| Contact with the defender | 23.7 s | 38.1 s | 41.8 s |

Low misses the notes, points and delay targets. **High slows cyclers no more than centre does.** It differs only in traffic and touched passes, so it
does not test a stronger defender.

## Parameters
| Name | Low, centre, high | Reason | Set by |
| --- | --- | --- | --- |
| `react` | 0.15, 0.20, 0.25 s | Human reaction. All drivers see opponents this late and extrapolate | Traffic guess |
| `stay` | 2, 8, 20 s | Time on one opponent before letting go | Notes and points lost |
| `slip` | 0.2 m | Error about protected lines, and twice that in seconds about a pin | Foul points. Weak: 0 gives about 1 point less |
| `block` | 0, 0.10, 0.33 | Chance to touch a note that is low over the robot | Pass guess |
| `hold` | 1, 2, 4 | Locked wheels resist more than driving ones push | Assumed. Almost no effect |

Four values were fitted to five targets. Two defender habits were also changed on fitting seeds because they cost the cyclers more: it
no longer prefers robots with a note, and it chases within 2.5 m instead of 1.5 m. Four other habits were tried and left alone. Undefended
notes were not fitted. A pin is let go at a count of 3, because getting clear takes 1.5 s.

**Pass height.** The match already gives a pass distance / 9 m/s + 0.4 s. Read as air time from 0.5 m, a 7 m pass takes 1.2 s and peaks at 2 m. Tall
robots (1.15 m) reach it near the passer and the landing, low ones (0.65 m) only at the landing. That is 39% and 21% of places
in the lane. A solid robot would touch all of those, so the 3% guess implies that passers mostly avoid the block. This matters for Test 3.

## Weak points
- The defender can hold one cycler very long. The worst single trip lost 57 s and the longest standstill under defense was 8.1 s. Without a
  defender the longest standstill was 3.6 s.
- The pin rule restarts only after 5 s, so a second pin at a new spot soon after the first is not counted. This is older code.
- Contact with the defender (38 s) is above the 8 to 25 s guess in the target report.
- Notes lost here cost 2.6 points each, against 3.5 to 4 in the target report, because `cycle` scores fewer amplified notes than real alliances.
- Delay is assigned to the nearest robot within 3 m. A robot alone on the field shows 0.05 s per trip of false delay.
- Fouls count every contact. Undefended `cycle` already receives about 2.8 foul points.
- Stolen passes are counted but were never measured in whole matches, as no passing controller was played.

## Commands
From `rust/seasons/2024`, after `cargo build --release -j 3`:

```
TRIAL_PRESSURE=centre target/release/trial pressure 625000 200
TRIAL_PRESSURE=centre target/release/trial trace cycle dedicated 620510
cargo test --profile quick -p trial pressure::
```

`TRIAL_PRESSURE` takes 0, 1 (centre), low, centre or high. `TRIAL_PRESSURE_REACT`, `_HOLD`, `_STAY`, `_SLIP` and `_BLOCK` replace single values.

## Matches worth watching
`cycle` is red and `dedicated` is blue, at the centre setting.

- **620510, 63 to 73 s:** the defender meets a cycler at the source and drives it up the wall into the far corner. Too strong to be typical.
- **620501, 49 to 55 s:** a cycler with a note is held near the stage, the defender lets go, and the cycler gets through.
- **620506, 39 to 49 s:** a long duel from the far side to the source exit lane.
