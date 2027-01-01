# REBUILT 2026 qualification simulator

Drivebase starts with REBUILT. Run start.cmd and open http://127.0.0.1:4173. The only season reference is the supplied 2026GameManual.pdf revision TU22. No online game data, prior-season profiles, team results or third-party strategy findings are used. All hypothetical performance and policy choices below are estimates to vary in experiments.

## Program AUTO

In Robot Builder choose a preview station. The station default adjusts to the assigned starting lane. Click Clear and click the half-field to append timed targets. A custom program keeps the same coordinates across stations, rotated for blue. Adjust the coordinates in feet and durations in tenths of a second. Drive pushes loose pieces. Intake runs during travel and while waiting at the point. Drive and Intake use timed cubic paths with a shared velocity at each waypoint. Tighter corners reduce the target speed. Reversals, repeated points and route ends specify zero speed. Shoot uses a braking approach and waits for alignment below about 1.15 ft/s. Hover over a step number for planned exit speed. The reference path can differ from actual travel if time, traction or space runs out. Unused time is idle. AUTO climb takes over during its return window. A blocked step times out on schedule. Steering has no access to FUEL locations during AUTO.

Optimize path compares the original with 24 variations of coordinates and timing across four layouts, then compares the best against the original on ten additional seeds using alliance AUTO score. Action order stays fixed. Use optimized path and save the robot to keep a better candidate. The saved-robot Self-play screen searches timing, coordinates, lineup and TELEOP decisions together.

## TELEOP decisions

Robots reassess every second and at each phase change. They use their cargo, home and far-side FUEL, teammates, active opposing shooters, score, and time until their HUB opens. The strategy preference biases those choices. A custom playbook can override them for specific HUB and score states.

Collection compares estimated travel cost with nearby FUEL supply and teammate demand. A target is retained unless a noticeably better patch appears. Robots finish crossing a barrier before switching reactive jobs, while phase changes and explicit playbooks remain authoritative. Sustained blockage before entry permits another crossing approach. AUTO remains a programmed path and does not use live FUEL selection.

Robots estimate travel, alignment, and unloading time before an active HUB window closes. Before their next window they return with partial loads and intake along the way. Full robots stage near their shooting positions instead of driving an arbitrary holding loop. TELEOP climb returns also account for travel and climbing time. These timing estimates are controller assumptions, not manual-derived performance measurements.

Fixed shooters aim the chassis before firing. A loaded shooter in legal range stops, locks its wheels and keeps firing over a defender instead of driving away. Contact never lowers its fire rate. Turrets track independently. With a moving-shot limit above zero they also shoot while intaking, as described below, and can ferry FUEL while repositioning through the neutral zone. Ferry landing targets stay fixed for an unloading trip. Defenders avoid opponents at the TOWER during endgame, and both Defense and Hybrid attempt to release pin pressure early. Collisions and congestion can still prevent a planned maneuver.

### Shooting while intaking

A robot with a rotating turret and a moving-shot limit above zero can fire at the HUB while it drives and collects. Preset strategies, custom playbooks and learned policies all use it in TELEOP:

* While shooting, the robot sweeps the nearest loose FUEL it can reach without leaving its legal firing area. With none in reach it holds position as before.
* While collecting with FUEL on board, it fires at the same time. This covers loose FUEL and the OUTPOST. If the target lies inside the firing area it slows to the moving-shot limit until empty. If the target lies elsewhere it drives at normal speed and fires only while slow enough.
* These shots need a scoring reason. Presets and playbooks follow their existing shooting windows, including the Overrun allowance. A learned policy needs an active HUB, whether it chose Shoot or a Collect action. A learned Shoot at an inactive HUB still fires from a standstill.
* The alliance zone, shooting range, aim tolerance, 0.1 s alignment, 12 FUEL/s turret cap, storage capacity and distance accuracy apply unchanged. Running empty ends the burst, and the next burst aligns again.
* A robot already firing when a defender arrives stops collecting and unloads in place at its full rate. Contact still multiplies accuracy by 0.85.

AUTO paths and drive orders keep their programmed actions. An AUTO Shoot step does not intake, and an Intake step does not shoot. Fixed shooters and turrets with a limit of zero behave as before. Results and learned policies from before this change used the older behavior, so rerun searches that include moving-shot turrets.

Automatic build search varies each of the three robots' role preferences, decision priorities, and enabled hardware ranges. AUTO tuning first improves alliance AUTO margin, and full-match validation ranks finalists by wins across the tested opponents and seeds. This is a finite search of parameterized controllers, not unrestricted reinforcement learning or evidence of optimal real-world driving. Rerun searches after controller changes because previous win-rate results used the earlier behavior.

## Human players

