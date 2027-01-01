# Preserving skills, compatible crossover and complementary teams

30 December 2026. A proposal only: nothing here has been built or run.

## Recommendation

**Keep learned policies whole and frozen. Combine them with learned gates and per-robot roles. Judge each by the match margin it adds to a team.**

1. **Skill:** an immutable snapshot of a complete `Policy`. Changing it makes a new skill, so a later update cannot damage the original.
2. **Role:** one base skill plus at most two gated skills. Exactly one skill scores each decision, so utilities from different policies are never compared.
3. **Team:** three robot roles and one alliance role (human player, buttons), all evaluated together.
4. **Assembler:** one lineage in the existing incubation trainer whose mutations are "insert, swap or tune a skill". It costs the same per round as any other lineage.

**Run the cheap test first.** E0 asks whether policies we already have combine into something better than the champion. If they do not, do not build the rest.

**The prior evidence is mixed.** `qd24` already had per-slot weights, slot crossover, an archive and messages, and showed no overall gain. This plan is worth testing only because it changes three specific things: `qd24` dropped the hinges, picked champions without fresh confirmation, and stored archive entries by solo quality.

## What the evidence says

| Observation | Source | Consequence |
| --- | --- | --- |
| Incubation minus `evolve`, 5 seeds: 2024 +3.8 ± 15.2, 2026 +3.0 ± 62.1, DunkTank −20.2 ± 35.4 | incubation reports | More lineages alone are not a demonstrated gain. Seed variation is large. |
| Unusual lineages passed, amplified or attacked, but were 34–89 points behind the fixed 2024 controllers and were retired as "behind" | 2024, DunkTank | They were judged as three clones playing alone, never as one member of a competent team. |
| `qd24` gave slot 2 a permanent amp job in 2 of 3 seeds, with no net gain | `qd24` | Specialisation is reachable, but is not valuable in itself. |
| Silencing messages changed nothing measurable (12 of 12 intervals include zero) | `qd24` | Leave messages out of the first version. |
| Zeroing the hinges cost a DunkTank policy 91.4 ± 7.1 points, without retraining | DunkTank review | Keep the nonlinear policy. |
| The learned tank attack was worth about zero, while the manual, timed, pooled one was worth +20.3 ± 3.4 | DunkTank review | A skill's value depends on timing and partners. Test it in context. |
| Slots are positions in a random draw in DunkTank. In 2024, slot 2 is always the third pick. | reviews | Roles need matching to robots, not to slot numbers. |
| `qd24` alliance decisions used slot 0's weights by accident | 2024 review | Give the alliance its own role. |

**Row grafting is not obviously broken.** I totalled the operator counts in the 15 saved incubation reports. `Graft` was accepted in 54 of 2,227 tries (2.4%), against 818 of 29,592 (2.8%) for all operators. Those counts mix a lineage's own ancestors with outside donors, so they do not say how foreign rows fare. E1 tests that directly.

## Why copying rows can fail

`Policy` picks the candidate with the highest utility. Only differences between actions matter, so two policies can behave the same with very different numbers:

- Adding the same constant to every action changes nothing. Nor does adding the same function of shared inputs such as time.
- Multiplying every utility by a positive number changes almost nothing. It only shifts the effect of the world's fixed tie noise, +0.1 for continuing and −0.5 for avoided jobs.
- Swapping an action's two hinges changes nothing.

A copied row brings the donor's private offset and scale. The action may then win always or never, even if the donor used it well. Averaging weights has the same problem, plus mismatched hinges.

## Alternatives

| Option | Keeps the skill exactly? | Main weakness | Decision |
| --- | --- | --- | --- |
| Copy an action row (current `Graft`) | No | Offset and scale mismatch. Splits skills that span several actions. | Control |
| Copy an aligned row | Approximately | Needs recorded decisions. Fails if the policies differ in more than offset and scale. | Test in E1 |
| Add the donor's change since a common ancestor | Approximately | Needs a known ancestor. Changes can interfere. | Later, once ancestry is recorded |
| Average weights | No | Same mismatches, everywhere at once | Reject |
| **Whole policy on one robot** | Yes, as a policy | Partners and situations may be new to it | **Use** |
| **Whole policy behind a gate** | Yes, while the gate is open | The gate must be learned. Switching may interrupt a job. | **Use** |
| Sum or vote over several policies | No | Mixes scales. Costs one full score per policy. | Reject |
| Distil several skills into one policy | No | Can lose rare behavior. Adds training cost. | Only if size becomes a problem |
| Three unrelated policies, trained jointly | Not protected | Triples the search space. Good habits can be overwritten. | Ablation in E2 |
| Archive by behavior measures | Yes | Needs chosen descriptors. `qd24` kept passing but never made it competitive. | Reject for selection |

