# System architecture

## Local process

The Node server binds to 127.0.0.1 port 4173. It serves a fixed allowlist of assets and accepts JSON up to 256,000 characters for individual matches, batches and AUTO previews. Simulation, training and study endpoints answer only requests from this computer. It has no user accounts and is intended for one trusted local operator. The browser stores named project snapshots under localStorage.drivebase. When an operator submits a saved run, the server writes independent snapshots of its inputs and results. The calculator hashes a local file inside the browser and only compares the result with the reviewed fingerprint.

| Boundary | Contract |
|---|---|
| GET /config | season (REBUILT), defaults (relay), relay limits and roles |
| POST /match | {project} returns score, bonus, final bots, frames and events |
| POST /batch | {project,count} returns rows and summary for 1 to 100 seeds |
| POST /auto | {project} returns AUTO-only frames, events and score (2024, 2025, 2026) |
| GET and POST /training?game=YEAR | Strategy training status and control (2024, 2025, 2026), see [training](SELFPLAY.md) |
| POST /simulation-runs | Starts a background run from one or more labeled project snapshots and match counts |
| GET /simulation-runs and GET /simulation-runs/:id | List saved runs and load status, progress, and inputs |
| GET /simulation-runs/:id/results | Streams committed per-match NDJSON in entry and seed order |
| POST /robot-studies | Schedules a persisted REBUILT comparison under a combined match budget for Qualification and Playoff |
| GET /robot-studies and GET /robot-studies/:id | List saved studies and load separate scenario rankings, Qualification RP chances, and individual feature comparisons |
| engine.ts | Pure validate, phase and simulate functions, record=false skips replay allocation |
| lab.ts, batch-worker.mjs | Headless match rows; a bounded server worker pool runs batch seeds concurrently |
| sim-runs.mjs | Run orchestration and a project-local file store for inputs, progress, and match rows |
| rust/navigation, navigation-wasm.js | CHARGED UP and REEFSCAPE obstacle routing, built as a WebAssembly module with a JavaScript fallback |
| rust/rebuilt-physics, rebuilt-physics-wasm.js | REBUILT FUEL floor motion, collisions, intake contacts, target selection, and field supply observations |
| field.js | Canvas drawing from game geometry and replay state |
| app.js | Playback, input forms, analysis, storage and navigation |
| rebuilt.js | Shared TU22 manual subset and calculator |
| season.js, match2026.js | Version 2026 configuration, validation, field, clock and simulation |
| chargedup.js | Manual-backed 2023 CHARGED UP configuration, validation, pieces, GRID, scoring and endgame simulation |
| fuel.js, referee.js | Per-piece contacts, flights and automatic calls from physical events |
| policy.js | Versioned 38-feature actors, task and target selection, and saved-policy migration |
| learn.js, learn-worker.js, compare.js | Self-play league training, frozen checkpoint selection, independent reporting, background UI |
| arena.js, compare.js | TU22 field layer and comparison tools |
| crescendo*.js, reef*.js | CRESCENDO 2024 and REEFSCAPE 2025 engines, policies, robots and views |
| strategy-training.mjs, evolution.js, alliance-plans.js, training-games.js, strategy-ui.js | Web Strategy training: evolution runner, per-game adapters and page |
| legacy/ | Older standalone trainer, search and saved tournament. The server keeps their old URLs |
| tests/, perf/ | Node tests and [offline benchmarks](perf/README.md) |
| rust/coach-lab | DunkTank drive coach, see [commands](rust/coach-lab/COMMANDS.md) |
| rust/seasons/2024, rust/seasons/2026 | Season trainers with their reproducible coach files; both include rust/shared/es.rs |
| rust/drive-coach | Reference joint selector, see [drive coach design](DRIVE-COACH.md) |

The installed Node runtime runs the TypeScript kernel directly. Native browser modules and Canvas need no npm package install. The optional Rust build produces WebAssembly used from the same simulator entry points in Node and the browser. The visualizer plays precomputed snapshots locally. Scrubbing does not re-run decisions or consume random numbers. Batches use a bounded Node worker pool and preserve the requested seed order. Saved runs write results in chunks so progress survives a restart. The separate trainer also uses a bounded worker. See [self-play](SELFPLAY.md).

