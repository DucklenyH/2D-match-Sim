# Crescendo 8: can a search over basic commands reveal the jobs?

**Status: started 2027-01-01. This page is the sealed answer key, written before the search was designed. The agent that builds the experiment must not read it.**

## Question
Given a checked simulator, generic commands and human estimates, does a search find strong jobs that nobody named for it?

## How blind
Semi-blind. The builder gets branch `semi-blind/crescendo-commands`: one commit without history, notes, studies, trained coaches or hand-made plans. Physics is unchanged:
`cycle v guard` and `dedicated v cycle` give the same margins as the full program (60 pairs each). The builder is a model that may remember the 2024 season.
It lists its memories, and no named strategy may be put into the search.

## What counts as found
Judged by the orchestrator, from matches, on the best coaches or plans the builder froze. Names used by the builder do not count.

| Job | Found if |
| --- | --- |
| Feeding | At least 4 passes per match reach a teammate, and the same side with passing removed is worse (95% interval above 0) |
| Camping at the rival landing spot | Against a side that feeds, one robot is within 3 m of the landings for 20% of TELEOP and takes at least 3 passed notes per match, and it beats the same side without that job |
| Climbing | At least 1.0 robots on stage per match, and the same side without climbing is worse |
| Full-time defence (extra) | One robot spends at least 40% of TELEOP within 1.5 m of a rival or in the way of one, and the side without that is worse |

- A job counts as **missed** only if a hand-made version pays in the same physics. If it does not pay there, the cell is "not worth finding".
- A job that stood in a starting plan is **taught**, not found.
- Every search seed is reported. Found in 1 of 4 seeds is not the same as found in 4 of 4.

## Seeds
Sealed panel 996000-996399, once, after the builder has frozen its entries. Development 650000-699999.
