# Command set (draft)

Derived from manual sections 6.4 to 6.5 and 7.4, and from the ways the simulator's state can change: a robot moves, touches, takes,
carries, releases, hangs; a human feeds, amplifies, throws a high note. Positions are in the alliance's own frame, so a program
plays either colour. An order is carried out as given. It never changes its own target for strategic reasons; if it cannot be
done it fails and the program goes to its next step.

Arms: **H** = hybrid (prebuilt + generic). **F** = prebuilt + the jobs at fixed places that the simulator already had.

## Prebuilt: complete jobs (both arms)

| Command | Free parameters | Why it exists |
|---|---|---|
| `collect-floor` | none: nearest loose note by drive time | Loose notes are the first supply (6.3.4) |
| `collect-source` | none: the nearer free lane | The other supply (G429) |
| `collect-any` | none: the quicker of the two | Any reader would combine them |
| `score-speaker` | lowest acceptable chance, 0.3 to 0.95: goes to the quickest known spot that reaches it | Main target (6.5.1) |
| `score-amp` | none | Second target, fills the amplifier (6.5.3) |
| `climb` | chain: 1, 2, 3, nearest, or one a partner uses | Onstage and harmony points (6.5.2) |
| `climb-and-trap` | chain, as above | Trap points (6.5.1) |
| `park` | none | Park points (6.5.2) |

Human player, both arms, as rules with free numbers: **amplify** when at least *n* partners hold a note within *d* metres of the
speaker, or *t* seconds after it became available, or never; **high note** at a chosen chain or at the chain with most robots,
from a chosen time, or never (6.5.4, G430).

## Generic (arm H only)

| Command | Free parameters | Why it exists |
|---|---|---|
| `go` | place | Movement is the base of everything |
| `hold` | place; returns there when pushed away | Standing somewhere is legal and changes what others can do |
| `take` | the loose or flying note nearest to a place, within a radius | Choosing a note is different from taking the nearest |
| `release` | place to aim at, from wherever the robot is; also a drop on the spot | A robot may let go of a note anywhere (6.5, G407, G414) |
| `shoot-here` | none | A speaker shot from any position |
| `follow` | robot, distance, bearing | Legal movement relative to a robot |
| `contest` | robot | Drive into its path; legal contact (G417 to G424) |
| `stand-between` | two places or robots, share of the way from one to the other | Being in the way without chasing |
| `hang` / `come-down` | chain | Going up and down at any time is legal |
| `feed-floor` (human) | keep *n* loose notes lying at the source, or never | Notes may enter through the source without a robot there (G429) |

**Place** = a fixed point (x and y anywhere on the field), or a point relative to something: itself, a partner, an opponent, a
note, the spot a partner aims at, or one of three **shared places** of the alliance, plus an offset of up to 3 m. A shared place lets
one change move two or three robots together. Its position is free and nothing says what it is for.

**Robot** = partner 1 or 2; opponent nearest to me or to a place; nearest opponent with or without a note.

## Existing jobs at fixed places (arm F only)

Kept as they are: 3 close and 5 far shooting spots, throws to 5 landing spots, waiting at those 5 spots, 2 waiting spots, 3 blocking
spots, `defend` opponent 1 to 3. These spots were chosen by people earlier and may carry what they knew.

## Program structure (both arms)

- One program per robot: up to three blocks (the first starts the match), each a loop of 1 to 5 steps. A block begins at a free time or
  when a condition first holds.
- A step = command + `if` (skip unless true) + `until` (stop when true) + a longest duration.
- Conditions, each can be negated: time left, I hold a note, a partner / an opponent holds one, score difference, notes in the amp
  (0, 1, 2), amplified now, a note / partner / opponent within *r* of a place, seconds since the step began.
- Start position: one of four legal starts.
- Who runs which program: sorted by one searchable robot property (speed, range, amp time, climb time, or draft slot), because
  rosters change from match to match.

## Physics that must be extended (default: unchanged)

1. Throws toward any point and from any point. Distance limit, scatter and flight stay. A throw that breaks G414 gives its foul
   (2, later 5 more) where the old list left it out; the AUTO rule G404 gives 5.
2. `feed-floor`: the note drops where a failed hand-over drops today, at the feeding rate of today.
3. Knobs for the human numbers that have none yet.

After each change the check `versus cycle guard 645000 60` must give +12.733, and the raw margins of 800 more fixtures must keep their
hash (PROTOCOL.md).

## Legal or possible, but not covered

Pushing notes along without holding them (herding); carrying two notes inside the own source zone; knocking a flying shot
down from more than 1.5 m; hanging on a partner; deliberately bouncing notes off things; choosing different hardware. Sending notes
into the opponents' targets is left out because it can only give them points.
