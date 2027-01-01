# Reproduce legacy web trainer runs

These commands use the existing strategy trainer. They do not launch the [drive coach](DRIVE-COACH.md); for that see [coach commands](rust/coach-lab/COMMANDS.md).
Use Node 24 or later and set `version` to a registered game that has training (2024, 2025 or 2026).
Keep development and final evaluation seeds separate.

**Run it.** Use a free port and an empty results folder. In PowerShell from the repository root:

```powershell
$env:DRIVEBASE_PORT = '4387'
$env:DRIVEBASE_SIMULATION_RESULTS_DIR = Join-Path $PWD 'simulation-results/trial-01'
node server.mjs
```

In a second terminal, with your version and target:

```powershell
@'
import {trainingGame} from './training-games.js'
const version = 2026, url = `http://127.0.0.1:4387/training?game=${version}`
const res = await fetch(url, {
  method: 'POST', headers: {'Content-Type':'application/json'},
  body: JSON.stringify({action:'start', id:null, robots:trainingGame(version).presets(), until:10, hallOfFame:true})
})
console.log((await res.json()).id)
'@ | node --input-type=module
```

GET the same URL to read `running`, `generation`, `matches`, `error` and `plans`. It is finished only when `running` is false and
`generation` equals the target. A dead server is a failure: write its exit code to a log, look at the checkpoint, then continue with
`{"action":"resume","id":"<ID>","until":200}`. `until` turns on parallel trials.

**Mutation size.** Test it before a long run: play about 30 random changes of a robot against their parent. If the average change
loses more than about 1 point in 100, halve `mutation` in the game's adapter and test again. The 2024 and 2025 adapters still set 8,
which has proved too big; 1 to 2 fitted better.

**Keep the evidence.** Play direct matches against the built-in robots (same hardware, unseen seeds, swapped colours) at fixed
generations and save every raw result in the run folder. The average score in self-play is not a progress measure.
