# The simulator in Rust

The engine, controller, trainer and server are Rust. The page in `web/` is plain JavaScript that only draws: no Node, no web build.

| Folder | What it does |
| --- | --- |
| `rust/sim-core` | Shared by every game: geometry, routes, steering, contact, playing a match, training |
| `rust/crystal` | Example game |
| `rust/sim` | The program `sim`: commands and the server for the page. It contains one game at a time |
| `web/` | The page. `sim serve` reads it from the folder you start in, so start in the repository root |

## Commands

```powershell
cargo build --release                 # the real thing, about a minute
cargo build --profile quick           # while developing: target\quick\sim.exe
cargo test                            # about 30 s, uses four threads
target\release\sim.exe match --output match.json
target\release\sim.exe batch --count 400 --project project.json
target\release\sim.exe versus --left plan-or-robots.json --right other.json --count 400
target\release\sim.exe contact --count 40
target\release\sim.exe benchmark --count 600 --threads 4
target\release\sim.exe train start --until 10 --dir simulation-results\trial-01
target\release\sim.exe train start --until 200 --dir simulation-results\study-01
target\release\sim.exe serve --dir simulation-results\study-01      # http://127.0.0.1:4520/
```

- Use `--threads` (default 4) for parallel work and `--output` for returned JSON. `serve` takes `--port`. Match, batch, contact and versus use `--seed`. Fixtures carry their own seeds. Benchmark and training use deterministic internal seeds.
- `versus` gives both sides the same project. A file with a plan changes the plan of that side, a file with three robots replaces them.
- `fixtures --input list.json` plays a list of `{"ids":[six preset numbers],"seed":1}`.
- Training saves after every stage. Stop it with Ctrl+C. For an interrupted run repeat its command with `train resume` in place of `train start`. A resumed run gives the same checkpoint as one that never stopped.
  Only one program may write to a results folder at a time.
- After work on speed, `benchmark` must print the same `points` as before for the same `--count`. Then compare a saved `contact` output and
  a two-generation checkpoint too.
- Comparison link: `/?compare=training&game=<version>&left=1&right=2`.

## How training works

Every alliance plays the plan that suits its three robots. `rust/sim-core/src/teams.rs` learns that from results, `training.rs` uses it in every
match: robot tests, plan tests, opponents, the Hall and saved generations. No plan gets a bonus.

A generation has one stage per robot, then four plan tests, then four stages that match plans to alliances:

- **Robot.** One robot changes what it learned. 36 pairs of matches in random alliances, then 144 new pairs if the first ones look good.
- **Plan test.** One plan changes. Up to six alliances that play the old form play the new one, against what each plays now. New matches decide.
  An accepted plan is added. The other alliances keep theirs until their own tests favour the new one. With more than 24 plans, the one that is
  furthest from being played goes.
- **Matching.** An alliance plays its present plan and three others against the same opponents with the same seeds. Every plan is tried in every
  alliance four times at first, later about once in 70 generations. The rest of the matches goes to plans that may well be better than the present one.
  Old results fade by 2% per generation. A plan with few results in an alliance is judged by its results in others too.

Every tenth generation samples 72 trios with replacement. It compares each sampled trio on its assigned plan and the standard plan against the same opposition ("points against the starting plan"). Both trials use the current robots.

- Cost: with 10 robots, 60 alliances and 17 plans about 2,700 matches per generation until every plan has been tried everywhere (5 generations),
  then about 1,800. The number of trials at the start grows with alliances × plans, so 32 robots need long runs. Prefer 6 to 12 robots.
- A generation file has `robots`, `plans` and `trios` (`[robot, robot, robot, plan]`, robots in rising order). In code: `training::Team`. From the
  server: `{"action":"replay","id","generation","lineup":[six numbers]}` also returns `lineup`, six robots with the plans of their alliances. A robot
  shown alone carries the plan that most of its alliances play.
