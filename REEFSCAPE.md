# REEFSCAPE 2025

Rules follow the official [2025 game manual](https://firstfrc.blob.core.windows.net/frc2025/Manual/2025GameManual.pdf) with [Team Updates 01–21](https://firstfrc.blob.core.windows.net/frc2025/Manual/TeamUpdates/TeamUpdate-Combined.pdf). Playoff strategies, robots and score checks use the public sources below. The model is for comparing strategies, not certified scorekeeping.

## Engine audit

Each fixed row has a test in `tests/reef-playoff-tests.mjs`. Results for existing 2025 projects changed because of these fixes. Saved robots, AUTO routes and version 1 policies still load.

| Item | Manual or match data | Simulator before | Status |
| --- | --- | --- | --- |
| Field, REEF center, starting line, REEF ZONE depth, BARGE depth, CAGE spacing | Manual §5; [field constants](https://raw.githubusercontent.com/Mechanical-Advantage/RobotCode2025Public/main/src/main/java/org/littletonrobotics/frc2025/FieldConstants.java) | Matched | Already correct |
| Side of the field | PROCESSOR on the drivers' right. NET, CAGES and BARGE ZONE on their left | All on one side | Fixed |
| Staged CORAL marks | 1.829 m apart | 1.675 m apart | Fixed |
| REEF ZONE shape | Hexagon | Circle | Fixed |
| Match timing; CORAL, ALGAE, LEAVE and BARGE points; ranking points | 15 / 3 / 135 s; 3-4-6-7 and 2-3-4-5; 6 / 4; 3; 2-6-12 | Matched | Already correct |
| Piece counts, preloads, supply, one CORAL plus one ALGAE | 126 CORAL, 18 ALGAE | Matched | Already correct |
| PROCESSOR ALGAE goes to the opposing human player | §5 | Matched | Already correct |
| ALGAE blocking | Alternating low and high. Low blocks L2 and L3, high blocks L3 ([discussion](https://www.chiefdelphi.com/t/494579)) | Low and high faces swapped, and low blocked only one level | Fixed |
| L1 capacity | No useful limit. Highest seen in 278 playoff scores is 27 | Limited by supply | Already correct |
| G427 zone contact | Applies while an opponent touches a robot in its own zone | Checked only at first touch | Fixed, once per contact |
| G425 pinning | 3 s, then minor and later major fouls | Missing | Fixed. Defenders usually release at 1.5 s |
| G403, G421, G428 | Manual §7 | Matched | Already correct |
| G418 opponent CAGE contact | Not allowed | Routes ran through opponent CAGES | Fixed by routing. Contact itself is not scored |
| Defense | Legal outside protected zones | Robots with the Defense role never defended | Fixed |
| Traffic | Partners share a REEF without wedging | Partners could lock together at a STATION, slide along together or stick to the REEF | Fixed. A rare stop of about 4 s remains in crowded matches |
| Bumper contact | Robots push and slide | Contact removed 40% of speed every step | Fixed |
| Loose pieces at walls | Reachable | Some gave "Route blocked" forever | Fixed |
| Red and blue symmetry | Even | Red always moved first | Fixed. 40-match mirror tests are even |
| Random seeds | Independent matches | Neighboring seeds shared early draws | Fixed |
| Scoring after time | Only BARGE and settled pieces | Matched | Already correct |
| Climb timing | Start late enough to score, early enough to hang | No REBUILT-style time cap. A fixed return time worked | Already correct. The playoff controller computes its own |

**Still simplified:** one climb attempt per robot; supply shared by both STATIONS; CAGES are not solid but slow traffic to 2.5 m/s; placement is a timed success chance with no 3D mechanism; cards, tipping, entanglement and referee judgment are not modeled.

## Real playoff scores

I read every playoff score breakdown from the [2025 Championship](https://www.thebluealliance.com/event/2025cmptx) and its eight divisions on The Blue Alliance: 139 matches, 278 alliance scores. Simulated rows average 30–40 seeds with the built-in controller.

| Per alliance | Total | AUTO | L4 / L3 / L2 / L1 | NET / PROCESSOR | BARGE |
| --- | --- | --- | --- | --- | --- |
| Real, Einstein (32) | 261 (10th–90th: 223–293) | 62 | 12.0 / 11.7 / 10.9 / 15.1 | 8.8 / 0.0 | 29.7 |
| Real, all playoffs (278) | 242 (205–275) | – | 11.9 / 11.8 / 10.4 / 7.7 | 8.7 | 28.7 |
| Simulated 2910 + 1323 + 4272 styles | 262 | 53 | 12.0 / 12.0 / 12.0 / 15.4 | 8.8 / 0.0 | 33.7 |
| Simulated 1690 + 4414 + 2056 styles | 284 | 61 | 12.0 / 12.0 / 12.0 / 26.2 | 9.1 / 0.0 | 28.7 |
| Simulated mixed presets (six alliances) | 192–237 | 28–48 | 12.0 / 11.9 / 8.7 / 1.5 | 8.9 / 0.0 | 28.8 |

The strongest simulated alliance scores near the real 90th percentile, mainly from L1. Mixed alliances score slightly low. I tuned driver speed, alignment and handling times to reach these values. Rules were not tuned.

## Playoff archetypes

Every preset is an approximation named after the robot that inspired it. CORAL, NET and climb rates come from a least-squares split of 500 division qualification matches across alliance partners, so they are estimates of each robot's share.

| Preset | Basis | CORAL (AUTO) | NET | Deep climb |
| --- | --- | --- | --- | --- |
| 2910-style all-rounder | Champion; [team recap](https://frcteam2910.org/2025/05/07/2025-recap-post/) | 22.9 (3.6) | 3.8 | 10 of 10 |
| 1323-style floor cycler | Champion | 21.8 (3.3) | 3.6 | 9 of 10 |
| 1690-style suction cycler | Einstein finalist | 20.0 (3.9) | 2.9 | 10 of 10 |
| 2056-style algae cycler | [Team binder](https://2056.ca/wp-content/uploads/2025/05/OPR25-2056-Technical-Binder.pdf) | 21.9 (3.9) | 5.3 | 8 of 10 |
| 4414-style overhead cycler | Einstein finalist; [build thread](https://www.chiefdelphi.com/t/493581) | 19.8 (2.2) | 2.9 | 8 of 11 in playoffs |
| 254-style quick climber | [Team binder](https://media.team254.com/2025/09/985607eb-2025-Tech-Binder-254.pdf) | not measured | not measured | not measured |
| 5449-style coral specialist | Division playoffs | 16.3 (3.0) | 1.0 | 7 of 10 |
| 6238-style net specialist | Division | 5.6 (1.4) | 6.0 | 6 of 10 |
| 4272-style third partner | Champion; [build thread](https://www.chiefdelphi.com/t/477934) | 13.8 (2.4) | 1.4 | 9 of 10 |
| 2158-style defender | [Defense discussion](https://www.chiefdelphi.com/t/493196) | not measured | not measured | not measured |

Strategy findings used for the action list:

- Winning alliances filled L4, L3 and L2, then used L1 as an overflow. NET was preferred to PROCESSOR, which gives the opponent a shot ([high-level play](https://www.chiefdelphi.com/t/482048)).
- Ground intakes with CORAL rolled in by the human player gave the shortest cycles, below about 4.5 s for the best robot ([discussion](https://www.chiefdelphi.com/t/495995)).
- Taking opposing ALGAE swings about 8 points per piece, but reviews disagree on its value ([3128 review](https://www.chiefdelphi.com/t/frc-3128-reefscape-strategy-postseason-review/501535), [season review](https://www.chiefdelphi.com/t/499842)).
- Defense had low impact at Championship. Station blocking and shadowing scorers did appear ([examples](https://www.chiefdelphi.com/t/493196)).
- Fast deep climbs were normal. 2.3 of 3 robots per playoff alliance hung deep.

### Sourced and estimated parameters

| Parameter | Status |
| --- | --- |
| 254 drive speed 13.2 ft/s; 2056 drive speed 15 ft/s | Sourced from team binders |
| 2910 climb 1.5 s | Sourced ([Onshape](https://www.onshape.com/en/blog/spectre-2025-first-world-championship-robot-built-in-cloud-native-cad)) |
| 254 climb 2 s | Sourced as under 1 s to engage plus under 1 s to winch |
| Climb success | From the match data above, rounded or blended with playoffs. 254 and 2158 estimated |
| AUTO CORAL count | Planned route set near the match data; misses reduce it |
| CORAL pickup type | Sourced for 254, 2056, 4414 and 4272; estimated for the rest |
| Size, other speeds, acceleration, driver speed factor | Estimated |
| Intake, alignment, placement and ALGAE times | Estimated, then tuned to the real totals above |
| CORAL and NET success, human-player NET success (60%), failure rate | Estimated |

## Controllers and training

Robots saved without a CORAL pickup keep the original controller. Robots with one use the playoff controller in `reef-tactics.js`, which picks the best target for each of 13 actions:

Score L4, Score L2 / L3, Score L1, Station CORAL, Floor CORAL, Clear own ALGAE, Loose ALGAE, Raid ALGAE, NET, PROCESSOR, Defend scorer, Block station, Climb.

An action is available only when it is possible now: for example, L4 needs a held CORAL and an open branch, and a raid needs a free REEF face and no partner past midfield. The built-in controller compares points per second. Its three 0–1 settings (Algae, Defense, Raid) are stored in `reefTuning`. A version 2 learned policy scores the same actions from 21 match features. Paths, avoidance and mechanism timing stay with the simulator. Version 1 policies and the older build search still work.

Presets carry one AUTO route per starting position in `autoRoutes`. Editing a route in Robot Builder replaces it with one `autoPath`.

### Training check

One run used all ten presets, 36 paired trials per challenger, Hall of Fame on and 400 generations: 288,000 training matches plus 4,800 championship matches. Results below use fresh seeds, identical hardware and both colors, with 1,400 matches per row. The ± values are 95% intervals.

| Matchup | W–L–T | Average margin |
| --- | --- | --- |
| Champion (generation 140) vs start | 978–374–48 | +10.2 ± 1.1 |
| Generation 400 vs start | 975–367–58 | +10.4 ± 1.0 |
| Generation 400 vs champion | 684–658–58 | −0.3 ± 0.8 |

Championships were won at generations 10, 30 and 140, and later generations only matched that champion. Defensive choices fell from 9% to under 1%. The 2158-style defender, 6238-style net specialist and 4272-style third partner stopped defending, and the 5449-style coral specialist moved from station CORAL to ALGAE and NET. PROCESSOR was never worth choosing. Five presets ended with a learned policy; the other five changed the built-in settings.

Much of the gain comes from robots leaving defense, which this simulator may undervalue, so treat that result as a property of the model rather than advice.

A change is accepted when its average gain is at least one standard error, so some accepted changes are luck. The count of accepted changes is not a measure of progress; the championship and the table above are.

## Files

`reefscape.js` rules, motion and scoring · `reef-field.js` geometry and routes · `reef-tactics.js` controllers · `reef-policy.js` policies · `reef-robots.js` presets · `reef-training.js` training adapter · `reef-view.js` drawing · `reef-planner.js` AUTO editor · `reef-lab.js` build search.

Run `node --test tests/reef-tests.mjs tests/reef-playoff-tests.mjs` for the 2025 checks.
