# Crescendo 4: two feeders and a finisher

**Status: protocol fixed 2027-01-01, before either panel was opened.** Not in the original list. It came from comparing the coaches with real
2024 Einstein matches, and it is the strongest form so far of the idea that an amp coach which also passes would overtake the cyclers.

## Where it comes from
- Report: `simulation-results/studies/dev/einstein-2024/report.md`. The best Einstein alliance put 90% of its TELEOP speaker notes in amplified windows, our coach 66%.
- **The plan**, rule `p0/3/20,m` in `rules.rs`: until 20 s before the end, two robots carry from the source side and pass to our amp corner. The
  third stays home and finishes. A loaded robot near home fills the amp first. The trained coach decides everything else.
- It was chosen from about 45 hand-made settings on development fixtures. One feeder loses, two win.
- Repeated by the orchestrator on 60 other fixtures (640500-640559):

| Against its own coach | s41 | s42 |
| --- | --- | --- |
| Normal | +12.6 ± 2.4 | +12.6 ± 2.1 |
| Every robot has an amp | +10.3 ± 2.0 | +8.1 ± 2.0 |
| Landing scatter doubled | +6.0 ± 2.3 | +4.1 ± 2.5 |
| Defender model on, nobody defends | +10.8 ± 2.7 | |

Against `cycle` with a full-time defender, feeding wins by 15.0 ± 2.2 and plain s41 by 19.4 ± 1.9. So a defender still makes cycling better.

- **Known weakness:** passed notes do not bounce or slide in the simulator, and no opponent was trained to steal them. This plan is taught, not discovered.

## Part A: does the hand-made plan win on fresh matches?
Panel 988000-988399, 400 colour-swapped fixtures, once. Joint coaches s41, s42 (Windows), s51, s52 (Linux, normal physics): plan over the coach against the same coach.

- Primary: normal physics, four values.
- Same rows with scatter 1.5 and 2, and with the defender model at its centre setting.
- With the defender model, plan and plain coach of s41 and s42 each against `dedicated`.

## Part B: does training inside the plan add anything?

| Arm | Start | Calls |
| --- | --- | --- |
| **R** | source, `+rule=p0/3/20,m` over both sides of every training match | 60,000, everything free |
| **C** | source, no plan | 60,000, everything free. The same runs as arm C of the [climb study](climb.md) |
| **C+plan** | each finished C with the plan laid over it | none |

Pairs 71 and 73 from warm/joint s41, 72 and 74 from s42, same seed in R and C. Normal physics, official margin only. All on Linux, one run at a time.

Panel 989000-989399, once, after all eight runs:
- Primary: R against C+plan, same pair. It asks whether practice inside the plan beats adding the plan afterwards.
- Secondary: R against C ("taught plan plus training"), all against `cycle`, R against its own start, and R against C with scatter 2 and with the defender model.
- Passes, relays, steals, amp and amplified notes. Two sources, so four pairs are not four independent cases.
- R only trains against other feeding alliances. If it loses to C+plan against `cycle` but not in direct play, that may be the reason.

Command, pair 71: `trial coach learn joint R 71 60000 +from=S +rule=p0/3/20,m`. The file remembers its rule and always plays with it.
