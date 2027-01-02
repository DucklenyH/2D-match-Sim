# Handoff, 2 January 2027, 00:30: Windows PC switched off, Linux finishes alone

The five Windows runs (F3 H4 F4 H5 F5) were stopped after 30 or 31 of 40 epochs and moved to the Linux `main` folder (checksums equal).
`study/queue.sh`, copied to the Linux command-search folder, now does everything without a person: it waits for H1 F1 H2 F2 H3, resumes the other five,
then plays choose, main, removal, worlds, the 15 refits and the refit league, as fixed in PROTOCOL.md. Protocol and programs are unchanged.

- Progress: `tail queue.log` in `~/.t3/projects/sim-compute/runs/command-search`. It ends with `ALL DONE`, or with `FAILED` or `GAVE UP`.
- After a stop or reboot: `setsid nohup bash queue.sh >> queue.log 2>&1 < /dev/null &` in that folder. Finished epochs and steps are kept.
- The choice of entries is frozen by `entries.sha256`, written before any result is played. Commit it with the entries.
- Left for a person or agent: commit entries and results, read matches, ancestry, traces, RESULTS.md.
- A copy of the Windows `command-search` folder (`keep`, `runs/dev`) is in `~/laptop-handoff/command-search` on Linux. Paths starting with `C:/` below no longer apply.

**The text below is older.**

---

# Handoff, 1 January 2027, 21:50: main run under way

Protocol frozen in commit 1ffd6bb. All go-ahead conditions held (last pilot against `cycle`: H +29.0 +- 4.0, F +38.2 +- 4.5). Started 21:36:

| PC | Runs | Start or resume (same command; finished epochs are kept) |
|---|---|---|
| Linux, `~/.t3/projects/sim-compute/runs/command-search/main` | H1 F1 H2 F2 H3 | in the command-search folder: `bash rust/seasons/2024/study/main.sh ./t8 main 1200000 3 H1 F1 H2 F2 H3`. Only name runs that are not running |
| Windows, `C:/Users/consp/.t3/worktrees/command-search/runs/main` | F3 H4 F4 H5 F5 | `powershell -ExecutionPolicy Bypass -File rust/seasons/2024/study/main-windows.ps1 C:/Users/consp/.t3/worktrees/command-search/runs/main 1200000 4 "F3 H4 F4 H5 F5"`. Skips running ones |

All threads are used, as the user asked; Windows runs at below-normal priority. Waiting: `keep/watch.sh` (two hours at a time). Curves: `python keep/cv.py FILES`.
Linux sleeps when idle; wake it with `keep/wake-linux-once.ps1`.

Afterwards: copy Linux `main/*` to Windows `runs/main` and Windows runs to Linux `main`; `python3 study/post.py ./t8 main choose main removal worlds`; commit the
entries; `bash study/refit.sh ./t8 main 6 2 a1 b1 c1 ...` (can be split over both PCs); `post.py ... refits`; matches, ancestry, traces, RESULTS.md. The scripts were
tried from end to end on pilot plans. **The text below is older.**

---

# Handoff, 1 January 2027, about 17:30 (Windows restart)

Branch `command-search`. Everything is committed; nothing was pushed. No sub-agent is running.

## State

| Stage | State |
|---|---|
| 1 number sheet, drafts | done, accepted |
| 2 build, review, pilot | built and reviewed; **only the last pilot is open** (see "Runs") |
| 3 main run | **not started**. PROTOCOL.md is written but not frozen: budget and checksums missing |

**Human numbers: applied**, with the correction to number 10. World files in `rust/seasons/2024/worlds/`, answers and conversions in
HUMAN-NUMBERS.md Part C. Read back with the present build: range 16.3 ft, aim 0.50 s, 10 m in 2.62 s (2.66 in play), source 2.2 s from 6 m with
1.0 s slowed, floor 9.5, amp 1.5 s, throw 8.7 m, median miss 7.5 ft (7.7 in play), open carpet 29.9% slower, stage gap 19%, pickup in that gap 40%,
climb 1.0 s, trap 6.5 of 10 in 10 s.

## Checks on the present build (code of commit 976e338, `trial8.exe` / `t8`)

