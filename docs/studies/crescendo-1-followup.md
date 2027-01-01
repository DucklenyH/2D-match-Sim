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
queue and were run there with the queue's own arguments. From 02:32 on 2027-01-01 (about call 48,000 of seed 23, all
of seed 24) they ran on a faster program that was proven bit-identical, see the [ledger](README.md#compute).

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

- Every row uses the same 400 fixtures, so rows are paired with each other. No row is added after the panel is opened.

## Commands
Everything is in `simulation-results/studies/crescendo-1-followup/`, script `score.py`. It names each coach by group and seed (`A41`).

```
python score.py collect   copies the 21 coaches, checks budget, physics, seed and version, writes manifest.json with every SHA-256
python score.py dev       development check, see below
python score.py SEALED    the one use: 31 rows, 400 pairs, both physics, panel-970000-mid1.json and panel-970000-mid0.6.json
```

- Scoring program: `trial` from commit `849bf84`, SHA-256 `2900a8baea404630ba69bf0e616bf3f95a2486173b68832ba6eb49836ae93316`. It also reports passes and amp work.
- It plays the same game as `trial-mid.exe` (SHA-256 `3a8dc68c1aacaf8974916f8c4fb97389ec53760e2a34b1d628a0589a5c665e76`), which trained these coaches: all margins of
  the 27 rows available on 2027-01-01 are equal on fixtures 640200-640203, in both physics settings.
- The only settings used are `TRIAL_MID_SLOW=1` and `TRIAL_MID_SLOW=0.6`.
