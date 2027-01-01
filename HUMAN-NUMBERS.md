# Human number sheet

Parts A and B are as written in Stage 1. Part C holds the answers and what was done with them.

Give people Part A only. Part B shows what the simulator assumes and would anchor them.

## Part A: the questions

Think of a **good playoff-level robot and driver**. For each line give **LOW / LIKELY / HIGH**: LOW and HIGH are values you
would be surprised to fall outside of. Guesses are fine, it should take under 5 minutes. TEST marks the ones where a quick try
with a real note beats a guess. Distances are from the front bumper unless the line says otherwise.

| # | Question | Unit | Why it matters | |
|---|---|---|---|---|
| 1 | Straight in front of the speaker with nobody in the way: from how far from the alliance wall does the robot still make 8 of 10 shots? | feet | Sets where shots can be taken | |
| 2 | Arriving at its shooting spot with a note loaded: how long from stopping until the note leaves? | seconds | Time cost of every shot | |
| 3 | Driving 33 ft (10 m) on open carpet, from standing still to standing still: how long? | seconds | Time cost of every trip | |
| 4 | At the source with the human player ready: how long from arriving until the robot drives away with a note? | seconds | Time cost of every fresh note | |
| 5 | Driving over a note lying on open carpet: how many of 10 are picked up on the first try? | of 10 | Value of loose notes | |
| 6 | At the amp with a note loaded: how long from arriving until the note is in and the robot can leave? | seconds | Time cost of an amp note | |
| 7 | What is the farthest a robot can throw a note and still choose roughly where on the carpet it ends up? | feet | Sets how far a note can move without being carried | TEST |
| 8 | A note is thrown at a spot on open carpet 25 ft away: after all bouncing, rolling and sliding, half of the throws come to rest within how many feet of that spot? | feet | Sets how predictable a loose note is | TEST |
| 9 | A robot needs to cross 25 ft of open carpet while one good opponent legally gets in its way the whole time: how many EXTRA seconds does it take? | seconds | Cost of contact | TEST |
| 10 | Take 10 shots that would all go in. Now an opponent built to the full legal height (4 ft) stands bumper to bumper between the shooter and the speaker: how many still go in? | of 10 | Cost of a shot taken under contact | TEST |
| 11 | Lined up under a chain: how long from starting the climb until the robot hangs clear of the carpet? | seconds | Latest moment a climb can start | |
| 12 | A robot built to score in the trap tries it in a real playoff match: how many of 10 tries score? | of 10 | Value of the trap | |

## Part B: what the simulator assumes now (do not show before the answers are in)

Strong = the six strong robots of the roster, third = the four third picks. Ranges run over robots. Each match also draws a driver
and robot form of up to +-12% on speed, aiming time and source time. "New" means the knob must still be added; its default will
leave today's behaviour unchanged.

