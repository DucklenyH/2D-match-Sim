# Crescendo 5: a coach that switches between feeding and cycling

**Status: part A fixed 2027-01-01 before its panel was opened.** It follows from the [feeding study](crescendo-4-feeding.md), where one camper beat the fixed plan.

**The switch** (rule `P0/3/20,m,h`, hand-set, chosen on development fixtures): decide every 3 s; feed unless an opponent has stood near the landing or near a feeder for a while.
Development report: `simulation-results/studies/dev/plan-chooser/report.md`.

## Part A: does the hand-set switch hold up on fresh matches?
Panel 990000-990199, 200 colour-swapped fixtures, once. Joint coaches s41, s42, s51, s52. Own plan: cycle (the plain coach), feed (`P0/3/20,m`), switch. Every opponent uses the same coach.

- Seven opponents: plain coach, feeder, camper (`T`), camper that follows the landing (`U`); and with the defender model on: plain coach, `dedicated`, guard rule (`g`).
- Two landing settings: kind (no roll or bounce) and rougher (`TRIAL_ROLL=0.5 TRIAL_BOUNCE=0.5`). The sizes are guesses.
- **Primary:** switch minus cycle on the equal mix of the seven, per coach and landing setting, paired by fixture.
- Also switch minus feed on the mix, and every opponent apart. The mix is a choice, not a measured share of real opponents: report how the answer changes without the two campers.

Command: `simulation-results/studies/crescendo-5-switch/part-a.py`.

### Result, 2027-01-01
Output `a-rough*.json`, table of every opponent in `part-a.txt`. Each interval covers 200 fixtures of one coach.

| Coach | Switch minus cycle, kind landings | The same, rougher landings | Switch minus feed, kind | Rougher |
| --- | --- | --- | --- | --- |
| s41 | +1.5 ± 0.7 | -1.5 ± 0.7 | +6.9 ± 0.5 | +6.9 ± 0.6 |
| s42 | +2.2 ± 0.7 | -0.7 ± 0.7 | +8.1 ± 0.5 | +8.5 ± 0.6 |
| s51 | +2.1 ± 0.8 | -0.4 ± 0.8 | +7.4 ± 0.5 | +7.6 ± 0.5 |
| s52 | +0.1 ± 0.7 | -2.8 ± 0.7 | +7.9 ± 0.6 | +8.8 ± 0.6 |
| **Without the two campers, switch minus cycle** | +3.5 to +6.1 | +0.2 to +3.3 | | |

- **On the chosen mix, switching against cycling is not settled.** It gains 0 to 2 points if passes land kindly and loses 0 to 3 if they roll and bounce 0.5 m.
- **Switching is the safest plan.** Worst result against any of the seven, over the four coaches:

| | Cycle | Feed | Switch |
| --- | ---: | ---: | ---: |
| Kind landings | -14.3 (a feeder) | -16.9 (a camper) | -1.2 |
| Rougher landings | -10.1 (a feeder) | -18.4 (a camper) | -2.9 |

- It beats the fixed feeding plan by 7 to 9 points on the mix, because it gives up feeding when a camper stands at the landing.
- Cycling already beats both campers by about 25, since a camper does not score. That drives the mix. The worst-case table was not planned before the panel was opened.
- The plan passes more often than any real alliance that was scouted (see the feeding study), so the gains against a plain coach are probably too high.
