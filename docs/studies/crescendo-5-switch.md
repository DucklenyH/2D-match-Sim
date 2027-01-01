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
