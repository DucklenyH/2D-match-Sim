# Strategy learning

The app has two separate learners. Neither is the [drive coach](DRIVE-COACH.md).

## Strategy training (evolution)

The **Strategy training** page is available for CRESCENDO 2024, REEFSCAPE 2025 and REBUILT 2026, with a separate run for each. It
evolves TELEOP strategies through self-play: robots change alone, in groups and through alliance plans, and a change is kept only if
paired trial matches support it. Hall of Fame keeps past champions as opponents and holds a title series every ten generations. Runs
can pause, resume and survive server restarts. They are saved under `simulation-results/` (or `DRIVEBASE_SIMULATION_RESULTS_DIR`).
Code: `strategy-training.mjs`, `evolution.js`, `alliance-plans.js`, `training-games.js`. Command line use: [legacy trainer
commands](LEGACY-TRAINING.md).

## Automatic build search (REBUILT, reinforcement learning)

Open **Simulation → Automatic build search**. The current red lineup supplies the three robots to optimize. After hardware screening and AUTO tuning, the current hardware and up to three build finalists each train through self-play. Quick uses 64 training matches per finalist, Normal 512, and Massive 4,096. The presets include training and checkpoint tests in their total match estimates. Custom settings expose the training count. Training uses a background browser worker and survives navigation between app pages. Reloading or closing the page stops it. Stop terminates the worker without changing saved designs.

Each robot has a versioned softmax policy with 38 match-state features. It observes cargo, HUB state, time and score, field position, fuel availability and distance by region, teammate and opponent activity, hardware, and previous choices. It can choose to collect on the home side, in midfield, or on the far side; shoot; defend an active shooter or the nearest opponent; or ferry. It commits for about three seconds, then can switch at a phase change or when its current task is no longer available. Saved policies from earlier versions are upgraded when loaded.

The actor uses REINFORCE with a running baseline. Training reward combines match score margin and win/loss with per-robot score, foul, travel, inactivity, and stuck-time feedback. It also adds a small alliance reward for covering more jobs, avoiding identical task mixes across robots, and matching each robot's choices to its size-derived capacity, intake, shooting, and drive capability. Travel has a small cost; idle and stuck time cost more, so the policy favors useful activity without treating necessary repositioning as a mistake. Robots train on both colors against a league of varied lineups and archived policies. Checkpoints are selected on separate held-out opponent lineups, then compared on the same seeds and sides. Physical motion, path following, aiming, pin release, and climb timing still use the simulator controllers; learning selects tasks, fuel regions, and defensive targets rather than motor commands.

The Automatic build search selects policies and hardware across all three robots. It keeps at most two trained finalists plus the current lineup, so the output is a short candidate list. Candidate builds and human-player plans use paired seeds against the same deterministic benchmark lineup recipes for a given saved robot library. Finalist validation has a 12-seed minimum (or four times the screening seeds, whichever is larger), capped at 250. The winning build and current lineup then get a second paired check on a separate lineup mix and seed range, plus stress cases. Results show win-rate uncertainty, paired confidence ranges, whether the measured lift is conclusive, and each finalist robot's main learned job, decision share, and hardware-fit estimate. Quick is a screening preset; it cannot settle close comparisons. Learning can fail to improve and the search does not guarantee an optimum.

Field Simulator replay includes a strategy and activity timeline. It distinguishes collection, shooting, ferrying, defense, travel, aiming, waiting, repairs, and climbing. Segment tooltips show the recorded decision reason. Clicking a segment selects that robot and jumps to the recorded moment; the inspector shows the robot's recorded reason for its choice.

Save a finalist alliance or individual robot to persist the model weights alongside hardware, AUTO route, and other settings. Robot Builder identifies an active policy and preserves it through edits. Assign those saved robots in Field Simulator to use learned decisions. Training a saved trained lineup resumes from its weights using subsequent training seeds. The search retrains each finalist after hardware and AUTO changes, then tests human-player plans. The original lineup remains a fallback if no trained candidate wins more often. Attribute effects revert one setting while holding policies and the rest of the lineup fixed; they do not retrain each counterfactual.

`node --test tests/tests.mjs tests/learning-tests.mjs` validates the match engine, policy updates, masks, reproducibility, persistence, and evaluation separation. All game evidence remains the supplied manual. Model features, optimization settings, and robot performance are engineering assumptions.

## Legacy evolutionary experiment (archived)

