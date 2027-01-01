# Prompt: review and clean up the repository

Paste everything below the line into a new thread on this project, or tell a new thread to read this file and follow it.

---

Organize a comprehensive multi-agent review and cleanup of `C:\Users\consp\Projects\2D-match-Sim`. The repository has become messy.
It has unused files, duplicate simulators and notes that are wrong. I want a smaller repository that is easy to understand, with
correct documentation and the same working behavior. Afterward we will return to the tests in `SIM-IDEAS.md`. Do not start those tests.

Use multiple Claude and Antigravity agents, favoring Claude. You manage the work, resolve disagreements and check the results.

## Before anything else: make a full backup

Do this yourself before starting any agents.

1. Copy the whole project folder to `C:\Users\consp\Projects\2D-match-Sim-backup-<date>`. It is about 5.5 GB. Use a real folder copy,
   such as `robocopy` with `/E /COPY:DAT /DCOPY:DAT /XJ`. **Do not use `git clone`**, which would leave out uncommitted and ignored
   files, including our newest trainers and coaches. Include `.git`, `simulation-results` and the build folders. Check free disk space
   first. Never use `/MIR` or `/MOVE`, and never copy into a folder that already exists.
2. Worktrees live outside the project folder. For each one in `git worktree list`, copy its uncommitted, untracked and ignored files into
   `worktree-files/<worktree name>` inside the backup. Skip only build output and `node_modules`. Their commits are already in the
   copied `.git`.
3. Verify it. Compare file counts and total sizes, and compare checksums for everything except build folders. Run `git fsck` in the
   backup and confirm it has the same branches and uncommitted changes. List any file that failed to copy.
4. Training may still be writing files while you copy. If so, after both queues finish, copy
   `simulation-results/discovery/season-es/2024/results` into the backup again and verify it. Stage 2 cannot start until this is done.
5. Tell me the backup's location, its size and whether it passed.

After that, treat the backup as read-only. No agent may work in it, build in it or clean it. If the backup fails, stop and tell me.
**Do not delete it when the cleanup ends.** I will decide that after I have checked the result.

## Two stages

**Stage 1 changes nothing.** Agents review everything and you give me one cleanup plan. Then stop and wait for my approval.

**Stage 2 makes the approved changes.** Work on a new branch in small commits that can be undone one at a time. Do not push or merge
unless I ask.

## Protect these first

- **Uncommitted work.** `match2026.js`, `REBUILT.md`, `tests.mjs` and `GAME-SETUP.md` have uncommitted edits. `research/`,
  `LEGACY-TRAINING.md`, `SHARED-FOUNDATION.md`, `SIM-IDEAS.md` and `CLEANUP-PROMPT.md` are new. The first three hold the
  corrected Rebuilt defense and turret shooting. `GAME-SETUP.md` is a large rewrite, so compare it with the committed version and
  report any useful lesson it lost. Ask me before committing this work, and make that the first commit of stage 2.
- **Ignored work.** Git ignores `simulation-results/`. It contains our only copies of the newest Crescendo and Rebuilt trainers,
  trained coaches, replays and research. "Ignored" does not mean disposable.
- **The Crescendo source.** `simulation-results/discovery/season-es/2024/rust` contains a paused, untested amp-and-passing
  experiment. Its `results/amp-pass` folder has the original source and a patch. Preserve both versions.
- **Running jobs.** Before touching `season-es` or building anything heavy, check that both queues ended with `ALL FINISHED`:
  - `simulation-results/discovery/season-es/2024/results/followup/status.txt`
  - on `connor@maryspc-linux`, `~/.t3/projects/sim-compute/runs/warm24/status.txt`

  If a queue stopped early, tell me. Do not restart it. Leave everything on the Linux computer unchanged.
- **Sealed test matches.** Never play or inspect Crescendo seeds 970000–970399.
- **Blind-run material.** Keep the blind-run write-ups and their evidence. Agents doing future blind setups must not see results, so
  keep that material clearly separated. Leave `C:\Users\consp\.t3\worktrees\blind-setups` alone. Those are separate repositories.
- **Browser saves and replay servers.** Do not change saved-data formats or stop servers you did not start.

## Starting facts to verify

I had these checked on December 31, 2026. Treat them as leads.

- On the current uncommitted code, `npm test` passed 190 tests and `npm run test:wasm` passed 3.
  That is a starting point. It does not show that the tests are useful or that they cover what matters.
- The top level has about 100 files. Several generations of code sit together: browser simulators, older JavaScript trainers,
  WebAssembly modules, the adopted Rust DunkTank coach in `rust/coach-lab`, and the ignored season trainers.
- A filename search found no references from the app or npm scripts to `trainer.mjs`, `test-reporter.mjs` and
  `rebuilt-physics-bench.mjs`. It found `traffic.js`, `contact-check.mjs` and `alliance-plan-toy.mjs` used only by tests. Check for
  manual commands, documentation and dynamic loading before calling anything unused.
- `simulation-results` has more than 20 Rust `target` build folders totaling several gigabytes. They can be rebuilt, but some hold
  programs that saved results refer to.
- `discovery/2024`, `discovery/2026` and `discovery/dunk` hold identical-looking copies of `GAME-SETUP.md`, `RUST.md`, `DISCOVERY.md`
  and `CRYSTAL-CAVERNS.md`. `discovery/coach/night` holds many copies of one source tree.
