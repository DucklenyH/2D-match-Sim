# 2D match Sim

A local FRC match simulator and alliance optimization workbench for CHARGED UP 2023, CRESCENDO 2024, REEFSCAPE 2025, and REBUILT 2026. Select the game in the upper-right corner. Each game has its own match model and saved robot library.

## Run locally

Install Node.js 24 or newer, then run:

```sh
npm start
```

Open http://127.0.0.1:4173. On Windows, you can also double-click `start.cmd`. Keep the server running while using the app. No API keys are required. The only npm dependency is for MP4 export; run `npm install` once to enable it.

### Play REBUILT online

Open **Online play**, create a room, and share its invite link with up to five other drivers. The first three seats are red and the next three are blue. The host can start with one to six drivers, and any empty seats fill with randomly selected AI robots. Each driver controls their own robot during AUTO and TELEOP. Use WASD or the arrow keys to drive, E to intake, Space to shoot, and C to climb. Hold the mechanism buttons to keep operating them. Touch controls are also available. The host can start a rematch after the final score.

For LAN play, set `DRIVEBASE_HOST=0.0.0.0` before starting the server. In PowerShell, run:

```powershell
$env:DRIVEBASE_HOST = '0.0.0.0'
npm start
```

Have everyone open the host computer's LAN address at port 4173 and create or share the room from that address. For internet play, run the server on an internet-reachable host or expose its online routes through an HTTPS reverse proxy, then share that public URL. Rooms live in memory and end when the server stops. Field Simulator, batch runs, and studies are available on the host computer at the loopback address.

Live matches and REBUILT replays have timed match cues. The cue types and timing follow [REBUILT Table 5-4](https://firstfrc.blob.core.windows.net/frc2026/Manual/2026GameManual.pdf#page=36). The start cue is a new rendering of Daniel J. Canty's public-domain [“Charge,” no. 158](https://commons.wikimedia.org/wiki/File:Bugle_signals,_calls_%26_marches_for_Army,_Navy,_Marine_Corps,_Revenue_Cutter_Service_%26_National_Guard_(IA_buglesignalscall00cant_0).pdf) from his 1916 score. The buzzer is [BlastOButter42's public-domain recording](https://commons.wikimedia.org/wiki/File:Buzzer.ogg). The [Nixe steam whistle recording](https://commons.wikimedia.org/wiki/File:WWS_Steamwhistle.ogg) is by Work With Sounds / Konrad Gutkowski and Jonathan Nicolai, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), used without edits. These are alternate recordings for the FRC cues.

### Build the WebAssembly accelerators

With Rust and Cargo installed, run `rustup target add wasm32-unknown-unknown` and then `npm run build:wasm` from the project directory. Restart the server after building. Matches use the JavaScript implementation if the generated WebAssembly modules are unavailable. Run `npm run test:wasm` to compare Wasm routing, seeded matches, and replay snapshots with the JavaScript path.

### Train strategies and export match videos

Open **Strategy training** to evolve TELEOP strategies through endless self-play in CRESCENDO 2024 or REBUILT 2026. Hall of Fame training keeps past champions as opponents and holds a title series every ten generations. Training pauses, resumes, and survives server restarts. It is available for CRESCENDO 2024, REEFSCAPE 2025 and REBUILT 2026, with a separate run for each. Set `DRIVEBASE_TRAINING_WORKERS` to limit how many matches a run with a generation target plays at once.

**Field Simulator → Compare generations** plays two generations side by side. Select **Export video** to save the full match as a 1080p MP4. **Side by side** shows each generation's own match. **Head to head** puts the two generations against each other with identical hardware, once for each trio of robots. Export needs Chrome or Edge.

### Compare robot designs

The app opens in **Simulation**. For REBUILT 2026, build or edit a robot concept, then queue it alongside other concepts to compare against the built-in Average benchmark. Start from the Average preset to test a single capability change.

Saved and queued concepts can be reopened with **Edit**. Select **Try at R1** to run a six-robot replay with that concept, or open **Field Simulator → Alliance lineups** to assign presets and saved concepts to any station. Every robot must be in its alliance zone to shoot at the HUB. The Dumper must also be within 10 feet of the HUB. The Turret has no additional distance limit, and shot accuracy still drops with distance.

Every study runs Qualification and Playoff together. Qualification models a 60-robot field with 40 Low, 9 Average, 3 Good, and 8 concept slots. Playoff models 16 robots with 9 Average, 3 Good, and 4 concept slots. These counts are modeling assumptions. Each round reserves one concept slot for the focal robot, then draws the other five robots without replacement from the selected pool. Every design and the Average benchmark get those same teammates and opponents on both colors. Adding designs divides the concept slots among more designs. Qualification ranks by average RP and shows win rate and RP chances. Playoff ranks by win rate.

Studies run the same tick-by-tick match engine as Field Simulator and skip recording replay frames. Each run gets a fresh random seed that is saved with its results. **Maximum matches** caps the total number of individual matches across both scenarios. The scheduler uses full rounds, with each matchup played on both colors and the same field draws shared across the designs. It may leave some of the budget unused to keep the comparison balanced. After an initial sample, a study can finish early when its tracked rates stay within 0.3 percentage points for five consecutive checks.

For custom lineup batches, use **Advanced simulation tools** on REBUILT or **Large runs** on earlier games. The local server continues studies and batches if the tab closes. Reopen a saved run to see progress or download the individual match results as NDJSON.

Each run has a folder under `simulation-results/` with its input snapshots, progress, and match results. An interrupted run retains its saved rows. Set `DRIVEBASE_SIMULATION_RESULTS_DIR` to an absolute directory to change where new runs are stored.

## Features

- Field Simulator: run and replay six-robot matches and load saved alliances.
- Robot Builder: edit robot attributes, save designs, and create and preview programmed AUTO routes.
- Simulation: search alliance builds, strategies, and AUTO routes; compare saved lineups and save optimized robots and alliances.
- Imperial display units for robot dimensions, distances, speeds, and acceleration.

Saved robots and alliances are stored in the browser. Use the same browser and local address to access them; uploading this source repository does not transfer browser saves.

## Models and limitations

The 2023 and 2026 models were developed from user-provided manuals and user-specified assumptions, without online season strategy data. The 2024 and 2025 models use the official manuals and public playoff data; their notes list every source. See [2023 notes](CHARGEDUP.md), [2024 notes](CRESCENDO.md), [2025 notes](REEFSCAPE.md), [2026 notes](REBUILT.md), and [training details](SELFPLAY.md).

Physics, mechanisms, driver decisions, and referee judgments are approximations. Optimization results describe performance within these models, not guaranteed real-world performance or a global optimum. Manual PDFs and local manual extracts are not included.

## Tests

```sh
npm test
```

`npm test` covers the match engines, training and studies. With the WebAssembly modules built, `npm run test:wasm` also checks them against the JavaScript path.
