# Crescendo 4: two feeders and a finisher

**Status: finished 2027-01-01. Training inside the plan adds 8 points to it, in all four pairs, and the plan still wins at a real pace. One camping opponent beats it.**

**First status: protocol fixed 2027-01-01, before either panel was opened.** Not in the original list. It came from comparing the coaches with real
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

### Result of part A, 2027-01-01
The plan over a coach against the same coach, 400 fixtures. Outputs `a-*.json`, log `part-a.log`, program commit `1fa5111`, SHA-256 `ac85715f...5cf3d14`.

| | s41 | s42 | s51 | s52 |
| --- | --- | --- | --- | --- |
| **Normal** | +12.7 ± 0.9 | +12.3 ± 0.9 | +12.5 ± 0.9 | +7.8 ± 0.8 |
| Landing scatter x 1.5 | +9.3 ± 0.9 | +9.6 ± 1.0 | +9.2 ± 0.9 | +4.5 ± 0.9 |
| Landing scatter x 2 | +5.0 ± 1.0 | +5.5 ± 1.0 | +5.6 ± 0.9 | +0.3 ± 0.9 |
| Defender model on, nobody defends | +11.2 ± 1.0 | +11.3 ± 1.0 | +12.7 ± 1.0 | +7.8 ± 0.9 |

Defender model on, against `cycle` with a full-time defender: with the plan +15.0 ± 1.0 (s41) and +13.2 ± 1.0 (s42), without it +16.2 ± 0.9 and +15.2 ± 0.9.

So the hand-made plan wins on fresh matches against a coach that does not react. Against a
defender it is a little worse than cycling (same fixtures: -1.2 ± 1.2 for s41, -2.1 ± 1.3 for s42), and the review below shows that
one camper beats it.

**Part A had already been opened when the review below arrived.** Its rows are kept as written. The camper and rolling notes get their own panel.

## Review, 2027-01-01
An independent review found no fault in the training code, and three reasons not to call the +12 a strategy gain yet:

- **One camping opponent beats the plan.** With one robot waiting at the landing spot the plan goes from +13.0 to -11.4 ± 1.6. The plan always uses one landing
  spot and never reacts.
- **Landings are kind.** Notes that bounce off robots cut the gain to +7.7 ± 2.2, bounce plus roll to +4.6 ± 2.1. Those sizes are guesses.
- **99% of the passes cross our stage.** That needs a high lob. If passers had to throw around the stage, the plan loses.

So a fixed plan is not the goal. The next step is a coach that chooses between feeding and cycling, or between landing spots.

## Part B: does training inside the plan add anything?

| Arm | Start | Calls |
| --- | --- | --- |
| **R** | source, `+rule=p0/3/20,m` over both sides of every training match | 60,000, everything free |
| **C** | source, no plan | 60,000, everything free. The same runs as arm C of the [climb study](climb.md) |
| **C+plan** | each finished C with the plan laid over it | none |

Pairs 71 and 73 from warm/joint s41, 72 and 74 from s42, same seed in R and C. Normal physics, official margin only. All on Linux, one run at a time.

Panel 989000-989399, once, after all eight runs:
- Primary, both needed for the claim "training adds something": R against its own start (`R/sNN.coach.json@0`), and R against C+plan, same pair.
- R, C+plan and the start each against the same outsiders: the plain source, `cycle`, and a source with a camper.
- R against its start with rolling and bouncing notes, if that option exists by then.
- Secondary: R against C ("taught plan plus training"); R against C with scatter 2 and with the defender model.
- Passes, relays, steals, amp and amplified notes. Two sources, so four pairs are not four independent cases.
- R only trains against other feeding alliances. If it loses to C+plan against `cycle` but not in direct play, that may be the reason.

Command, pair 71: `trial coach learn joint R 71 60000 +from=S +rule=p0/3/20,m`. The file remembers its rule and always plays with it.