- The result belongs to three robots, not to their stations. A plan with different jobs must therefore choose who does what by hardware.
- Checkpoints of the older trainer (one plan for all) are refused, by `train resume` and by `serve`. Their generation files can still be read.

## How to write a new game

Start from [`rust/sim-core/tests/new_game.rs`](rust/sim-core/tests/new_game.rs), a complete small game with field, robots, plan, steering and
tests. `cargo test` plays it, so it always fits the current traits. Read `rust/crystal` for the larger pattern: a survey of the options, points per
second, jobs, fouls, AUTO commands.

### Steps

1. Create `rust/<game>/Cargo.toml`:

   ```toml
   [package]
   name = "<game>"
   version = "0.1.0"
   edition.workspace = true

   [dependencies]
   serde.workspace = true
   serde_json.workspace = true
   sim-core.workspace = true
   ```

2. Copy the skeleton to `rust/<game>/src/lib.rs` and rename `Shuttle`. Split it when it grows. The example uses `lib.rs` (types, field,
   start), `rules.rs` (clock, scoring, actions), `controller.rs` (decisions), `motion.rs` (driving, contact, fouls, defence), `plans.rs`
   (plans and `impl Game`), `replay.rs` (`impl Match`), `presets.json` and `plans.json`.
3. Register it: add `"rust/<game>"` to `members` in `Cargo.toml`, replace the `crystal` line in `rust/sim/Cargo.toml` by `<game> = { path = "../<game>" }`, and change the
   line `use crystal::Crystal as GameImpl;` in `rust/sim/src/main.rs`. Nothing else in `rust/sim` or `rust/sim-core` names a game.
4. Run `cargo test`, then `sim match`, `sim contact` and `sim batch`.
5. Write the page files (below) and watch a match.
6. Pick a new `VERSION` and use the same number in `project()`. Checkpoints of another version are refused.

### Trait `Game`: the game as trainer, commands and server see it

| Item | What it must do |
| --- | --- |
| `Robot`, `Plan` | Plain data that survives a round trip through JSON. Name the fields in camelCase (`#[serde(rename_all = "camelCase")]`). Optional fields need `skip_serializing_if` |
| `State<'a>` | One running match. Borrows the six robots |
| `VERSION` | One number for the game, also in `project()` |
| `STEPS`, `AUTO_STEPS` | Match length and end of AUTO with its pause, in steps of 0.05 s. Both even |
| `start(robots, seed, record)` | The match before the first step. Robots 0 to 2 are red, 3 to 5 blue. All chance comes from `seed`. Collect events only if `record` |
| `presets()` | The roster. The first three and the next three are legal alliances |
| `project()` | `{"game":{version,name,width,height,auto,teleop,endgame},"seed","robots":[six]}`. The numbers in `game` must match when a project comes back |
| `validate(robot)` | Every range, every name of a choice, the plan and the learned values. Everything from the page, a file or a checkpoint passes through here |
| `describe`, `name` | Short text for the page |
| `legal(three robots)` | The draft rule. The trainer only plays alliances that pass |
| `plans()` | Starting plans, the standard one first |
| `valid_plan`, `describe_plan` | Check and one readable line |
| `mutate_plan(plan, other, rng)` | A changed copy. Must be able to reach every setting. The trainer drops results that are invalid or already known |
| `assign(robot, plan)` | Put the plan on the robot. The trainer puts the same plan on all three robots of an alliance, also before `mutate` |
| `baseline(robot)` | Remove everything learned, keep hardware and plan. The result is the built-in opponent |
| `action_count()` | Length of the list that `decisions` returns |
| `mutate(robot, donor, generation, rng)` | Change what is learned, never the hardware. The result must pass `validate`, or the run cannot be resumed |

### Trait `Match`: one running match

| Method | What it must do |
| --- | --- |
| `step(tick)` | Move everything 0.05 s forward. `tick` counts from 0 |
| `score()` | `[red, blue]`, right after every step and at the end |
| `decisions(slot)` | How often this robot chose each action |
| `observation()` | Place, radius, `docked` (hanging or parked), `defending`, and a `progress` number that changes with every pickup, score or pass. `sim contact` counts touching, idling and the longest time without progress from it |
| `frame()` | One picture for the page. Only called when recording, every second step |
| `finish()` | The result as JSON |

