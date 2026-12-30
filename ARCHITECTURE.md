# Simulator architecture

- `games.js` registers each game's project, validator, simulator, robot fields,
  drawing and editor adapters, and browser assets. A project has a game
  version, field dimensions, an integer seed, and six robots in red then
  blue order. The game validator owns game-specific constraints.
- `engine.ts` dispatches by game version. A simulation returns scores,
  alliance results, robot statistics, and optional replay frames and events.
  The engine uses SI units and advances in 0.1-second ticks.
- `server.mjs` serves browser modules through an asset allowlist. Its local
  JSON API offers `/config`, `/match`, `/auto`, and `/batch`. `lab.ts` supplies
  headless match rows and aggregates. `batch-worker.mjs` evaluates seeds in
  a bounded worker pool.
- `sim-runs.mjs` queues project snapshots and persists progress and per-match
  NDJSON. `sim-run-ui.js` assembles inputs and displays saved runs.
- `training-games.js` documents the training adapter. `strategy-training.mjs`
  serves local training requests and persists checkpoints and replays.
  `evolution.js` evaluates individual and group changes in matched trials.
  `alliance-plans.js` evaluates whole-alliance plans using score margin.
- `traffic.js` adjusts nearby robots' travel intents. `contact-check.mjs`
  measures contacts, near misses, and idle or backtracking time from frames.
- `app.js` handles project editing and match replay. `field.js` uses the game
  drawing adapter. `strategy-ui.js` compares generations on a shared seed.
  The video exporter uses the same frames and score breakdowns.
