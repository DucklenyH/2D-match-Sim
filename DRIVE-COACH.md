# Evolve one drive coach per alliance

**Status.** The adopted [DunkTank coach](rust/coach-lab/COMMANDS.md) picks each robot's job separately from one shared team snapshot, starting
from editable preferences to keep the current job and avoid teammates' targets, and evolves on official score margin only. The joint
assignment with pair terms described below is a design and comparison arm, not the adopted default. Season trainers are in
`rust/seasons/2024` and `rust/seasons/2026`.

The experiment asks whether a coach that can change several assignments together beats independent decisions
with the same hardware, information and practice time. Keep the entire team on one fitness record. One robot
may finish with no points and still have made the winning contribution.

## Who knows what

| Component | Supplied or learned | Responsibility |
| --- | --- | --- |
| Referee | Supplied | Resolve physics, timing, legal possession, penalties and official scoring. |
| Robot executor | Supplied and calibrated | Navigate to an instruction's target, use its mechanisms competently, report progress or failure. |
| Team observation | Supplied | Combine legal sightings and teammate reports, including their age and uncertainty. |
| Coach | Evolved | Choose starts, assignments, targets, timing, coordination and revisions as play unfolds. |
| Optional skill library | Learned in earlier runs | Offer frozen alternatives for executing decisions. Measure their contribution in mixed teams. |
| Optional draft | Separate experiment | Choose among robots still available under the selection rules. |

The coach knows the scoring table and the team objective. A robot can estimate travel time, shot probability,
expected points on a hit and completion time. The executor never overrides a legal instruction just because
another task could score more immediately. Final match margin is the only fitness signal. There is no reward
for passing, touching pieces, spreading out, keeping busy or using a particular specialist.

## One decision

1. Construct a single immutable observation for the team. Include own hardware and current work, reported
   loads and readiness, clock, score, rule schedule, target occupancy, visible pieces and opponent movements.
   Represent unknown facts explicitly. A delayed report stays delayed even when the referee knows the answer.
   The benchmark coach must use this same interface. Keep referee state out of controller callbacks.
2. List each actor's feasible instructions with their real parameter ranges. Use physical verbs, such as move
   to a point, acquire a specific piece, release toward a location, operate a mechanism, wait or continue.
   Include simultaneous modes supported by the hardware. A noninterruptible actor has a singleton continuation.
   Retain human controls as distinct actors when legal. Never infer an agreement from a possible receiver.
3. Evaluate **whole assignments**. The existing nonlinear scorer can supply two sets of rows for the same
   action vocabulary. One set values individual instructions. The other values an instruction given another
   actor's proposed instruction. Both are evolved together.

   ```text
   team value = sum of individual values
              + sum over ordered pairs of different actors of their interaction values
   ```

   Individual inputs include the actor's capabilities, task parameters, progress and team context. Pair
   inputs begin with the other action kind encoded as one active bit. Append observable relationships such
   as distances, time differences, shared destination, capacities and commitments. Include relevant context
   in the pair inputs too. No input identifies the preferred role or calls a strategy by name. Normalize and
   version the layout. A pair term can value a combination that neither actor would choose alone.
4. Dispatch the winning instructions together, with realistic decision and communication delays. Preserve
   ongoing work. Recheck legality at execution. Record interruptions separately from completions. Reconsider
   after observable changes, failures and at a measured cadence. Use the last communicated assignments as
   memory. No one gets to see a partner's proposed decision earlier because of array order.
5. Learn pre-match choices using only information available then. During restricted autonomous play, run the
   resulting contingent policy using permitted sensors and communications. A central simulator must never
   give robots an illegal live communication channel. At the next legal decision, include the actual carried
   state. A later experiment can add longer memory or learned sequences if reactive decisions fall short.

## An example for evaluation only

In the proposed 2024 situation, two midfield notes remain and one partner still holds its preload. On the first
decision the coach could send one robot to a particular note, assign the loaded robot to the amp and direct
the remaining robot to the source. A later decision could send the acquired notes toward the amp corner.
Each release depends on possession, legal range, landing location and what changed along the way. If the
opponent gets there first, the coach has to choose again. Reassign the fastest hardware to another slot,
remove one note or change the target state and inspect the new decisions.

This example belongs in analysis after the policy is frozen. It supplies no training label, scripted sequence,
target preference or acceptance test that requires a particular answer. A different assignment may win.

## Reference implementation and limits

[The isolated Rust selector](rust/drive-coach/src/lib.rs) takes candidate lists, a scoring callback, a relation
encoder, a joint feasibility predicate and a seeded tie draw. For A kinds and F inputs with F at least A,
bind the existing nonlinear Policy with 2A rows of width F. Rows 0 through A−1 value tasks and the remaining
rows value interactions. The selector returns one candidate index per actor. Keep the index-to-command map
with the snapshot, including each target. Empty or infeasible input returns no assignment and must be logged.
Run the reference tests with `cargo test --offline --manifest-path rust/drive-coach/Cargo.toml -j 1`.

The exact mode caches pair values but still enumerates the product of the list sizes. The experimental
`assign_bounded` mode keeps the first candidate for continuation, the best individual candidate of each
kind and additional high-scoring targets up to a soft limit. Ties use a separate seeded draw. The caller
should randomize the first position if there is no continuation. It retries the full search if no retained
combination is legal. This does not recover every valuable target. Compare with exact search on manageable
states, especially when low individual scores hide valuable pairs. Pair terms may miss interactions requiring
three actors at once. Test that limitation before adding a higher-order scorer.

## Experiment order

1. **Verify parity.** Trace both input paths and rule masks. Hold public observations fixed while changing hidden
   information. Check mirrored states, actor permutations, delays and joint updates. Rerun the handwritten
   baseline through the same interface. Record any inaccessible historical inputs.
2. **Separate information from coordination.** Start with assigned rosters. Compare the existing learner,
   independent choices with the expanded team observation, and joint choices with that same observation.
   Keep the executor, hardware, opponent panel, seeds and resource budget fixed. Compare team choices with
   pair terms disabled and retrain that control to measure the benefit of learning interactions.
3. **Test specialists.** Freeze a library from training data alone. Compare teams with one policy substituted
   against identical-policy teams and random substitutions on matched rosters. If mixed teams help, let the
   coach select a policy per actor or decision. Keep outputs separate so score scales cannot bias selection.
   Include library training cost or give both arms the same frozen library. Report novel combinations on
   fresh opponents. A specialist can be valuable without ever winning as three copies.
4. **Test drafting separately.** Freeze the coach, give it a realistic available pool and pick order, and
   compare legal drafts against a fixed selection method. Cross both coaches with both rosters. Report gains
   from choosing hardware separately from gains from directing it. Only then consider joint draft and play.

For each comparison, report final margins and uncertainty across training seeds, behavior by actor and phase,
completed versus interrupted tasks, useful recoveries, decision latency and simulation throughput. Charge
foundation development to the same clock.
