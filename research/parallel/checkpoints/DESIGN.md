# Durable checkpoints and resumable training for incubation

Status: design only. Nothing here has been built or tested.

Sources: `simulation-results/discovery/incubation/core` (`src/discovery.rs`, `src/discovery/incubation.rs`, `src/lib.rs`, `tests/incubation.rs`) and the [archived foundation plan](../../../docs/archive/SHARED-FOUNDATION.md).

## 1. Goals and limits

1. A fixed-call run that is interrupted any number of times gives **byte-identical** `Incubation` JSON to an uninterrupted run.
2. A timed run charges every second of training once, including work that was thrown away.
3. A crash at any instant leaves a loadable checkpoint, or none. It never leaves a half-applied decision.
4. `evolve`, `incubate`, `Policy` and saved policy files keep their behaviour.

**Study rule.** The archived plan says "Restart a disrupted pair in full and document it." So the timed study (seeds 11, 22, 33) **does not resume**. Its checkpoints serve audit, diagnostics and preservation of the last confirmed champion. Resume is for non-study runs. Allowing it in the study would change the predeclared protocol and must be decided before the first timed run.

## 2. Units of work

State changes only when a whole unit completes.

| Unit | Contents | Calls at default settings |
| --- | --- | --- |
| `Init` | Spawn the first lineages | 0 |
| `Foundation{g}` | One evolve-style generation: screen and fresh confirmation | `pairs × (population + 4)` |
| `Handoff` | Seed incubation from the foundation elite | 0 |
| `Develop{cycle, i}` | Screen, second screen, confirmation, accept or reject | 88 |
| `Review{cycle}` | Panel, challenge, crown, extend, retire, spawn | up to 240 with 5 lineages |
| `FinishPanel` | Choose the final challenger | up to `(lineages + 2) × review_pairs` |
| `FinishConfirm` | Final paired test, on all calls that remain | varies |

Three kinds of "pair" can be interrupted, and none is ever half-saved:

- **Colour pair.** One callback call plays both colours. It returns one margin or nothing.
- **Paired comparison.** Candidate and incumbent on the same fixtures. If any call is missing, the whole unit is discarded. Partial margins are not cached.
- **Study pair.** Both arms of one training seed. Restart both (section 1), keep the old directory, and number the attempts. Never choose between attempts by their results.

A unit has already mutated state before it finishes (RNG draws, `used`, `proposals`, `tried`, `extensions_used`). So each unit works on a clone:

```rust
fn step<F>(committed: &State, eval: &F, gate: &Gate) -> Result<State, Aborted>;
```

On abort or panic, drop the clone. No undo code is needed, and cloning is cheap next to matches.

## 3. State to save

```
State {
  phase: Cursor,            // next unit, from the table above
  cycles: usize,
  reviews: Vec<Review>,
  search_rng: u32,          // Search.rng
  used: Vec<u32>,           // sorted
  spent: Spending,
  active:  Vec<LineageState>,   // order matters
  retired: Vec<LineageRecord>,  // order matters
  hall: Vec<Policy>,            // order matters: indexed by RNG
  champions: Vec<Policy>,
  champion_lineage: Option<usize>,
  finish: Option<{ who: Policy, id: Option<usize>, panel_done: bool }>,
  foundation: Option<{ rng: u32, history: Vec<Policy> }>,
  final_challenge: Option<Challenge>,
}
LineageState { record, rng: u32, trail, snapshot, momentum, proposals }
```

Rebuilt on load, not saved:

- `probe`: from the seed and policy shape.
- `founders`: probe signatures of all lineage founders in id order. Its length also decides the next origin, so check it equals `active + retired`.
- `calls`: `spent.total()`.

**Cursor matters.** The main loop tests "enough calls for another cycle" only at the start of a cycle. A resume at `Develop{i}` with `i > 0` must not test it again. A review is due only after `cycles` is incremented and the same conditions as today hold.

**Where the code goes.** Add the stepper in the discovery child module, and express `incubate` as a loop over it, so there is one copy of the algorithm. The foundation stepper must copy `evolve`'s body, because the top of `discovery.rs` must stay byte for byte. The child module can call the private `fixtures` and `perturb`. An equivalence test guards the copy.

