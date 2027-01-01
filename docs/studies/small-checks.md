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
