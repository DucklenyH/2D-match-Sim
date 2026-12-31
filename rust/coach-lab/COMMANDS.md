# DunkTank coach commands

Run from this directory. Training uses every core by default.

```sh
cargo build --release
T=target/release/trial      # trial.exe on Windows
```

## Recommended drive coach

One alliance policy scores each actor's options from a shared snapshot. Evolution strategy starts with editable preferences to keep the current job and avoid teammates' current targets. Only official score margins influence learning and selection.

```sh
# Play the bundled seed 11 submission or train a fresh coach.
$T coach eval coach:policies/independent-s11.json 950800 200 vs=manual
$T replay coach:policies/independent-s11.json manual 950800 match.json
$T coach learn results/new 21
# Equivalent explicit command for another output directory
$T coach es independent results/explicit 21 60000 +hold=1 +space=1
```

The bundled file preserves every training seed and checkpoint. The last policy won the internal tournament. Of 60,000 colour-swapped calls, 57,000 train and 3,000 select. On 400 held-out pairs per training seed, seeds 11–15 averaged +30.2 points against manual (95% t interval across seeds +25.6 to +34.7). Keep the original 990000–990399 evaluation fixtures out of future comparisons. Use a new output folder for each configuration.

## Earlier lineage trainer and controls

```sh
# 1. Smoke: smallest run of both arms (110 calls each). Checks, not a result.
$T coach smoke

# 2. Matched training: same seed, config, rules and call budget for both arms.
#    Repeat with several seeds. Existing output files are never overwritten.
RAYON_NUM_THREADS=8 $T coach train both results/coach 1 20000
RAYON_NUM_THREADS=8 $T coach train both results/coach 2 20000

# One arm only
$T coach train joint results/coach 3 20000
$T coach train independent results/coach 3 20000

# 3. Held-out comparison against PublicManual (joint first, then independent)
$T coach compare 900000 200 \
  coach:results/coach/joint-s1.json coach:results/coach/independent-s1.json \
  coach:results/coach/joint-s2.json coach:results/coach/independent-s2.json

# Single side
$T coach eval coach:results/coach/joint-s1.json 900000 200
$T coach eval zero-joint 900000 200
$T coach eval coach:results/coach/joint-s1.json 900000 200 vs=coach:results/coach/independent-s1.json
# Diagnostic: interaction rows zeroed without retraining
$T coach eval coach:results/coach/joint-s1.json:nopairs 900000 200

# 4. Traces and diagnostics
$T coach trace coach:results/coach/joint-s1.json publicmanual 900000
$T timeline coach:results/coach/joint-s1.json publicmanual 900000 20
$T speed coach:results/coach/joint-s1.json publicmanual
```

## Sides

`coach:FILE.json` (final champion), `:N` (champion N), `:bias`, `:nopairs` (joint only), `zero-joint`,
`zero-independent`, `publicmanual`, and every earlier `duel` side. `duel`, `trace`, `timeline` and `speed`
accept them too. `evolve` and `progress` still handle only the earlier learner.

## Budget and records

- `EVALUATIONS` is the exact number of search callback calls, even, at least a few thousand with the default
  incubation settings (an error states the minimum). One call is two matches, colours swapped.
- The arms match on calls and matches, not CPU time. Joint decisions cost more. Each file records threads,
  wall seconds and wall times threads (an upper bound on CPU seconds).
- Each file is `dunk-coach` version 1: mode, layout, seed, rules, config, spending, calls, matches, the extra
  check calls, every training match seed, champions and the incubation report.
- `eval` and `compare` refuse seeds seen in training and append to `results/coach-eval.jsonl`.
- Rules are given as `key=value` (as for `duel`), except `off=`, which these commands reject.

## Watch a match

`$T replay coach:FILE.json manual SEED OUT.json` records one match. Copy `web/replay.html` as `index.html` beside the
recordings, with a `matches.json` holding `[["OUT.json", "title"], ...]`, and serve the folder over HTTP.