The foundation handoff adds lineage origins that `Origin` does not have (coordinated mutants of the foundation elite). Add them before fixing schema version 1.

## 4. RNG

- `Random` is a single `u32`. Saving it restores the stream exactly.
- Save the fixture RNG, each living lineage's RNG and the foundation RNG.
- A new lineage derives its stream from `stream(seed, 1000 + id)`, so restoring `retired` and `active` restores future streams.
- `used` must be saved, or a resumed run could repeat a fixture seed and diverge.
- Never reseed on resume, and never derive anything from time, thread id or process id.
- Thread count does not change results. Timed runs still require the same worker count.

## 5. Deadlines

```rust
trait Clock { fn now(&self) -> Duration; }   // Instant in production, fake in tests
struct Gate<C: Clock> { clock: C, limit: Duration, stop: AtomicBool, dispatched: AtomicUsize }
```

- Check the gate **before every callback dispatch**, inside the parallel map. Expiry or a stop request makes `play` return `Aborted`.
- Calls already running finish. A unit commits if all of its calls were dispatched before expiry. Record the overshoot, at most about one call per worker.
- On expiry, output the last committed champion. Record `finish_reached: bool`. Champions change only at reviews and at the finish.
- A timed run returns a `TimedOutcome`. It must not pass through the `spent == evaluations` assertion of the fixed-call path.
- The foundation phase ends at 25% of the total clock. Its unfinished generation is discarded, and `history.last()` is the elite. Its overshoot comes out of the total.
- Operator stop: a `STOP` file in the run directory, polled between units and about once a second. No signal-handling dependency. A hard kill is covered by section 7.

**Schedule under a time limit (open decision).** Incubation plans protection and the final test in calls, not seconds. Recommended: before the study, calibrate throughput and predeclare a call budget `N` that should finish inside the time limit with margin, calibrated separately for the 900 s and 675 s incubation phases. The deadline is then only a hard stop. Report unused time. The risk is that throughput varies with policy behaviour: too high an `N` means the finish never runs, too low wastes time. Starting the finish from the clock instead would change the algorithm, so it is not proposed here.

## 6. Fair timing

`Instant` does not survive a process, so persist charged time.

- `charged = earlier sessions + this session's monotonic elapsed − checkpoint I/O`.
- Checkpoint writes happen between units, with no workers running. Pause the charge clock around them and report their total. Compilation, test evaluation and final export are also excluded, equally for both arms.
- Use the same write cadence in both arms: after every `Review`, `Handoff` and finish unit, at a deadline or stop, and otherwise after the first unit that ends 5 s or more after the last write.
- A small heartbeat file records charged time and dispatched calls every second. It is written off the main thread and replaced by the same method as section 7.
- On resume, charge `max(checkpoint, heartbeat) + 1 s`. Discarded work is never refunded. Without this, each interruption would give free compute.
- Calls lost in a hard kill are known only from the heartbeat, so `discarded_calls` is a lower bound. Say so in the report.
- Windows' performance counter keeps counting through sleep. A heartbeat gap over 10 s marks the run disrupted. A study pair is then restarted.
- Each session logs start, end, reason, workers, committed calls, discarded calls and overshoot.

## 7. Atomic writes on Windows

Never overwrite a checkpoint.

```
run/
  lock
  manifest.json          identity, written once
  ckpt-00000041.ckpt
  ckpt-00000042.ckpt
  heartbeat-*.json
  sessions.jsonl
```

Write:

1. Create `ckpt-N.tmp` with `create_new`.
2. Write header and payload, call `sync_all` (flushes the file on Windows), and close it.
3. Rename to `ckpt-N.ckpt`, a name that does not exist yet. On a sharing violation (antivirus, indexer, sync client), retry with short backoff up to 2 s, then fail loudly.
4. Delete all but the newest three. A failed delete is only a warning.

