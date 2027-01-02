# Protocol

Frozen by the commit "Freeze the protocol", before any main run was started. The Stage 1 draft is in the history.

**Question.** If robots get basic commands, does a search on match margin find strong jobs and teamwork that nobody named for it?

## Arms

| Arm | May use |
|---|---|
| H | prebuilt + generic commands (COMMANDS.md) |
| F | prebuilt + the existing jobs at existing fixed places |

Everything else is equal: program structure, trainer, number of matches, opponent rule, seeds and fixtures. H has the larger space, so it may
also lose by searching it less well. That is part of the answer. `defend`, made by people earlier, is in both arms.

## World

LIKELY human numbers: `rust/seasons/2024/worlds/likely.env` (HUMAN-NUMBERS.md, Part C). Rosters are drawn per fixture, both teams play both sides.

## Search (one run = one arm and one seed)

1. **Start.** 2,000 random alliances: every command, place and condition drawn by chance. Each plays 4 colour-swapped pairs against 8 random
   alliances. Programs and results are saved (`start.json`, `start-played.json`). No hand-written program enters.
2. **Archive by behaviour.** 14 measured numbers per robot (time in parts of the field, notes taken by source, notes scored by target, notes let go
   and who got them, contact, time off the ground), scaled and capped, whichever robot does what. 60 plans are kept. Cells are not drawn beforehand:
   when the archive is full, the weaker of the two most alike plans goes, judged on the same fixtures. (The draft had 300 cells cut from
   the random starts. In the pilot the 50 best plans fell into 16 to 20 of those cells, so they would have merged.)
3. **New plans,** 96 at a time. Parents: one third evenly from all cells, two thirds from the strong end (about the best 6 on average). One robot is
   changed (50%), two (30%) or three (20%) at once: changed steps, moved places, parts or whole robots copied from the other parent or from a
   partner. 10% are fresh random alliances.
4. **Playing.** 4, then 16, then 32 colour-swapped pairs. A plan goes on only while it is not clearly behind the plan most like it. It takes a
   cell only by beating the owner on the same 32 fixtures. A new cell needs to beat the weakest quarter of the archive.
5. **Opponents.** 8 per epoch: the best 4, two from the upper half, two earlier leaders. 40 epochs. Each epoch has new fixtures, everything is
   played again, and the weakest third makes room. The first 12 always have 32 pairs.
6. **Reward:** official match margin only. Behaviour decides which cell a plan lives in, never its value.
7. **Curve.** After each epoch the leader plays 40 pairs against `cycle` (hand-written) and `loops` (three robots: collect anything, score in the
   speaker, climb late). Neither ever plays in the search or decides anything. These matches are not counted in the budget.

## Choosing one entry per run

Finalists of a run are its last best 12. Round 1: the best 4 of each run are the pool; every finalist plays all pool plans of the **other** runs,
32 pairs each. Round 2: the best 4 of each run in round 1 play the same pool on new fixtures, 100 pairs each. The best average is
the run's entry. All ten entries are then frozen with their SHA-256 before the result seeds are opened.

## Seeds

| Range | Use |
|---|---|
| 650000-650999 | machine check, development |
| 651000-652999 | pilot, planted task |
| 653000-653139 | reference curve and archive spread, never for choices |
| 654000-654999 | calibration scenes |
| 660000-689999 | search: 660000 + 3000 x (seed - 1). Both arms share a seed's fixtures. Main run +0, refits +1500, +2000, +2500 |
| 690000-692999 | finalists, round 1 |
| 693000-694999 | finalists, round 2 |
| 695000-695999 | main result |
| 696000-696999 | removals and teamwork |
| 697000-697999 | LOW and HIGH worlds, blocker what-if |
| 698000-698999 | refits |
| 699000-699999 | reading matches, traces |
| 996000-996399 | sealed, not played here |

## Budget

**2 arms x 5 search seeds x 1,200,000 matches = 12 million,** 40 epochs of 30,000. Linux plays H1 F1 H2 F2 H3, Windows F3 H4 F4 H5 F5. In the last
pilot (105,000 matches, seed 42) Linux played 290 matches/s with 10 threads, so this takes about 6 hours with both PCs. The refits (15 x 200,000)
need about 2 hours more and the remaining measures about 1. The number of threads does not change results.

Pilot, leader against `cycle` / `loops` after each epoch of 20,000 matches: H +13/-56, -11/-26, +29/-5, +11/+2, +29/+12; F -4/-25, +27/-2, +30/+1, +38/+7,
+38/+7. H was still moving, hence more than ten times that budget here. A run counts as **levelled off** if its leaders gain less than 3 points against
`loops` from the mean of epochs 21 to 30 to the mean of epochs 31 to 40.

## Reported measures

1. **Main:** the 5 H entries against the 5 F entries, all 25 combinations, 200 pairs each on the same fixtures. The interval treats the search
   seeds of **both** arms as the sample: squared error = variance of the 5 row means / 5 + variance of the 5 column means / 5, with t = 2.78
   (4 degrees of freedom, on the careful side).
