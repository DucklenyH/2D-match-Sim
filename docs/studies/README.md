# Season study ledger

Owner: the orchestrating agent. Started 2026-12-31. Base commit `13593e9`. Raw outputs are in the ignored folder
`simulation-results/studies/` of the main checkout. This file is the only place where evaluation seeds are handed out.

## Evaluation seeds

A panel is played only by its own study, after its protocol is committed. Trainers never draw 900000-999999.

| Panel | Game | Study | State |
| --- | --- | --- | --- |
| 970000-970399 | Crescendo | [Test 1](crescendo-1-followup.md) | **Sealed.** One use, by the orchestrator |
| 973000-973399 | Crescendo | [Test 2](crescendo-2-amp-pass.md) | Unopened |
| 974000-974399 | Crescendo | Test 3, defender and traffic | Unopened |
| 975000-975399 | Crescendo | [Climb](climb.md) | Unopened |
| 976000-976399 | Rebuilt | [Seed 31 confirmation](rebuilt-1-seed31.md) | **Used 2026-12-31** |
| 977000-977399 | Rebuilt | [Separating the changes](rebuilt-2-ablation.md) | Unopened |
| 983000-983399 | Rebuilt | [Climb](climb.md) | **Used 2027-01-01** |
| 985000-985399 | Rebuilt | [Wheel-lock sensitivity](small-checks.md) | **Used 2027-01-01** |
| 988000-988399 | Crescendo | [Feeding plan, hand-made](crescendo-4-feeding.md) | **Used 2027-01-01** |
| 989000-989399 | Crescendo | [Feeding plan, trained](crescendo-4-feeding.md) | Unopened |
| 986000-986399 | Crescendo | [Shortlist length](small-checks.md) | **Used 2027-01-01** |

Prior use was checked on 2026-12-31 by searching every saved result, log and script under `simulation-results/discovery`
on Windows and the run folders on Linux. The numbers 970000-970199 appear only in DunkTank runs, a different game. The other
panels appear nowhere.

Used, no longer fresh: 965300-965699 (both games), 968500-968539, 980000-980199, 987100-987119.

## Development seeds

| Range | Use |
| --- | --- |
| 73501-73502 | Retained-coach reproduction |
| 600001-600999 | Earlier Crescendo development |
| 610000-619999 | Crescendo trainer, passing and climb work |
| 620000-629999 | Crescendo defender and traffic |
| 630000-639999 | Rebuilt trainer and climb work |
| 640000-649999 | Replays and pilots by the orchestrator |

Training can draw a development seed by chance. The evaluators refuse a fixture that a loaded coach trained on.

## Training seeds

| Seeds | Study |
| --- | --- |
| 21-24 | Crescendo from scratch, follow-up queue and recovery |
| 41, 42, 51, 52 | Crescendo continued coaches, already trained |
| 61-64, 1061-1064 | Crescendo Test 2 |
| 91, 92 | Crescendo nudge pilot, development only |
| 31-35 | Rebuilt, already trained, and the same seeds in the ablation arms |
| 36-38 | Rebuilt full arm |
| 71-74 | Crescendo climb teaching and feeding plan, shared control |
| 81-84 | Rebuilt climb teaching, if run |

## Compute

Windows PC (Ryzen 7 2700X, 16 threads, below-normal priority): Crescendo recovery and Test 2. Linux PC (Ryzen 5 1600, 12 threads):
Rebuilt ablation, every arm, so that the machine is not mixed up with an arm. The owner lifted the read-only rule for Linux at
2027-01-01 00:36. Work there goes only into `~/.t3/projects/sim-compute/runs/studies-20270101/`. Only the orchestrator starts runs
longer than a few minutes.