- There are two 2026 trainers, `discovery/2026` and `discovery/season-es/2026`.
- There are 22 extra worktrees and about 38 local branches. Most branches appear to be fully included in `online-rebuilt`. These have
  commits that are not: `blind2/*`, `blind3/*`, `gpu-acceleration`, `rust-sim`, `speed` and `t3/reefscape-blind-training`. Two
  worktrees have uncommitted files: `t3-51a21ac5-05cb8199da476b1e` and `t3-cfb0b62e-2ef05983fef4f2fb`.

Documentation leads:

- `REBUILT.md` says defenders prefer turret shooters less. Check that against the corrected code.
- `LEGACY-TRAINING.md` calls the drive coach "proposed", but commit `e638fe9` adopted it.
- `DRIVE-COACH.md` describes scoring whole three-robot assignments, while the adopted DunkTank coach decides for each robot separately.
- `SHARED-FOUNDATION.md` and `ROADMAP.md` read as future plans. Check what has happened since.
- `README.md` does not mention DunkTank or the drive coach.
- `season-es/RESULTS.md` and `season-es/2026/NOTE.md` report older physics. Preserve the numbers and label them as historical.
- `SIM-IDEAS.md` has the latest conclusions. Check it against the saved result files too.

## Stage 1: review

Give each agent a clear area and a fresh context. Agents only read, apart from writing their own report in
`simulation-results/cleanup-review/`. Tests and builds must run in a separate copy that includes the uncommitted work.

1. **App and JavaScript.** Trace what the server, pages, workers, tests and commands use. Find dead code, duplicate logic and bugs.
2. **Rust and WebAssembly.** Map every trainer and copied source tree. Name the current version for each game and list real differences.
   Recommend how to bring the Crescendo and Rebuilt trainers into tracked source.
3. **Documentation.** Check every markdown file claim by claim against code, tests and results. Cover commands, paths, numbers, game
   rules and project status. Find contradictions, repetition and outdated plans.
4. **Results and research.** Sort `simulation-results/` and `research/`. Identify unique evidence, trained coaches worth keeping,
   superseded runs, copies and files that can be regenerated. Check for broken links between saved results and the programs behind them.
5. **Git.** Review branches, worktrees, ignore rules and large files. List unique commits and uncommitted files for each branch or worktree.
6. **Correctness.** Look for real bugs in match rules, scoring, physics, seeds, training and saved data. Reproduce each one. Separate bugs
   from modeling choices.
7. **Tests.** Review every test, including the Rust ones. For each, name the behavior it protects and whether the real program uses that
   code. Find tests of unused code, duplicates, tests that cannot fail, tests that repeat the implementation, outdated expectations and
   slow tests with little value. Check suspicious tests by breaking the code they cover in a separate copy. Also list important behavior
   with no test, such as scoring, saved data, replays and the coaches we use.

Code used only by tests counts as unused unless there is another reason to keep it. Review the code and its tests together, so a test
does not keep dead code alive.

Then have a new agent, which has not seen your conclusions, try to disprove every proposed deletion and serious bug. Check important
claims yourself.

Give every item one label: **keep**, **fix**, **merge**, **move**, **archive**, **delete** or **ask me**. Each needs evidence and a risk.
Lack of imports alone is not enough evidence to delete something.

## The plan to show me

Keep it short enough to read in ten minutes, with full tables in a linked file. Include:

1. The biggest problems and your recommended final folder layout.
2. Exactly what would be deleted, grouped by purpose, with sizes and how each group can be recovered.
3. What moves into tracked source, including which trained coaches.
4. Bugs and documentation errors to fix, plus tests to remove, repair, combine or add, with a reason for each.
5. Which branches and worktrees can go. List any unique work separately.
6. Decisions only I can make, each with your recommendation.

End by asking for approval of named groups, then stop.

## Stage 2: after approval

1. Record the test results, file counts and sizes before changing anything.
2. Confirm the full backup is complete and up to date. Restore a few files from it into a temporary folder as a test. Then commit
   the uncommitted work as approved.
3. Clean in this order: generated files, duplicates, unused code, folder layout, bug fixes, documentation. Keep file moves separate
   from behavior changes.
4. Delete only what I approved. Inspect each item again first. Before removing a worktree, check for uncommitted files. Before
   deleting a branch with unique commits, confirm that the backup has it.
5. Give each bug fix its own commit and a test that fails without it. Do not change physics assumptions, strategy or training
   settings as part of cleanup. List those for later.
6. Keep one current document per subject. Remove repetition, mark historical results clearly and add a short index that says where to start.
   Update `SIM-IDEAS.md` whenever a path moves.
7. After each group, run the relevant tests. At the end run `npm test`, `npm run test:wasm` and the Rust tests for every trainer we
   keep. Start the app and check every game, a replay, training and video export. Confirm that kept coaches still load and give the
   same scores on a few development seeds.
8. Have a fresh agent review the final changes for lost work, broken links and wrong documentation. Fix what it finds.

All remaining tests must pass, but keeping 190 tests is not a goal. Fewer, better tests are fine. Remove an irrelevant test only as part
of the approved plan, and explain what still covers that behavior or why it no longer matters. Never weaken or delete a test because
it fails. Find out whether the test or the code is wrong. Never commit secrets, manuals or large build output. If an agent runs out
of usage, save its findings and continue with another.

Finish with a short report: what changed, before and after sizes, bugs fixed, test results, what was kept on purpose, where the backup is and how
to restore removed items from it, and whether `SIM-IDEAS.md` is ready to start.