Each robot study schedules both scenarios within one match cap. Each seeded round evaluates every concept and the Average benchmark against shared fields drawn separately from the Qualification and Playoff pools, on both color assignments. Pools are recorded with the study so saved matches can be reconstructed. Saved rows record the seed, scenario, and lineups. New studies are version 4, which draws Qualification fields from a random stream that no robot uses. Earlier studies keep their stored version and original fields, and rows from different versions cannot be combined. The server does not continue an interrupted study. Qualification RP is computed from the simulated scoring result. Playoff rankings use win rate.

## Manual command lines and tests

Run from the repository root with Node 24.

| Task | Command |
|---|---|
| Server | `npm start` or `start.cmd` |
| All JavaScript tests | `npm test` |
| One test file | `node --test tests/reef-tests.mjs` |
| WebAssembly build and tests | `npm run build:wasm`, `npm run test:wasm` |
| Contact check | `node contact-check.mjs 2025` |
| Benchmarks | [perf/README.md](perf/README.md) |
| Legacy tournament (overwrites legacy/selfplay.json) | `node legacy/trainer.mjs` |
| DunkTank coach | [rust/coach-lab/COMMANDS.md](rust/coach-lab/COMMANDS.md) |
| Season trainer tests | Run `cargo test --locked` from `rust/seasons/2024` or `rust/seasons/2026` to load the local Cargo settings |
| Season trainer usage | See the development checks below. |

### Trainer checks

The two season programs and the adopted DunkTank coach share `rust/shared/es.rs`. Their movement and decision code differs. From the appropriate year directory, build with `cargo build --locked --release -p trial`. On Windows these commands check previously used development fixtures. Supply a new filename for each run.

```powershell
# In rust/seasons/2024
.\target\release\trial.exe coach eval check24.json 73501 2 policies/ind-control/s21.coach.json:cycle policies/warm/joint/s41.coach.json:cycle policies/warm/joint/s42.coach.json:cycle

# In rust/seasons/2026
.\target\release\trial.exe coach eval coach:policies/turret-joint/train/coach-s31.json manual 73501 2 check26.json
```

The tracked 2024 trainer includes the edits of `paused-amp-pass.patch`, which is kept for reference and no longer applies. `TRIAL_ALL_AMP=1` gives S5 and T7 an assumed amp. `+from=` continues an independent or a joint coach and `+train=passing` then trains the passing weights only. `coach report OUT.json FIRST_SEED PAIRS A:B` plays the same matches as `coach eval` and adds what both sides did. Its terms are defined in the output. Every `TRIAL_` name must be a known option. A source trained in other physics needs `+physics=changed`, which is refused when nothing differs. `+relay`, `+catch`, `+pass` and `+far` with `+from` add to five recorded starting weights. `coach nudges` measures such a start. `TRIAL_ROLL` and `TRIAL_BOUNCE` let landed passes roll on and bounce off robots, in metres. `plan.rs` chooses between feeding and cycling during a match, and `coach plan` trains only that choice. In 2026, `TRIAL26_TRENCH_FIX=1` repairs low robots in the trench, and `TRIAL26_ZONE_JOB=1` with `+from=` and `+zone-start=VALUE/HOLD/DARK/WEAK` gives a finished joint coach the job of holding the rival zone, in two policy rows after the others. `coach zone-use` measures such a start and `+paired` marks the run without the job. `TRIAL26_EQUAL_WAY=1` takes the right of way from markers. All three are off by default. The five 2026 turret-joint policies cover seeds 31 through 35, including the defense-heavy outlier. The local results trees remain unchanged. Earlier numbers from different physics revisions are historical.

Both season trainers take practice opponents. `+field=SPEC`, once for each, gives 2 of the 4 pool fixtures of every generation (`+field-share=N`) to opponents that self-play never shows: a past centre of the run under a plan (2024: a rule such as `P0/3/20,m`, `T`, `U` or `g`; 2026: a plan such as `z2,o2`), or `side=SIDE`. Strength does not enter the update, because both ends of a trial change meet the same opponent and every field fixture is ranked apart. Half of the final selection is play against the field. The same command without `+field` is the control: same fixtures, calls and random changes.

