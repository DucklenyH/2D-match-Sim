# Crescendo Test 3: a real defender and traffic

**Status: calibration targets fixed 2026-12-31, before the model exists and before any passing controller is played against it.**

## Question
Does passing beat cycling once cyclers face believable defense and traffic, and once defenders can also take or block passes?

## Rule against tuning for a winner
The pressure model is fitted only on matches between handwritten `cycle` alliances, with and without one dedicated defender.
No controller that passes (`relay`, `relay2`, passing coaches) is played with the new physics until the parameters are committed.
Afterwards they do not change because of who wins.

## Targets
From `simulation-results/studies/dev/realism/calibration-targets.md`, with its correction file. All per alliance per match.

| Measure | Accept | Centre | Basis |
| --- | --- | --- | --- |
| TELEOP notes, no dedicated defender | 20 to 29 | 23.5 | measured, 240 division and 30 Einstein scores |
| TELEOP notes lost to one dedicated defender | 15% to 38% | 27% | derived, 17 opponents and 4 final scores |
| Points the opponent loses to the defender | 16 to 35 | 25 | measured, 17 opponents, standard error about 10 |
| Time the defended alliance is delayed | 15 to 40 s | 25 s | derived from a 19% to 30% share in one final |
| Foul points the defender gives away | 2 to 12.5 | 6 | measured foul totals, cause not separated |
| Passes touched in flight, defender in the lane | 0% to 10% | 3% | guess |
| Delay from ordinary opposing traffic in midfield | 2 to 8 s | 4 s | guess |

- The first five decide whether the model is accepted. The last two are guesses: they are reported, and varied in sensitivity runs.
- Stolen passes after landing are an outcome, not a target.
- "Delayed" is measured by comparing each trip with the same robot's free driving time.
- If the first two cannot be met together, say so and keep the closest setting. Do not stretch a range.

## Arms after the model is accepted
Panel 974000-974399, in normal physics and with the pressure model at its low, centre and high setting. Passing coach and control come
from [Test 2](crescendo-2-amp-pass.md), plus `cycle`, `relay` and the source coaches. Opponents are `cycle` with one dedicated defender and plain `cycle`.
Coaches trained without pressure may be badly adapted to it, so retraining under pressure is a second step with an equal-budget control.

Primary: passing coach minus control, both against the defending opponent, per training pair, at the centre setting.
