# Resume here (2 January 2027)

Written when work moved from the Windows PC to a laptop. Goal: work out the winning strategy of an FRC game from kickoff information only. The first real test
is the 2027 game, released 9 January.

## Branches

| Branch | What it holds |
|---|---|
| `studies/sim-ideas` (this one) | Everything finished: simulators, trainers, selected coaches, study results, method documents. Contains `cleanup/verified-20261231` |
| `command-search` | The basic-command experiment, built semi-blind. Its own `HANDOFF.md` and `PROTOCOL.md` |
| `semi-blind/crescendo-commands` | The stripped base that experiment started from |

Nothing is merged to `main`. Read `SIM-IDEAS.md` for the status of every idea and `docs/method/KICKOFF-WORKFLOW.md` for the kickoff plan.

## Running now, on the Linux PC

The basic-command experiment: 10 searches, then the steps of its protocol, all started by `queue.sh`. Folder
`~/.t3/projects/sim-compute/runs/command-search`; progress with `tail queue.log`. Expected to finish on the morning of 2 January.

**Interim scores, not a result:** prebuilt jobs only (F) was ahead of basic commands (H) in every run.

## When it says ALL DONE

1. On `command-search`: commit the entries, `entries.sha256` and the output of `queue.log`; write `RESULTS.md`.
2. Play the sealed panel once and grade with `docs/studies/crescendo-8-commands.md` on this branch. **Whoever works on `command-search` must not read that
   page before the entries are frozen.**
3. Record the result there, in the seed ledger (`docs/studies/README.md`) and in `SIM-IDEAS.md`.

## Not on GitHub

Raw results are ignored by Git. They were copied to `~/laptop-handoff` on the Linux PC:

| Path | What |
|---|---|
| `simulation-results/` | All raw runs and replays, without build folders |
| `command-search/` | Windows half of the experiment, pilots, tools |
| `all-branches.bundle` | Every local branch, also the old ones not pushed. `git fetch all-branches.bundle 'refs/heads/*:refs/old/*'` |
| `claude/memory/` | Agent memory. Copy into the memory folder of the new checkout |
| `claude/*.jsonl` | Transcript of the lead session |
| `loose/` | Uncommitted leftovers of two old worktrees |

Documents that name `C:\Users\...` or `simulation-results/` mean these copies.

## Open decisions

- Use the 2027 game on 9 January as the first real test?
- Allow a "taught" track, where known jobs are shown to the trainer, in `GAME-SETUP.md`?
- Make the sheet of human estimates (low, likely, high) a required kickoff step?

## Setting up the laptop

Node and Rust (`cargo`). Clone, check out `studies/sim-ideas`, then follow `README.md`. Trainers build with `cargo build --offline --release` inside
`rust/seasons/<year>`; leave out `--offline` the first time.
