# Implementation plan and roadmap

## 1. Reproducible foundation — implemented for the demo

1. Inspect repository and runtime, isolate static assets, JSON rules and the headless kernel.
2. Validate dimensions, possession, lane clearances and individual robot limits before simulation.
3. Run a fixed-step six-robot match with collection, deliveries, timed shots, contact, defense, failures, protected strips and docking.
4. Render the same snapshots in Canvas, inspect individual agents and replay by seed.
5. Check phase boundaries, stationary AUTO, piece conservation, scoring, contact, penalties, invalid layouts and repeatability. Keep the CLI tests green before expanding the rule system.

## 2. Strategic analysis — partial

Current support includes role policies, headless Monte Carlo batches, cancellation, seed replay, aggregate statistics, CSV results and one-axis comparisons. Next steps in order are to factor the lane policy out of the kernel, introduce planar acceleration and swept footprint contacts, implement paths around obstacles, and test partner reservations and safe release from blocking. Compare scripted six-agent encounters with hand-calculated trajectories. Add event-level cycle metrics, per-role time budgets, field occupancy and distributions. Persist experiment inputs and results with engine versions.

## 3. Design and strategy optimization — planned beyond single-axis sweeps

Implement paired confidence intervals and two-axis grids first. Accept team-supplied cost, mass, development time and reliability constraints. Exclude candidates without defensible cost assumptions from constrained rankings. Add separate design and policy populations, seeded selection, crossover, mutation and held-out evaluation. Validate against small exhaustive grids and known Pareto sets. Gate each candidate on legal actions, design bounds and score accounting. Report uncertainty and opponent dependence without claiming global optimality.

## 4. Season support — TU22 qualification simulation available

Delivered the manual-based 2D qualification simulator, paired design and strategy comparisons and score reconciliation. See [REBUILT](../../REBUILT.md) for the remaining modeling gaps. Further work follows.

1. Extend the reviewed 2026 entries with geometry, scoring restrictions and interaction rules from the supplied manual. Flag unresolved dimensions. No external field data or later-season information.
2. Generalize the existing season dispatch into versioned hooks for staging, action eligibility, timed events, processing windows, score assessment and qualification bonuses. Exercise the hooks with both a relay and an independently reviewed season scenario. Require boundary tests for every shift and scoring delay.
3. Build local document ingestion with page-indexed evidence and explicit manual approval of ambiguous rules. Add an optional backend model adapter only with approved data handling. Keep keys outside client code. Test that a 2025 project rejects 2026 documents, cached facts and learned priors.
4. Compare predictions against user-supplied earlier matches of the same season if available. Report score and event discrepancies separately. No historical match dataset was supplied for this build.

## 5. Learning and calibration — planned

Expose observation, action mask, reset and step interfaces after validating mechanics. Train against scripted baselines and varied self-play checkpoints. Version reward weights, random seeds, training data and model files. Split prior matches chronologically within a season. Evaluate on unseen legal scenarios with frozen policies. Import only authorized same-season measurements under the current evidence constraint. Never infer individual mechanisms from aggregate scores alone.
