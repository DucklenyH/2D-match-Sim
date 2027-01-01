# Protocol (DRAFT, frozen only after the human numbers arrive)

**Question.** If robots get basic commands, does a search on match margin find strong jobs and teamwork that nobody named for it?

## Arms

| Arm | May use |
|---|---|
| H | prebuilt + generic commands |
| F | prebuilt + the existing jobs at existing fixed places |

Everything else is equal: program structure, trainer, matches, opponents rule, number of seeds. H has the larger space, so H
may also lose by searching it less well. That is part of the answer.

## World

Contact model `TRIAL_PRESSURE=centre`, `TRIAL_ALL_AMP=1`, later with the LIKELY human numbers. Rosters are drawn per fixture, the
same for both teams' swaps.

## Search (one run = one arm and one seed)

1. **Start.** 2,000 random alliances: every command, place and condition drawn with equal chance. All are played directly and saved as
   the starting population. No hand-written program enters.
2. **Archive by behaviour.** After its matches a plan is described by what was measured: per robot, time in each third of the field,
   notes taken from floor and source, notes scored by target, notes released and who got them, contact time with
   opponents, time off the ground; robots are sorted by these values, not by program. The space is cut into 300 cells by
   clustering the starting populations of both arms together, and the cells are then fixed for both. A cell keeps its best plan.
3. **New plans.** Parents come equally from all occupied cells. Change one robot (50%), two (30%) or three (20%) at once: new or
   changed steps, moved places, moved shared places, swapped robot programs from another cell. 10% are fresh random alliances.
4. **Playing.** 4 colour-swapped pairs first, then 12, then 32, dropping plans that clearly cannot win their cell. To replace
   a plan, the new one must beat it against the same opponents on the same fixtures.
5. **Opponents.** A panel of 8 from the archive, mixed from the strongest and from different cells, renewed 20 times per run.
   The archive is replayed against each new panel, so old results do not linger.
6. **Reward:** official match margin only. Novelty decides which cell a plan lives in, never its value.
7. **Finalists.** The 12 best cells play each other on the development seeds. The run's entry is the plan with the best
   result in the optimal mix of that table; the best average plan is also reported.

Optional, if time is left: train a learned coach starting from the different winners. Reported separately.

## Seeds

| Range | Use |
|---|---|
| 650000-650999 | speed, machine check, development (650000-650799 used in Stage 1) |
| 651000-652999 | pilot |
| 660000-689999 | search, 3,000 per search seed 1 to 10; both arms share a seed's fixtures |
| 690000-694999 | choosing finalists |
| 695000-699999 | reported results, opened after the entries are frozen |
| 996000-996399 | sealed, not played here |

## Budget

Measured with the hand-written controllers: 83 matches/s on Windows (10 threads), 87 on Linux (12 threads), 170 together, so 8 hours
hold about 4.9 million matches. Proposal: **2 arms x 5 search seeds x 360,000 matches = 3.6 million, about 6 hours**, plus about
1 hour for finalists, removals and LOW/HIGH worlds. Each machine gets runs of both arms. Programs may run faster, as they need no
option list; extra speed buys more seeds first. The pilot fixes the final figure. Windows keeps at least 4 threads free.

## Reported measures

1. **Main:** H entries against F entries, all 25 combinations, 200 pairs each on the same fixtures. Mean margin with a 95% interval over
   search seeds (not over matches).
2. Each entry against all others, and against the old hand-written `cycle`, `guard` and `dedicated`, which are never used in the search.
3. Winning behaviours per seed, read from matches. Same behaviour in several seeds counts as found again.
4. For each robot of a winner: replaced by standing still, and by the plain loop collect-any / score-speaker. For teamwork: both
   partners changed together and one at a time. A pair counts as **teamwork** if changing both gains more than the sum of each alone,
   with an interval above 0.
5. Ancestry of each winner: step by step, and whether its behaviour cell was filled at the start.
6. LOW/HIGH worlds: one number at a time, then all together; which one changes the winner.

"Something new was revealed" needs all of: H beats F with the interval above 0; the gain disappears when the generic commands are
taken out of the plan; and the behaviour shows in at least 3 of 5 seeds. Anything less is reported as such.

## Stop rules

A run ends at its budget, never early for a good result. Curves show whether it had levelled off; if not, that is stated.
A physics or executor fault found during the run stops both arms; both are rerun after the fix and the old output is kept.
All seeds are reported, failed ones too.

## Machine check (done)

`table` with `cycle guard 650000 400` and `cycle dedicated 650400 400`, raw margins, and the trace of `cycle dedicated 650001`, identical on
both machines. Reference world: `TRIAL_PRESSURE=centre TRIAL_ALL_AMP=1`.

| File | SHA-256 |
|---|---|
| margins | `5de1aa246f6736a40f0693ef9f02c92cb50891bae5dbf3dfdae8cbca6bdac168` |
| trace | `4c27e32f72a62a5fd9109c5fed27895717296c322190ed05e79461fe801efe9c` |

`versus cycle guard 645000 60` gives +12.733 on both.

## Blindness log

- The lead's memories are in `MEMORIES.md`. Builders and reviewers must not open it.
- Seen by accident at the start of the session, before the branch switch: titles of a few general notes and five commit titles of the
  original checkout. None states a strategy for this game.
- Seen in this branch: the hand-written styles and their weights in `control.rs` (throwing set to -30, for example), the named
  landing spots in `field.rs`, a counter for "relays" in the reports, and physics options for throws and landings. They show that earlier
  work looked at throwing and at defence, not whether either is good.
- Seen from the machine check: `cycle` beats `guard` by 14.0 +- 0.8 and `dedicated` by 5.2 +- 0.8. Not used in the design.
- The questions on throwing and on contact (7 to 10) tell readers that these exist in the simulator, not that they are good.
