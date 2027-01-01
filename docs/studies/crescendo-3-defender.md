# Crescendo Test 3: a real defender and traffic

**Status: model built 2027-01-01, provisional.** Targets were fixed 2026-12-31, before the model existed. No passing controller has been
played against it.

**Decision on the model (2027-01-01).** At the centre setting four of the five deciding targets are met, two of them only just. The delay target
is missed: 69.5 robot-seconds against 15 to 40. That target comes from "the delayed share of TELEOP" in one final, and the source does
not say whether it is clock time or robot time. It is still counted as a miss. As planned below, the closest setting is kept and no
range is stretched. So every result with this model is **conditional on a provisional defender**. The low setting is
weaker than any accepted target, and the high one does not slow cyclers more than the centre, so low to high is not a full sensitivity range.

**Correction, later the same day.** The 19% and 30% in that source are shares of the robot time of an alliance's two scorers (52 of 270 and 82 of 270
robot-seconds). Adding up the annotated delays gives 38 to 96 robot-seconds per alliance in the two finals. So the range 15 to 40 was a misreading, and
69.5 is inside the real range. This was found after the model was built, by the comparison with Einstein matches, and it comes from the source
and not from who wins. Nothing in the model changed. Two annotated matches are a small basis, and the longest single delay there was 20 s, against 57 s here.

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

## Final plan, 2027-01-01, before the panel was opened
Test 2 was finished and development fixtures 648500-649999 had been played with its coaches. Panel 974000 had not. What changed against the plan below:

- **Who plays.** No coach of the teaching arm passes. The passers are the three coaches that learned it alone: C63 and N63 from source s41, N62 from s42.
  Controls that never pass: C61 (s41) and C62 (s42). Also the hand-made feeding plan on C61 and on C62, `cycle` and `relay`.
  The passers were picked for passing on the Test 2 panel, so this test says what learned passing is worth. It does not say how often it is learned.
- **Program:** `TRIAL_THROW` adds seconds to every pass. With 0 nothing changes. SHA-256 `54b7c8e9e964c6a6...`.
- **Settings**, all with `TRIAL_ALL_AMP=1`:

| Name | Pressure | Drive speed | Extra time per pass |
| --- | --- | ---: | ---: |
| normal | off | 1 | 0 |
| low, centre, high | low, centre, high | 1 | 0 |
| centre+1s | centre | 1 | 1 s |
| **matched** | centre | 0.7 | 1 s |
| matched+1s | centre | 0.7 | 2 s |

- **Why "matched".** On development fixtures `cycle` then scores 24.5 TELEOP notes (real 20 to 29, centre 23.5) and the feeding plan throws 26.6 passes (the real
  alliances that passed most: 20 to 28). Four of the 12
  cells looked at met both ranges: speed 0.7 with 1 or 2 s, 0.8 with 1 s and 0.8 with 2 s. Matched is the one nearest 23.5 notes with the smaller extra time. 0.6 and 0.9 with 1 s also met them loosely. The
  margins of those cells had been seen: in matched, the three passing sides were 5 to 17 points ahead. So matched is not a blind choice and matched+1s is given beside it.
- **Primary, as before:** passer minus control, both against `dedicated`, at centre. **Equal weight now: the same at matched.**
- Then the same against plain `cycle`, direct play against the control, and each passer against itself without passes.
- 400 colour-swapped fixtures, intervals over fixtures, each passer reported alone. Script: `simulation-results/studies/crescendo-3-defender/score.py`.

## First plan for the arms
Panel 974000-974399, in normal physics and with the pressure model at its low, centre and high setting. Passing coach and control come
from [Test 2](crescendo-2-amp-pass.md), plus `cycle`, `relay` and the source coaches. Opponents are `cycle` with one dedicated defender and plain `cycle`.
Coaches trained without pressure may be badly adapted to it, so retraining under pressure is a second step with an equal-budget control.

Primary: passing coach minus control, both against the defending opponent, per training pair, at the centre setting.
