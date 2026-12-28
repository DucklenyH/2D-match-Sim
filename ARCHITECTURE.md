# System architecture

## Local process

The Node server binds to 127.0.0.1 port 4173. It serves a fixed allowlist of assets and accepts JSON up to 64,000 characters for individual matches and legacy batches. It has no user accounts and is intended for one trusted local operator. The browser stores named project snapshots under localStorage.drivebase. When an operator submits a saved run, the server writes independent snapshots of its inputs and results. The calculator hashes a local file inside the browser and only compares the result with the reviewed fingerprint.

| Boundary | Contract |
|---|---|
| GET /config | season (REBUILT), defaults (relay), relay limits and roles |
| POST /match | {project} returns score, bonus, final bots, frames and events |
| POST /batch | {project,count} returns rows and summary for 1 to 100 seeds |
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

The installed Node runtime runs the TypeScript kernel directly. Native browser modules and Canvas need no npm package install. The optional Rust build produces WebAssembly used from the same simulator entry points in Node and the browser. The visualizer plays precomputed snapshots locally. Scrubbing does not re-run decisions or consume random numbers. Batches use a bounded Node worker pool and preserve the requested seed order. Saved runs write results in chunks so progress survives a restart. The separate trainer also uses a bounded worker. See [self-play](SELFPLAY.md).

Each robot study schedules both scenarios within one match cap. Each seeded round evaluates every concept and the Average benchmark against shared fields drawn separately from the Qualification and Playoff pools, on both color assignments. Pools are recorded with the study so saved matches can be reconstructed. Saved rows record the seed, scenario, and lineups. Qualification RP is computed from the simulated scoring result. Playoff rankings use win rate.

## Simulation semantics

Robots with `learnedPolicy` use a learned action selector in TELEOP instead of the reactive mode selector or legacy four-state playbook. Models serialize with each robot and are checked at the season boundary. Learning hooks are an optional fourth argument to `simulateSeason`; ordinary matches use deterministic inference and never update weights. Random exploration uses a seeded stream separate from game physics. Training records action probabilities and observations, then updates all three actors from the final alliance outcome. See [SELFPLAY.md](SELFPLAY.md) for training and validation details. Programmed AUTO, physics, navigation, and climbing remain controllers.

The engine dispatches on game.version. The season replay stores FUEL positions in internal fixed-point units as base64 little-endian uint16 pairs indexed by persistent piece ID. A zero x coordinate indicates a piece outside the floor simulation. Chute counts and flight coordinates are separate. The client interpolates poses without changing scoring or physics. See [REBUILT](REBUILT.md) and [CHARGEDUP](CHARGEDUP.md) for the two manual-backed FRC games. The following description covers the separate relay demo.

### Circuit Relay

A match begins with frame zero. Each 100 ms interval uses its starting phase. Its effects appear in the next frame. The engine rotates robot update order, applies downtime and phase eligibility, resolves docking or role intent, chooses the nearest available own-lane piece or feeder and advances toward a target. Motion uses a braking speed envelope and clamps at targets and contact. Wall and opposing bumper bounds are hard. Lane separation prevents partner and obstacle contact by construction. Time at a target accrues in whole steps. A shot attempt consumes one piece and draws a success sample. One seeded random stream drives failures, shots and docking. Matched seeds reproduce a design exactly, but different decisions can shift subsequent draws.

Each robot observes its lane, own internal state, public score and clock. Defense can deny feeder access indefinitely in this simplified topology. There are no pin timers, lateral passing, adaptive routing, full collision dynamics, human players, or realistic ball trajectories. The displayed velocity can drop instantly at a target. Results can exaggerate defense and are unsuitable for real robot sizing.

The browser calculates red strict wins divided by total matches. Ties are separate from wins. Mean SE is sample standard deviation divided by square root of sample size. It measures sampling variation within the model only. The score threshold is a synthetic bonus. No demo result is a 2026 prediction.

## Evidence boundaries

The header game selector reads the installed-year catalog in `games.js` through `/config`. CHARGED UP 2023 and REBUILT 2026 have distinct engines, field rendering and year-keyed robot libraries. Circuit Relay remains a legacy demo, not another FRC year. The 2026 Simulation Lab has no CHARGED UP search adapter yet; it reports that scope rather than reusing REBUILT scoring or strategy as a substitute.

Robot libraries use year-specific storage keys. The current alliance library and search implementation are 2026-specific and must gain their own adapters when a new year is added. Switching game versions keeps separate in-session projects and lab views so running work retains its original context. Named project saves are deep snapshots, not references to editable active lineups. They include match inputs, not optimization results. The selector does not offer an in-app game importer.

Season evidence is limited to the user-supplied 2026 TU22 and 2023 CHARGED UP manuals. No outbound data service is configured. Scoring facts and field totals are manual-backed; robot capabilities, policy, and physical simplifications are labeled assumptions in the season model notes.

Future season packages must specify season, document digest, revision, page, rule identifier where present, review state and provenance per field. Permit only user-supplied manual material and approved prior games from the target season. Reject missing season, later evidence, online results and cross-season defaults. Keep scenario assumptions explicit and out of verified facts. No 2026 defaults may populate a 2025 project.
