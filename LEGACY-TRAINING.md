# Reproduce legacy web trainer runs

These commands use the existing strategy trainer. They do not launch the proposed drive coach.
Use Node 24 or later and substitute a registered game version for the example number.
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
const version = 2027, url = `http://127.0.0.1:4387/training?game=${version}`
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
