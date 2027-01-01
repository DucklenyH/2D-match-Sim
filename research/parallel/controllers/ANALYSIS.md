# Why Handwritten Controllers Beat Trained Ones (2024, 2026, DunkTank)

**Date:** 2026-12-30  
**Scope:** Completed reports and targeted code under `simulation-results/discovery/{2024,2026,dunk,manager-probes,incubation}` only. No live `foundation` directory, tests, builds, git, web, or delegation were used.  
**Core finding:** Across all three games, outcome-only evolution learned large gains over an untrained zero founder (**+78 to +510 pts**) and discovered key game mechanics (AUTO cycles, amp delivery in some 2024 seeds, inactive-window passing and stockpiling in 2026, own-tank endgame hoarding and enemy-tank attacks in DunkTank). Yet **zero trained policies across any seed, budget, or trainer (`evolve`, `qd24`, `incubate`) beat the handwritten controller**: best gaps sit at **−22.5 to −34.9 pts (2024)**, **−34.0 pts (2026)**, and **−64.9 pts (DunkTank)**. The gap is not a single failure mode. It is the product of four distinct layers—**observation advantages**, **setup/representation constraints**, **execution errors**, and **search/selection limits**—whose relative weights differ sharply by game.

---

## 1. Cross-Game Scoreboard

Match counts use `evolve`'s exact per-generation cost (`population * pairs + 2 * 2 * pairs` paired calls × 2 colour-swapped matches; see `discovery.rs:133-168`).

| Game | Run / Arm | Trainer | Budget (calls / matches) | Seeds | Test panel (pairs) | vs Handwritten (primary) | vs `zero` | Notes |
| --- | --- | --- | ---: | --- | --- | ---: | ---: | --- |
| **2024** | Run A | `evolve` 200×16×12 | 48,000 / **96,000** | 11 | `7000001` (200p) | **−24.3 ± 1.0** vs `cycle` (0/200) | +83.6 ± 1.4 | 35 accepted; flat after gen 70 |
| **2024** | Run B | `evolve` 200×16×8 | 32,000 / **64,000** | 22 | `7000001` (200p) | −27.9 ± 0.9 vs `cycle` (0/200) | +85.0 ± 1.4 | 39 accepted; no amp |
| **2024** | `qd24` orig / new | `evolve` vs 4-island QD | 32k–48k / 64k–96k | 11, 22, 33 | `42000001` (200p) | −22.5/−28.0/−25.8 vs −25.1/−27.2/−26.2 | +82.8 to +86.4 | Direct duels: −0.3 to −1.2 |
| **2024** | `incubation/2024` | `evolve` / `incubate` 100×16×8 | 16,000 / **32,000** | 11–55 | `3e9` (200p) | −33.0 ± 2.8 / −30.1 ± 5.8 vs `cycle` | +79.9 / +78.2 | Paired primary diff: +3.8 ± 15.2 |
| **2026** | Run 101 | `evolve` 200×16×8 | 32,000 / **64,000** | 101 | `900001` (200p) | **−34.0 ± 5.3** vs `manual` (149/400) | +510.4 ± 6.1 | 36 accepted; +96.8 ± 5.0 vs `carry` |
| **2026** | Run 102 | `evolve` 100×16×8 | 16,000 / **32,000** | 102 | `heldout-102` (100p) | −180.5 ± 8.2 vs `manual` (7/200) | +279 ± 6 | Marked 138 s dark; no passing |
| **2026** | `incubation/2026` | `evolve` / `incubate` 100×16×8 | 16,000 / **32,000** | 11–55 | 200p fresh | −167.4 ± 56.0 / −165.5 ± 78.6 vs `manual` | +355.3 / +371.9 | Paired primary diff: +3.0 ± 62.1 |
| **DunkTank** | `run101` | `evolve` 200×24×12 | 67,200 / **134,400** | 101 | `900000` (120p) | −102.4 ± 4.0 vs `manual` (0/120) | +234.3 ± 3.5 | Hoops + throws; 2 endgame tank pts |
| **DunkTank** | `run202` | `evolve` 100×24×12 | 33,600 / **67,200** | 202 | `900000` (120p) | −86.4 ± 3.9 vs `manual` (0/120) | — | Predecessor of `run202b` |
| **DunkTank** | `run202b` | `evolve` +110×24×12 | 70,560 / **141,120*** | 202→303 | `900000` (120p) | **−64.9 ± 5.4** vs `manual` (1/120) | +208.4 ± 4.8 | *Continues `run202`; 20 accepted |
| **DunkTank** | `incubation/dunk` | `evolve` / `incubate` 100×16×8 | 16,000 / **32,000** | 11–55 | 2³¹+ (200p) | −119.6 / −139.8 vs `manual` | +205.7 / +202.8 | Paired diff: −20.2 [−55.6, +15.2] |