## Architecture

### Skills and library

- Identify a skill by the hash of its weights and its schema. The schema covers the game and rules version, action order, feature order and scaling, and context inputs. Refuse any mismatch. **Skills do not transfer between games; only the method does.**
- Admit lineage elites at reviews and on retirement. No one names or labels a skill.
- Keep 16 in the active library and the rest on disk. When full, drop the skill with the lowest measured contribution among those with a near duplicate. Never drop one used by the champion or a trial team.
- Measure similarity as the share of **recorded real decisions** where two policies choose differently. The present `preference_distance` uses random inputs and can mislead.
- Store every contribution with its team, opponents and fixtures. A skill has no context-free score.

### Roles and gates

- A gate is an affine function of context: observations that are the same for every candidate in one decision (time, phase, score, own load).
- It opens above 0 and closes below `-hold`, where `hold >= 0` is learned. This limits rapid switching.
- If several gates are open, the highest wins, with ties broken by order. If none is open, the base scores the decision.
- Gate state belongs to one robot and resets each match.
- When proposing a gate, draw random weights on one or two inputs, then set the bias so it opens on 10%, 25% or 50% of recorded decisions. This avoids gates that never or always open, without choosing a tactic.
- **Exactness rule:** with all gates closed, a team must reproduce its base policy's matches exactly, including random draws.

### Matching roles to robots

At match start, each role scores each robot from its public abilities. Choose the best of the six assignments and keep it for the match. Zero scores give the original slot order, so old policies load unchanged. Changing roles mid-match waits for a later version.

### Training loop

The budget, fixtures, screening and confirmation stay those of `incubate`. One round costs 88 calls.

1. **Solo lineages** develop as now and feed the library.
2. **The assembler** starts as the champion on all roles. Each proposal is one of:

| Proposal | Share |
| --- | ---: |
| Put a library skill on one role | 25% |
| Add, replace or remove a gated skill | 25% |
| Change two roles together | 25% |
| Tune a gate, role matching or a copy of one skill | 25% |

These shares are starting guesses. Fix them before E2.

3. **Learning in context.** Tuned copies are evaluated inside the team, so a specialist is judged by what it adds. Play half the fixtures with the current team and half with the previous one, to discourage dependence on one set of partners.
4. **Trial team.** A two-role change may need practice before it pays. Allow one trial at a time to develop for six rounds (528 calls), then test it on 32 fresh pairs. The value of protection is unproven, so E3 removes this.
5. **Review.** Teams and solo policies compete for the title under the present promotion rule. A solo policy is a team with one skill.

**Contribution** of skill `s` is `margin(team) − margin(team with s replaced by the role's base)` on the same fixtures. For a base skill, replace it with the champion's shared base. For a pair, also measure `both − first − second + neither`. Positive interaction is evidence that they complement each other. These are differences in match margin, not extra rewards.

## API sketch

```rust
pub struct Schema { pub game: String, pub rules: u64, pub actions: Vec<String>,
                    pub features: Vec<String>, pub context: Vec<String>,
                    pub abilities: Vec<String> }

pub enum Actor { Robot(u8), Alliance }           // Robot is 0..3 within its side

pub struct Candidate<'a> { pub action: usize, pub features: &'a [f64] }
pub struct Decision<'a> { pub actor: Actor, pub context: &'a [f64],
                          pub candidates: &'a [Candidate<'a>] }

pub struct Skill { pub id: SkillId, pub schema: SchemaId, pub policy: Policy,
                   pub parents: Vec<SkillId>, pub born_at: usize }   // immutable
pub struct Gate  { pub skill: Arc<Skill>, pub weights: Vec<f64>, pub hold: f64 }
pub struct Role  { pub base: Arc<Skill>, pub gates: Vec<Gate>, pub affinity: Vec<f64> }
pub struct Team  { pub schema: SchemaId, pub robots: [Role; 3], pub alliance: Role }

impl Team {
    pub fn from_policy(schema: &Schema, p: Policy) -> Self;
    pub fn begin(&self, abilities: [&[f64]; 3]) -> TeamState;  // roles, closed gates
    pub fn score(&self, s: &mut TeamState, d: &Decision, out: &mut Vec<f64>);
}

pub struct Outcome { pub margin: f64, pub trace: Option<Trace> }

pub fn evolve_teams<F>(start: Team, seed: u32, config: &TeamConfig, play: F) -> TeamRun
where F: Fn(&Team, &Team, u32, Record) -> Outcome + Sync;
```

