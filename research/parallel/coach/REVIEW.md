# One evolved drive coach: critique and design

30 December 2026. Design only: nothing was built or run. I read the saved reports, `incubation/core`, and the DunkTank decision code. I did not check the 2024 or 2026 decision code directly, or open the live foundation study.

## Recommendation

**Build one coach that scores a whole alliance assignment, not three robots that each pick a job.** Its score is the sum of each robot's job value and a learned value for every pair of jobs. Search over assignments happens at decision time; evolution learns only the values, from match margin.

Four choices matter most:

1. **Store the coach as an ordinary `Policy` with twice the rows.** `incubate` then trains it unmodified.
2. **Give the coach and the manual controller the same public state type.** Today they do not see the same things.
3. **Start with DunkTank.** It has the largest gap to manual (−64.9) and the clearest missing team information.
4. **Test information separately from joint choice.** Otherwise a gain from seeing partner loads will be credited to coordination.

This is a hypothesis with mixed support. `qd24` already produced a dedicated amp robot in two of three seeds, with no net gain. Coordination is reachable; its value is unproven.

## What is wrong now

In DunkTank, `think(i)` picks the best job for robot `i` alone (`world.rs:444`). It sees partners' current jobs only as counts. Three consequences:

- **No joint choice.** Two robots cannot switch together. If a job pays only when a partner also changes, the first mover looks wrong.
- **No shared plan.** Human feeding and the bonus button are chosen separately, on their own clocks.
- **Unequal information.** `manual` takes the whole `World` and sums the team's electrolytes. The learned policy sees only its own load, yet an empty tank needs at least two loads.

A coach fixes the first two. Only the parity rule fixes the third.

## Boundaries

| Layer | Decides | Must not |
| --- | --- | --- |
| **Game adapter** | Legal tasks, public facts, estimated times and quantities | Name roles, set time gates or thresholds, or drop a task as "bad" |
| **Coach** | Who does which task, when to switch, when to wait | Steer, aim or read hidden state |
| **Executor** | Route, avoid contact, align, complete, report failure | Change its task or choose strategy |

**Tasks must last.** An assignment holds until it is done, fails or is replaced. In 2024, staying on the stage meant winning `CLIMB` again every 0.5 s, and one lineage scored traps but no onstage points.

**Waiting is a task**, loaded or empty, at a neutral set of places. In 2026 an empty robot could not choose to wait at home.

**"Competent" needs a test.** Before training, give each executor every task alone and with traffic, and record completion, time and stalls. Both sides use the same executors. Otherwise evolution learns to avoid jobs the executor does badly, which looks like strategy.

## Policy

For robots `i` with candidate tasks `c_i`:

```text
score(assignment) = sum_i     own[kind(c_i)] (candidate and team facts)
                  + sum_{i≠j} pair[kind(c_i)](kind of c_j, relation facts, context)
```

With `A` task kinds, rows `0..A` are `own` and rows `A..2A` are `pair`. Both use the existing affine-plus-two-hinges form. Keep the hinges: zeroing them cost a DunkTank policy 91.4 ± 7.1, without retraining.

**Own inputs:** the present features, plus partner loads, team load, individual stack levels and hardware facts.

**Pair inputs:**

- The partner's task kind, one input per kind. "Prefer A when a partner does B" is then **one weight**. A product of two learned tags would need two simultaneous mutations before anything changed.
- Relation facts: same target, distance between targets, arrival-time difference, partner already committed, partner loaded, joint contribution against a public requirement, and whether it meets it.
- Time left and phase.

The requirement facts are rule arithmetic, such as "these two loads reach 100". The adapter supplies the sum, never when to use it.

**Sharing:** all robots use the same rows and are told apart by hardware and state. Never use slot number as an input. DunkTank slots come from a random draw, so a slot role can land on an unsuitable robot.

**Size:** with about 32 inputs, DunkTank needs 42 × 101 = 4,242 weights, against 1,554 now. The larger search is a real cost.

### Choosing the assignment

All triples of up to 140 candidates is too many. Use a shortlist:

1. For each robot keep the current task and the best candidate of every kind by `own` score. Then add the next best with a different target, up to 12 or the number required.
2. Score all pairs once into tables, then check every triple by addition.
3. Treat the human and button as extra actors with their few options, in the same maximisation.
4. Improve the winner one robot at a time over the full lists.

**Do not shortlist by `own` score alone.** That removes the job that is only good with a partner, before the pair score is seen. Compare the shortlist with exhaustive search on recorded states, and report how often it differs and by how much.

Do not forbid shared targets. The coach can learn that from the pair row.

### When to decide

Decide for all actors together when a task ends or fails, at a public event such as a phase change, and at least once a second. Robots in a physical action that cannot be interrupted keep their task but still count in the pair scores.

Expose "current task" and "work already done" as inputs, so switching cost is learned. Keep the existing +0.1 and −0.5 adjustments in the first version, equally in every arm.

Real coaches cannot redirect three drivers every second. Add an instruction delay as a physics assumption for both sides, and test 0, 0.5 and 1 s after training.

## Public information parity

Create one `PublicState`, built by the game. **Change `manual` to accept it instead of `World`,** so the compiler enforces parity.

| Visible to both controllers | Visible to neither |
| --- | --- |
| Score, clock, phase, field pieces, tank and stack levels | Random state, future draws |
| All robot positions and published hardware | The opponent's assignments or policy |
| Own loads and assignments | Hidden or uncertain quantities, unless given as estimates |

Decide once per game whether opponents' loads are visible. Check that changing a hidden value never changes either controller's choice.

Equal raw information does not make the contest equal: `manual` still contains human formulas. Rerun the manual baseline after the change, since its strength may move.

## Integration