`finish()` needs `score`, `results` (two objects with `total` and every scoring category), `bonus` (two booleans), `bots` (six, each with `fouls`),
`events` (`{"i":robot,"msg":text,"tick":frame number}`) and `inventory`. If it has `paths`, the page adds them to the AUTO frames.
`frame()` needs `score` and `bots` with `x`, `y`, `angle`, `v`, `load`, `action`, `intent`, `points`, `collected`, `scored`, `passed` and `fouls`, plus
whatever your drawing uses.

### Order inside a step

1. Clock, awards with a deadline, pieces that land.
2. Shared state of each alliance, a few times a second.
3. Each robot: decide if its last choice is finished or no longer possible, then act. The action sets the wanted velocity.
4. Steer all robots from one snapshot: `steer(i, &view, field, DT, 0.15)`. `view` holds partners with their true goals, and opponents with
   `guessed: true` and a goal only where a driver could guess it. `fixed` is a robot that will not move away.
   `ignore` skips one, such as the robot you defend or an opponent who has held you up for long.
5. `advance`, `field.contain`, then `field.resolve` for every pair. `resolve` returns the direction of the contact, for fouls.

### Page files

| File in `web/` | What to change |
| --- | --- |
| `drawing-data.js` | Field positions, the options of each choice in the robot editor (`crystalChoices`), action names in the order of `decisions` |
| `crystal-caverns-view.js` | Draws field, pieces and flight. Blends two frames for smooth playback |
| `crystal-caverns-ui.js` | Phases and clock in frames of 0.1 s, field labels, status bar, final summary, controller settings |
| `field.js` | Draws the robots and calls the view |
| `training-games.js` | `configure`: rows of the results overview, phase borders, `teleopTick`, names of the learned fields (`policyKey`, `tuningKey`, `tuningNames`) |
| `app.js` | The imports at the top, `Possession` in `paint`, and in `builder` the fields that are not edited and the line that reads the controller settings |

`strategy-ui.js`, `sim-run-ui.js` and `comparison-video.js` work for every game. Use your own file names, and import them where the old ones were.

### Common mistakes

- **Chance from one shared source.** One extra draw then changes everybody's luck, and paired comparisons become noise. Give each robot, and each
  kind of chance, its own `Random` made from the seed.
- **Draws that depend on `record`.** The recorded match then differs from the trained one.
- **Always serving robot 0 first.** Red wins every tie. Change the order, and test both colours with the same seeds.
- **Fouls through steering.** Steering round somebody can push a robot over a line it may not cross. Limit the velocity near that line.
- **Slot-dependent luck.** Starting places, piece colours and preloads that suit one side. Test every lineup the other way round too.
- **`mutate` that `validate` refuses,** or a plan setting that `mutate_plan` never touches. Nobody warns you: it is just never trained.
- **`baseline` that forgets a learned field.** The built-in opponent then changes during training.
- **Partners with the same working spot.** They push each other forever. Space the spots by the real robot size.
- **Body goal not set.** `steer` needs `body.goal` to see who has to wait and to slow down behind an occupied spot. Clear it when the robot stands still.
- **`Graph::new` in the step loop.** It is slow. Keep one per robot radius for the whole program, as `graph` in the skeleton does.
- **Building JSON or text while not recording.** It can halve the speed. Check `record` first.
- **Changing rules without a new `VERSION`.** Old checkpoints then load and give wrong comparisons.

## Tests

`cargo test` checks routes, steering, contact, drafting and resuming (`rust/sim-core/tests`), the example game (`rust/crystal/src/tests.rs`), and
the real server over HTTP (`rust/sim/tests/server.rs`). The server tests use whatever game `sim` contains.
`cargo clippy --all-targets` is clean.