2. All ten entries against each other and against `cycle`, `guard`, `dedicated` and `loops`.
3. Winning behaviours per seed, read from matches, and how many seeds found the same one.
4. **Removal.** Each robot of each entry replaced by a parked robot and by the plain loop, against the 5 entries of the other arm, 200 pairs each.
5. **Teamwork.** With v(S) the margin when only the robots in S keep their program and the others run the plain loop:
   for two robots A and B (third kept), t = v(AB) - v(A) - v(B) + v(neither). They work together if t > 0 with the 99.7% interval over fixtures above 0. That is about 5% for all
   15 pairs of an arm together. Below 0 means they get in each other's way or do the same job twice.
6. **Refits,** 200,000 matches each, 10 epochs, same trainer, started from variants of an entry, two of eight opponents always the other arm's entries:
   (a) H entry, arm H; (b) H entry, arm F, generic steps replaced by random ones of arm F; (c) F entry, arm F. The leader of the last epoch counts.
   a - b is what the generic commands are worth in those plans, at equal effort. a against c is the main comparison once more, when both have
   seen the other arm.
7. Ancestry of each winner: step by step, and how close the nearest plan of the random start was.
8. **LOW and HIGH worlds:** the same frozen entries in 24 worlds with one human number moved, and in all-low and all-high. The entries are not
   trained again there, so this shows whether the plans survive, not what would be found there.
9. **What-if, not part of the result:** the third robots are full-height blockers (`TRIAL_BLOCKER=1`).

"Something new was revealed" needs all of: H beats F with the interval of measure 1 above 0; a against c has the same sign; a - b above 0; and the behaviour shows in at
least 3 of 5 seeds. Anything less is reported as such.

## Stop rules

A run ends at its budget, never early for a good result. Curves show whether it had levelled off; if not, that is stated.
A physics or executor fault found during the run stops both arms; both are rerun after the fix and the old output is kept.
All seeds are reported, failed ones too.

## Machine check

With all knobs at their default except `TRIAL_PRESSURE=centre TRIAL_ALL_AMP=1`: `versus cycle guard 645000 60` gives +12.733 on both machines, and `table` with
`cycle guard 650000 400` and `cycle dedicated 650400 400` the same margins
(`5de1aa246f6736a40f0693ef9f02c92cb50891bae5dbf3dfdae8cbca6bdac168`).

In the LIKELY world `search H 21 651000 9000 3 30 400` writes the same files on both machines: `log.jsonl`
`2c4968d51fb52e46b5d4a09ad83128fedd9f41c9611d0ac59b000e20fdb955c1`, `finalists.json` `60b0dec341c1ab8ab0471ec7ab7726cb70ebd2919a552c5c12cdf04d97ec89c9`.
This needed one maths library for both (`TRIAL_MATH=1`, part of the LIKELY file); with the systems' own ones the last digit of some
numbers differed.

Programs of the main run:

| File | SHA-256 |
|---|---|
| `trial8.exe`, Windows | `d372f2b02342ce2d263cd2b95ca05e36a34bfc33d8274d9513961da188d1c134` |
| `t8`, Linux | `415ec210383626abf080b208936445a132bd86c29a12767d1d4e21e7a725b3cd` |
| `worlds/likely.env` | `7db98e48dcc7c23832c2ce9e100a914cb91073407d5702c2a16c8235356be37d` |

Both programs are built from commit 976e338. Starting and resuming: `study/main.sh` (Linux), `study/main-windows.ps1`; refits `study/refit.sh`; all measures
`study/post.py`, written before any main run.

## Blindness log

- The lead's memories are in `MEMORIES.md`. Builders and reviewers must not open it.
- Seen by accident at the start of the session, before the branch switch: titles of a few general notes and five commit titles of the
  original checkout. None states a strategy for this game.
- Seen in this branch: the hand-written styles and their weights in `control.rs` (throwing set to -30, for example), the named
  landing spots in `field.rs`, a counter for "relays" in the reports, and physics options for throws and landings. They show that earlier
  work looked at throwing and at defence, not whether either is good.
- Seen from the machine check: `cycle` beats `guard` by 14.0 +- 0.8 and `dedicated` by 5.2 +- 0.8. Not used in the design.
- The questions on throwing and on contact (7 to 10) tell readers that these exist in the simulator, not that they are good.
- The fresh reviewer of Stage 2 saw code, protocol and command set, not `MEMORIES.md`.
- The person who gave the numbers said where a robot is easy and hard to block. It is quoted in HUMAN-NUMBERS.md and used only to check the contact model.
- Seen in pilot runs, before the freeze: a plan that took the notes thrown in for the opponents, through faults in the new supply. The faults were fixed.
  Leaders' matches were read for faults only; nothing from them entered the start or the trainer.
- `cycle` and `loops` are references by people. `loops` beats `cycle` by about 23 in the LIKELY world.
- Planted task: 5 of 6 seeds solved (seed 4 not, after 100,000 matches); changing one robot at a time solved 0 of 6.
- `post.py` was tried on copies of the pilot plans with 2 to 6 pairs per cell. That touched the first few fixtures of the ranges 690000 to 698000, with pilot
  plans only.
- Two short matches of the pilot's best plans were read for faults before the freeze. None was found.
