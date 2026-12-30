# 2D Match Sim

Crystal Caverns is the fictional example game. Install Node.js 24 or newer,
run `npm ci` and `npm start`, and open http://127.0.0.1:4490. Run `npm test`
for the test suite. Set `DRIVEBASE_SIMULATION_RESULTS_DIR` to choose where
the server saves local runs.

Field Simulator replays seeded six-robot matches. Robot Builder edits designs.
Simulation queues batches. Strategy training saves generations you can compare
and export as silent MP4 in a browser with H.264 WebCodecs. After training
with Hall of Fame enabled, `/?compare=training&game=2027&left=0&right=1`
opens the starting lineup alongside the first saved generation.

For a new game, use the `crystal-caverns*` files as a template for rules and
simulation, robot presets, policy, field drawing, and the page adapter. Register
the game and its browser assets in `games.js`. Register a training adapter in
`training-games.js` if the game supports self-play. Add its tests to the
`test` script in `package.json`. The first game registered is the default.

See [Architecture](ARCHITECTURE.md) for shared interfaces and
[Crystal Caverns](CRYSTAL-CAVERNS.md) for the example rules.