Sources: [2024.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/2024.md), [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md), [REPORT-2026.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/REPORT-2026.md), [2026-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2026-REVIEW.md), [DUNK.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/DUNK.md), [DUNK-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/DUNK-REVIEW.md), [incubation/2024/RESULTS.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/2024/RESULTS.md), [incubation/2026/RESULTS.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/2026/RESULTS.md), [incubation/dunk/RESULTS.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/dunk/RESULTS.md).

**Caveat on comparability:** `incubation/*` used 32k matches (half of 2024 B / 2026 Run 101, and less than a quarter of DunkTank `run202b`), and `2024` / `qd24` / `incubation/2024` used different test seed panels. Only paired rows within the same experiment isolate trainer effects cleanly. Also, `2024` `qd24` seed 11 actually matched Run A's 96k budget (not 64k as reported in `qd24/RESULTS.md`, per [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L27)).

---

## 2. Where the Points Actually Go (Decomposition)

| Game (best learned vs handwritten) | Phase / Category Deltas (learned − handwritten, pts/match) | Dominant Deficit |
| --- | --- | --- |
| **2024** (`run-a` 112.4 vs `cycle` 137.0; 50p, [profile-a.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/profile-a.json), [profile-cycle.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/profile-cycle.json)) | AUTO speaker −7.1, auto amp +0.2, TELEOP amp +0.7, unamped speaker +13.8, **amplified −22.5**, **stage −10.2** (onstage −6.3, spotlit −1.7, harmony −1.4, trap −0.7, park −0.2), fouls +0.5 | **Amp coordination** (1.64 vs 2.69 amped/window) and **endgame stage** (−10.2; note Run A loses −21.4 even vs `cycle` without endgame, [diagnostic-3.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/diagnostic-3.json)) |
| **2026** (`run-101` 737.4 vs `manual` 771.4; 200p, [vs-manual.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/results/heldout-101/vs-manual.json)) | AUTO fuel −15.1, transition +11.6, **shifts −59.5**, endgame fuel +76.0, tower −47.0 | **Shifts** (−59.5). Skipping climb is *not* the defect: adding `manual`'s climb to Run 101 loses **−11.1 ± 2.7** (100p, [2026-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2026-REVIEW.md#L30)) |
| **DunkTank** (`run202b` 249 vs `manual` 314; 120p, [evaluate.txt](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/results/evaluate.txt)) | AUTO hoops −13, AUTO tank +20, exits 0, **TELEOP hoops −44**, ENDGAME tank +7, **full stacks −32**, fouls −3 | **TELEOP hoop throughput** (−44) and **post-clear stack recovery** (−32; 2 vs 34 stack pts) |

---

## 3. Separating the Four Causes

### A. Observation Advantages (Information Asymmetry)

Even though comments claim handwritten controllers "use the same candidates and physics," **code inspection reveals direct state access in all three games that the learned `Policy` never receives in `x[]`**.