- **The game supplies** candidates, features, context, abilities and the actor. It keeps its legal masks, driving, tie noise and continuity bonus. The library never sees action meanings.
- **`Record`** asks for a small random sample of decisions from a match already being paid for. Traces are used only for similarity, gate thresholds and alignment, never as rewards.
- **Context adds no information.** It must repeat values the policy already sees. Check that each is constant across a decision's candidates. In DunkTank, input 19 changes for some actions, so it cannot be used as it stands.
- **`TeamRun`** records every call, proposal, parent, gate opening rate, contribution and rejection.
- `evolve`, `incubate` and saved `Policy` files stay unchanged.

**Aligned row copy (E1 only).** On recorded decisions, fit a positive scale `a` and a context function `c` so that `a × donor + c` best matches the recipient on all *other* actions. Then insert `a × donor row + c`. Scale the hinge gains, not their conditions. A large fitting error marks the pair as incompatible.

## Failure modes

| Risk | Sign | Response |
| --- | --- | --- |
| No useful skills exist to combine | E0 is no better than random changes | Stop. Work on observations, actions or opponents. |
| Lucky picks from many combinations | Screening gains vanish on fresh fixtures | Fresh confirmation, and a control with equal picks |
| Partners overfit each other | Contribution collapses with the previous team | Two partner contexts |
| A frozen skill goes stale | Contribution falls after a team change | Remeasure at reviews. Tune a copy and keep the original. |
| One skill takes over | One gate is open over 95% of the time | Test it as the base, which is simpler |
| Rapid switching or abandoned jobs | Many switches, many starts, few completions | Learned `hold`. Report both counts. |
| Roles follow slot numbers | Performance changes when robot order is permuted | Role matching, plus a permutation test |
| Free riding | Removing a robot's skill changes nothing | Report contributions per role |
| Weak league | Beats its own league, loses to fixed controllers | Report it. This design does not fix it. |
| Slower matches | Fewer matches per second | Report wall time and apply the clock rule below |

**What this cannot fix.** Skills cannot use information or actions the game does not provide. Known cases are the constant pass probability and 0.5 s climb renewal in 2024, and unseen partner loads in DunkTank. Fix those for all arms first, or make no claim about those tactics.

## Experiments

**Common rules**

- Pair arms by training seed and give them identical call budgets. One call is two matches, one per colour. Count recording, contribution tests and failed proposals.
- Use the training seed as the unit of analysis. Report every seed and a paired 95% t interval.
- Keep fixed controllers out of training and selection. Test only the final champion on 200 fresh pairs from a seed range not used in earlier reports.
- **Primary outcome:** mean margin against `manual` in DunkTank, and against `cycle` and `guard` in 2024. Report `relay` separately, because pass stealing dominates its variance.
- Behavior counts are descriptive and never decide a result.
- **Clock rule:** if a team arm is over 10% slower than its control, repeat the deciding comparison at equal wall time before claiming a gain.

Times below are extrapolated from the earlier four-worker runs and exclude any slowdown from teams, compilation and final tests. Start only when training releases the CPU.

### E0. Can existing policies combine? (no training)

Use the five saved incubation runs in DunkTank and in 2024. Within each run, combine the champion `C` with up to five lineage elites, chosen by a fixed rule: latest retired or surviving first.

| Arm | 45 proposals per run |
| --- | --- |
| Combine | An elite on one robot (15), or an elite before or after 25%, 50% or 75% of the match (30) |
| Control | 45 ordinary mutations of `C` |

Each arm screens on 16 pairs (720 calls), replays its best six on 32 (192), then tests one winner against `C` on 200 fresh pairs (400). Opponents come from that run's own policies. The total is 13,120 calls per game, about 3 minutes for DunkTank.

- **Continue** if, in either game, the combined winner's mean gain over `C` is positive and it beats the control winner in at least four of five runs.
- **Otherwise stop**, or run E0 once more on policies from the completed shared-foundation study. That is the only retry.
- This is a screen, not proof: four of five happens by chance 19% of the time per game. It can also miss combinations that need practice together.

### E1. Which crossover works?

Use the same saved parents and donors with the hinged policy. The five arms are row copy, aligned row copy, whole policy on one robot, gated policy, and a **placebo gate** holding a mutated copy of the parent that disagrees with it about as often as the donor does.

