# 2D match Sim

A local FRC match simulator and alliance optimization workbench for CHARGED UP 2023, REEFSCAPE 2025, and REBUILT 2026. Select the game in the upper-right corner. Each game has its own match model and saved robot library.

## Run locally

Install Node.js 24 or newer, then run:

```sh
npm start
```

Open http://127.0.0.1:4173. On Windows, you can also double-click `start.cmd`. Keep the server running while using the app. No npm dependencies or API keys are required.

## Features

- Field Simulator: run and replay six-robot matches and load saved alliances.
- Robot Builder: edit robot attributes, save designs, and create and preview programmed AUTO routes.
- Simulation: search alliance builds, strategies, and AUTO routes; compare saved lineups and save optimized robots and alliances.
- Imperial display units for robot dimensions, distances, speeds, and acceleration.

Saved robots and alliances are stored in the browser. Use the same browser and local address to access them; uploading this source repository does not transfer browser saves.

## Models and limitations

Game models were developed from user-provided manuals and user-specified assumptions, without online season strategy data. See [2023 notes](CHARGEDUP.md), [2025 notes](REEFSCAPE.md), [2026 notes](REBUILT.md), and [training details](SELFPLAY.md).

Physics, mechanisms, driver decisions, and referee judgments are approximations. Optimization results describe performance within these models, not guaranteed real-world performance or a global optimum. Manual PDFs and local manual extracts are not included.

## Tests

```sh
npm test
```

This development snapshot has known unresolved test failures: the latest local run passed 56 of 64 tests. Test fixes and further validation are still in progress.
