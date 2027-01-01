# Crescendo Test 1: the follow-up runs

**Status: frozen 2027-01-01 04:12, before the panel was opened.** All 21 coaches are complete. Coach list, comparisons, physics settings, measures and analysis do not change from here.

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

## Frozen inputs
`manifest.json` SHA-256 `7218fa68332265722b6306d125ae3be273488cb09fe949c5001225245e92da30`, `score.py` SHA-256 `c3fd9b041793badf201c8e859acdabb37a7295aa3573560e78c0a4e056ea4969`.
The development check passed for all 31 rows in both settings. Prior use of 970000-970399 in Crescendo: none found in any saved result, log or script on either PC.

| Coach | SHA-256 |
| --- | --- |
| A41 | `6bd687e7464873d32cda3fe8362d4c31ca9c1a0245f38f66f02456aed73b1a14` |
| A42 | `3164bae6c002ef307109775c45fece0fbdcba52716d1f495d5c17fb809079bd9` |
| B41 | `a7c88f7fc6c94a441bdfde2b06cfb22a3e6613e1312918fdbf53e64da87a2146` |
| B42 | `47b25a38b57f6d71a60637167bf5d95dd7030c2df48631e47b4be14d297346b3` |
| B51 | `03133016e70caedcef40a77448fc49a192e2ce96def8e5854f85bcb26fb14ccc` |
| B52 | `19ece3ce7fa039e2b0f08bf18dd410e9d022a6bdfec8246aceafa89c6061adff` |
| C51 | `7933af11546888372df1ca415eb2cbbcc08c1ba2212697c1d671fbcce9dd8001` |
| C52 | `9e1ee7c87a84da28fb440517700e0b7edac9cf5a46fd9b2cf624033568218b86` |
| D51 | `de3b414b3c6b3020b78396c547483c3e827d6a22091d8e44c2f66600ea47c8bf` |
| D52 | `501d9e650360a8efaa488cc4c435b43f53e43d3203b748554883709cecec0dcb` |
| E51 | `a21c77b0e9a6b060a0b20298c911fe271aef678e279f7699af90b1c717d14ec1` |
| E52 | `4e4a8c5307f08b0a58280e05b172990b40facb1fd5d9957ecf65bb33b1de844f` |
| F21 | `a94bb2298d485462c29ffeac4f483bc64d93dda8b833e0859401d775194842fc` |
| F22 | `30eb8a440801a7295a50981ff8d88c3a1dddc14f6b874009561b62bec557e846` |
| F23 | `4a6add7c33efb48dfd30d6906a145e09fa91bf152b420b4787b6d8cd96428916` |
| F24 | `c30e147ece7e1ea766c364b4c60bb6e1f6566945853ca3a42cbd3c7a548ecb94` |
| G21 | `9ccb498f8c61ef5d16be0c89a3cbb676adb25580a9e20574bf4c3680a6dc989a` |
| G22 | `63f1dbe174f8e7febc63a6aef3ad4f671211d3143059e58ff957db1c7da8bfff` |
| G23 | `5273b2965a1ec408948c1a100662dd4d7ee6c345bc2ed5cc04196c777581daa7` |
| G24 | `a5acce7dd6706586792ba91a90ac9517502c3daa75be42f31dcec233014b7ed3` |
| H21 | `f7568bc710217553088b41ecb0f0e6088c51c5a5111919bb01d20fdb9c4bb33d` |
