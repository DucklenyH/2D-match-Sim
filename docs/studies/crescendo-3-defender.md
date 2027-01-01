# Crescendo Test 3: a real defender and traffic

**Status: finished 2027-01-01, with a provisional defender model.** Learned passing beats its control against a defender, also at a real pace. It stops paying when each
pass takes one second longer still. The fixed feeding plan loses to a defender in every setting. Results are at the end.

Targets were fixed 2026-12-31, before the model existed. No passing controller had been played against it when it was committed.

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

## Result
Panel 974000-974399, played once. 95% intervals over 400 fixtures. C63, N63 and N62 learned to pass in Test 2. "Plan" is the hand-made feeding plan on the control coach.

**Primary: gain over the control, both against an alliance with a full-time defender**

| Setting | C63 | N63 | N62 | Plan on C61 | Plan on C62 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **centre** | **+14.7 ± 1.5** | **+12.6 ± 1.4** | **+5.4 ± 1.2** | -4.0 ± 1.3 | -3.4 ± 1.3 |
| **matched** | **+8.2 ± 1.4** | **+2.6 ± 1.2** | **+4.0 ± 1.0** | -6.9 ± 1.1 | -9.0 ± 1.1 |
| matched+1s | -8.7 ± 1.3 | -2.4 ± 1.1 | +4.0 ± 1.1 | -12.7 ± 1.1 | -14.9 ± 1.1 |
| centre+1s | -3.5 ± 1.3 | -0.3 ± 1.2 | +4.2 ± 1.2 | -13.4 ± 1.2 | -13.5 ± 1.2 |
| low | +15.2 ± 1.4 | +10.8 ± 1.3 | +5.8 ± 1.0 | -4.9 ± 1.2 | -4.9 ± 1.1 |
| high | +14.6 ± 1.6 | +11.9 ± 1.6 | +4.4 ± 1.3 | -5.1 ± 1.3 | -4.4 ± 1.3 |
| normal (defender with old physics) | -11.5 ± 1.6 | -7.6 ± 1.6 | +2.1 ± 1.5 | -10.7 ± 1.6 | -10.5 ± 1.7 |

**Direct play against the control, and against itself with passes blocked**

| Setting | C63 | N63 | N62 | Plan on C61 | Plan on C62 | C63 / N63 / N62 against themselves without passes |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| normal | +20.2 ± 0.9 | +16.1 ± 0.9 | +9.6 ± 0.7 | +11.0 ± 0.9 | +13.3 ± 0.9 | +17.9 / +15.1 / +3.8 |
| centre | +18.2 ± 1.1 | +14.1 ± 1.0 | +9.8 ± 0.8 | +9.3 ± 0.9 | +11.3 ± 0.9 | +15.0 / +14.5 / +3.7 |
| matched | +15.2 ± 0.9 | +6.3 ± 0.9 | +3.7 ± 0.8 | +12.7 ± 0.7 | +8.2 ± 0.7 | +18.1 / +5.7 / +2.7 |
| matched+1s | -9.3 ± 0.8 | -2.9 ± 0.8 | +1.4 ± 0.8 | +0.3 ± 0.7 | -3.8 ± 0.7 | -5.4 / -3.0 / +0.3 |

**What it means**
- **Against a defender, the learned passers keep a clear lead and the fixed plan does not.** The plan always sends the same robot to feed and cannot react. The coaches choose again each time.
- **Pace decides, not defense.** From matched to matched+1s, C63 goes from +15.2 to -9.3. The low, centre and high defender hardly differ.
- **How many passes are needed?** In matched the plan throws 27 passes per match and gains 8 to 13. In matched+1s it throws 23 to 24 and gains nothing. The best real alliances
  were counted at 20 to 28 long passes, the average two-feeder alliance at 18.6. So passing pays here only for the fastest feeders known.
- C63 throws 60 passes in matched, in two hops. Its feeder alone makes about 30 to 35 of them, still above any real count. Its +15.2 is an upper bound.
- N62 passes little. Most of its lead is not from passing: it stays ahead in the settings where blocking its passes changes nothing.
- With the old physics the defender hurts passers more and non-passers less (they win by 40). The provisional model reverses this, so **the answer against a defender depends on that model.**
- The old handwritten `relay` loses by about 20 everywhere. Over 15 of its passes are stolen. It says nothing about good passing.

**Limits.** Three passers, picked for passing. None trained against a defender or at this pace; [Test 7](crescendo-7-pace.md) does that. Real bounce, roll and pass time were never measured.

Files: `simulation-results/studies/crescendo-3-defender/`: `panel-974000-*.json` with `panel.sha256`, `tables.txt` (SHA-256 `108ddb001d347610...`), `score.py`, and one recorded match per passer
at matched pace, `trace-C63.txt`, `trace-N63.txt`, `trace-N62.txt`. In those matches no robot stood longer than 11 s without an event.
