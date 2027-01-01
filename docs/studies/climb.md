# Climbing, both games

**Status: finished 2027-01-01. Crescendo: climbing late is worth about 4 points. Two hand-written rows give nearly all of it, training adds +0.5. Rebuilt: worth almost nothing.**

## Diagnosis (development fixtures)
Full report: `simulation-results/studies/dev/climb/climb.md`, code on branch `t3/climb-diagnosis-both-games`.

- **The coach can select and finish a climb.** It is offered to every robot able to climb in every TELEOP decision sampled, and always
  kept in the joint shortlist. Held to the order, 90% finish with 14 s left in Crescendo, and with 9, 12 and 16 s left for L1, L2 and L3
  in Rebuilt.
- **Training drops it early and then cannot find it again.** It is gone by the first snapshot in the two runs checked. Random trial changes
  around the finished coaches completed a climb in 0 of 160 tries (Crescendo) and 0 of 300 (Rebuilt).
- **Worth in Crescendo:** hand-set climb weights gain +3.3 ± 0.7 over the source. Repeated by the orchestrator on 150 other
  development fixtures: +3.8 ± 0.6, and +20.7 against `cycle` where the source has +17.4.
- **Worth in Rebuilt:** small. Hand-set weights gain +3.5 ± 1.3 (repeat: +3.9 ± 2.1) with about 0.4 robots up. Every fixed-time rule for
  whole alliances loses, because a robot scores more fuel than the tower pays at this model's very high fuel rate.
- Why it is dropped early (badly timed climbs teaching the search to avoid the job) is a guess. It was not tested.

## Teaching study, Crescendo
**Redesigned 2027-01-01 after an independent review, before any run.** The first plan compared a taught and trained coach with an untaught one. The
hand-set start already leads its source by about 4 points, so that would have measured the hand-written rows, not the training.

**Question.** Is training around a taught climb worth more than adding the same climb to a coach that had the same training without it?

| Arm | Start | Calls |
| --- | --- | --- |
| **H** taught | source with the two hand-set climb rows (`+hand=7/2.5/1/8`) | 60,000, everything free |
| **C** control | source | 60,000, everything free |
| **C+hand** | each finished C with the same two rows written in | none |

Pairs: 71 and 73 from warm/joint s41, 72 and 74 from s42. H and C use the same seed. Normal physics, robots as in the roster. Reward is the official margin only.
This is a taught strategy. It must not be reported as discovered.

There is no climb-only stage. In the review's trials the signal in that stage was about a sixth of the noise, and a pure random walk of its
expected length cost 2.6 of the 4.2 points.

Panel 975000-975399, 400 colour-swapped fixtures, opened once after all runs are finished:
- Primary: H against C+hand, same pair, direct play. Four values, mean, and mean per source (two sources, so not four independent cases).
- Secondary: H against C, labelled "taught start plus training". H against its own start: did training keep and improve the climb?
  C+hand against C: what the rows are worth when added afterwards. All against `cycle`.
- Robots up at the end, climbs tried and finished, stage points, and the notes given up.

Commands, pair 71: `trial coach learn joint H 71 60000 +from=S +hand=7/2.5/1/8` and `trial coach learn joint C 71 60000 +from=S`. C+hand is the side
`hand=7/2.5/1/8=C/s71.coach.json`, the start is `H/s71.coach.json@0`.

## Rebuilt
No long training is planned. The prize is about 4 points, and coaches from different seeds differ by about 20, so no affordable number of seeds could
settle it. Instead the hand-set coach is played against seed 31 on panel 983000-983399, once. This tests the hand-set
rule, not learning.

**Result, 2027-01-01: +1.6 ± 1.3 over seed 31** on 400 fresh fixtures, with 7.4 tower points per match. That is less than the development
estimates of +3.5 and +3.9. In this model climbing is worth next to nothing for seed 31, so its absence is a reasonable choice and not a large
missed gain. Output: `simulation-results/studies/climb-rebuilt/`.

## Result, Crescendo
Panel 975000-975399, played once. Fixture intervals per pair, t interval over the four pairs (two sources, so they are not four independent cases).

| | 71 | 72 | 73 | 74 | Over pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Primary: H against C+hand** | +0.5 ± 0.7 | +0.5 ± 0.6 | +0.3 ± 0.7 | +0.6 ± 0.6 | **+0.5 ± 0.2** |
| H against C | +4.3 ± 0.7 | +4.4 ± 0.6 | +3.8 ± 0.7 | +4.1 ± 0.6 | +4.2 ± 0.4 |
| C+hand against C | +4.2 ± 0.4 | +4.4 ± 0.4 | +3.7 ± 0.4 | +4.1 ± 0.4 | +4.1 ± 0.5 |
| H against its start | +2.8 ± 0.7 | +1.1 ± 0.6 | +0.9 ± 0.6 | +1.1 ± 0.6 | +1.5 ± 1.4 |
| Against `cycle`: H | +22.4 | +22.1 | +21.4 | +22.7 | +22.1 ± 0.9 |
| Against `cycle`: C | +18.5 | +18.3 | +17.3 | +17.7 | +17.9 ± 0.9 |

- **Add the two rows to a finished coach.** That costs no training and gives 4.1 of the 4.2 points. Training around the climb adds half a point, which is real but not worth 60,000 calls.
- Training keeps a taught climb: 2.2 to 2.4 robots are up at the end of a match, of 2.6 to 2.8 that try. They give up about 5 points at the speaker for it.
- No traps are tried.
- This is a taught strategy. No coach found it alone.

Files: `simulation-results/studies/crescendo-4-feeding/part-b/tables-climb.txt` (SHA-256 `b79865fb657ad835...`), `climb-normal.json` (`cec8be6386d1273d...`), `inputs.sha256`.

**Against real matches** (score breakdowns in `CRESCENDO.md`): Einstein alliances had 1.80 robots on stage and 0.37 traps per match, division playoffs 1.75 and 0.45. So the taught coaches climb a little
more than real alliances, and the others, which never climb, miss something real teams do. Our coaches still never trap. At 5 points each, real rates would be worth about 2 points per match before
the time it costs. That has not been tested.

## On top of the passing coaches (development, 200 fixtures from 649600)
The same two rows added to the coaches of [Test 2](crescendo-2-amp-pass.md) that pass, against the same coach without them:

| | C63 | N63 | N62 |
| --- | ---: | ---: | ---: |
| Normal pace | -0.3 ± 0.6 | +0.8 ± 0.7 | -0.6 ± 0.6 |
| Matched pace of [Test 3](crescendo-3-defender.md) | +2.6 ± 0.7 | +3.5 ± 0.8 | +2.6 ± 0.7 |

At the simulator's fast pace a passing alliance scores so much in the last seconds that climbing gains nothing. At a real pace it gains about 3 points. So the 4 points above do not carry over to every coach.
Every robot had an amp here, which was not so in the climb study. Files: `simulation-results/studies/dev/combo/`.
