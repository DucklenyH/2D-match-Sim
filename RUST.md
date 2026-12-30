# State and next steps

- The Cargo workspace builds the native match, replay JSON, benchmark, contact measurements, batch and head-to-head commands. Build with `cargo build --release`.
- The engine uses f64, cached field graphs, fixed-step seeded games, static dispatch and Rayon. Four worker threads by default.
- Checked 400 paired fixtures. Native training, pause and resume work. The loopback server and viewer work. Next add regression tests, retire the old example simulator and finish copy instructions.
- From the root use `target/release/sim serve --dir scratch` and open http://127.0.0.1:4520/. Use one writer per results directory. The web directory includes the existing MP4 muxer 5.2.2 and its license. No Node install or web build is needed.
- Browser checks included single playback, field, seek, event jumps, final breakdown, training progress, `/?compare=training&game=2027&left=1&right=2`, synchronized comparison, an 8× MP4 (1920×1080, 22.5 seconds), saved run creation, reload, NDJSON and replay.
- `sim train start --until 2 --dir scratch --threads 4` runs two generations. Stop at a stage boundary with Ctrl+C or `--stages 4`, then use `train resume` with the same directory and absolute generation target.
- Two generations took 6.06 s at 12 workers (333 matches/s). A 16-worker run stopped at stage four and resumed at 402–404 matches/s. All 2,016 matches produced the same checkpoint across these runs except for ID and save time.

## Migration checks

The reference was commit `8567a13`, Node 24.24.0. Seeds 1000–1399 used the
same six legal preset IDs on each side of the comparison. The original
contact study's draft generator started at 7. The table shows Rust minus
reference, averaged over the two alliances per match. Half-widths are
1.96 times the standard error across 400 paired differences. These are
implementation checks, with no ranking of designs or strategies.

| Metric | Change | Half-width |
|---|---:|---:|
| Total points | +0.101 | 1.164 |
| Leave and all autonomous categories | 0 | 0 |
| Driver-controlled piece points | +0.095 | 0.669 |
| Lower, upper and classifier counts | +0.055, −0.022, −0.016 | 0.200, 0.106, 0.228 |
| Climb points and counts | 0, 0 | 0.673, 0.034 |
| Endgame piece points | +0.113 | 0.525 |
| Foul credit | −0.106 | 0.201 |
| Fouls per match | −0.033 | 0.044 |
| Partner contact, percentage points | +0.004 | 0.012 |
| Idle, percentage points | +0.015 | 0.081 |

Two swapped staged piece colors explained the first autonomous discrepancy.
Correcting their order restored exact autonomous totals. All 400 inventories
balanced. No remaining mean shift exceeded its paired interval. Individual
trajectories differ due to floating-point evaluation and steering thresholds.
The native idle sampler also includes the final active frame. This test
does not establish parity for evolved policies.