`incubation/core` is frozen by checksum. Leave it alone and work in a new game copy.

```rust
// sim-core/src/coach.rs, plus one `pub mod coach;` line. Uses only Policy::score.
pub struct Task { pub kind: usize, pub target: usize, pub own: Vec<f64> }
pub trait Adapter {
    fn tasks(&self, s: &PublicState, actor: usize) -> Vec<Task>;   // legality only
    fn relation(&self, s: &PublicState, a: &Task, b: &Task, out: &mut [f64]);
}
pub fn assign(p: &Policy, s: &PublicState, g: &impl Adapter, ties: &mut Random) -> Assignment;

let start = Policy::new(2 * A, F);
let out = incubate(start, seed, &Config::matching(200, 16, 8), margin);
```

This is a sketch: use fixed-size buffers in the real loop. The callback, budget, reports and saved format stay as they are. Three side effects need handling:

- **Unused inputs.** `own` and `pair` rows share one width, so some weights do nothing. Count mutants that play identically to their parent. If they are common, add per-row input masks in a new trainer version.
- **Diversity.** `preference_distance` uses random inputs, which are impossible states for one-of-many inputs. Ignore it here and compare assignments on recorded states. It also picks founders, so judge fresh lineages with care.
- **Pair mutations.** A useful pair often needs both directions. If accepted steps rarely touch pair rows, add an operator that changes `A given B` and `B given A` together.

**Warm start:** copy a trained policy into the `own` rows and leave `pair` at zero. This will not replay its old matches exactly, because the timing and order of decisions change. Measure the difference before training. Use the running foundation study's result to choose between warm and zero starts, not this document.

## Test plan

**Before training**

1. A two-robot toy where a job pays only if both switch. Hand-set weights must solve it, and one-robot-at-a-time choice must fail.
2. `check_callback`, colour balance, repeatability, and the same assignment when slots are reordered (with tie noise off).
3. Shortlist against exhaustive search.
4. Executor and parity checks.
5. Decision time per match. The coach may make the same match budget much slower.

Hand-set weights prove the coach can express something. Never use them to seed training.

**Arms**, with equal matches, executors, tasks and opponents:

| Arm | Team facts | Pair rows | Choice |
| --- | --- | --- | --- |
| 1. Current | No | No | One robot |
| 2. Informed | Yes | No | One robot |
| 3. Paired | Yes | Yes | One robot, partners fixed |
| 4. **Coach** | Yes | Yes | Joint |

- **Primary result:** arm 4 minus arm 2 against manual, paired by training seed. Arm 4 minus arm 3 tests joint choice. Arm 2 minus arm 1 tests information.
- Use at least five training seeds, 200 fresh colour-swapped pairs and at least 64,000 matches per run. At the recorded DunkTank speed, four arms and five seeds take about 2.4 hours on four threads, before any coach overhead.
- Five seeds may not settle it. The last DunkTank comparison had an interval of −55.6 to +15.2. If the result is unclear, say so.
- Manual stays out of training. Report each fixed opponent separately.
- Record starts and completions, idle time by load, pooled load when a joint task starts, and recovery after a setback. Never reward them.

**Stop** if arm 4 does not beat arm 2, or if removing the pair rows from the trained coach changes nothing. Then the problem is information, executors or search, and a larger coach will not help.

## Pitfalls already seen

| Pitfall | Evidence | Rule for the coach |
| --- | --- | --- |
| A role is mistaken for value | `qd24`: one robot made 7–8 amp trips a match, but margins did not improve | Judge by margin, not by visible specialisation |
| Half a tactic loses | 2024 lineages with partial passing, amp or climbing trailed by 70–95 points and were retired | Joint choice removes one valley. Evolution can still face others. |
| A good idea, badly timed | Learned tank attack: −2.8 ± 5.2 when removed. Manual's: worth +20.3 ± 3.4 in mirror play | Include pooled load, arrival gap and commitment |
| Churn | 24.9 attack starts and 2.2 completions a match. Partial dumps count as incomplete. | Durable tasks and learned switching cost |
| Wrong owner for a team action | `qd24` let slot 0 control the amplify button while slot 2 did the amp work | Human and button belong in the joint choice |
| Messages assumed to help | Silencing them changed nothing measurable in all 12 tests | A central coach needs none |
| A useful combined task ignored | 2026: manual spent 108 s a match collecting while scoring; the learned policy spent none | Check that the task is offered and the executor does it well before blaming search |
| Weak opponents | Champions beat zero by 80–510 points and still lost to manual | Never headline the margin against zero |
| One seed believed | 2026: −40.0 and −180.5 at equal training | Report every seed |
| Bad measurement | The first 2026 probe missed pickups and passes in the same tick | Log events, not before-and-after states |

The coach does **not** fix weak self-play opponents, missing tasks, simplified contact or guessed physics.

## Later: roster selection

Keep it off by default and outside the first study. Two things now make it possible later: hardware facts as inputs, and training on random rosters. Hold some robot combinations out of training and test on them.

When the coach is stable, freeze it and score each available partner by paired match margin. If that is too slow, evolve a small separate `Policy` that ranks robots from public facts, including fit with those already chosen. Do not evolve both together at first: a weak coach would teach the selector to pick robots that hide its faults. In a real draft, picks also deny robots to opponents, so test selection as alternating choices.

## Limits of this design

- **Pairs only.** A job that needs three particular robots is approximated by pair scores and team totals. Add a whole-team row only if recorded failures show the need.
- **No lookahead.** The coach values the current assignment and does not simulate the future. Preparation must be learned through time and state inputs.
- **Task lists still shape strategy.** Neutral setup reduces human bias but cannot remove it. Publish the full list and every reason a task can be unavailable.