## Real pass data, found 2027-01-01
Counted again by the orchestrator from the [public scouting files](https://github.com/wildstang/2024_scouting_data) of one championship division, 250 qualification alliance-matches
(`simulation-results/studies/dev/pass-data/newton.py`; raw counts by people, with errors):

| Long passes by the alliance | Alliance-matches | TELEOP notes scored |
| --- | ---: | ---: |
| 0 | 26 | 14.5 |
| 1-7 | 94 | 13.5 |
| 8-14 | 79 | 16.7 |
| 15-19 | 26 | 19.7 |
| 20-28, the most seen | 25 | 22.2 |

- **Our plan passes about 34 times per match, more than any of these.** So the simulator makes feeding too easy or too fast, and +12 is probably too high.
- Alliances that passed more also scored more. That fits the plan, but better robots do both, so it proves nothing.
- Nobody published a measured landing scatter, roll distance or recovery rate. One annotated pair of finals has 1 of 13 passes stolen. The sizes in our tests stay guesses.

## Added to part B before its panel was opened (2027-01-01)
Test 2 showed that the gain of passing depends on tempo. Part B is therefore also played in the "matched" setting of [Test 3](crescendo-3-defender.md): traffic and defender model at
centre, drive speed 0.7, one more second for every pass. R against C with the plan, against C without it, against its start and against `cycle`. The coaches did not train in it.
The primary comparison stays the one in normal physics. Only what holds in both settings is called a result about real feeding.
The scoring program is the one of Test 3. With the pass time off it gives the same results as before.

## Result of part B
Panel 989000-989399, played once after all twelve Linux runs. Fixture intervals per pair, t interval over four pairs (two sources).

| | 71 | 72 | 73 | 74 | Over pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Primary: R against its start** | +8.4 ± 0.9 | +14.4 ± 0.9 | +7.9 ± 0.9 | +11.6 ± 1.0 | **+10.6 ± 4.8** |
| **Primary: R against C+plan** | +3.6 ± 0.8 | +11.5 ± 0.9 | +7.0 ± 0.9 | +8.9 ± 0.9 | **+7.7 ± 5.3** |
| R against C | +12.9 ± 0.9 | +16.8 ± 0.9 | +14.5 ± 0.9 | +16.6 ± 0.9 | +15.2 ± 3.0 |
| R against `cycle` | +36.9 | +40.5 | +34.6 | +37.3 | +37.3 ± 3.8 |
| C+plan against `cycle` | +35.6 | +34.0 | +33.7 | +34.8 | +34.5 ± 1.3 |
| **R against a camper** | -8.1 ± 0.9 | -5.0 ± 0.9 | -8.2 ± 0.9 | -7.3 ± 0.9 | **-7.1 ± 2.4** |
| C+plan against a camper | -8.6 | -9.7 | -9.1 | -8.7 | -9.0 ± 0.8 |
| C against a camper | +26.1 | +24.9 | +25.4 | +24.4 | +25.2 ± 1.1 |

| R against C in other physics | Over pairs | R against C+plan |
| --- | ---: | ---: |
| Roll and bounce 0.5 m | +11.5 ± 3.1 | +7.7 ± 5.5 |
| Scatter doubled | +8.1 ± 3.8 | |
| Defender model on, nobody defends | +15.0 ± 4.3 | |
| **Matched: traffic, speed 0.7, one more second per pass** | **+16.2 ± 9.7** | +13.0 ± 19.2 |

- **The planned claim holds:** training adds something to the hand-made plan. Most of it shows against other feeding alliances, where R trained. Against `cycle` R is only 2.8 ± 4.1 better than C+plan, which is not settled.
- **The plan gains at a real pace too**, 11 to 25 points in every pair, at about 27 passes per match. [Test 3](crescendo-3-defender.md) shows that this gain ends near 23 passes, and that the plan loses to cycling against a full-time defender.
- **A camper still beats it.** Training did not help, because R never met one and the plan always uses the same landing spot. Against a camper cycling is worth 32 points more than R.
- R throws 33 to 34 passes per match in normal physics, more than any real alliance counted (28).
- **Practical reading:** feed when nobody waits at the landing spot, and stop as soon as somebody does. That is what the [switch](crescendo-5-switch.md) does.

Files: `simulation-results/studies/crescendo-4-feeding/part-b/`: `tables-feed.txt` (SHA-256 `467cd2449c4dfb62...`), `feed-*.json` with `panel.sha256`, `inputs.sha256`, `score.py`.
