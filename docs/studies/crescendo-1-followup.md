# Crescendo Test 1: the follow-up runs

**Status: draft.** It is frozen by a commit once every artifact below is complete. The panel stays sealed until then.

## Question
Does the decision structure (joint or independent) matter when continuing one good coach, and how does a slower midfield change that?
Separately, does training from scratch at midfield speed 0.6 lead to passing?

## Coaches
Submitted champion of each file, whatever it scores. None is left out.

| Group | Machine | Trained physics | Seeds | Start |
| --- | --- | --- | --- | --- |
| A joint, continued | Windows | normal | 41, 42 | ind-control s21, plain conversion |
| B independent, continued | Windows | normal | 41, 42, 51, 52 | ind-control s21 |
| C joint, continued | Linux | normal | 51, 52 | ind-control s21, crowding moved to the pairs |
| D joint, continued | Linux | midfield 0.6 | 51, 52 | as C |
| E independent, continued | Linux | midfield 0.6 | 51, 52 | ind-control s21 |
| F joint, from scratch | Windows | midfield 0.6 | 21, 22, 23, 24 | habits 1 and 1 |
| G joint, from scratch | Windows | normal | 21, 22 (pass-control), 23, 24 | habits 1 and 1 |
| H source | Windows | normal | ind-control s21 | reference |

Windows 21 and 22 of group F were interrupted at about 43,000 of 60,000 calls. They were continued from verified copies of their
journals with the same program in `simulation-results/studies/crescendo-recovery`. Seeds 23 and 24 never started in the original
queue and were run there with the queue's own arguments.

## Comparisons
Panel 970000-970399, 400 colour-swapped fixtures, played once in each physics setting (midfield 1 and 0.6).

1. Every coach against `cycle`.
2. Direct: A against B at 41 and 42. C against B at 51 and 52. D against E at 51 and 52. Each in both settings.
3. Direct: D against C and E against B, same seed, in both settings: what training in the slower midfield is worth.

## Measures and analysis
- Primary: margin per fixture, averaged over both seats. Report each training seed with its 95% interval over fixtures.
- Secondary: passes, completed relays, stolen passes, amp notes and amplified notes, from the same fixtures.
- A, and C with D, are reported apart. The warm starts differ, so seeds 41-42 and 51-52 are never pooled.
- Two seeds per group: differences between groups are described with both values. No claim of a general effect from two seeds.
- All continued coaches share one source that was picked after seeing its result. Conclusions apply to that source.

## Commands
Program `trial-mid.exe` (SHA-256 `3a8dc68c...5e766`), the one that trained the Windows groups.
Exact command files and outputs will be listed here when the protocol is frozen.