The sections below describe the older standalone trainer (`legacy/trainer.mjs`) and its archived data (`legacy/selfplay.json`), not the current Strategy training or build search. They are kept as a historical record.

## Your saved robots

In Robot Builder save hardware and match strategy together. Older hardware-only entries receive default strategies when opened. Drive orders stay with the match. In Self-play select the saved REBUILT entries to train with. Select three or more for distinct teammates, or enable repeats. The same design can appear on both sides. No preset opponents are added.

Choose wins or qualification RP. The population is at least large enough to include every robot once. If all combinations fit in one generation, the initial population includes each trio. Otherwise the search samples lineups. Each generation competes against current policies and, after the first, the prior leader. The two strongest survive. Children mix station assignments and vary AUTO waypoint positions and durations and change role tables, supply, route and climb timing. Hardware, preload, AUTO participation and climb level stay fixed. The search uses up to four local browser workers. Keep the tab open. Navigation inside the app does not cancel the search.

Up to four finalists, favoring different sets of teammates, play the same seeded opposition twice per pairing with colors swapped. Half of the opponent draws use saved settings and half use randomized strategies. Each finalist also tests its original strategies and retains the better result. Wins give ties half credit for ranking, while displayed win percentages count only outright wins. Mean score margin breaks objective ties. These comparison matches select the winner, so they are not an independent estimate of future performance. Repeat across seeds to assess stability.

The latest completed result persists locally. Choose a rank to inspect strategies, replay matches, apply it against your current blue lineup, or save all three as new copies. Original library entries remain untouched.

## Preset example

Expand **Example tournament** to inspect the separate saved policies. Pick a test set, lineup and trial number. Odd trials put the selected team on red and even trials put it on blue. Open replay uses the recorded opponent and seed. Use as red vs. original starts a new comparison. Edit the four actions in Robot Builder. Save project preserves the learned decisions. Running `node legacy/trainer.mjs` from the project directory repeats the tournament locally with up to five CPU workers. **It overwrites the tracked `legacy/selfplay.json`** and writes `training-progress.json` in the current directory. The runtime uses Node.js 24 without network access. Training progress appears in the terminal.

## What learned

Each alliance has three policies. At a shift boundary and every two seconds a robot selects an action using its HUB state and whether its alliance trails. Evolution selects that action table, station-based AUTO route via crossing preference, supply preference, crossing preference, AUTO climb and return times. The mixed track can also choose one of six fixed designs per station. The motion, collection, aiming, role primitives and referee are programmed. No design changes during a match. This is population-based policy search, without neural control or a claim of optimality.

Only the supplied 2026GameManual.pdf TU22 supplies rules, staging, terrain and scoring. The manual does not establish feasible robot performance or relationships between mechanisms. All profiles, training weights, initial policies, physics parameters and opponent distributions are hypothetical. The study compares bundles, not the isolated causal effect of each mechanism.

## Run 341

| Stage | Matches | Method |
|---|---:|---|
| Self-play | 2,304 | 2 tracks × 8 generations × 12 teams × 6 opponents × 2 colors |
| Selection | 224 | 7 candidates × 16 unseen lineups × 2 colors |
| Held out | 480 | 3 finalists including baseline × 80 scenarios × 2 colors |
| Direct duel | 80 | Learned mixed vs. learned standard |
| Hardware stress test | 1,260 | 9 lineups × 14 reference teams × 5 seed pairs |
| Fresh head-to-head | 160 | Stress winner vs. two learned finalists on new seeds |
| Total | 4,508 | Full matches with physics and score reconciliation |

The search uses seed 341. Each generation competes against the baseline, the most recent champion, an archive draw and three current population draws. The two best survive. Children inherit station policies from the best four, then individual fields are resampled with 25% probability. Fitness is the mean of win credit (1, 0.5 for a tie, 0 for a loss) plus 0.003 × score margin plus 0.025 × qualification RP. Ranking is specific to that objective. Every matchup swaps sides using the same seed. Paired matches are dependent. Archive opponents and stress lineups repeat.

## Interpretation

Use the held-out, stress and fresh head-to-head tables to compare performance across different opponents. Intake uses a simplified bumper-width capture model. Validate cycle times and capacity with real hardware before making design decisions.

The saved JSON contains the rule revision, search seed, profiles, leaders, validation scores, test opponents and results. Each raw row is red score, blue score, red RP, blue RP, credit to red and credit to blue. Evaluation seeds increment once per mirrored pair. See `legacy/trainer.mjs` for generation scheduling.
