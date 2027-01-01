# Training diagnostics: why lineages learned, survived, retired, and what was missed

Design only, 2026-12-30. Nothing here is built or tested. It targets `simulation-results/discovery/incubation/core` and also covers `evolve`. Examples: [example-events.json](example-events.json) (made-up values).

## 1. Questions and limits

| Question | Answered by | Extra matches |
| --- | --- | --- |
| What did each lineage try, and what was kept? | round events | none |
| Why did it survive or retire at each review? | a verdict per lineage, with the numbers the rule used | none |
| Did it really get stronger? | fixed anchor panel on stored elites | some, after training |
| Does it behave differently? | action and availability profile | some |
| What did the run fail to use or test? | missed-opportunity ledger (§5) | none to moderate |

The diagnostics explain what the search **did**. They do not show that protection, lineages or a mutation operator **caused** a result. That needs the ablation arms in the core `DESIGN.md`, which the completed 2024, 2026 and DunkTank studies dropped.

**Rules**
1. **Read-only.** No diagnostic value reaches the trainer. No labels, shaping or action names enter selection.
2. **No perturbation.** No draws from trainer RNG streams, no use of the `calls` counter or budget.
3. **Separate seeds.** Diagnostics use seeds `0xD000_0000..=0xDFFF_FFFF`, recorded in the manifest and checked against the study's test seeds. Training stays below 2^31. An adapter whose game masks seeds must say so, and the run is then marked contaminated-possible.
4. **Game-independent.** The core sees opaque action and feature indices. Names are optional display strings from the adapter.
5. **After training.** Tiers 1-3 (§6) never run while a training job is using the CPU.

## 2. Architecture

- **Observer** in the trainer: an optional sink called at existing decision points, default no-op. It receives values the trainer has already computed. The frozen core has `SHA256SUMS`, so this goes in a new versioned copy, never in place.
- **Adapter** per game, for tiers 1-3 only:
  - `describe()` → action count, feature count, optional names, engine and rules hash.
  - `trace(a, b, seed)` → margin plus, per side and action: `offered`, `chosen`, `starts`, `ticks`. It may add named score components, which are displayed and never interpreted.
  - optional `trace_masked(a, b, seed, mask)` → removes or forces an action for side `a` when legal.
  - `offered` means the world listed the action as a legal candidate at that decision. It does not mean it would have succeeded.
- **Store**: one append-only `events.jsonl` per run, plus `policies/<sha256>.json`, each policy written once.
- **Report**: a pure function from the store to Markdown and JSON.

## 3. Schema

Every line: `{"v":1, "run", "seq", "type", "at", ...}`. `at` is training calls spent. Order is `seq`, assigned on the trainer thread after parallel evaluation joins, so output does not depend on thread count. There are no timestamps inside events; wall time goes in the manifest.

| `type` | Key fields | Source in `incubation.rs` |
| --- | --- | --- |
| `run_start` | config, seed, trainer and engine hashes, seed blocks, game shape | `incubate` |
| `lineage_born` | lineage, origin, parent policy hash, founder hash, `novelty`, protected_rounds | `spawn` |
| `round` | lineage, round, protected, step_size before and after, `candidates[]`, finalist, confirm, accepted | `develop`, `mutate` |
| `review` | population, restart_possible, `standings[]`, challenge, `verdicts[]` | `review` |
| `lineage_retired` | lineage, reason, rule inputs, elite hash | `review` |
| `finish` | entrants, pick, final challenge | `finish` |
| `run_end` | spending, champion hash, event count | end; absence means a torn log |
| `profile`, `anchor`, `probe` | post-training tiers, with `calls`, seed block, `n_pairs` | adapter |

**`candidates[]`**: `index`, `op_requested`, `op_applied`, `size`, `donor` hash, `screen1`, `screen2` (null if cut), `policy` hash for survivors only. Requested and applied differ today: `Momentum` without a step becomes `Switch`, and a no-op child becomes `Contrast`.

**`confirm` and `challenge`**: `gain`, `se`, `n`, `z_required`, per-group gains and counts, `accepted`, `mde80 = (z + 0.84)·se`. `mde80` is roughly the true gain that would pass 80% of the time.

**`verdicts[]`**: exactly one per active lineage per review, the first matching code in this order:

| Code | Condition in the current rule |
| --- | --- |
| `protected` | rounds < protected_rounds |
| `champion_lineage` | owns the champion |
| `population_floor` | no restart possible and population ≤ min(lineages, 2) |
| `retired_duplicate` | first mature twin: identical panel scores or preference distance < 0.01 |
| `not_assessed` | another lineage left as a duplicate, so "behind" was never checked |
| `leader` | highest panel margin |
| `within_noise` | gap to leader ≤ 1 paired SE |
| `extended` | behind, progress > progress SE, extension used |
| `retired_behind` | lowest margin among those left behind |
| `behind_not_chosen` | behind, but only one can leave per review |

Each verdict carries `margin`, `gap_to_leader`, `gap_se`, `progress`, `progress_se`, `extensions_used` and `twin_of`. This adds what the current `Report` omits: the gap to the leader, per-group results, and why a lineage was spared.

**Available today without new code**, from `report.json`: births and deaths, origin, rounds, acceptances, per-operator counts, standings, challenges, extended/retired/born, spending. Some verdicts can be inferred, but gap-to-leader SE cannot. Not available: per-round gains, rejected candidates, or elite history.

## 4. Explanations in the report

One block per lineage, built from fixed templates, with every sentence tied to event `seq` numbers.

- **Born**: origin, parent, novelty.
- **Learned**: acceptances per round, which operators and step sizes produced them, anchored strength (below), behaviour change between founder and last elite.
- **Survived or retired**: the verdict timeline, such as `protected → protected → within_noise → extended → retired_behind`.
- **Legacy**: whether its elite was champion, entered history, or donated a row that was accepted elsewhere.