Load: try the highest `N` first and check magic, version, length and SHA-256. If it fails, keep the file, warn and try the one before. Ignore `.tmp` files. If checkpoints exist but none verifies, **stop**; never start fresh over them.

There is no "latest" pointer file to tear. Rust's standard library cannot flush a directory on Windows, so a power cut may lose the newest rename. The loader then falls back one checkpoint. Keep run directories on a local NTFS disk, outside synced folders.

One writer per run: hold `lock` open with an exclusive share mode (`share_mode(0)`). Windows releases it when the process dies, so there are no stale PID files. A new run refuses a non-empty directory.

A sequence number only grows. A `.tmp` left by a crash is skipped over, not reused.

## 8. Versioning and validation

Header: `magic`, `format_version` (file layout), `state_schema` (fields), payload length, SHA-256.

The manifest identifies the run, and every checkpoint repeats its hash. Resume requires all of these to match:

| Item | Purpose |
| --- | --- |
| `algorithm_id` | Bumped by any change that can alter a decision |
| Source, game and lockfile hashes; rustc; profile; target | Same binary behaviour |
| Exact `Config`, seed, arm, workers, time limit, phase split | Same experiment |
| Initial policy hash | Same start |
| Callback fingerprint: margins of fixed reference policies on fixed training-range seeds | Catches a changed referee or game |

Policy:

- No silent migration. An unknown version or mismatch is an error that names the field. To finish an old run, use its old binary.
- State structs use `deny_unknown_fields` and no `serde(default)`.
- After parsing, call `Policy::validate` on **every** policy (deserializing does not). Check `momentum` and signature lengths, lineage ids, cursor range and `spent.total() <= evaluations`.
- Writers and readers need `serde_json` with `float_roundtrip`, which the crate enables only for tests today. Reject non-finite numbers before writing, because JSON turns them into `null`.
- File I/O and hashing live in the runner. The trainer only exposes serializable state and gains no dependency.
- Checkpoints hold no test fixtures or test results.

## 9. Tests

All use the toy games and a fake clock. None needs real time, except the process-kill test.

**Equivalence**

1. Before refactoring, record golden `Incubation` JSON for several seeds and shapes. The refactored `incubate` must match it byte for byte, on 1 and 7 threads.
2. The foundation stepper matches `evolve` for several seeds.
3. For `small()`, stop after every unit boundary, save, load and finish. Compare bytes. Include `FinishPanel` to `FinishConfirm`.
4. Interrupt many times in one run, including at a config with retirement, extension and restarts.
5. `State` survives a JSON round trip exactly, including awkward floats.

**Interruption and deadlines**

6. Expire the gate before call `j` in each unit type, including mid-pair. State equals the last commit, and discarded calls are exact.
7. No dispatch happens after expiry. A unit fully dispatched just before expiry commits.
8. A panicking or non-finite callback leaves the last checkpoint intact.
9. Expiry inside the foundation phase, at the 25% boundary and before the finish gives the expected champion and `finish_reached`.
10. Fake-clock accounting: checkpoint I/O excluded, resume charges the heartbeat, a repeated crash never lowers charged time.

**Storage**

11. Inject a failure after each write step. Every case loads the old or the new state.
12. Truncate and bit-flip the newest file: fall back one. Corrupt all: refuse to start.
13. A second writer is refused. A leftover `.tmp` is harmless. A transient sharing violation is retried.
14. Kill a real child process at random points, resume, and compare with the golden output.

**Versioning and protocol**

15. Each manifest field, changed alone, is rejected by name.
16. An invalid policy inside a valid checksum is rejected.
17. Study mode refuses to resume.
18. The existing tests in `tests/incubation.rs` pass unchanged.

## 10. Order of work

1. Work in the isolated copy that the archived plan requires, and record golden outputs first.
2. Add `State` and `step`; pass tests 1–5. Update `SHA256SUMS` in that copy deliberately.
3. Add the gate and clock; tests 6–10.
4. Add the runner's storage and manifest; tests 11–17.
5. Measure checkpoint size and write time, then confirm the 5 s cadence. `used` and `trail` grow with the run.
6. Calibrate `N`, predeclare it, then start the study.
