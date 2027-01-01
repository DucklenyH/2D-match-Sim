# Practice against plans that real alliances used (both games)

**Status: the Rebuilt half is finished (2027-01-01): practice opponents did not help. The Crescendo half is training on Linux.**

**Protocol: protocol fixed 2027-01-01, before any run or panel. The Rebuilt half was amended the same day, before any run: equal right of way, as in the [zone study](rebuilt-3-zone.md).**

**Why.** In training a coach only meets itself and its own past. The Einstein comparisons show plans that never appear there: a robot that holds the rival zone
(Rebuilt), and two feeders with a finisher (Crescendo). Untrained, both beat our coaches clearly.

**Question.** Does a coach that also practises against such plans play better against them, and what does it lose elsewhere?

## Arms
`+field=` gives pool fixtures to practice opponents. Everything else stays as in the control: start, seeds, match seeds, trial changes, number of calls. Reward: official margin only.
`+field-share=4`: every pool fixture goes to the field, a third of the evidence of each update. The pilots used 2 and showed nothing after 1,600 calls.

| | Crescendo | Rebuilt |
| --- | --- | --- |
| **F** | feeder `P0/3/20,m`, camper `T` | zone holder while the rival hub is lit `z2,o1`, zone holder always `z2`, fixed coach 35 |
| **C** control | arm C of the [climb study](climb.md) | arm C of the [zone study](rebuilt-3-zone.md) |
| Pairs | 71, 73 from s41; 72, 74 from s42 | 131-135 from coaches 31-35, trench fix and equal right of way on, `+paired` |
| Calls per run | 60,000 | 60,000 |
| Machine, same as C | Linux | Windows |

```
trial coach learn joint F 71 60000 +from=S +field=P0/3/20,m +field=T +field-share=4
TRIAL26_TRENCH_FIX=1 TRIAL26_EQUAL_WAY=1 trial coach es F 131 60000 +from=sources/coach-s31.json +paired +field=z2,o1 +field=z2 +field=side=coach:sources/coach-s35.json +field-share=4
```

## Evaluation
400 colour-swapped fixtures, once, after all runs of that game. Crescendo 992000-992399, Rebuilt 993000-993399.

- **Primary, Crescendo:** F minus C against s51 playing the feeder plan, which neither met.
- **Primary, Rebuilt:** F minus C against the pair's source coach with `climber=z2,o1=`.
- **Cost:** F against C direct, and both against the handwritten controller.
- **Other:** both against `T` and, in Crescendo, the feeder with roll and bounce 0.5 m. In Rebuilt against seed 35; pair 135 is shown apart, because 35 is its own start.
- Every pair with its interval, and a paired t interval over pairs. Two sources in Crescendo, so four pairs are not four independent cases.
- A gain only against the practised plan counts as that, not as a better coach. That needs a direct result of F against C that is not negative.

Added before the Crescendo panel was opened (2027-01-01): F against C, and both against the feeder plan, also in the "matched" setting of [Test 3](crescendo-3-defender.md).
Script: `simulation-results/studies/crescendo-practice/score.py`.

## Result, Rebuilt
Panel 993000-993399, played once. Equal right of way, paired t intervals over five pairs.

| | 131 | 132 | 133 | 134 | 135 | Over pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Primary: F minus C, against the old coach holding the zone** | +0.7 ± 5.7 | +0.9 ± 5.5 | -1.6 ± 5.3 | +1.9 ± 5.0 | +2.2 ± 5.5 | **+0.8 ± 1.8** |
| **Cost: F against C** | -3.4 ± 3.1 | +3.0 ± 2.9 | -4.0 ± 3.0 | +4.6 ± 2.7 | +0.9 ± 3.5 | **+0.2 ± 4.7** |
| F minus C, against an all-TELEOP holder | +1.9 ± 6.0 | +5.0 ± 5.7 | +11.2 ± 5.8 | -5.0 ± 6.0 | -0.6 ± 5.9 | +2.5 ± 7.6 |
| F minus C, against coach 35 | -0.8 ± 4.7 | +6.9 ± 4.6 | +0.6 ± 4.8 | +10.1 ± 4.7 | +1.5 ± 5.0 | +3.7 ± 5.8 |
| F minus C, against `manual` | -0.7 ± 4.4 | +3.7 ± 4.5 | +6.7 ± 4.7 | -3.3 ± 4.4 | -5.9 ± 5.3 | +0.1 ± 6.3 |

With rivals giving way the picture is the same: primary +1.1 ± 6.7.

- **Practice against the zone plan does not teach an answer to it**, even against exactly the plan that was practised. It costs nothing either. A gain above about 3 points is ruled out with equal right of way.
- **What was missing is the ability and not the opponent.** Coaches that were given the job ([zone study](rebuilt-3-zone.md)) beat these F coaches by 14.1 ± 8.3 (development, 40 fixtures from 645200), as much as they
  beat coaches without practice opponents (15.4 ± 11.7). So their gain is not just surprise. Give F the same job by the handwritten rule and the gap is 2.7 ± 4.4.
- An F coach sees the holder only through the general inputs. It has no order such as "push through" or "pass around". That may be why practice did not help. This was not tested.

Files: `simulation-results/studies/rebuilt-3-zone/tables-practice.txt` (SHA-256 `a7256e8e0d0ca1f5...`), `panel-practice/` with `panel-practice.sha256`.
