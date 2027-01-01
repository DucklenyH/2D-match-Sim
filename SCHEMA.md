# Project formats

The app and downloadable JSON use inches for robot dimensions, feet for field dimensions and positions, ft/s for speed and ft/s² for acceleration. Manual measurements use the published inch values. Time is in seconds unless labeled otherwise. Coordinates normalized to a field fraction remain dimensionless.

New project downloads include unitSystem set to imperial and a unitGuide. Unmarked legacy projects, server API payloads and internal model files retain their original SI representation. The importer converts marked files once. Keep the unit marker when editing a project.

This file covers the unit rules, the Circuit Relay demo, and the 2023 and 2026 pointers. It does not specify the 2024 or 2025 project formats; see [CRESCENDO](CRESCENDO.md), [REEFSCAPE](REEFSCAPE.md) and their validation code.

REBUILT uses game.version 2026. See [TU22 model and inputs](REBUILT.md). CHARGED UP uses game.version 2023 and is described in [its model notes](CHARGEDUP.md). The v1 schema covers Circuit Relay.

## Project schema v1

Exported JSON contains exactly game, seed and robots. The runnable example is returned by GET /config under defaults. For Circuit Relay, its limits member maps each numeric key to [minimum, maximum, optional integer flag]. TypeScript definitions and cross-field validation live in engine.ts. Missing and extra keys are rejected. Names are nonblank strings of up to 36 characters. Seed is an integer from 0 through 2147483647.

## Circuit Relay game

See relay.json. Version must be 1. All values are invented for the demo.

| Keys | Meaning |
|---|---|
| name, version | Display name and schema version |
| width, height | Horizontal and vertical span in feet |
| lanes | Three ascending normalized y centers from the top |
| columns | Ascending normalized initial piece x positions on the left, mirrored on the right for every lane |
| blocks, blockSize | Normalized [x,y] centers, square side length in feet. Keep these clear of lanes |
| start, protectedDepth | Center start and protection boundary distances in feet from the alliance wall |
| auto, teleop, endgame | Positive whole seconds, additive. Here teleop excludes endgame |
| autoPoints, points | Points for a successful piece during auto and after auto respectively |
| dockPoints, foulPoints | One-time successful endgame dock award and opponent credit per entry into their protected strip |
| limit, bonusAt | Possession ceiling and demo alliance score threshold, including foul credits |

Each row has a scoring wall at either end and an unlimited center feeder reachable 1.80 ft from center. Each robot uses the pieces on its own half first. Misses consume pieces. Docking targets 2.79 ft from home. A failed dock can be retried while time remains.

## Robot array

Exactly six entries in red then blue order. Each group runs top to bottom. All default robot numbers are estimates. No real team measurements are bundled.

| Keys | Meaning |
|---|---|
| name, role | Label and Cycle, Rapid, Defense or Adaptive |
| size, speed, acceleration | Square footprint in inches, speed in ft/s, acceleration in ft/s² |
| skill | Speed multiplier |
| capacity | Integer pieces up to game.limit |
| intake, throughput, alignment | Seconds per pickup, shots per second, setup seconds per scoring visit |
| range, guard | Shooting distance from home and defending distance from opposing wall in ft |
| accuracy, failure, dockChance | Probabilities per shot, per match for one repair, per docking attempt |
| recovery | Repair seconds |
| auto, dock | Boolean participation switches |
| returnAt, dockTime | Seconds remaining to begin returning during endgame and required seconds per attempt |

## 2026 TU22 evidence

rebuilt.js exports a separate rule subset, not a v1 game. Source and sha256 identify the exact supplied file. Page attributes refer to printed pages. The field dimensions are approximate. The piece limit is null with unlimitedAfterStart explicitly true (p. 32). It is distinct from staging.maxPreload (p. 43). Periods list AUTO, transition, four shifts and end game. The 3 s delay is separate. Points and thresholds follow Tables 6-4 and 6-5, using the numeric columns printed on p. 48 despite the announcement note below them. Foul credits follow Table 6-6.

calculate accepts two rows in red, blue order. Each row contains seven FUEL counts in period order, the assessed number of AUTO L1 climbs, three final levels, minor and major foul counts. The next argument is an event key from thresholds.events. The last argument is the FMS tie selection (0 red, 1 blue). Output includes active windows, FUEL points, TOWER points, foul credit, total, three bonus flags and estimated qualification RP.