**Do not sum confirm gains as progress.** Those gains were selected for passing, so they overstate. They are also against changing opponents and own ancestors. Review margins from different reviews are not comparable either, because champion and history change.

**Anchored strength** (tier 1): each stored elite plays one fixed panel, namely the start policy, the final champion and any fixed controllers, on the same diagnostic seeds. It gives a comparable curve. It is measured after the fact and describes strength only against that panel.

## 5. Missed-opportunity ledger

Each entry has an evidence grade. Only `demonstrated` may be worded as a missed gain.

| Kind | Detection | Grade |
| --- | --- | --- |
| `never_offered` | action's `offered` is 0 for every profiled policy | observation; possibly rules, state or adapter |
| `offered_unused` | offered often, champion chooses it under 0.1% of the time | observation; it may simply be bad |
| `held_elsewhere` | a lineage elite uses an action or profile the champion lacks | lead |
| `near_miss` | rejected confirm or title test with gain > 0 | untested; show `mde80` |
| `unchallenged` | a lineage above the champion on the review panel got no title test (only the best one does) | untested |
| `niche_loss` | rejected overall, but clearly positive against one opponent group | lead |
| `probe_gain` | an intervention beats the champion on fresh seeds | demonstrated, for those opponents and that engine |

**Interventions** (tier 3), chosen from leads by a fixed rule, at most 10 per run, all listed whether or not they succeed:
1. **Row transplant**: the champion takes one action row from a donor elite. This is the existing `graft`, applied on purpose.
2. **Mask**: remove a used action, to see what it is worth.
3. **Force or bias**: raise a `offered_unused` action when legal.
4. **Observation control**: `bias_only()`, to see whether conditioning on observations matters.

Two stages: screen on one block, then confirm only the positives on a second untouched block. Report every probe and the number tried, with a Holm correction across the confirmed set. A failed transplant does not show the behaviour is worthless: it may need several rows to change together, as DunkTank's specialists that never combined attack with a competitive base suggest.

**Retirement follow-up** (tier 4, opt-in only): continue a retired lineage for R rounds to see whether it was about to improve. It needs the lineage's full state (RNG, trail, momentum, step size, proposals, hall and champion at retirement), which the observer must checkpoint. Its opponents are frozen, so it is a counterfactual approximation and not what the run would have done.

## 6. Costs

A call is one colour-swapped pair (two matches). Reference run: 16,000 calls, 4 lineages, 88 calls per round, about 165 rounds. Measured throughput in the completed studies was roughly 33-80 calls/s on 4 threads.

| Tier | Content | Extra calls (share of a run) | Est. time on 4 threads |
| --- | --- | ---: | --- |
| 0 | observer events | 0 | serialisation only; target < 2% |
| 1 | anchor panel: 30 elites × 3 opponents × 16 pairs | 1,440 (9%) | 20-45 s |
| 2 | profiles: 8 policies × 50 pairs | 400 (2.5%) | 5-12 s |
| 3 | 10 probes × 100 pairs + shared base 100; confirm 3 × 200 + base 200 | 1,900 (12%) | 25-60 s |
| 4 | one retirement follow-up, 12 rounds | about 1,060 plus evaluation (7%) | 15-35 s |

Times assume tracing costs the same as a plain match, which is unmeasured. Tier 1 samples at most 30 elites: founder, last elite, and evenly spaced acceptances per lineage.

**Storage** (estimate): about 2,000 candidate records, under 1 MB of events per run. A policy has `actions × (3·features + 5)` weights; 20 actions and 30 features is 1,900 weights, about 35 KB. Survivors and accepted elites may total 700 policies, about 25 MB. An option keeping only accepted elites and founders cuts this to about 3 MB.

## 7. Verification plan (not run)

1. **No perturbation**: on the synthetic games, observer on and off give byte-identical champions and `Report`, with 1 and 4 threads.
2. **Reconciliation**: events reproduce `Spending`, operator tried/finalist/accepted counts, standings, challenges, births and deaths. `calls` still equals `evaluations`.
3. **Rule replay**: an independent function recomputes every verdict from logged inputs and matches the trainer. Unit cases for each code, including ties and exhausted extensions.
4. **Seeds**: training, diagnostic screen, diagnostic confirm and test sets are disjoint.
5. **Adapter**: traced margins equal untraced on every checked seed; action counts equal independent engine counters. Ordered event logs are required, since a before/after tick probe already missed same-tick transfers ([CORRECTION.md](../../../simulation-results/discovery/manager-probes/CORRECTION.md)).
6. **Planted truths**: toy games with (a) a valuable action the start never picks, which must reach `probe_gain`; (b) a harmful offered action, which must not; (c) a never-legal action; (d) identical lineages; (e) a payoff needing two rows together, where single transplants should fail and the report must not claim "no value".
7. **False positives**: a null game where all policies are equal. Across repeated runs, `demonstrated` entries appear at no more than the stated rate.
8. **Damaged input**: a truncated log or mismatched hash is rejected, not partly reported.
9. **Usefulness**: apply to one saved 2026 or DunkTank run. A reader should be able to say why each lineage ended and which claims are only leads.

## 8. Build order

1. Read existing `report.json` files into partial lineage timelines (no trainer change, no matches).
2. Observer, verdicts and checks 1-4.
3. Adapter and profiles; then anchors.
4. Probes. Retirement follow-up only if a specific question needs it.

Retroactive use has a limit: exact events for an old run require rerunning it with the same trainer, engine and seed. Verify that the rerun reproduces the saved champions before trusting any of them.
