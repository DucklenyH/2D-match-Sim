# Faster search for 2024, 2026 and DunkTank: what to try next

Written 2026-12-30 from reading code and saved timing records. Nothing was built, run, profiled or probed for this plan. **No speedup below is measured unless it says so.** The computer's GPU and core layout were not checked.

## Recommendation

1. Finish and measure the prepared throughput patch first. It is the baseline for everything here.
2. Next, measure how long mutants of one parent play identical matches. If long enough, **play the shared part once** (idea A). It keeps results bit-identical and is not in the prepared patch.
3. Take one real profile, then do only the exact CPU changes it supports (idea B).
4. Test whether fewer matches can give equally good decisions (ideas D and E).
5. **Do not port to a GPU now.** One search round is too small a batch, the code branches heavily, and all the training in a three-game study took about 2.6 hours. Reopen this only if the gate under H is met.

## What limits us

### Time today

From the finished training records: 32,000 matches per run, 4 threads, before the prepared patch. Other studies were running for part of this time, so treat these as rough.

| Game | One run | Ten runs | Matches/s | Thread time per match | Ticks per match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2024 | 214-263 s | 42 min | 121-150 | 27-33 ms | 3,060 |
| 2026 | 405-601 s | 82 min | 53-79 | 51-75 ms | 1,660 |
| DunkTank | 173-260 s | 35 min | 123-185 | 22-32 ms | 2,700 |

Thread time is run time x 4 / 32,000, so it includes waiting at barriers. The ten-run totals add up to 159 minutes. **Even an infinitely fast simulator saves no more than that per study of this size**, less once the prepared patch is in use.

### Batch size

Each search round waits for its results before choosing the next policies. One callback is two matches.

| Step | Matches that can run together |
| --- | ---: |
| `evolve` screen, then confirmation | 256, then 64 |
| `incubate` screen, second screen, confirmation | 96, 32, 48 |
| `incubate` review, 4 lineages | up to 288 |
| `incubate` promotion test | 128 |
| Ten runs together, first step of each | 1,760 at most |

Lineages cannot simply run side by side. They share one random stream, and a later lineage may face an elite that was just updated. Changing that makes a new trainer.

### Shape of the work

- **Steering**: about 8,000-9,600 calls per match if all six robots are active. Each tries up to 54 velocities against up to five robots and stops early when it can. The stopping rule uses the best cost so far, so work per call varies widely.
- **Decisions**: short lists of varying length (space reserved for 40, 140 and 96 candidates), then one policy score each.
- **2026 fuel**: 504 records, about 50 kB per match, passed over about a dozen times per tick in the original code.
- **Numbers**: everything is `f64`. Results depend on order of operations, order of random draws and fuel number order.

## Ranking

"Exact" means the same bits as now. Effort and odds are judgements from reading the code.

| Rank | Idea | Results | Effort | Odds of paying off | Main risk |
| ---: | --- | --- | --- | --- | --- |
| A | Play shared match beginnings once | Exact | Medium | Unknown, cheap to find out | Mutants part ways early |
| B | Profile-led CPU work | Exact | Small to medium | Good | Work on code that is not hot |
| C | Better use of threads and machines | Exact | Small | Good | Memory or core limits; math libraries differ |
| D | Fewer matches per decision | New trainer | Small to medium | Moderate | Drops slow-starting strategies |
| E | Cheap model for screening | Approximate | Medium to large | Low to moderate | Search exploits the model's errors |
| F | Several matches in one SIMD batch | Exact possible | Large | Low | Matches diverge; an earlier try failed |
| G | GPU for steering or scoring only | Approximate | Large | Very low | Transfer on every decision tick |
| H | Whole match on the GPU | Approximate | Very large | Low at today's size | Two engines to keep equal |

## The ideas

### A. Play shared match beginnings once

All mutants in a screen meet the same opponent on the same seed. In all three engines a policy affects a match only through `choose`. Until two policies pick different candidates, their matches are identical, including random draws.

So play one match for the whole group. At each decision of the tested side, score the candidates with every policy still in the group. If they disagree, copy the world and split the group. Do this for each colour. A mutant that never disagrees gets its margin free. Child against elite, and elite against its earlier snapshot, can share in the same way.

**Measure first, without building it.** Log each match's choices for real training rounds and find the first difference. Let `D(t)` be the number of different matches alive at tick `t` in a group of `K`:

    upper bound on speedup = K x ticks / sum of D(t)

Report it by game, mutation kind, step size and training stage. Large mutations may differ at the first choice, in which case the gain is close to none.

**Break-even:** time of removed ticks > time to score extra policies + world copies + lost parallelism. Build only if the bound is at least 1.3 on training rounds from all stages.

**Watch for:** worlds and random streams must copy completely; ties must resolve the same way; groups are larger tasks, so a split should become a new task.

### B. Profile-led CPU work

Profile the patched build first, one thread, trained policies. Record the share of time in steering, routes, candidates, scoring, fuel, contacts and allocation. If a part takes share `p` and becomes `s` times faster, the whole gains `1 / (1 - p + p/s)`. Skip any part below 10%: removing it entirely gives at most 1.11x.