- Old check `versus cycle guard 645000 60`: +12.733 on both PCs.
- Tests: 39 passed, 3 ignored tracers.
- LIKELY world, small search: `start.json`, `start-played.json`, `log.jsonl`, `finalists.json` equal on both PCs (hashes in PROTOCOL.md).
  `state.json` and `curve.json` differ in wall time only. New today: one maths library for both PCs (`TRIAL_MATH=1`, in likely.env), because the
  systems' own functions gave different last digits in the start programs.
- SHA-256: `trial8.exe` d372f2b02342ce2d263cd2b95ca05e36a34bfc33d8274d9513961da188d1c134, `t8` 415ec210383626abf080b208936445a132bd86c29a12767d1d4e21e7a725b3cd.

## Go-ahead rule

| Condition | State |
|---|---|
| planted teamwork task solved | 5 of 6 seeds: 1, 3, 5, 6 with 24,000 matches, seed 2 with about 37,000. Seed 4 still at 0 after 85,000. The one-robot hill climb: 0 of 6 |
| no open serious review finding | yes. The protocol points (teamwork formula, equal refits, two-way interval) are now in the text |
| H improves from a random start, near or above `cycle` | yes in the earlier pilot (-17 to +33 against `cycle`), which ran before later physics fixes. **To be confirmed by p9** |
| both PCs equal bit for bit | yes |

## Runs

**Linux** (`ssh connor@maryspc-linux`, folder `~/.t3/projects/sim-compute/runs/command-search/`). Started with nohup, parent is process 1, they
survive a disconnect. The same command resumes from the last finished epoch.

| Run | PID | Command (after `. rust/seasons/2024/worlds/likely.env`) | Expected end |
|---|---|---|---|
| pilot H | 92532 | `RAYON_NUM_THREADS=5 ./t8 search H 42 652000 105000 5 60 2000 dev/p9-H` | about 17:33 |
| pilot F | 92533 | same with `F`, `dev/p9-F` | about 17:33 |
| planted task, seed 4 | 92339 | `RAYON_NUM_THREADS=3 ./t8 search H 4 651000 96000 8 60 300 dev/toy8-4 meet` | about 17:28 |

Curves: `python3 dev/cv.py dev/p9-*.txt` (columns: epoch, matches, seconds, leader's own mean, against `cycle`, against `loops`, cells, changes).

**Windows**, both suspended by the orchestrator, seed 41. Not needed for the decision if the Linux pair is clear. To rerun or resume, from the
repository root in Git Bash, only when Windows is free:

```
. rust/seasons/2024/worlds/likely.env
K=C:/Users/consp/.t3/worktrees/command-search
for a in H F; do RAYON_NUM_THREADS=5 nohup $K/keep/trial8.exe search $a 41 651000 105000 5 60 2000 $K/runs/dev/p9-$a > $K/runs/dev/p9-$a.txt 2>&1 & done
```

Saved from the temp folder in `C:\Users\consp\.t3\worktrees\command-search\keep`: `trial5.exe` to `trial8.exe`, `env.sh` (shell helpers, copy to
`/tmp/env.sh`), `cv.py`, pilot logs, calibration output.

## Review findings

All ten are fixed or documented (COMMANDS.md, PROTOCOL.md). Accepted limits: the gap at the stage is no choke point here (19% against 30% on open carpet);
LOW and HIGH replays do not train the plans again; `contest` stops when its target hangs.

## Next steps

1. Read p9 on Linux. H must rise clearly from the start and come near or above `cycle`. Read one or two matches of its leader for faults.
2. Try `study/post.py` on a dry folder on Linux. It has not been run yet. It needs H1 to H5 and F1 to F5, so copy the pilot folders under those names.
3. Fill in budget and checksums in PROTOCOL.md, replace "NOT FROZEN YET", commit. That commit is the freeze.
4. Start the Linux share, in the Linux folder:
   `bash rust/seasons/2024/study/main.sh ./t8 main 850000 2 H1 F1 H2 F2 H3` (raise threads if Windows stays away).
5. Queue, only when the orchestrator says Windows is free: the same script with `keep/trial8.exe` and `F3 H4 F4 H5 F5`. If it stays away, run
   these on Linux afterwards; results are the same on either PC.
6. Register the wait with `t3_background_wait`, end the turn.
7. After the runs: `post.py EXE RUNS choose main removal worlds`, then the 15 refits (PROTOCOL.md, measure 6), `refits`, traces, RESULTS.md.