The Field Simulator alliance panel and Simulation matchups let each alliance choose how to use its OUTPOST. Feed on request releases pieces when a robot comes to collect them. Open chute releases the initial stock early in TELEOP. Shoot at HUB throws while the HUB is active. Adaptive feeds a nearby collecting robot or throws when the HUB is active. The manual describes the chute, human scoring and legal delivery in pp. 31, 39 and 74. The model uses the initial 24 FUEL, a 1.2-second throw cycle and estimated 55% accuracy. It does not simulate human collection from the CORRAL.

## Direct a robot

Select a bumper or monitor row. At 0:00 choose **8 s override** and click a field target. This preprograms a destination for the first eight seconds. During TELEOP (elapsed 0:23–2:43), pause or scrub to a moment, choose **Drive** to push pieces or **Drive + intake** to collect while moving, then click a destination. Drivebase recomputes the seeded match and resumes at the order. Each target lasts eight seconds or until superseded. The robot holds its position on early arrival and then returns to its policy. Orders override scoring and climb decisions. Nonparticipation in AUTO, repairs and completed climbs still take precedence. A blocked or distant target may not be reached.

**Clear** removes all orders for the selected robot. Orders follow the design when saving, exporting or comparing projects. Each optional robot.orders entry stores t in tenths of a second from replay start and exported x and y in feet from the top left. The limit is 64 orders per robot.

Choose **Defense** in Robot Builder to follow the opposing robot at the same station in TELEOP. **Hybrid** defends during inactive HUB windows and tries to disengage before three seconds of pin pressure. Orange rings mark defenders. The full-match referee log below the field links to each call. The monitor shows calls made up through the playhead. Scores include opponent foul credits.

## Compare designs and strategies

1. Select the qualification event in New match. Save the designs in Robot Builder and assign the same opponent lineup to the three blue slots in Alliance Builder. Set roles in Robot Builder before assigning designs. Use Save project for a named baseline.
2. Click Compare in Field Simulator. Choose a red slot and capacity, throughput, accuracy, route, climb level, role or another variable. Enter comma-separated values. Capacity must hold the configured preload. Run 100 or more matches per alternative when practical.
3. To compare changes across multiple robots, edit them, save each project and select Saved red alliances in Compare. Check the alternatives. Only their red robots are copied. The current project supplies blue, event and seed for every trial.
4. Review red win fraction (ties excluded from wins), points, FUEL, TOWER, ranking points and bonus frequencies. Paired change is mean red score minus current red score at matching seeds. Change SE is the standard error of the paired differences. Small differences relative to SE are inconclusive. Try other opponents and assumptions before committing resources. Seeds control separate random streams for accuracy, climbing, returns and repair. Altering a design may change how many samples it consumes.
5. Replay a numbered trial or export per-match CSV. A replay loads the sampled design. Save unsaved changes first. Analysis is in memory and a fresh run replaces it.

## Manual rules implemented

| TU22 source | Simulator behavior |
|---|---|
| pp. 18, 21–27, 31–32 | Approximate 651.2 × 317.7 in plan, 158.6 in alliance zones, HUBs, four BUMPs, TRENCH openings, TOWERS, DEPOTS, OUTPOSTS and 5.91 in FUEL. No game possession cap after start. |
| pp. 43, 63 G303 | Nominal 504 FUEL, 24 per depot and chute, 0–8 preloaded per robot, remainder neutral. Starts overlap the line. |
| pp. 44–46 | 20 s AUTO, 3 s assessment delay, 10 s transition, four 25 s shifts and 30 s end game. AUTO FUEL leader goes inactive first. Ties use a seeded selection. Both HUBs are active in AUTO, transition and end game. Final 3 s review includes late processing. Replay spans 166 s including both assessment periods. |
| pp. 46–48 | AUTO L1 is 15 points for at most two robots per alliance. One TELEOP level per robot adds 10, 20 or 30. FUEL, climb points and win/tie determine qualification RP under Table 6-5 for the selected event. |
| pp. 64–65 G403, G407–408 | Default policies try to stay on their own half during AUTO and shoot inside their alliance zone. Drive orders can violate the center-line restriction. HUB returns land on the floor before acquisition. |
| pp. 25, 79 | Stowed height up to 30 in. A trench route requires at most 22.25 in. No deployable height mechanism. |

## Model choices and limits

