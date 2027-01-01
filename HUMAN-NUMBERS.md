# Human number sheet (Stage 1)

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