| # | Parameter | Assumed now, in the unit of the question | Conversion | Knob |
|---|---|---|---|---|
| 1 | `Spec.range`, `Spec.near` | strong 4.7 to 13.9 ft | `range` is the centre distance (m) where half of the close-range chance is left, fall-off 0.55 m. 8 of 10 lies 0.92 m closer at `near` 0.95; bumper is 0.45 m ahead of the centre | `TRIAL_RANGE` (adds metres) |
| 2 | `Spec.aim` | strong 0.35 to 0.55 s | direct | `TRIAL_AIM` (factor) |
| 3 | `Spec.speed`, `Spec.accel` | strong 2.9 to 3.5 s | 10 / speed + speed / accel | `TRIAL_SPEED` (speed only); accel new |
| 4 | `Spec.source`, `feed` | strong 0.7 to 0.9 s; the same human needs 1.3 s between two notes | direct | `TRIAL_FEED`; source new |
| 5 | `Spec.floor.1` | strong 9.4 to 9.7 of 10 | direct | new |
| 6 | `Spec.amp.0` | 0.6 to 1.5 s where fitted; 1.4 s for a robot without one when `TRIAL_ALL_AMP=1` | direct | new |
| 7 | `PASS_MAX` | 30 ft (9.0 m) for every robot | direct | new |
| 8 | `Spec.scatter`, `roll` | strong 1.5 to 2.1 ft | median miss = 1.18 x `scatter` x distance; `roll` is 0 | `TRIAL_SCATTER`, `TRIAL_ROLL` |
| 9 | `Pressure.hold`, `stay`, `react` | no single number: it comes out of the contact model (centre 2 / 8 s / 0.2 s) | Stage 2 fixture: the same 25 ft trip with and without an opponent; fit `hold` and `stay` | `TRIAL_PRESSURE_*` |
| 10 | shading factor in `shot_p` | 3.5 of 10 behind a tall robot, 7 of 10 behind a low one, if within 1.5 m | direct | new |
| 11 | `Spec.climb.0` | strong 3.2 to 5.5 s, success 0.82 to 0.95, times 0.88 on a shared chain | direct | new |
| 12 | `Spec.trap` | 0 for most robots, 5.5 and 7.5 of 10 for two strong robots, 4 of 10 for one third pick; 3 s on top of the climb | direct | new |

**How answers become the LIKELY world.** The whole roster is shifted or scaled by one amount per parameter so that the median
strong robot equals the median LIKELY answer. Differences between robots stay. LOW and HIGH worlds do the same with the median
LOW and HIGH answers. If people disagree widely, the full spread is reported and used for the sensitivity runs.

**Left out to keep it short**, staying at the simulator's value: climb success, amp success, where missed shots come to rest
(12% lost, else 0.8 to 3.8 m from the wall), bounce off a robot (0), high-note accuracy (0.18), slowdown in traffic (none beyond
contact).

## Part C: the answers and their conversion

One experienced person, answered before seeing any simulator value. LOW is worse for the robot, HIGH better. Quotes are verbatim.
World files: `rust/seasons/2024/worlds/` (`likely`, `q01-low` to `q12-high` with one number moved, `all-low`, `all-high`). Every line
below was read back from the running simulator with `trial numbers`. "Median robot" means the median of the six strong robots.