In likely order:

1. **Profile-guided compilation.** No source change. Train the profile on seeds and policies not used for timing. Native CPU instructions and full link-time optimization are already on.
2. **Score several candidates at once.** Strict `f64` summation keeps the compiler from vectorizing `Policy::score`. Computing four candidates side by side, each in its original order and without fused multiply-add, keeps the bits. Check the starting zero of the sum and hinges with zero gain.
3. **2026 fuel by due time.** Airborne and hub fuel needs work only when due, and resting fuel only when touched. Due fuel must still be handled in number order, because hub exits share a random stream and intake order matters.
4. **Reuse candidate lists** in 2024 and 2026, which allocate one per decision. DunkTank already reuses its list.
5. **Split hot and cold robot data.** The 64-point route sits inside each robot record.

Do not repeat what the patch notes record as slower or useless: eight-lane steering, lazy path sampling, division-free sight lines, and `rayon::join` in the foundation patch.

### C. Better use of threads and machines

- **`train-all`** is already prepared: one run's waiting threads play another run's matches. Measure 1, 2, 4, 8 and more threads up to the computer's limit, in total matches per second. Stop adding threads when a step gains under 10%.
- **Start the elite's confirmation matches early.** Their opponents and seeds do not depend on the screen results in either trainer. They can fill idle threads during the screen, with the same draws, calls and results. It mainly helps a single run; with `train-all` the gain may vanish.
- **Whole training seeds on other computers.** Keep each run on one computer. `sin`, `exp` and similar functions may differ between systems, so compare match fingerprints first. If they differ, balance arms across computers. Renting machines needs the user's approval.

### D. Fewer matches per decision

These change the search. They need a new version name and full comparisons, not only a speed test.

- **Random numbers tied to events.** Today one extra draw shifts all later luck of that robot. Drawing by seed, robot, event kind and count would keep luck aligned between two policies. That may reduce noise in paired gains, and it also suits GPUs. Measure the variance of paired gain under both schemes at equal average behaviour. If it falls to a fraction `v`, about `v` times as many matches give the same precision.
- **Stop clearly weak mutants sooner.** Use fixed checkpoints and rules chosen beforehand. Compare quality at equal *matches*, not equal rounds. Protected lineages must keep their protection, because new strategies often start weak.

### E. Cheap model for screening

Options: longer time steps, held steering, simple travel times in place of steering, or a learned margin predictor. Final decisions stay with the exact engine.

Two ways to use one:

1. **As a filter:** the cheap model drops mutants and exact play judges the rest. Measure how often the exact winner is dropped, and how many points that costs.
2. **As a correction:** combine many cheap matches with a few exact ones. Let `c` be cheap cost / exact cost and `r` the correlation of *paired gains between policies*. With the best split and known variances, cost for equal precision becomes

       (sqrt(1 - r^2) + sqrt(c x r^2))^2

   of exact-only cost. It pays only if `r > 2 sqrt(c) / (1 + c)`.

| Cheap model is | Needs correlation above |
| ---: | ---: |
| 1.15x as fast | 0.998 |
| 2x | 0.943 |
| 4x | 0.800 |
| 10x | 0.575 |

So `SIM_HOLD` and `SIM_THINK` make sense only as direct replacements under the rule in the throughput README, unless they turn out far faster. A model that skips traffic must be several times faster and still see blocking, pins and fouls. Those are where it is most likely to be wrong, and defence would be misjudged first.

Longer steps are the weakest option: pins, holds and handling times depend on the step in all three games. Test a learned predictor on later training stages and unseen strategies, not on random held-out matches.

### F. Several matches in one SIMD batch

Run 4 matches in step with `f64`, or 8 with `f32`. Matches soon do different things, so lanes sit idle. Before any rewrite, log velocities tried and near robots per steering call and compute lane use. Stop if average use is under 60% on patched code. The failed eight-lane test was inside one steering call, so it does not settle this, but it lowers the odds.

Laying out only 2026 fuel as separate arrays is a smaller form of this and belongs in B.

### G. GPU for steering or scoring only

Every steering tick needs results before the next tick can start, so a match would cross between CPU and GPU 1,350-1,600 times. Policies are small as well. Not worth a prototype.

### H. Whole match on the GPU

Everything must stay on the GPU from start to score, with one flat memory block per match, fixed list sizes and only margins returned.

**Against it now**

- Many consumer GPUs are slow at `f64`. Using `f32` changes trajectories, so exact comparison is lost.
- Even in `f64`, functions such as `sin`, `exp` and `tanh` may round differently from the CPU.
- Neighbouring matches take different branches in steering, routes and jobs, and the slowest in a group holds up the rest.
- A batch must finish its 1,660-3,060 ticks in order. Long kernels on a Windows display GPU can also be stopped by the driver, so work must be cut into chunks.
- Every rule change would need two engines kept equal.

**Break-even.** The GPU must finish the *real* round sooner than the CPU. At the recorded 4-thread speeds the CPU takes:

| Matches in batch | 2024 | 2026 | DunkTank |
| ---: | ---: | ---: | ---: |
| 32 | 0.21-0.26 s | 0.41-0.60 s | 0.17-0.26 s |
| 96 | 0.64-0.79 s | 1.2-1.8 s | 0.52-0.78 s |
| 256 | 1.7-2.1 s | 3.2-4.8 s | 1.4-2.1 s |
| 1,760 | 12-14 s | 22-33 s | 9.5-14 s |

The patch and more threads will lower these bars, so measure them again. Quote GPU speed at 32, 96 and 256 matches, never only at a huge batch.

**Gate.** Consider a prototype only if all four hold:

1. A to C are done, and simulation still limits the work.
2. Planned training exceeds about 100 studies of today's size, or a new search needs at least several thousand matches per round.
3. The GPU is known and free.
4. The user accepts results that match statistically, not bit for bit.

**Smallest useful prototype:** 2024 steering only, on recorded inputs, all on the GPU, compared with the patched CPU code on all usable threads. 2024 has circular obstacles only and no fuel or cell grid, so it is the simplest to move. Stop if it is less than 5x as fast at 256 matches x 6 robots: a full match adds branching, memory use and rules, so it will do worse. Passing this test does not show that a full port pays.

## Checking results

**Exact changes (A, B, C)**

- Same scores, positions and final random states for at least 2,000 matches per game. Include trained policies, both colours, every robot type, fouls, blocked robots and full candidate lists.
- Same champions and call counts from both trainers, on two different thread counts.
- For A, also compare every split match with the same match played from the start.
- One difference is a bug. Do not explain it away as rounding.

**Changed results (D, E, `f32`, GPU)**

- Set limits before looking. Start from the five-point rule in the throughput README.
- Compare with a second exact panel, so ordinary luck is not mistaken for error.
- Check margins, ranks, points by category, fouls, contacts, pins, idle time and action shares. "No significant difference" is not enough: the whole interval must lie inside the limit.
- Train at least ten paired training seeds each way and judge champions in exact play on fresh seeds. The training seed is the unit.
- Check that champions found with the fast version do not lean on its errors: compare their margins in fast and exact play.
- Do not mix engine versions within one comparison.

**Speed**

- Only when no study is running. Alternate old and new, at least six repeats, same policies and seeds.
- Report time per match, whole training time and spread. Whole training time decides.
- Include compiling, copying, starting up and retesting.
- For GPUs, compare with the best CPU build on all usable threads, not one thread or the old build.

## Is it worth building?

    studies needed = (building + checking + upkeep time) / (time saved per study)
    time saved     = current study time x (1 - 1 / whole-training speedup)

Examples at the recorded 2.6 hours per three-game study. These are arithmetic, not forecasts:

| If whole training became | Saved per study | Studies to repay 10 h | Studies to repay 100 h |
| ---: | ---: | ---: | ---: |
| 1.2x as fast | 0.44 h | 23 | 227 |
| 2x | 1.3 h | 8 | 76 |
| 5x | 2.1 h | 5 | 48 |
| Infinitely fast | 2.6 h | 4 | 38 |

Computer time can overlap other work, so this overstates the value of speed unless waiting is the real limit. Larger searches change the answer; use their expected match count.

## Order of work, once training is over

| Step | Do | Go on if |
| ---: | --- | --- |
| 1 | Finish the prepared patch's `exact` and `speed` checks | Every match is identical |
| 2 | Measure thread scaling with `train-all` | Record the new baseline |
| 3 | Profile; log first differing choices, steering work and round times | - |
| 4 | Build A for the game with the best bound | Bound is at least 1.3 |
| 5 | Do B items above 10% of time, one at a time | Each gains at least 3% beyond timing noise |
| 6 | Test event-tied random numbers on fixed policies | Paired-gain variance falls at least 20% |
| 7 | Correlate one cheap model with exact gains | It beats the correlation table |
| 8 | Review the GPU gate | All four conditions hold |

The thresholds are proposals. Change them before measuring, not after.

## Not known

- Where the time goes. The cost list in the throughput README also comes from reading, not from a profile.
- Speed of the final prepared code. Its notes report about 1.13-1.19x for a separate exact DunkTank patch, on whole training with 4 workers. The final 2024, 2026 and DunkTank code has not been fully checked or timed.
- GPU model, memory, core types and memory bandwidth.
- How early mutants differ, and how well any cheap model ranks policies.

## Sources

- Trainers: `simulation-results/discovery/incubation/core/src/discovery.rs` and `discovery/incubation.rs`
- Engines: `world.rs`, `field.rs` and decision code under `incubation/2024`, `2026` and `dunk`; steering in `sim-core/src/traffic.rs`
- Times: `incubation/2024/run.log`, `2026/results/*.meta.json`, `dunk/runs/*/meta.json`
- Prepared work: `README.md`, `PLAN.md`, `run.mjs`, `harness/bench.rs` and parts of `changes.patch` in the `perf/training-throughput` worktree

The live foundation directory was not read.
