# CRESCENDO 2024

Rules source: the official [2024 Game Manual](https://firstfrc.blob.core.windows.net/frc2024/Manual/2024GameManual.pdf), sections 5 to 7. Strategy and calibration sources are linked below. The simulator plays playoff matches.

## Rules used

| Topic | Values |
| --- | --- |
| Field | 54 ft 3¼ in by 26 ft 11¼ in. AMP center 4 ft 1½ in from the alliance wall, SUBWOOFER 3 ft deep, STAGE 10 ft 1 in from the wall, STAGE core clearance 2 ft 4¼ in |
| NOTES | 107: 45 in each SOURCE, 3 in each WING, 5 on the center line, 6 preloads. A robot controls one (G403, G409) |
| Timing | 15 s AUTO, 3 s delay, 135 s TELEOP |
| NOTE points | AMP 2 in AUTO, 1 in TELEOP. SPEAKER 5 in AUTO, 2 in TELEOP, 5 amplified |
| Other points | LEAVE 2, PARK 1, ONSTAGE 3 (4 SPOTLIT), HARMONY 2, TRAP 5, foul 2, tech foul 5 |
| Amplification | Two AMP NOTES buy 10 seconds or four NOTES. The bank holds two, and NOTES scored during an amplification are not banked |
| Bonuses shown | MELODY at 25 NOTES and ENSEMBLE at 10 STAGE points with two robots ONSTAGE. These are Championship thresholds and do not affect playoff scores. MELODY includes AUTO and TELEOP AMP and SPEAKER NOTES. Earlier results omitted AUTO, so compare ranking points only within the same rule revision |
| Contact rules | G405 AUTO crossing, G420 pin (5 s), G422 PODIUM (until the last 20 s), G423 SOURCE and AMP zones, G424 STAGE zone (last 20 s) |

NOTE and STAGE coordinates come from team 1678's published [field layout code](https://github.com/frc1678/C2024-Public), checked against the manual's drawings.

## What real playoffs looked like

I parsed the score breakdowns of all 135 division and Einstein playoff matches at the 2024 Championship from The Blue Alliance ([Einstein](https://www.thebluealliance.com/event/2024cmptx), and event codes `2024arc`, `2024cur`, `2024dal`, `2024gal`, `2024hop`, `2024joh`, `2024mil`, `2024new`). These are alliance totals, not robot statistics. The simulated column is 300 seeds of random preset lineups under the built-in controller. The "learned" column is the untrained starting policy.

| Per alliance | Divisions (240) | Einstein (30) | Built-in | Learned |
| --- | --- | --- | --- | --- |
| Total | 125.0 | 130.4 | 122.9 | 128.7 |
| 10th / 50th / 90th percentile | 91 / 125 / 155 | 95 / 127 / 165 | 96 / 126 / 147 | 106 / 133 / 148 |
| AUTO points | 33.9 | 39.0 | 36.9 | 36.9 |
| AMP NOTES, TELEOP | 8.8 | 9.0 | 10.1 | 10.6 |
| SPEAKER NOTES, plain | 1.9 | 1.4 | 1.3 | 2.0 |
| SPEAKER NOTES, amplified | 12.8 | 13.2 | 11.4 | 13.2 |
| Robots ONSTAGE | 1.75 | 1.70 | 1.84 | 1.98 |
| TRAP | .45 | .37 | .38 | .41 |
| HARMONY | .07 | .10 | .02 | .01 |
| Foul points received | 6.1 | 5.1 | 7.2 | 2.1 |

The standard deviation is 21 simulated and 25 real, so blowouts are rarer in the model. AMP scoring is about 15% high. Two values were tuned to reach this fit: referees call 30% of protected contacts, and 14% of AUTO pickups fail. General pace, loading time and climb chance were also set against these averages. No rule was changed.

## Strategies and archetypes

- [Annotated Einstein finals](https://www.chiefdelphi.com/t/analysis-of-2024-einstein-finals/465032): time between scores was usually about 12 s. The delayed share of TELEOP in final 2 was 19% for one alliance and 30% for the other. 1323 passed 10 times in final 1, 321 played defense, and both alliances took passed or missed NOTES.
- [Meta at Champs](https://www.chiefdelphi.com/t/meta-at-champs/461634) and [Viability of passing](https://www.chiefdelphi.com/t/viability-of-passing/453718): feeding, cycling and defense as competing plans, with feeder, scorer and defender splits.
- [The SOURCE choke point](https://www.chiefdelphi.com/t/effective-crescendo-defense-the-source-choke-point/457036): defend the trip to the SOURCE instead of the shot. This is `Defend source`.

Every preset is an approximation named after the robot that inspired it. Only the values in the "sourced" column were published. **All other parameters are estimates**, including accuracy, shot range, driver factor, intake, SOURCE, AMP and TRAP times, and climb and TRAP chances.

| Preset | Based on | Sourced |
| --- | --- | --- |
| 254-style turret | [Vortex binder](https://media.team254.com/2024/10/8f2607a0-2024-Tech-Binder.pdf). Turret, shoot on the move, elevator for AMP and TRAP | 18 ft/s; 27 in frame (34 in with estimated bumpers); climb under 2 s (2.5 s used) |
| 1690-style cycler | [Doppler reveal](https://www.chiefdelphi.com/t/orbit-1690-presents-2024-robot-reveal-doppler/455350). World champion scorer | 5.6 m/s measured |
| 1678-style ferry shooter | [Published code](https://github.com/frc1678/C2024-Public) with separate ferry shot maps. Its alliances averaged 156.5 points | Passing as a main mode |
| 1323-style feeder | Annotated finals | Feeder role |
| 2910-style moving shot | [Published code](https://github.com/FRCTeam2910/2024CompetitionRobot-Public). Turret and moving-shot compensation | 16 ft/s; 28 by 26 in frame. Its code gates shots at 8 m; the preset uses 6.4 m |
| 2056-style low rider | [Technical binder](https://2056.ca/wp-content/uploads/2024/05/OPR24-2056-Technical-Binder.pdf). Low robot, under-bumper intake | 16 ft/s ("over 16") |
| 4522-style amp cycler | Annotated finals. World champion second scorer | Cycling role |
| 1477-style harmony | Its alliances averaged .67 HARMONY per match | HARMONY as a specialty |
| 321-style defender | Annotated finals and [published code](https://github.com/RoboLancers/321-Crescendo-2024). World champion defender | Defense role |
| Average | A generic playoff partner | None |

## Implementation

- `crescendo.js`: field data, validation, routes, AUTO programs, the seeded 0.05 s simulation and scoring. Frames are saved every 0.1 s.
- `crescendo-policy.js`: 12 activities scored from 38 features, including what partners are doing, passes in the air, steal risk and the built-in controller's own choice. Earlier 30-feature policies still load and play the same. Impossible activities are masked.
- `crescendo-robots.js`: presets and the default lineup, which follows the Einstein finals with 2056 in place of 294.
- `crescendo-training.js`, `crescendo-view.js`, `crescendo-ui.js`: training adapter, field drawing and page text.

The activities are Collect source, Clean up wing, Collect centre, Steal notes, Speaker, Amplified speaker, Amp, Ferry, Defend scorer, Defend source, Climb and Trap. The built-in controller compares expected points per second and has three settings: amp focus, defense and ferry. AUTO offers Near notes, Centre race, Preload only, and Adaptive, which splits staged NOTES between partners. Robots also accept custom `autoPath` commands, but there is no visual editor for them.

## Strategy checks

Each row changes one alliance's starting policy and plays 120 matches against the unchanged policy on identical hardware and both colors. The 95% margin of error is about 5 points.

| Change | Margin |
| --- | --- |
| Two robots ferry often | +12 |
| One robot ferries often | +3 |
| Never use the AMP | −39 |
| Never wait for amplification | −11 |
| Never clean up the wing | −8 |
| All robots only shoot / only AMP | −38 / −62 |
| One full-time defender | −30, or −16 against a ferrying alliance |
| Two full-time defenders | −59 |

The ferrying rows only hold against the starting policy, which never steals. With 700 seed pairs one ferrier gained nothing clear (−1.3 to +2.1) and two gained +11.6 ± 2.1. The same kind of pair lost to the built-in controller by 9.6 ± 2.5, because it stole about 10 passes per match. With that stealing switched off, the pair won by 6.1 ± 3.0.

The 1678-style robot now has a `Ferry shooter` role, because its published code has separate ferry shot maps. It passes when an empty partner is near home and no thief is close: about 2.2 times per match, up from .04. This scores 2.5 ± 2.0 points worse in mixed lineups. It was kept because it matches the source, not because it wins.

No single plan dominates. A full-time defender lowers opposing TELEOP points by roughly 15 to 20%, close to the delays annotated in the finals, but costs more by not scoring. In the first Einstein final, the winning alliance's defender scored no TELEOP points, so the model probably undervalues defense.

## First training run: one robot at a time

This run used the earlier trainer, the 1678-style robot as `Balanced`, and all ten presets, 36 paired trials per challenger, Hall of Fame on and 400 generations: 288,000 training matches plus 4,800 championship matches. Results below use fresh seeds, identical hardware and both colors, with 1,400 matches per row. The ± values are 95% intervals.

| Matchup | W–L–T | Average margin |
| --- | --- | --- |
| Champion (generation 310) vs start | 815–561–24 | +4.1 ± 1.1 |
| Generation 400 vs start | 832–541–27 | +4.8 ± 1.1 |
| Generation 400 vs champion | 676–691–33 | −0.2 ± 0.7 |

The gain is real but small. Championships were won at generations 10 and 310. Two presets ended with a learned policy (1323-style feeder and 321-style defender), two kept the built-in controller, and six changed its settings. Both learned policies collect from the SOURCE and score; they almost never defend, steal or ferry.

A change is accepted when its average gain is at least one standard error, so some accepted changes are luck. The count of accepted changes is not a measure of progress; the championship and the table above are.

## Second training run: group challenges and a control

Two things changed. A robot moving to a learned strategy now starts by playing exactly like the built-in controller, instead of from generic weights. The trainer can also change two or three robots together (see `training-games.js`). To separate the two, a control run used the same code and the same total matches with group challenges off.

| Run | Generations | Training matches | Matches per generation | Titles won at |
| --- | --- | --- | --- | --- |
| First run | 400 | 288,000 | 720 | 10, 310 |
| Group challenges | 200 | 209,088 | 1,045 on average | 10, 20, 60, 170 |
| Control, no groups | 290 | 208,800 | 720 | 30, 140, 160, 220, 290 |

Championship matches are extra: 4,800, 2,400 and 3,480. Results below use new seeds, identical hardware and both colors, with 95% intervals. Rows marked * use 1,000 seed pairs, the others 700. "Start" is the new starting lineup.

| Matchup | W–L–T | Average margin |
| --- | --- | --- |
| Group generation 200 vs start | 968–402–30 | +13.1 ± 1.4 |
| Group generation 200 vs old champion (310) | 822–551–27 | +6.9 ± 1.3 |
| Group generation 200 vs old generation 400 | 803–565–32 | +5.6 ± 1.3 |
| Group champion (170) vs start | 1001–373–26 | +13.1 ± 1.3 |
| Group champion (170) vs old champion (310) | 844–526–30 | +6.7 ± 1.2 |
| Group champion (170) vs old generation 400 | 839–538–23 | +6.5 ± 1.2 |
| Group generation 200 vs its champion | 660–716–24 | 0.0 ± 1.0 |
| Control generation 290 vs start * | 1514–461–25 | +19.4 ± 1.4 |
| Control generation 290 vs old champion (310) * | 1334–637–29 | +14.4 ± 1.3 |
| **Group generation 200 vs control, equal matches** * | 743–1222–35 | **−10.1 ± 1.3** |
| Group generation 200 vs control generation 200 | 582–801–17 | −5.3 ± 1.4 |
| Group generation 100 vs control generation 100 | 710–661–29 | +0.6 ± 1.2 |

Both new runs beat the first one with fewer matches, so starting from the robot's own play is the likely reason. Partner inputs and the 1678 role also changed, and were not tested separately. **Group challenges did not help.** Each kind of run was done once, so part of the gap between them may be luck.

**No teamwork strategy appeared.** 800 groups were tested, 59 passed the first check and 21 were kept. Tested again part by part, none gained measurably more together than the sum of its parts. In 13 of the 21, at least one member's change had no effect at all. The largest gain (+16 ± 11 at generation 4) came from the defender giving up defense to score, worth +20 ± 11 alone. Only 3 of 423 planned combinations were kept, against 18 of 377 random ones.

**Ferrying came back only slightly.** Passes per alliance were about 6 at the start, 0.2 for the old champion, 0.5 at old generation 400, 1.0 at group generation 200, 0.2 for the group champion and 0.6 for the control. Switching ferrying off in group generation 200 cost only 0.8 ± 0.7. In the control, passing lasted to generation 100 (6.8 per alliance) and then died out, so it was no longer lost through a bad conversion.

Per robot and match, from match results:

| Robot | Passes: start → group 200 | Steals | Defense time, s | AMP time, s |
| --- | --- | --- | --- | --- |
| 254-style turret | 0 → 0 | .22 → .33 | 0 → 0 | 5.4 → .2 |
| 1690-style cycler | 0 → 0 | .25 → .39 | 0 → 0 | 6.1 → 5.9 |
| 1678-style ferry shooter | 2.7 → 0 | .23 → .35 | 0 → 0 | 5.0 → 5.5 |
| 1323-style feeder | 17.5 → 1.9 | .15 → .69 | 0 → 15.4 | 1.5 → 4.8 |
| 2910-style moving shot | 0 → 0 | .24 → .36 | 0 → .1 | 5.5 → 5.3 |
| 2056-style low rider | 0 → 1.2 | .25 → .20 | 0 → 1.3 | 5.5 → 4.7 |
| 4522-style amp cycler | 0 → 0 | .18 → .42 | 0 → 8.5 | 5.3 → 4.5 |
| 1477-style harmony | 0 → 0 | .19 → .34 | 0 → 0 | 6.1 → 6.1 |
| 321-style defender | 0 → 0 | .09 → .29 | 108.5 → .1 | 1.5 → 7.1 |
| Average | 0 → 0 | .13 → .28 | 1.6 → 1.2 | 7.1 → 7.2 |

## Limits

This is a planar comparison model, not a physics recreation. Robots are circles. Shots, passes, climbs and TRAP attempts are success chances, with no NOTE flight or chain physics. A NOTE in the air cannot be blocked. HIGH NOTES set a fixed 13% SPOTLIGHT chance, matching 63 of 475 climbs in the parsed matches. HARMONY only happens when a partner already hangs. G404, G414 and G421 are avoided by the controllers instead of being called. Cards, surrogate rules, Coopertition and qualification ranking are not modeled. Trained strategies depend on these assumptions.

## Verification

`node --test tests/crescendo-tests.mjs` covers repeatability, recorded and headless parity, NOTE conservation in every frame, single possession, scoring, amplification, climbs, action masks, activity effects, AUTO programs, presets and one training generation.
