# Practice against plans that real alliances used (both games)

**Status: protocol fixed 2027-01-01, before any run or panel. The Rebuilt half was amended the same day, before any run: equal right of way, as in the [zone study](rebuilt-3-zone.md).**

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