| # | Answer LOW / LIKELY / HIGH | Conversion | Knobs LOW / LIKELY / HIGH | Read back in LIKELY |
|---|---|---|---|---|
| 1 | 6 ft in front of the wing line / 3 ft in front of it / at the wing line | wing line at 5.87 m = 19.3 ft (field file), so 13.3 / 16.3 / 19.3 ft from the front bumper | `RANGE` +0.906 / +1.82 / +2.734 m | 16.3 ft |
| 2 | "from slowing to below 0.5 m/s; robots shoot below a certain threshold, unlikely to fully stop." 1.0 / 0.5 / 0.25 s | the executor already starts the clock at 0.5 m/s, within 0.18 m of the spot | `AIM` x2.105 / 1.053 / 0.526 | 0.50 s |
| 3 | "estimate with constant acceleration kinematics for SDS MK4i, Kraken X60 FOC, 130 lb with bumpers, L3 and L4 gearing." | orchestrator's estimate: 2.9 / 2.6 / 2.4 s from 4.7 and 6.0 / 4.9 and 8.5 / 5.8 and 8.5 (m/s, m/s2). Free speed of L3 checked: 5.04 m/s | `SPEED` x1.056 / 1.101 / 1.303, `ACCEL` x1.154 / 1.635 / 1.635 | rated 2.62 s, driven in play 2.66 s |
| 4 | "humans throw the note onto the ground and robots pick it up with a ground intake." 3 s of slowed driving / 1 s of slowed driving / no slowed driving, swoop in and out at full speed | new supply, same for both arms: a person throws a note to the floor in front of the source, the robot drives over it. The last seconds are driven at 2 m/s (assumed meaning of "slowed"). One person still needs 1.3 s between notes | `GROUND` 3 / 1 / 0 s | 1.0 s slowed, 2.2 s from 6 m away |
| 5 | 8.5 / 9.5 / 9.9 of 10 | direct; HIGH ends at 9.88 because one robot is capped at 0.99 | `FLOOR` -0.105 / -0.005 / +0.035 | 9.5 |
| 6 | 3 / 1.5 / 1 s | direct | `AMP_TIME` x2.609 / 1.304 / 0.870 | 1.5 s |
| 7 | from the midline / from the opposite wing line / from anywhere on the field | a throw that ends about 2 m from the own wall: 6.3 / 8.7 / 14.5 m | `PASS_MAX` | 8.7 m |
| 8 | 10 / 7.5 / 6 ft | total of scatter and roll: put all of it into scatter, roll stays 0. It grows in proportion to the distance, so 12 ft away the median is 3.6 ft | `SCATTER` x5.66 / 4.25 / 3.40 | 7.5 ft by formula, 7.7 ft thrown in play |
| 9 | 60% / 30% / 20% slower. "Depends on how good the defender is and what the other robot is doing. If it tries to pick up a note, you can easily block it between the stage. If it is just going back to its speaker and can roll off you, it is very hard to make a meaningful slowdown." | percent of average speed over 25 ft on open carpet, loaded, towards the own speaker. Fitted with one value: how long a defender stays on a robot before it is shaken off. Nobody has extra push (`HOLD` 1) | `PRESSURE_STAY` 4 / 0.7 / 0.1 s | 59% / 30% / 22% |
| 10 | "for most robots probably 0, they are completely blocked." Then how often they still get the shot off: 5 / 7 / 9 of 10. Corrected below | one factor for every robot that stands in the way | `SHADE_TALL` = `SHADE_LOW` = 0.5 / 0.7 / 0.9 | 0.7 |
| 11 | 3 / 1 / 0 s ("some pneumatic climbers only need to line up, the automatic action after the match lifts them in time for scoring") | manual 6.5 C: the stage is assessed 5 s after the timer shows 0:00, or when all robots have come to rest. So HIGH is possible. In LOW and LIKELY the climb must be finished at the buzzer | `CLIMB_TIME` x0.667 / 0.222 / 0 | 1.0 s |
| 12 | given 10 s: 3 / 6.5 / 7.6 of 10 | a try takes 10 s from being lined up, climb included | `TRAP` -0.35 / 0 / +0.11, `TRAP_TIME` 10 | 6.5, 10 s |

**Correction to number 10, same person, verbatim (general hardware knowledge, valid for most games):** "It was very rare to see a 4 ft
tall defender on the field ever. Those robots typically do not make it to the world championship or district championship in pretty
much every game. Usually defenders are weaker robots that were built to play the game normally and defend as if they were a heavy, low
center of gravity drivebase that gets in the way."

Applied: `tall` now only decides where a robot can drive (`TRIAL_LEVEL=1`, also for touching a note in flight). No robot is a full-height
blocker. The evasion answer is the shading factor and nothing is fitted on top. The contact model moves any two robots equally (test
`opponents_differ_only_in_speed_when_they_push`). `TRIAL_BLOCKER=1` with both shades unchanged makes the third picks full-height blockers, for
the separate what-if only.

**Checks that came out differently from the answer**

- *Narrow places.* The gap between the stage and the long wall is 2.6 m wide between the leg and the wall. A robot driving through it is slowed by
  19%, less than the 30% on open carpet, in the LIKELY world. Picking up a note lying in that gap is slowed by 40%. So pickups are easier to
  block than trips, as the answer says, but the gap itself is not a choke point here. With robots that are blocked longer (`q09-low`)
  the gap costs about 25% and open carpet 59%.
- *HIGH of number 4* still has a robot turn round at the wall, so it is not a true full-speed swoop.