Each arm gets 32 children on 8 pairs (256 calls), the best four on 16 more (64), and one winner against its parent on 64 fresh pairs (128). That is 448 calls per arm and run, or 11,200 per game, plus one shared recording set. DunkTank would take about 2.5 minutes.

- **Measure:** the winner's fresh gain, and the share of decisions changed outside the intended action or gate.
- **Reject gating** if it does not beat both row copy and the placebo on average.
- **Prefer aligned rows** if they match gating. They are simpler and run at the original speed.

### E2. Does the full method help?

Four arms in DunkTank and 2024, ten training seeds each, 32,000 calls (64,000 matches) per run:

| | No library | Library and gates |
| --- | --- | --- |
| **One shared policy** | A: `incubate` | B |
| **Separate roles** | C | D: full method |

- `Config::for_budget(32_000)` gives A five lineages with 18 protected rounds. B, C and D use four of those lineages plus one assembler.
- B's assembler applies every change to all robots. C's changes roles directly, without library skills or gates.
- Start all arms from the same policy: zero, or a shared foundation if that study supports one. Charge any foundation cost to every arm.
- Expected training time is 4.3–5.0 hours for DunkTank and 4.8–5.8 hours for 2024.

**Primary test:** D minus A.

- **Supported** if the interval is above zero in at least one game and not wholly below zero in the other. Because two games give two chances, use 97.5% intervals for this decision.
- **Rejected as a default** if neither game meets that. If the interval still includes useful gains, call the result unresolved, not negative.
- `D − B − C + A` tests whether the library and roles help each other. Expect it to be imprecise.

**What ten seeds can detect.** If variation matches the earlier runs, the 95% half-width would be about ±20 points for DunkTank and ±4 against `cycle` alone in 2024. The 97.5% intervals are wider. Smaller gains would be missed.

### E3. Why, and does it transfer?

Run only if E2 supports D. Use fresh training seeds.

1. **Content:** replace library skills with equally different random ones. If D keeps its gain, extra flexibility explains it, not preserved skill.
2. **Preservation:** let updates overwrite skills instead of copying them. If nothing is lost, drop the frozen library.
3. **Protection:** remove the six-round trial. If nothing is lost, drop it.
4. **Complementarity:** in final teams, measure each contribution and pair interaction on fresh fixtures. Claim complementary play only if the interaction interval is above zero across training seeds.
5. **Transfer:** freeze every setting, then run A and D on 2026 with ten seeds. Expected training time is 4.5–6.7 hours. Do not call the method game-independent before this. Earlier variation suggests a half-width near ±36 points, so only a large effect would show.

## Checks before any training

- A saved policy and its one-skill team give identical margins on 100 fixtures.
- Closed gates change no decision or random draw.
- A skill's hash is unchanged after its copy is tuned.
- Schema mismatches are refused.
- Swapping colours reverses the margin, and thread count changes nothing.
- Alliance decisions use the alliance role.
- Every match is counted, including recording and contribution tests.
- In a toy game where two roles pay only together, the pair proposal finds the solution. In a toy game with no such benefit, the method reports none.

## Build order

1. E0, using a small adapter that selects between saved policies by robot or time.
2. If E0 passes, add skills, gates and recording, then run E1.
3. If E1 supports whole-policy crossover, add roles, contributions and the assembler, then run E2.
4. If E2 passes, run E3 and remove every part that does not earn its place.

Leave out messages, mid-match role changes, distillation, behavior labels and cross-game skills. Add one only when a measured failure calls for it.

## Sources

All paths are under `simulation-results/discovery/` unless noted.

- `incubation/{2024,2026,dunk}/RESULTS.md`, `incubation/core/DESIGN.md`, and operator counts in the 15 `incubate` reports
- `qd24/RESULTS.md` and its `alliance.rs`, `qd.rs` and `control.rs`
- `manager-probes/{2024-REVIEW,2026-REVIEW,DUNK-REVIEW,CORRECTION,BRIEF}.md`
- `incubation/dunk/rust`: `discovery.rs`, `incubation.rs`, and the trial's `control.rs` and `world.rs`
- [Shared foundation plan](../../../docs/archive/SHARED-FOUNDATION.md), since archived. Its live study was not opened.

The 2024 review found that `qd24` seed 11 had the same 96,000-match budget as its baseline, not 1.5 times as `qd24/RESULTS.md` states. This plan relies on the review for that point.
