# 2025 (REEFSCAPE) Blind Simulator Run — Record

> [!CAUTION]
> **Contains facts about real 2025 matches.** Agents doing a blind 2025 run must not read this file. Every statement about real play comes only from [2025-blind-run-notes.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/2025-blind-run-notes.md) and is labelled **Real 2025 play**.

This file records the blind 2025 REEFSCAPE run (`blind3-2025`, 200 generations, branch `blind3/reefscape-2025`, final commit `182a70f`). "Blind" means the builder agents used only the game manual, pre-kickoff evidence, and earlier-season binders—never real 2025 match results.

**Primary sources**
- Code and notes: worktree `blind3/reefscape-2025` at commit `182a70f` ([REEFSCAPE-BLIND.md](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/REEFSCAPE-BLIND.md), [GAME-SETUP.md](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/GAME-SETUP.md), [reefscape.js](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/reefscape.js), [reefscape-robots.js](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/reefscape-robots.js), [reefscape-alliance.js](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/reefscape-alliance.js), [reefscape-policy.js](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/reefscape-policy.js), [reefscape-training.js](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/reefscape-training.js), `git log --date=iso`).
- Training record: [strategy-training-2025.json](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/simulation-results/blind3-2025/strategy-training-2025.json) (run ID `74172a56-7796-41bc-846b-02b6f2c3f790`), champion snapshot [140.json](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/simulation-results/blind3-2025/strategy-replays/74172a56-7796-41bc-846b-02b6f2c3f790/140.json), and [exit.log](file:///C:/Users/consp/.t3/worktrees/2D-match-Sim/t3-17c96687-46d09595fe6815b8/simulation-results/blind3-2025/exit.log).
- Post-run observations and test: [2025-blind-run-notes.md](file:///C:/Users/consp/Projects/2D-match-Sim/simulation-results/realism/2025-blind-run-notes.md), plus manager notes supplied with this write-up.

---

## 1. Summary

- **What was done.** Built a 2D FRC REEFSCAPE simulator from the 2025 manual, fixed an early rotated-field / ALGAE-height error, added route planning around parked robots, `traffic.js` steering, and live whole-alliance plans, then ran 200 generations of evolution (`blind3-2025`, `220,704` total matches).
- **Headline result.** The generation 140 Hall champion beat the built-in robots (same hardware, colours swapped) by **`+5.2 ± 1.7` points** on 162 unseen seeds (`300.9` vs `295.7`; `192` wins, `127` losses, `5` ties; `REEFSCAPE-BLIND.md`). In 25 champion-vs-champion matches, alliances averaged **`296` points** with L2–L4 nearly full and **`0.1%` partner contact** (contact measured at gen 106).
- **Biggest mistake (found after the run).** Human player NET accuracy was set to **`65%`** (`reefAssumptions.human = .65`). **Real 2025 play:** human players hit **~90% in general and 95–100% at Einstein**. That single number flipped the ALGAE game from NET to PROCESSOR, created rebound loops (`6 + 4 = 10` points from one ALGAE), and added ~**29 points** per alliance.
- **Second observation (found after the run).** The simulated AUTO is a little weak: the two main robots score ~3 pieces each. **Real 2025 play:** 4–5 at Einstein, but the overall idea (weakest robot scores preload and stays clear) looked right to the user.

---

## 2. Setup

### Rules, field, and sources
- **Evidence cutoff:** January 4, 2025. Rules came from an April 2025 hosted copy of `2025GameManual.pdf` (sections 5 V4, 6 V13, 7 V11, 8 V11; SHA-256 `dc6aa9dd...`). Exact edits since kickoff could not be isolated (most likely CAGE/ANCHOR rules 6.5.2, G419, and staging counts). Pre-kickoff speed/climb figures came from Team 254 (Oct 2024) and Team 2056 (May 2024) binders; other estimates came from `GAME-SETUP.md` 2019–2024 tables (`REEFSCAPE-BLIND.md` §0).
- **Field (`reefscape.js`):** `17.55 × 8.05 m`, **180° rotational symmetry** (verified against Figures 5-2 to 6-3 after an early fix; see §6). Starting line `x = 7.56`, REEF centre `(4.49, 4.025)`, two CORAL STATIONS in own corners (`1.93 m` opening), PROCESSOR at `(5.95, 8.05)` feeding the opponent's human player at `(9.9, -0.3)` beside the opponent's NET.
- **Timing and pieces (`reefscape.js`):** `0.05 s` physics steps (`0.1 s` replay ticks). `15 s` AUTO, `3 s` delay, `135 s` TELEOP (`20 s` endgame), `3 s` scoring grace. `126` CORAL (`6` staged, up to `6` preloaded, rest at STATIONS) and `18` ALGAE (`6` on each REEF, `6` staged).
- **Points:** LEAVE `3`; CORAL L1/L2/L3/L4 `3/4/6/7` (AUTO) and `2/3/4/5` (TELEOP); ALGAE PROCESSOR `6`, NET `4`; PARK `2`, shallow CAGE `6`, deep CAGE `12`; minor/major foul `2/6`. No RP/Coopertition (playoffs).
- **Fouls modelled:** G425 pin (`> 3 s`, defenders release at `2.2 s`), G427 protected REEF/BARGE zone contact (called `50%` of the time via `contactCalls = .5`), G428 CAGE contact in last 20 s. G403, G410, G411, G418, G420, G421 are prevented by masks/routes. Cards, damage, tipping, human-player fouls, storage limits (G435), and knocked-off CORAL are omitted.

### Robots, actions, driving, and plans
- **10 fictional presets** (`reefscape-robots.js`): 4 **Elite** (floor cycler, algae ace, reef filler, quick climber — all can load Station/floor, score L1–L4, take/clear ALGAE, NET/PROCESSOR, hold both, deep climb), 2 **Strong** (all-rounder: can't hold both; coral cycler: no NET), 4 **Third** (plain scorer, helper, defender, reliable climber — no NET, slower, Defender has no L3/L4). **Draft rule (`draftedAlliance`):** exactly **one `Third` robot** per 3-robot alliance.
- **Measured vs estimated:** Only drive speed (`15–18 ft/s`) and elite climb (~1–2 s in 254 binder) rest on binders. Handling times (`station 0.4–1.2 s`, `floor 0.3–1.2 s`, `place 0.4–2.0 s`), success rates (`CORAL 0.85–0.98`, `NET 0.60–0.97`, `deep climb 0.55–0.95`), breakdowns (`0.02–0.10/match`), `human = 0.65`, `humanDelay = 2.5 s`, `contactCalls = 0.5`, `bumperGrip = 0.6`, `trough = 0.35`, `cageSpeed = 2.5 m/s`, and `form = 0.12` are **estimates** (`REEFSCAPE-BLIND.md` §4).
- **19 actions** (`reefscape-policy.js`): Station coral, Floor coral, Reef algae, Floor algae, Far algae, Clear algae, Score L4–L1, Net, Processor, Set coral, Pass algae, Defend scorer, Guard station, Climb, Park, Wait. Linear policy: `19 × 43 = 817` weights per robot, initialized from the built-in adviser (`builtInChoice` weight = `1`).
- **Driving (`reefscape.js`, `traffic.js`):** Routes avoid standing/expected-stopped partners and stalled opponents; `traffic.js` steers moving robots around each other; robots push past defenders rather than fleeing. Partners coordinate faces, lanes, CAGEs, and named CORAL handoffs (one waiting at a time).
- **Alliance plans (`reefscape-alliance.js`):** Up to 4 phases triggered by visible state (`branches`, `left`, `lead`, `behind`, `algae`), 12 jobs (`Open`, `Coral`, `Algae`, `Opener`, `Low`, `Feed`, `Finish`, `Pass`, `Net`, `Raid`, `Defend`, `Guard`), reassigned every `0.3 s`. 13 starting plans. Job weights in `work` are **builder guesses**, not measured.

---

## 3. Timeline

Local time `-0500` on 2026-12-29 (`git log --date=iso`, replay timestamps, `exit.log`).

| Time | Commit / event | What happened |
| --- | --- | --- |
| 17:08–17:30 | `d1949e9`–`9e3302c` | Base imported; blind rules, worksheet, and first REEFSCAPE engine added. |
| 18:05 | `fad7e41` | Match-to-match form variation and assumption checks added. |
| 18:36 | `5b1eca4` | **Field fix:** ALGAE height, BARGE ZONE, and STATION corner matched to manual drawings. Earlier run `702020ac` (`blind-2025`, stopped gen 170) declared **invalid**. |
| 18:45–19:14 | `b76d46a`–`11c61ff` | Faster training code; stopped robots pushing working partners; recorded reality checks and 8-gen short test (`blind-2025-test`). |
| 20:15–20:40 | `571e09a`–`a34637c` | Added `contact-check.mjs`, parked-robot routing, `traffic.js`, live alliance plans, named CORAL handoffs, and tests. |
| 20:46–21:29 | `blind3-2025` | Started run `74172a56...`; reached gen 61 (`21:29:07`). **First silent server death** (~`21:29`). |
| 21:41–21:49 | `blind3-2025` | Resumed from checkpoint (gen 62 at `21:41:46`); reached gen 75 (`21:49:32`). **Second silent server death** (~`21:49`). |
| 21:54–23:00 | `blind3-2025` | Restarted under exit-logging wrapper (`21:54:12`, `exit.log`, PID `8904` under `20524`). Ran cleanly from gen 76 (`21:54:57`) to gen 200 (`23:00:53`). |
| 22:04–22:41 | `9491c24`, `4d0bf82` | Replay overview UI and generation-link comparison commits. |
| 23:10 | `182a70f` | Final results appended to `REEFSCAPE-BLIND.md`. |

Total wall span: **~2 h 14 min** (~1 h 56 min running, ~18 min lost across the two silent exits; causes unknown).

---

## 4. Training

From `strategy-training-2025.json` (`state`) and `reefscape-training.js`:

| Setting / counter | Value | Notes |
| --- | --- | --- |
| Run ID / saved | `74172a56-7796-41bc-846b-02b6f2c3f790` | Finished `2026-12-30T04:00:53Z` (`challenge: null`) |
| Solo policy trials | `200` gens, `36` pairs/robot/gen | `confidence = 1` SE, `mutation = 8`, `groups.perGeneration = 0` |
| Alliance plan tests | `4`/gen (`36` screen, `72` confirm) | `screen = 1` SE, `confidence = 1.64` SE, `branches = 1`, `minimum = 8` |
| Hall of Fame | Every `10` gens, `60` rounds (`120` games) | Promote at `≥ 55%` wins (`≥ 66/120`) and positive margin |
| Solo matches | `144,000` | `200 × 10 × 2 × 36` |
| Plan matches (`plans.matches`) | `74,304` | `57,600` screen + `16,416` confirm + `288` unitemized |
| `state.matches` | `218,304` | Solo + plan matches (`REEFSCAPE-BLIND.md` headline) |
| Hall matches (`hall.matches`) | `2,400` | Separate counter (`20 × 120`) |
| **Total matches** | **`220,704`** | `state.matches + hall.matches` |

- **Progress flattened early.** Hall promotions occurred only at **gen 20** and **gen 140**. Gen 200 vs gen 140 ended `59` wins, `58` losses, `3` ties (margin `−0.18`, not promoted). Against built-in robots (manager figures; raw files not saved): **gen 66** `+6.1 ± 3.4`, **gen 106** `+7.1 ± 3.2`, **gen 140** `+5.2 ± 1.7` (162 seeds). `strategy-training-2025.json` stores no per-generation score curve.
- **Alliance plan search:** `800` tried, `114` screened (mean screen margin `−2.86`), **`29` accepted** (mean confirm margin `+2.11`), `771` rejected.
  - Only **1 challenge** replaced the active plan: at **gen 6**, `id 6` (`ALGAE relay`) beat `id 0` (`Open play`) by `+5.42 ± 3.66` screen / `+5.61 ± 2.52` confirm.
  - At **gen 8**, tuning `id 35` (`ALGAE relay *`) beat `id 6` by `+2.97 ± 2.06` screen / `+3.22 ± 1.66` confirm and stayed current through gen 200 (`273` of `274` mutations on line `6` rejected).
  - The other `27` acceptances tuned non-current lines (`8` on retired branch lines). Largest jump: `id 547` vs `id 538` (`+35.01 ± 2.87`, gen 175, switching a defender off defence when `algae ≤ 5`). In gens `176–200`, `0/25` challenges passed screening and `3/75` tuning mutations were accepted.

---

## 5. Results

*Raw output files for the 162-seed, 25-match, gen 66/106, and 60-match 95% evaluations were not saved in `blind3-2025/`; those figures come from `REEFSCAPE-BLIND.md`, `2025-blind-run-notes.md`, and the manager.*

- **Champion vs built-in (`140.json`, 162 unseen seeds, colours swapped):** **`+5.2 ± 1.7`** points (`300.9` vs `295.7`; `192` wins, `127` losses, `5` ties).
- **Winning alliance plan (`id 35`, `ALGAE relay *`):** Start `Coral / Net / Pass`; at `left ≤ 30 s` `Open / Open / Open`; at `algae ≤ 4` `Coral / Net / Opener` *(note: in `planPhase`, the last matching phase wins, so `algae ≤ 4` overrides `left ≤ 30` in the final 30 s — `REEFSCAPE-BLIND.md` overlooks this)*.
- **Champion self-play (25 matches, per alliance):** `296` total; L1–L4 `16.1 / 11.7 / 12.0 / 12.0` (`6.2` of L4 in AUTO); `5.0` robot NET, `5.9` PROCESSOR, `3.9` human NET; `29` BARGE (`2.3` deep climbs).
- **Robot state at gen 140 (`140.json`):** `6/10` robots had learned policies (led by `Elite algae ace` with `3,384` episodes / `383` non-default weights and `Third helper` with `792` / `123`); `Strong all-rounder` and `Third defender` used tuned heuristics; `Third plain scorer` and `Third reliable climber` stayed default. *(By gen 200, all `10/10` had learned policies.)*
- **Driving quality (`REEFSCAPE-BLIND.md` §11):** Route/spot planning + `traffic.js` cut partner contact from **`5.6% / 7.3%`** (built-in / trained, 40 matches) to **`0.1% / 0.1%`**, partner bumps from **`37 / 48`** to **`4 / 4`**, and non-defender opponent contact from **`1.2% / 1.1%`** to **`0.1% / 0.1%`**. On 400 matched line-ups, routing alone added `+4.8 ± 1.3` (built-in) and `+7.6 ± 1.0` (trained). At gen 106, partners touched **`0.1%`** of the time and stood still **`4.4%`**.

### Pre-training worksheet vs actual (blind, before the 95% test)
| Per alliance | Worksheet Einstein pred. | Pre-run best start (built-in) | Gen 140 self-play (65% HP) |
| --- | ---: | ---: | ---: |
| Total | 200 (170–235) | 302 | 296 |
| AUTO CORAL pts | 40 | 46 | — (`6.2` L4 pcs) |
| L1 / L2 / L3 / L4 pcs | 5 / 9 / 10 / 6(+AUTO) | 16.3 / 12 / 12 / 12 | 16.1 / 11.7 / 12.0 / 12.0 |
| NET / PROCESSOR pcs | 5 / 1.5 | 10.5 / 2.5 | 5.0 / 5.9 |
| BARGE pts | 26 | 29 | 29 |

*Sources: `REEFSCAPE-BLIND.md` §3, §7A, §11. Pre-training check A failed on total score because the worksheet found ~55 CORAL for 36 BRANCHES but counted only 6 L1 instead of 19, and because of repeat ALGAE (§6).*

---

## 6. What went well and what went wrong

### What went well
- **Field error caught before the final run.** Checking drawings element-by-element caught swapped ALGAE heights, a BARGE ZONE shifted `0.18 m`, and a STATION corner `7 cm` too deep (`5b1eca4`). Invalid run `702020ac` was discarded.
- **Very clean driving.** Partner contact fell to `0.1%` and stalls fell from `87` to `17` in 200 matches (before `traffic.js`).
- **Draft rule and clean plan search.** Every alliance kept exactly one `Third` robot. Out of 800 plan tests, 771 were rejected instead of churning on noise.
- **Honest pre-run reporting.** Check A was kept marked failed rather than tuning robots down to hit 200.

### Main failure — Human player accuracy (65% vs 90–100%)
Step by step, using `reefscape.js`, `REEFSCAPE-BLIND.md`, and `2025-blind-run-notes.md`:

1. **Wrong assumption.** `reefAssumptions.human = .65`, picked as the middle of low `.4` / middle `.65` / high `.85`. **Real 2025 play:** human players scored PROCESSOR ALGAE into the NET about **90% in general and 95–100% at Einstein**. Even the builder's "high" value (`.85`) was too low.
2. **Why the PROCESSOR looked good.** Ignoring time, one ALGAE in the NET at 90% robot accuracy is worth **`4 × 0.9 = 3.6`**. In the PROCESSOR, the alliance gets `6` and loses `4h` to the opposing human player, plus up to **`4 × 0.9 × (1 − h)`** if its own robot rebounds the miss into the NET:
   - At **`h = 0.65`**: `6 − 4(0.65) = 3.4` base, up to **`4.7`** with rebound (**beats NET**).
   - At **`h = 0.95`**: `6 − 4(0.95) = 2.2` base, up to **`2.4`** with rebound (**loses clearly to NET**).
3. **The rebound loop.** In `reefscape.js` (`land()`), a missed human-player throw drops inside a `4.4 × 2.4 m` box around the BARGE target (`mid`, `~2.05 ± 1 m`). The alliance that used the PROCESSOR could grab the miss at once and score it in the NET: **`6 + 4 = 10` points from one ALGAE**. **Real 2025 play:** this was almost unheard of.
   - Pre-training Check C **literally saw this**: across 100 seed pairs (both alliances), `7.4` (best start) to `11.4` (district) ALGAE scored **twice** and `0.6` to `2.4` scored **three times** per match—all through PROCESSOR → human player → throw. The builder marked Check C **"Pass"** because it checked only legality.
4. **Test with `human = 0.95` (60 matches, 120 alliance scores, gen 140 robots, no retraining).** The built-in adviser reads `reefAssumptions.human` live (`processValue()`), so robot choices shifted immediately even without retraining:

| Per alliance | Sim 65% | Sim 95% | Real 2025 play: Champ | Real 2025 play: Einstein |
| --- | ---: | ---: | ---: | ---: |
| ALGAE in PROCESSOR | 6.2 | **1.1** | 0 | 0 |
| ALGAE in NET by robots | 5.0 | **7.8** | 8.7 | 8.8 |
| Human player NET scores | 4.0 | **1.1** | — | — |
| Total score | 301 | **272** | 242 | 261 |

   One number explains most of the wrong ALGAE mix and **~29 points** of total score. Lead over built-ins held (`5.8 ± 2.0`).
5. **Why the setup let it happen.** The builder explicitly wrote *"HUMAN PLAYER success is a deciding assumption"* and tested `.4` and `.85`, yet kept the middle value `.65` for elite matches. Its paper sum omitted the rebound. And `GAME-SETUP.md` §4 had evidence tables only for **robots**—nothing about human players improving by playoffs or avoiding the middle for a deciding assumption.

### Other issues
- **AUTO slightly weak (**Real 2025 play**).** Main robots scored ~3 pieces each vs 4–5 at Einstein; the user judged the layout acceptable.
- **Two silent server exits** (`~21:29`, `~21:49`), no error message; stopped occurring under the exit-logging wrapper. Cause unknown.
- **Early invalid run & stalled tests.** Wrong field invalidated run `702020ac` (gen 170). Pre-fix stalls hit `87` in 200 matches; loosened handoff test hid two bugs until raised to 15 (then 29/29 passed).
- **Small gaps in notes/records.** `REEFSCAPE-BLIND.md` omitted `2,400` Hall matches from its headline total, missed the `algae ≤ 4` phase override in `ALGAE relay *`, and did not save raw evaluation files or a per-generation score curve. `"Climb with time to spare"` quick-plan test result was never recorded.
- **Training plateau after gen 66.** Gen 66/106/140 leads vs built-ins were indistinguishable (`+6.1 ± 3.4`, `+7.1 ± 3.2`, `+5.2 ± 1.7`).

---

## 7. Blindness record & what cannot be verified

### Possible leaks / memory noted in `REEFSCAPE-BLIND.md`
1. **§0 "Possible contamination" (6 disclosures):** L4 mattered most and top alliances filled much of the REEF; floor CORAL pickup from human-player drops; one robot specializing in ALGAE/NET; deep climbs common at Championship; winning scores > 200; defence limited by zone protection. Each was given a standalone rules/worksheet reason.
2. **"Sources and blindness" (driving/plan agent):** *"I know the general shape of the 2025 season, so the idea of an ALGAE specialist beside two CORAL robots, and of a weaker robot filling low levels, may not be independent. Both also follow from the worksheet."*
3. **Minor metadata seen in passing:** `crescendo*` filenames in listings/`package.json`, two `reef-*` test filenames in a merge conflict, and branch commit titles. None were opened. Old run `blind-2025-crash-check` supplied robots only for contact/route timing checks. No web, videos, results, or other branches were consulted during the blind run.
4. **Post-run exposure:** `2025-blind-run-notes.md` records real 2025 observations made after gen 140/160. Any future run using them is no longer blind.

### Cannot be verified from the saved record
- Raw match outputs behind the gen 66, 106, and 140 built-in checks, the 25 champion-vs-champion matches, and the 60-match 95% test.
- Cause of the two silent server deaths (~`21:29` and ~`21:49`).
- Per-generation training score curve (not stored in `strategy-training-2025.json`).
- Breakdown of the `288` extra matches in `plans.matches` beyond `2 × (screen + confirm)` (consistent with two 72-pair audits).
- Exact rule edits between the January 4, 2025 kickoff manual and the April 2025 hosted copy.
- Whether `ALGAE relay` stays best if trained from scratch at `human = 0.95` (only tested without retraining).

---

## 8. Advice for future blind runs

Ordered by importance, each tied to something in this run:

1. **Model human players by event level, just like robots.** Give low/middle/high values for human accuracy, and use the upper range for championship playoffs. *Here:* `0.65` (with even "high" at `0.85`) missed real `90–100%` accuracy and added ~29 points plus a bogus PROCESSOR meta.
2. **Never pick the middle value for a deciding assumption.** When Check G shows an option flips on one parameter, run and report the study at each event level's value instead of averaging. *Here:* the builder flagged `human` as deciding, tested `.4` and `.85`, then trained on `.65`.
3. **Price the rebound after every miss, and treat repeat scoring as a warning sign.** Paper math must track who grabs a miss and what it is worth; Check C must question high repeat counts, not just rule legality. *Here:* `6 + 4 = 10` rebounds and `7–11` twice-scored ALGAE per match passed Check C unquestioned.
4. **Always run long training under a process wrapper that logs exit codes and signals.** *Here:* two silent deaths (~`21:29`, ~`21:49`) cost ~18 minutes with no error message and no root cause.
5. **Save raw evaluation JSONs, per-generation score curves, and `hall.matches` in the run folder.** *Here:* post-run numbers cannot be independently re-verified, and `REEFSCAPE-BLIND.md` omitted the `2,400` Hall matches.
6. **Check phase-ordering precedence and quick-plan bookkeeping.** Confirm `planPhase` priority matches plain-English descriptions (*here:* `algae ≤ 4` overrides `left ≤ 30` in `ALGAE relay *`) and record or cancel unfinished quick tests (*here:* `"Climb with time to spare"`).
7. **Stop or reassess once built-in lead and Hall promotions flatten.** *Here:* gens `66–200` added no measurable gain over built-ins (`+6.1 ± 3.4` → `+5.2 ± 1.7`), and `id 35` went unbeaten from gen 8 to gen 200.