For blind work exclude the [informed 2024](docs/informed/2024-BLIND-RUN.md), [2025](docs/informed/2025-BLIND-RUN.md) and [overnight](docs/informed/OVERNIGHT-REVIEW.md) reports, research, [studies](docs/studies/README.md) and results. The [roadmap](docs/archive/ROADMAP.md) and [foundation plan](docs/archive/SHARED-FOUNDATION.md) are historical. The latter study ran three pairs. Its local `simulation-results/discovery/foundation/dunk/eval/summary.md` records a mean difference of +1.1, with a 95% interval from -49.6 to +51.8.

## Simulation semantics

Robots with `learnedPolicy` use a learned action selector in TELEOP instead of the reactive mode selector or legacy four-state playbook. Models serialize with each robot and are checked at the season boundary. Learning hooks are an optional fourth argument to `simulateSeason`; ordinary matches use deterministic inference and never update weights. Random exploration uses a seeded stream separate from game physics. Training records action probabilities and observations, then updates all three actors from the final alliance outcome. See [SELFPLAY.md](SELFPLAY.md) for training and validation details. Programmed AUTO, physics, navigation, and climbing remain controllers.

The engine dispatches on game.version. The season replay stores FUEL positions in internal fixed-point units as base64 little-endian uint16 pairs indexed by persistent piece ID. A zero x coordinate indicates a piece outside the floor simulation. Chute counts and flight coordinates are separate. The client interpolates poses without changing scoring or physics. The game notes are [CHARGED UP](CHARGEDUP.md), [CRESCENDO](CRESCENDO.md), [REEFSCAPE](REEFSCAPE.md) and [REBUILT](REBUILT.md). The following description covers the separate relay demo.

### Circuit Relay

A match begins with frame zero. Each 100 ms interval uses its starting phase. Its effects appear in the next frame. The engine rotates robot update order, applies downtime and phase eligibility, resolves docking or role intent, chooses the nearest available own-lane piece or feeder and advances toward a target. Motion uses a braking speed envelope and clamps at targets and contact. Wall and opposing bumper bounds are hard. Lane separation prevents partner and obstacle contact by construction. Time at a target accrues in whole steps. A shot attempt consumes one piece and draws a success sample. One seeded random stream drives failures, shots and docking. Matched seeds reproduce a design exactly, but different decisions can shift subsequent draws.

Each robot observes its lane, own internal state, public score and clock. Defense can deny feeder access indefinitely in this simplified topology. There are no pin timers, lateral passing, adaptive routing, full collision dynamics, human players, or realistic ball trajectories. The displayed velocity can drop instantly at a target. Results can exaggerate defense and are unsuitable for real robot sizing.

The browser calculates red strict wins divided by total matches. Ties are separate from wins. Mean SE is sample standard deviation divided by square root of sample size. It measures sampling variation within the model only. The score threshold is a synthetic bonus. No demo result is a 2026 prediction.

## Evidence boundaries

The header game selector reads the installed-year catalog in `games.js` through `/config`. CHARGED UP 2023, CRESCENDO 2024, REEFSCAPE 2025 and REBUILT 2026 have distinct engines and field rendering. Circuit Relay remains a legacy demo, not another FRC year. Build search and Strategy training exist only for games with their own adapter. No game reuses another's scoring or strategy.

Robot libraries use year-specific storage keys. Library and search code must gain their own adapters when a new year is added. Switching game versions keeps separate in-session projects and lab views so running work retains its original context. Named project saves are deep snapshots, not references to editable active lineups. They include match inputs, not optimization results. The selector does not offer an in-app game importer.

The 2023 and 2026 models use only the user-supplied manuals (2023 CHARGED UP, 2026 TU22). The 2024 and 2025 models use the official manuals and public playoff data, listed in their notes. No outbound data service is configured. Scoring facts and field totals are manual-backed; robot capabilities, policy, and physical simplifications are labeled assumptions in the season model notes.

Future blind season packages (see [setup guide](GAME-SETUP.md)) must specify season, document digest, revision, page, rule identifier where present, review state and provenance per field. Permit only user-supplied manual material and approved prior games from the target season. Reject missing season, later evidence, online results and cross-season defaults. Keep scenario assumptions explicit and out of verified facts. No 2026 defaults may populate a 2025 project.