* The estimates in season.js are starting inputs, not performance measurements or additional FRC rules. The Project JSON uses game.version 2026, fixed dimensions and an event key from rules.thresholds.events. Seed is a nonnegative 31-bit integer. The six robots are R1–R3 then B1–B3. See season.js for exact ranges and enum choices. No season values are inherited from the relay game.
* Circular bumper envelopes approximate robot contacts even though the drawn robots have rotated square bumpers. They represent neither inspection perimeters nor a full rigid body simulation. Steering runs at 10 Hz. Acceleration, braking and turning share one limit on the change in the velocity vector. Contacts, field constraints and match pauses can change velocity independently. In TELEOP, robots choose crossings by distance, clearance, traffic and preferred route. They can take a different crossing when available. The 58% BUMP speed multiplier, fixed climb slots, heading rate, short-range avoidance and braking distances are estimates. Robots may stall in heavy traffic.
* The field uses approximate geometry from Figure 5-4. Nominal FUEL counts stay fixed even at championships. Every piece has persistent identity, position and velocity. Starting locations use seeded positions on each side of the divider in the 206 × 72 in staging box on pp. 42–44. The neutral counter counts loose pieces by center position. OUTPOST delivery is a proximity-triggered feed from a finite chute.
* Loose pieces use 50 ms steps, rolling drag, bumper pushes and approximate inelastic ball, wall and obstacle contacts. Damping and restitution are uncalibrated. Dense clusters can compress. The four BUMPs use the 44.4 in depth, 73 in width and 6.513 in crest height on p. 25. Slope affects rolling pieces. Robots reduce commanded speed over a BUMP. This is a planar approximation, without chassis suspension or vertical bounce. The four TRENCH arms are drawn above robots and enforce 22.25 in clearance. The raised TOWER footprint is passable to robots and loose FUEL in this planar model. The intake collects from a short radius around the robot. Human throw and hopper packing physics are omitted.
* Shots use a 3D gravitational arc to the HUB opening height (p. 23), a nominal 0.6 s flight and an aim offset sampled from accuracy. Effective accuracy drops with distance from the HUB, including within the alliance zone. Touching an opponent multiplies accuracy by 0.85 and leaves fire rate alone. A stopped shooter with locked wheels takes one fifth of a push against a rolling robot, so it can still slide. Robots never block shots. A circular aperture approximates the hexagon. Hits return via one of four randomized exit directions and misses continue to the floor. Ballistics omit drag, spin, airborne collisions and net impacts.
* AUTO L1 and final climbs use one timed probabilistic attempt each, without rung physics. AUTO climbers resume driving after the delay without modeled descent time. TELEOP climb attempts are scheduled near the end of end game, reserving at most eight seconds for the return and climb so robots can keep scoring during the earlier active-HUB portion. Level 0 skips final climbing. Accuracy, driver factor, failure and climb chance use 0–1 inputs. Intake time is fixed at 0.05 s and auto-alignment at 0.1 s. Size-derived capacity is calibrated to 115 FUEL at maximum modeled height and width and 85 at maximum width with only TRENCH-clearing height. Each pickup accepts several FUEL at once, limited by remaining capacity. Throughput is shots per second.
* Cycle fills before returning. Rapid targets up to six per trip. Stockpile tops up a partial load during inactive time. Raid prefers far-side neutral FUEL in TELEOP. Overrun attempts extra shots whose modeled processing completes within the three-second deactivation allowance. That timing is an assumption, not a guarantee for real shots. Home first considers nearby depot pieces and requests OUTPOST feed for station 3. Neutral penalizes distant wall pickups.
* The field engine is for comparing hypothetical qualification scenarios. It has not been calibrated to real matches. A strong result is conditional on the assumptions and opponent lineup.

## Automatic referee

The 2026GameManual.pdf TU22 tables on pp. 47–49 set the points. Minor and major fouls credit 5 and 15 points to the opponent and do not count toward FUEL or TOWER thresholds. Model calls approximate human decisions.

| Rule | Detection |
|---|---|
| G403, p. 64 | Entire bumper beyond the far edge of center tape during AUTO, plus new opposing contacts while across. |
| G407, p. 65 | Launch into your HUB from completely outside the alliance zone. Relay aims at open floor beside the HUB from its current position and awards no direct points. A rotating turret can aim independently of the chassis and enables moving shots up to the configured limit. |
| G418, p. 72 | A marked defender in direct contact suppressing opponent translation below 1.25 ft/s approximates a pin. Counted pressure over 3 s draws a minor, then a major per further 3 s. Distance and displacement thresholds pause the count and reset after more than 3 s at 72 in separation or displacement. Reversed pinning clears the original count. |
| G420, p. 73 | End game contact with an opponent touching its TOWER, directly or through a common floor piece, draws a major. An already suspended robot receives level 3. A push that reaches the TOWER after contact began also counts. The same continuous contact draws one call. Earlier results could miss this foul. |

The pin proxy can overcall stationary contact or miss indirect pins. The detector does not adjudicate intent, strategic conduct, collusion, damage, cards or disqualifications. No empirical match data was used to tune these parameters.