| Game | What Handwritten Directly Reads (Not in Learned `x[]`) | Exact Code Evidence | Operational Impact |
| --- | --- | --- | --- |
| **2024** | Exact partner-action/target match `others(act, target)` (vs spatial `p.dist < 0.8` in `x[10]`); exact team `amp_robot` ranking (fastest amp robot among capable teammates); exact `helper` ranking (`range + speed` across trio); exact teammate `note.is_some() && own.x < WING` count for `HOLD`; `w.amplified(side, t + c.time)` arrival check (vs continuous `x[9]`); exact `me.s.trap`, `me.s.climb.0`, `w.travel(i, c.p)` | [control.rs:51-116](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/control.rs#L51-L116) vs `cand()` [world.rs:288-347](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L288-L347) | `HOLD` can count *actually armed robots inside own wing*; `Policy` only sees `held` (all partners holding, anywhere) and `wing` (loose floor notes in wing). `PASS` also hardcodes `prob = 1.0` ([world.rs:394](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L394)), blinding the policy to scatter/distance risk. |
| **2026** | Exact `hw.hit` shooting accuracy (learned `x[9]` only encodes shoot *rate* `hw.shoot`); exact `hw.turret` flag (`0.93` vs `0.75` `SWEEP_SCORE` multiplier); exact `hw.hopper` for threshold ratios (`load < 0.5 * hw.hopper`); a **second future** `w.window(side, t + travel + work + home, t + total)` call for `COLLECT` (learned `x[13]` only queries the *collecting* window, not post-return scoring); exact `rel(side, p).x > BACK` / `change > travel + 3.` gates; `hw.climb_ok < 0.95` safety buffer | [decide.rs:254-309](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/rust/trial/src/decide.rs#L254-L309) vs `view()`/`put()` [decide.rs:41-88](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/rust/trial/src/decide.rs#L41-L88) | Smaller gap than DunkTank, *except* for `COLLECT` timing (knowing whether the hub will still be lit **after returning home** vs while picking up) and turret/accuracy awareness. Note `hw.climb_time` is only summarized as max level `x[10]`, not remaining climb seconds. |
| **DunkTank** | **Exact pooled team electrolyte load** `sum(bots[j].elec)` + `g.tank[1 - side] >= 100` (`can` attack check); **exact stack counts** `g.stack(side)` per hoop and `g.stacks[1 - side]` (learned `x[8]`/`x[9]` only give normalized totals `/12`); **exact teammate count with `elec >= 40`** (`hoarders`); **exact `elec == 50` preload count**; **exact enemy safe-zone check** `safe(1 - side, c.p)` and box distance `> 3.2`; **exact `THROW` partner-open check**; **exact `reserve` / tank distance** for `FLOOR_ELEC` and `FLOOR_BALL` round-trip ETA | [control.rs:254-374](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/rust/trial/src/control.rs#L254-L374) vs `common()`/`add()` [control.rs:25-109](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/rust/trial/src/control.rs#L25-L109) | **Severe, structural blindness.** One hopper caps at 90 (`ROSTER` max), so an empty tank needs ≥2 robots to clear. `x[10]` (`threshold`) checks *only this robot's load* (`n + qty >= 100`). Learned policies **cannot observe partner electrolyte loads or whether the alliance can actually trigger a clear**. |

**Quantified takeaway on observations:** Bias-only ablations prove learned policies rely heavily on the observations they *do* have:
- **2024 Run A:** −86.8 vs `cycle` (loss of **−62.2 pts** from −24.6; largest groups: success chance −43.3, loose notes −36.9, place −31.5; [2024.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/2024.md#L152)).
- **2026 Run 101:** **−337.5 ± 10.9** vs full policy against `manual` ([2026-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2026-REVIEW.md#L35)).
- **DunkTank `run202b`:** **−148.2 ± 4.0** vs full policy ([evaluate.txt](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/results/evaluate.txt)).

So the learned policies are *not* failing to use observations—they are missing specific **team-state, future-window, and hardware-quality features** that the handwritten controllers read directly.

---

### B. Setup Constraints (Policy Architecture, Action/Rule Coupling, League)

These are hardwired properties of the experiment design rather than optimizer mistakes:

1. **Compact shared policy shape vs handwritten nonlinear formulas.**  
   All three `evolve` runners use the exact same `Policy` architecture (`discovery.rs:11-56`): one affine utility plus **two ReLU hinges per action**:
   - 2024: 16 actions × 22 features → **1,136 weights** (shared across all 3 robots + human).
   - 2026: 13 actions × 20 features → **845 weights** (shared across all 3 robots + human, using middle robot `i = side*3 + 1` as human proxy in [decide.rs:197-205](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/rust/trial/src/decide.rs#L197-L205)).
   - DunkTank: 21 actions × 23 features → **1,554 weights** (shared across all 3 robots + human + button).  
   By contrast, every handwritten controller computes exact **multiplicative interactions, ratios (`pts / time`), and hard phase/geometry gates** (e.g., `c.win * load * hw.hit / (c.travel + c.work + ...) * crowd * keep` in 2026 [decide.rs:278-295](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/rust/trial/src/decide.rs#L278-L295)). Zeroing just the two hinges in DunkTank `run202b` drops it **−91.4 ± 7.1 pts** against `manual` (−156.4 ± 5.4; [DUNK-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/DUNK-REVIEW.md#L56)), proving the model is *already* heavily capacity-bound on those two hinges.

2. **No explicit role division or communication in the baseline learner.**  
   All three robots share identical weights. Specialization can emerge only from hardware features (`range`, `amp`, `hopper`, `shoot`) and partner-count features (`same_job`, `same_target`). When `qd24` added per-slot weights on 2024, specialization *did* emerge (slot 2 became dedicated `source → amp` in seeds 11 & 33: 7.83 and 7.35 amp notes/match vs 0–0.12 for slots 0–1), yet margins barely moved (−0.3 to −1.2) because `humans()` routed `BUTTON`/`HOLD` exclusively through `base % 3 == 0` (**slot 0**'s weights; [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L29)), decoupling the button from the amp robot.

3. **Game-specific action and rule coupling traps.**
   - **2024 `PASS` has no hand-off:** [world.rs:682-693](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L682-L693) drops passes as `Note::Floor` with 6% per-axis scatter. Even handwritten `relay` loses **−18.7 ± 2.1** to `cycle` (0/60, [diagnostic-3.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/diagnostic-3.json)), and `qd24`'s best passing cell (`302`, 16.68 partner pickups) lost **−76.8 ± 2.1** with 12.78 stolen ([2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L64)). Passing wasn't missed only by search—in this engine it is net-negative unless tightly coordinated.
   - **2024 `CLIMB`/`TRAP` renewal trap:** Staying hung requires re-winning `CLIMB` every 0.5 s; any other winning action drops the robot for `down = 2.0 s`, forfeiting onstage/harmony/spotlight ([world.rs:514-518](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L514-L518)). In `incubation/2024`, `incubate-44` scored 9.6 `TRAP` pts (3.49 ok) and **0.0 onstage pts** simply because `TRAP` bias (+0.60) beat `CLIMB` bias (−0.21).
   - **2024 `AMP` + `BUTTON`/`HOLD` split:** `BUTTON`/`HOLD` only runs when `bank == 2` ([world.rs:542-558](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L542-L558)); `HOLD` is never logged in `Stats` (instrumentation bug; [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L28)).
   - **DunkTank `OWN_TANK` / `ENEMY_TANK` multi-robot constraint:** Partial dumps to an enemy tank do not score and do not prevent opponents from clearing or scoring; there is no "wait for partner" commitment primitive.
   - **Low contact physics:** Opponent contact averages only **0.26 s (2024)**, **0.66 s (2026 Run 101)**, and **0.7 s (DunkTank `run202b`)** per match, suppressing defensive tactics across all games. (Exception: 2026 Run 102 forced `18.3 s` of contact by marking.)

4. **Pure self-play ceiling (no external pressure).**  
   All trainers draw opponents strictly from their own history (`50%` latest incumbent, `25%` random ancestor, `25%` founder `zero`; [discovery.rs:95-107](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/sim-core/src/discovery.rs#L95-L107)). A policy never faces amp-timed `cycle`, `sweep_score`-heavy `manual`, or a timed T−35 enemy-tank clear during training. Notably, DunkTank `run202b` lost **25.9 ± 5.8** vs `run101` against `zero`, yet **beat `run101` directly by +27.5 ± 5.0** (99/120) and closed the gap to `manual` by **+37.5 pts** (−102.4 → −64.9; [DUNK-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/DUNK-REVIEW.md#L64)). Training signal is strictly relative to the evolving league.

---

### C. Execution Gaps (Observed Behaviour in Matches)

Even when a trained policy **discovers the exact right strategic concept**, its execution trails the handwritten controller in concrete, measurable ways:

1. **2024: Discovered amp, failed to synchronize windows.**  
   Run A chose `amp` 19.8 times/match (completing 8.6, 7.87 ok) and triggered **2.68 windows/match**—nearly matching `cycle`'s 3.30. Yet Run A scored only **1.64 amplified notes/window** vs `cycle`'s **2.69** (4.39 vs 8.89 amplified notes total; [profile-a.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/profile-a.json), [profile-cycle.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/profile-cycle.json)). Run A also stalled **4.63 robot-s/match** vs `cycle`'s **1.19** (queuing at one subwoofer spot when two were free; [2024.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/2024.md#L145)). Run B never learned amp at all, trailing `cycle` stripped of amp & endgame by only **−4.9 ± 1.6** ([diagnostic-2.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/results/diagnostic-2.json)).

2. **2026: Discovered inactive passing, under-loaded every cycle and skipped `sweep_score`.**  
   Corrected event-log recount ([CORRECTION.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/CORRECTION.md), 100p, per inactive-then-active window):
   - Collect-then-pass **sequences per robot** are statistically **identical**: **2.89 ± 0.10** (Run 101) vs **2.85 ± 0.08** (`manual`) at 1 s pause (**1.92** vs **1.94** at 2 s pause). Repeat returns home are rare for both (20% vs 16% of windows).
   - **Yet Run 101 passes 36% less fuel:** **132.3 ± 4.0** vs **206.8 ± 4.6** passes while dark (same-tick transfers: **42.7 ± 2.2** [32%] vs **104.6 ± 5.1** [51%]).
   - Resulting floor stock from passing: **103.8 ± 4.4** vs **154.4 ± 3.1**; direct first-shot points in the next 25 s: **61.4 ± 2.7** vs **98.0 ± 2.5** (a **−36.6 pt/window** gap, ~**−73/match**, closely mirroring the **−59.5** shift deficit).
   - **Why fewer balls per sequence?** Run 101 spends **0.0 s** in `sweep_score` vs **`108.2 s`** for `manual`, splitting work into discrete `collect` (**183.8 s**, 51.7 dark) and `score` (**223.7 s**, 27.7 dark) vs `manual`'s `collect` (**89.6 s**, 9.1 dark) and `score` (**126.8 s**, 10.4 dark; [vs-manual.json](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/results/heldout-101/vs-manual.json)). Learned also leaves **88** fuel stuck in hoppers at reopening vs **69** (`manual`; [2026-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2026-REVIEW.md#L56)), scoring 60% of its floor stock vs 68%.  
   *(Methodological note: the original `conversions.jsonl` missed same-tick LIFO `gather → fire` transfers in [world.rs:924-927](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/rust/trial/src/world.rs#L924-L927), understating both policies and the gap between them.)*

3. **DunkTank: Discovered enemy-tank attack, executed it with severe churn and zero recovery.**  
   Compare `run202b` vs `manual` ([DUNK-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/DUNK-REVIEW.md#L25-L38), [evaluate.txt](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/results/evaluate.txt)):
   - **Value of the attack itself:** In `manual` mirror play, timed attack earns **+20.3 ± 3.4** (55/60 wins; [sensitivity.txt](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/dunk/results/sensitivity.txt)). Removing `manual`'s attack improves `run202b` by **+38.1 ± 4.7** (−64.9 → −26.9). Removing `run202b`'s attack barely changes anything: **−2.8 ± 5.2** vs `manual` (self-play ablation: **−3.1 ± 4.4**).
   - **Timing & impact:** `manual` clears at median **104.6 s** (102–110), removing **11.5** balls; `run202b` clears at median **98.5 s** (80–112), removing **7.5** balls, and fails to clear at all in **12/40** traced matches.
   - **Churn & ball-holding interference:** `run202b` starts `enemy_tank` **24.9 times/match** for only **2.2 completions**. From 75–90 s, ≥1 robot is attacking 67% of the time while the team holds ~191 electrolytes; **88%** of sampled attackers carried a basketball (delaying dunks, driving the **−44** TELEOP hoop gap).
   - **No post-clear recovery:** After `manual`'s clear (~30 s remaining), `run202b` finishes with **2 stack pts** vs **55** when `manual` does not attack (and **34** for `manual` against `run202b`).

---

### D. Search & Optimization Limits

Why didn't evolution find those missing habits or fix the bad execution?

1. **Fitness valleys for joint/coordinated habits.**  
   Single-row and small global perturbations (`discovery.rs:64-92`) punish partial coordination:
   - In **2024**, an amp note (1 pt) loses to a speaker note (2 pts) unless `AMP_` + `BUTTON`/`HOLD` + armed teammates align. `incubation/2024` *did* discover passing/amp/climb lineages—e.g. `55/5` (27.6 amp notes, 7.5 windows, **0.26 amped/window**, −79.9), `11/2` (1.19 teammate passes, −70.5), `33/6` (1.05 passes, −88.6), `33/3` (17.2 climbs, −95.3)—**and retired every single one as `Behind`** ([2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L76)).
   - In **DunkTank** `incubation/dunk`, elites discovered dedicated enemy-tank attacks (`11/1`, `22/6`, `44/2`, `55/4`: 15–34% attack time, 0.10–0.70 forced clears) and lost −201 to −242 vs `manual` ([incubation/dunk/eval/summary.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/dunk/eval/summary.md#L126-L157)). None merged attack with a strong base.

2. **Extreme training-seed sensitivity & early basin lock-in.**  
   `evolve` tracks **one incumbent** with low acceptance rates (**17.5–19.5%** in 2024 A/B and 2026 Run 101; **18.2%** in DunkTank `run202b`):
   - **2026 at equal gen 100 (32k matches):** Run 101 hit **−40.0 ± 8.1** (inactive passing), while Run 102 locked into marking (**138.3 s dark**) at **−180.5 ± 8.2**—a **140.5 pt swing from seed alone** ([REPORT-2026.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2026/REPORT-2026.md#L14-L16)).
   - **2026 `incubation`:** `evolve` ranged from **−125.9 to −237.7** vs `manual` across 5 seeds; `incubate` ranged from **−90.5 to −233.8**. Interestingly, 3/5 `incubate` champions reopened with >50 passed stock vs 0/5 `evolve` (+56 ± 88 fuel, unresolved), yet the *strongest* champion (`incubate-11`, −78 in probe / −90.5 held-out) barely passed (15 dark passes, 0.7 stock; [incubation/2026/RESULTS.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/2026/RESULTS.md#L27-L41)). Passing alone doesn't overcome weak cycling.
   - **DunkTank:** `run101` converged to hoops + throws (2 endgame tank pts); `run202` converged to tank play. `run202b` was explicitly continued from the better seed.

3. **Under-budgeting vs diminishing returns.**  
   - **2024:** Moving the *exact same seeds* (11, 22, 33) from 32k (`incubation/2024`) to 64k–96k (`2024`/`qd24`) gained **+8.1 to +9.3 pts vs `cycle`** (note: different test panels; [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L87-L91)). Yet Run A plateaued from **gen 70 to 200** (−24.9 → −24.8), and Run B plateaued on amp/endgame.
   - **2026:** Run 101 gained only ~6 pts from gen 100 to 200 (−40.0 → −34.0, overlapping CIs) and never once picked `sweep_score`.
   - **DunkTank:** Continuing `run202` for 110 more gens (`run202b`) gained **+21.5 ± 6.9** vs `manual`, with only 20 accepted (last at gen 104).
   - **Why `incubate` didn't beat `evolve` at 32k:** With 4 lineages sharing 16,000 calls, 65–66% went to screening and 24–25% to confirmation, leaving each lineage only **47–50 rounds** (vs 100 for `evolve`), and in `incubation/2024` **0/14 `Fresh` lineages** ever promoted ([incubation/2024/RESULTS.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/incubation/2024/RESULTS.md#L64-L81)).

4. **Noisy selection and metric artifacts.**  
   - Confirmation (`mean > 1.0 * SE` on `2 * pairs` fresh matches in `discovery.rs:163-166`) passes false positives ~16% of the time under null, and in `qd24` dropping fresh confirmation made selection even noisier (~11 pt SE on 8 pairs in DunkTank; [DUNK-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/DUNK-REVIEW.md#L57)).
   - In `incubation/2024`, two *retired* lineages profiled slightly better vs `cycle` than their own champions (`44/2`: −16.7 vs −18.6; `55/2`: −26.0 vs −28.4; [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L78)).
   - In `2024`, pass-stealing against `relay` created a **34.85 pt swing** between `old33` (+6.1) and `team33` (−28.7), blowing up `incubation/2024`'s `relay` CI to **±38.8 pts**!

---

## 4. Attribution Matrix (Relative Importance by Game)

| Factor | 2024 (gap −24.3) | 2026 (gap −34.0) | DunkTank (gap −64.9) |
| --- | --- | --- | --- |
| **Observation advantage** | **Moderate** (`HOLD` wing-armed count, exact `amp_robot`/`helper`, `PASS prob=1.0`) | **Low–Moderate** (`hw.hit`, `hw.turret`, post-return `COLLECT` window) | **High** (no pooled team load, no per-hoop stack counts, no `hoarders` count) |
| **Setup / representation** | **High** (shared weights, decoupled `BUTTON`/`HOLD`, fragile `CLIMB` renewal, no `PASS` hand-off) | **Moderate** (shared weights, 2-hinge limit for `collect`/`score` vs `sweep_score`) | **High** (2-hinge loss = −91.4 pts, shared weights, no commit-to-clear primitive) |
| **Execution quality** | **High** (1.64 vs 2.69 amped/window; queuing 4.6 vs 1.2 s) | **High** (0 vs 108 s `sweep_score`; 36% smaller loads per pass sequence) | **Very High** (24.9 starts / 2.2 clears, 88% attackers hold ball, 2 vs 34 stack pts) |
| **Search / league** | **High** (amp & climb fitness valleys; self-play blind spot; 0/14 Fresh promoted) | **Very High** (140 pt seed variance; Run 101 vs 102; plateau by gen 100) | **High** (no attack+base merger; 32k `incubate` too short; league lacks timed attack) |

**Common thread across all three games:**  
When handwritten beats trained, **it is rarely because evolution misses the *idea* of the winning strategy**. In 2024 Run A it found `amp`; in 2026 Run 101 it found dark-window passing and repeated 2.89 sequences/robot; in DunkTank `run202b` it found endgame hoarding and enemy-tank attacks. It loses because **(1) the shared 2-hinge policy lacks key team-state/future-window observations and exact ratio/gate algebra, (2) self-play never punishes sloppy timing or weak defence, and (3) noisy single-incumbent/short-lineage search stops in the first workable basin before synchronizing execution.**

*(Important external-validity caveat noted in all three reports: absolute scores in 2026—737–771 pts vs 270–540 predicted—and near-zero contact times across all games mean these gaps measure **relative controller performance inside simplified simulators**, not real-world FRC optimality.)*

---

## 5. Prioritized Counterfactual Tests

To turn these correlations into causal decompositions, run these **controlled, equal-budget** experiments (≥5 training seeds each, fresh held-out seeds ≥2³¹, fixed handwritten controllers *never* inside training unless explicitly testing curriculum):

### Test 1 — Isolate Observation Blindness (Highest signal in DunkTank, clean in 2024 & 2026)
- **DunkTank:** Add exactly three features to `common()`/`add()`—(a) pooled team `elec / 100`, (b) enemy tank + pooled team `>= 100` flag, (c) per-hoop stack fill indicators—and retrain at matched budget vs baseline. Compare attack starts/completions, ball-holding attackers, clear time (target ~104 s), and post-clear recovery.
- **2024:** Replace `PASS prob = 1.0` with distance/scatter recovery estimate, add `armed_in_wing` (matching `manual`'s `HOLD` input), and fix `world.rs` to log `HOLD` choices.
- **2026:** Add `hw.hit`, `hw.turret`, and the post-return `COLLECT` window feature (`w.window(t + travel + work + home, ...)`).
- **Readout:** If gap shrinks substantially without changing trainer or policy shape, **observation asymmetry** caused that share.

### Test 2 — Isolate Policy Capacity & Representation (Hinges vs Richer Model vs Exact Gates)
- **All 3 games:** At fixed features and budget, compare (a) linear-only (`0` hinges), (b) current `2` hinges, (c) `8` hinges or small 1-layer MLP / bilinear product features (`hub_lit * location`, `qty / (travel + work + 0.5)`).
- **2026 quick zero-retrain probe:** Force `SWEEP_SCORE` over `COLLECT`/`SCORE` when lit on Run 101 (matching `manual`'s rule) and measure how much of the **−59.5** shift deficit vanishes immediately. Similarly test `manual` *without* climbing to resolve whether climbing actually helps `manual` at 770-pt fuel rates.
- **Readout:** Separates "optimizer couldn't find `sweep_score`" from "2 hinges can't cleanly separate lit `sweep_score` vs dark `sweep_pass`."

### Test 3 — Isolate Execution Bugs vs Strategy Discovery (2024 Climb, 2026 Loads, DunkTank Recovery)
- **2024:** Fix `CLIMB`/`TRAP` renewal so staying onstage does not drop on a single 0.5 s tie, and route `BUTTON`/`HOLD` independently of robot slot 0 (if testing per-slot weights). Measure amp window efficiency (`amped/window`, target 2.69) and onstage pts.
- **2026:** Compare Run 101's exact load-per-sequence distribution against `manual`, and run a diagnostic forcing `COLLECT` minimum fill / `SWEEP_PASS` threshold before transitioning home.
- **DunkTank:** Evaluate **pure post-clear recovery** by freezing a policy against a scripted T−35 clear (evaluation diagnostic only, separate from training), and log pooled load at attack start + stack balls rebuilt.

### Test 4 — Isolate Search & Valley Crossing (Foundation Warm-Start, Coordinated Mutation, Duration)
- **Protocol:** Keep `evolve` baseline at **≥64k–96k matches** (32k in `incubation/*` left lineages at 47–50 rounds and lost +8–9 pts on 2024 alone). Test the shared-foundation design (1 elite + coordinated multi-row mutations + 1 fresh escape hatch) against plain `evolve` and against multi-start `evolve` (best of N independent seeds on *dev* seeds, to control for seed luck!).
- **Key control:** Include a **coordinated-mutation** arm (2024: mutate `AMP_` + `BUTTON`/`HOLD` together; 2026: mutate `SWEEP_SCORE` + `COLLECT` opposite; DunkTank: mutate `ENEMY_TANK` + `OWN_TANK`/`LOW-HIGH`).
- **Evaluation fix:** Never pool `relay` into a single unweighted primary metric in 2024 (report `cycle`, `guard`, and `relay` + pass-stealing separately). Always retain fresh paired confirmation before champion promotion (`mean > 1.28 * SE` or better).

### Test 5 — Isolate Self-Play Blind Spot vs Optimizer Limit (Curriculum Diagnostic)
- **All 3 games:** Train one explicitly **labelled non-blind** diagnostic arm where 10–25% of training fixtures face the handwritten opponent (or a fixed strong past champion, never the held-out test seed panel).
- **Readout:** If a policy trained *with* external pressure still trails by −20 to −60 pts, the bottleneck is **observation/representation/execution**, not the self-play league. If it matches or beats the handwritten controller, **self-play ceiling** was the primary blocker.

### Test 6 — Isolate Physics Realism Before Making Real-Robot Decisions
- Before translating sim gaps into robot build choices, run the highest-leverage field tests already identified across the reports:
  - **2024:** Pass recovery / scatter (`TRIAL_SCATTER=0.3` moved `relay` from −18.7 to −11.7 vs `cycle`) and human feed interval.
  - **2026:** Sustained intake rate (halving intake cut scores to ~610–635 and shrank Run 101's gap to −23.9 ± 7), pass roll distance, and climb time (decides L3 climb vs shooting to buzzer).
  - **DunkTank:** Hopper capacity (`cap=0.7` worsened `run202b` to −104.3 ± 5.0), drain rate/jamming, and referee legality of enemy-tank dumping (rule question 3).

---

## 6. Key Data & Code Discrepancies Noted During Audit

1. **`qd24` seed 11 budget:** `qd24/RESULTS.md` understated `old11.json` as 64k matches; SHA-256 matches `2024/results/run-a.json` (**96k matches**, equal to `qd11`; [2024-REVIEW.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/2024-REVIEW.md#L27)).
2. **2024 `HOLD` counter unlogged:** `humans()` in [world.rs:538-561](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/2024/rust/trial/src/world.rs#L538-L561) never increments `stats.chosen[side][HOLD]`; judge holding via `amplified / windows` instead.
3. **2026 `conversions.jsonl` superseded:** Missed 51% (manual) and 32% (learned) of dark passes due to same-tick LIFO transfers and conflated misses with passes; always use [CORRECTION.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/discovery/manager-probes/CORRECTION.md).
4. **2026 `DESIGN-2026.md` policy description:** Calls the policy linear, but `discovery.rs:11-56` uses **two hinges per action**.
5. **DunkTank `run202b` vs `run101`:** `run202b` is a *continuation* of `run202` (`run202[-1] == run202b[0]`, total ~141k matches), not an independent seed, and `BRIEF.md` notes its quoted dev-seed progression (+265 → +215) has no saved output.
6. **Non-matching confidence interval note in 2026:** `BRIEF.md` quotes `+510.4 ± 6.2` vs `zero` while `2026-REVIEW.md` quotes `+510.4 ± 6.1` (rounding difference).
