# Offline match benchmarks

Use Node 24 from the repository root. No server or training run is required.
The benchmark imports local game modules and their existing Wasm assets.
It never opens saved runs. Use an idle machine for throughput measurements.

## Check behavior first

Keep a separate unchanged source snapshot with the same Node version and Wasm files.
For each year from 2023 through 2026, run the equivalent of

```powershell
node perf/matches.mjs 2025 verify 200 1 C:\path\to\original
```

The count is full matches. Two consecutive matches use the same seed with
colors swapped. Seeds start at 42 and advance by 7919 per pair. The pairs
alternate between the game's standard project and deterministic learned
policies (a defender for 2023). The harness checks that both snapshots
generate identical inputs, then compares the complete headless outputs and
ordered action traces. The first four matches also compare every recorded
frame and event. For REBUILT, compare the next four draws from each final
robot's random streams since closures can't be compared by identity.

## Measure throughput

Run `node perf/check-dispatch.mjs` to check training queue ordering with a
deliberately delayed worker. This uses synthetic jobs and starts no training.
The comparison UI submits up to 16 matches per request. Set
`DRIVEBASE_BATCH_WORKERS` before starting a dedicated server to override
the default of up to four workers. Training uses its own
`DRIVEBASE_TRAINING_WORKERS` setting. Budget for both pools if running together.

Run `node perf/check-shutdown.mjs` to start and close real coordinators with
and without a nested worker, without running matches. After live jobs finish,
repeat the restart test in `tests/evolution-tests.mjs` in fresh Node processes with
one and multiple workers. Capture the Node version, OS, worker count, exact
command, standard error, exit code and any OS crash report for each failure.
An entire process crash can bypass all JavaScript worker error handlers.

```powershell
node perf/matches.mjs 2025 speed 200 1
node perf/matches.mjs 2025 speed 200 all
```

The final argument also accepts a worker count. Set MATCH_SOURCE to select
an alternate source directory. Both modes default to the parent of this folder.
Run with identical counts, Node flags, available CPUs and Wasm settings.
Alternate the two versions for at least five repetitions. Compare median
matches per second and spread. Startup and four warm-up matches per worker
are reported separately. Worker match fraction measures time inside matches
divided by total worker wall time. The points sum is only a smoke check.

Workers hold the fixtures locally. This measures engine capacity. Measure
actual training and comparison throughput separately with job serialization,
challenger barriers, checkpoint writes and startup included. Verify legacy
checkpoint continuation, group stages, promotions and pause/resume before
deploying scheduler changes. Never use active run directories for this.

## New games

Register a deterministic six-robot project, an explicit headless entry point
and a repeatable second lineup. Add targeted congestion, defense, endgame
and legacy fixtures for the game's rules. Keep random streams, floating-point
operation order and tie-breaking stable. Cache only immutable geometry or
values whose complete inputs are unchanged. Keep presentation work out of
headless loops. Profile before adding Wasm, and compare both execution paths.
