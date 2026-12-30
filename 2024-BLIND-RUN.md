# 2024 (CRESCENDO) Blind Simulator Run — Record

This document records the frozen blind 2024 CRESCENDO simulation run (`blind3-2024`, 200 generations, code frozen at commit `5abc2e0` on branch `blind3/crescendo-2024`). "Blind" means the builder agents worked only from the game manual, the field geometry, and pre-kickoff evidence—never from real 2024 match results. Nothing in this record describes how the real 2024 season was played; a comparison with real matches is kept separate so later blind agents can read this repository safely.

Facts discovered after the run froze are labelled **found after the run**.

**Primary sources**
- Frozen code and notes: commit `5abc2e0` (`CRESCENDO-BLIND.md`, `crescendo-rules.js`, `crescendo-plans.js`, `crescendo-alliance.js`, `crescendo-lanes.js`, `crescendo.js`, `crescendo-training.js`, `evolution.js`, `alliance-plans.js`, `traffic.js`).
- Training record: `simulation-results/blind3-2024/strategy-training-2024.json` (run ID `eae23d93-20ef-4fa3-9d78-4e9de344908f`).
- Post-run setup guide update: commit `9428e6a` on branch `online-rebuilt` (`GAME-SETUP.md`).

---

## 1. Summary

- **What was done.** Built a 2D FRC CRESCENDO simulator from the game manual and an overhead field image, fixed an early field-symmetry error, added proper local steering, one-way lanes, and a live alliance plan system, then ran a 200-generation evolutionary training run (`blind3-2024`, ~56 minutes).
- **Main result.** The generation 190 Hall champion beat the built-in robots (same hardware, colours swapped) by **+12.3 ± 1.6 points** on 160 unseen seeds (`121.9` vs `109.6`, 265 wins, 50 losses, 5 ties; `CRESCENDO-BLIND.md`, commit `5abc2e0`). In 30 champion-vs-champion matches, each alliance averaged **131 points** with very clean driving (`0.5%` partner contact, `0.3%` opponent contact). The winning alliance plan was **Score / Score / Score**, shared Amp charging (whoever is nearest), saving up to **3 Notes for up to 4 s** before opening an Amplification window, with no passing and no full-time defender.
- **Most important lesson.** Training can only discover strategies that exist in the engine and can be chosen by a plan. **Found after the run:** the engine omitted a legal throw landing spot (between Speaker and Amp) and capped pass range at 9 m, hardcoded poor AUTO routes (including `Cadence` scoring in the 2-point Amp instead of the 5-point Speaker), and prevented training from modifying AUTO. That one missing throw was worth **+6.7 ± 2.4 points** over the generation 190 champion with identical hardware.
- **Why it was missing.** The setup guide used for this run asked for an action list "from jobs" and for both halves of every handoff, but never asked the builder to go through every zone and every landing place. So no robot ever ferried Notes home in this run. That was a gap in the setup, not evidence that ferrying is weak.

---

## 2. Setup

### Rules and sources
- **Cutoff and manual:** January 6, 2024 evidence cutoff. Rules came from the supplied April 2024 consolidated copy of `2024GameManual.pdf` (sections 5 V8, 6 V10, 7 V13, 8 V8, 10 V5; SHA-256 `1b7e1dc3...`). Individual edits between kickoff and April could not be isolated from one consolidated PDF (`CRESCENDO-BLIND.md`, §0–1).
- **Pre-kickoff hardware estimates:** Drawn from pre-2024 examples (2019, 2022, 2023) in `GAME-SETUP.md` §4, not newly collected 2024 data.
- **Timing (`crescendo-rules.js`):** 0.1 s ticks. AUTO `[0, 15)` s (Speaker sensor grace to 18 s), disabled transition `[15, 18)` s, TELEOP `[18, 153)` s (endgame `[133, 153)` s, Speaker grace to 158 s).
- **Scoring values:** Leave 2; AUTO Amp 2 / Speaker 5; TELEOP Amp 1 / Speaker 2 / Amplified Speaker 5 (4 Notes or 10 s window after 2 banked Amp Notes); Park 1; Onstage 3; Harmony 2 per extra robot on a shared chain; Spotlight 1 per Onstage robot on a lit chain; Trap 5.
- **Fouls modelled:** G405 (AUTO contact across center, 5), G420 (pin > 5 s, 2 then 5 every 5 s; defenders retreat after 3.8 s), G422 (protected Podium contact before endgame, 5), G423 (protected Source/Amp contact, 5), G424 (protected Stage contact, 10). G414 is enforced as a launch mask on Wing-targeted passes from the opposing Wing (`crescendo.js`). Procedural, human-player, tipping, and safety fouls (G401–403, G406–408, G410–413, G415–419, G421, G425–430) are masked as unavailable or omitted.

### Field
- **Dimensions (`crescendo-rules.js`, `CRESCENDO-BLIND.md` correction):** `16.54 × 8.21 m`, Wing at `x = 5.87 m`, Center line `x = 8.27 m`, starting zone depth `1.93 m`.
- **Corrected mirrored layout:** Both Speakers and Amps are on the south rail (`y = 8.21`), both Sources are at opposite north corners (`y = 0`). Red reflects to blue across `x = 8.27 m` with `y` unchanged. (The earliest attempt rotated the field 180° instead—see Timeline and What went wrong.)
- **Key red-side coordinates (m):** Speaker `(0.46, 5.54)`, Amp `(1.84, 7.78)` (note: manual §5.3 pocket edge ~1.26 m, scoring center modelled at 1.84 m), own Source catch `(15.17, 1.05)`, Wing spikes at `x = 2.90`, `y ∈ {7.01, 5.54, 4.105}`, Center spikes at `x = 8.27`, `y ∈ {0.75, 2.43, 4.105, 5.78, 7.46}`.
- **Notes:** 107 normal Notes (45 per Source, 11 on carpet, 6 preloads moved to Source if omitted) plus 3 High Notes per alliance. Each normal Note has a unique ID and is tracked through supply, floor, flight, possession, scored, or lost—no recycling loop back to the Source.

### Robots and alliances
Ten fictional presets across three tiers (`crescendo-rules.js`). **Draft rule (`allianceAllowed`):** every alliance in training and Hall checks must have 3 robots with **exactly 1 `Third`-tier robot**.

| Tier | Robot | Key traits / limits | Default role | Default AUTO |
| --- | --- | --- | --- | --- |
| Elite | Overtone | Long accurate shots (`5.15 m`, 97% acc, `1.05 m` tall) | Cycle | Center |
| Elite | Tremolo | Fastest (`5.43 m/s`, `6.65 m/s²`), best Source/pass (`8.1 m` pass range) | Adaptive | Center |
| Elite | Staccato | Low profile (`0.69 m` clears Stage), fast intake/Amp (`1.02 s`, 97%) | Amp | Wing |
| Elite | Coda | Best climber/Trap (`2.1 s`, 96% climb; `2.9 s`, 85% Trap) | Adaptive | Center |
| Strong | Verse | Solid all-rounder (`4.77 m/s`, no Trap) | Adaptive | Wing |
| Strong | Bridge | Low-ish (`0.72 m`), no Amp | Cycle | Wing |
| Third | Cadence | Good Amp (`1.78 s`, 91%), slow drive (`4.18 m/s`), no Trap | Amp | **Amp** |
| Third | Counterpoint | Feeder (`1.06 s`, 88% pass, `7.5 m` range), no Trap | Feed | Preload |
| Third | Breakbeat | Wide (`0.94 m`), no Amp, no Source catch, no Trap | Defense | Preload |
| Third | Finale | Better climb (`3.55 s`, 88%) and has Trap (`5.15 s`, 62%) | Endgame | Preload |

*Hardware ranges in `crescendo-rules.js`:* `passRange` is capped at **`3–9 m`**, `shotRange` `1.7–5.6 m`, `speed` `1–5.7 m/s`.

### Actions
26 discrete actions (`crescendo-rules.js`): `Wait`, `Wing pickup`, `Center pickup`, `Far pickup`, `Source catch`, `Source floor`, `Speaker close`, `Speaker range`, `Amp`, `Send high lane`, `Send low lane`, `Receive high lane`, `Receive low lane`, `Clear`, `Intercept`, `Defend scorer`, `Guard source`, `Screen partner`, `Yield lane`, `Park`, `Climb`, `Harmony`, `Trap`, `Save for amplification`, `Send midfield`, `Receive midfield`.

- **Only three fixed pass landing spots** (`receive` in `crescendo-rules.js`): `(4.8, 1.12)` (high lane), `(4.8, 6.90)` (low lane), and `(7.7, 2.5)` (midfield). There is **no** landing spot in the home corner between Speaker and Amp.
- **AUTO (`crescendo.js` `autoChoice`, `bestFloor`):** Fixed per robot preset (`None`, `Leave`, `Preload`, `Wing`, `Center`, `Amp`). `Wing` AUTO only allows the one Note assigned to the robot's start slot (`id !== 90 + slot*2 + side`). If that Note is gone (and it isn't on `Center` with time left), the robot drives over the line (`YIELD`) and parks. Training never touches `autoPath`.

### Driving and traffic
Added on branch `blind3/crescendo-2024` before the final run (`crescendo-lanes.js`, `traffic.js`, `crescendo.js`):
- **Dedicated work spots and queues:** 2 Source spots (a third robot does not fit on the 2.16 m Source wall), 3 Speaker spots, 1 Amp spot, spaced ≥ 1 m apart, with waiting queues behind them. Nobody is allowed to park in front of the Amp (`y > 6.95`, `x < 3.9`).
- **One-way lanes around each Stage:** 4 lanes per Stage so outbound and return trips stay separated and mirror cleanly across colours.
- **Local steering (`traffic.js`):** Velocity steering around moving robots respecting real acceleration limits (previously robots could change direction at full speed).
- **Defender push-through:** After being slowed by a defender for > 0.5 s (`harried > 5`), a driver pushes past instead of fleeing away from the goal (`crescendo.js`).
- **Late Stage detour:** In the last 20 s, robots route around an occupied opposing Stage to avoid G424 fouls.

### Alliance plans
All three robots on an alliance share one JSON plan (`crescendo-plans.js`, `crescendo-alliance.js`), updated ~3×/s from visible field state:
- **Jobs:** `Score`, `Charge`, `Feed`, `Finish`, `Relay`, `Defend`, `Flex`.
- **Charging policy:** `named` (assigned robot), `shared` (whoever is nearest), or `none`.
- **Amplification saving:** `hold` (1–4 ready Notes) and `patience` (0–15 s max wait before opening).
- **Conditional switches:** Up to 2 triggers (`late`, `ahead`, `behind`, `rivalWindow`, `ownWindow`) that reassign jobs.
- **8 starting plans:** `Own roles` (standard), `Score/Score/Score (shared, hold 3)`, `Score/Score/Charge (named, hold 3)`, `Score/Score/Score (shared, hold 1)`, `Score/Score/Score (none, hold 1)`, `Score/Feed/Finish (shared, hold 3)`, `Defend/Score/Score (shared, hold 2)`, and `Score/Score/Charge (shared, hold 3, switch to Defend on rivalWindow)`.

### Main assumptions (estimates, not measurements)
From `CRESCENDO-BLIND.md` §4 and `crescendo.js` (marked as model estimates):
- Drive speed (`3.7–5.49 m/s`), acceleration (`3.3–7.0 m/s²`), handling times (intake `0.45–1.65 s`, Source catch `0.65–2.1 s`, shot align `0.75–2.75 s`, Amp `0.90–3.0 s`, pass `0.70–2.10 s`, climb `1.8–8 s`, Trap `2.5–7 s`).
- Success chances: Speaker close `0.70–0.98` (range penalty `−0.04/m` past 2 m), Amp `0.86–0.98`, pass accuracy `0.65–0.95`, human High Note Spotlight `0.18` (range `0.08–0.38`), lost Note on miss `0.12`.
- Contact slows a robot to `67%` (`contactSlow = 0.67`).
- No breakdowns, lost comms, or driver mistakes—so match-to-match spread is narrower than real FRC events.
- Circular bumper approximation (no rectangular corner snags, tipping, or rigid 3D jams).

---

## 3. Timeline

All timestamps are `-0500` on 2026-12-29 unless noted (`git log --date=iso 5abc2e0`, file timestamps in `blind3-2024/`).

| Time | Commit / event | What happened |
| --- | --- | --- |
| 17:08 | `af91bb5` | Base simulator repo imported for blind setup. |
| 17:11 | `79af5b9` | Original blind rules and paper predictions frozen (on **invalid rotated field**). |
| 17:34–18:22 | `d6a80c9`–`ba21c0c` | First CRESCENDO engine built; two 200-gen runs (`blind-2024`, run 2 after G424 detour `825e140`) completed. Later declared **invalid** due to rotated field. |
| 18:33–18:38 | `a279a1f`, `78f0c8e` | Field corrected to mirrored symmetry using supplied overhead image; screenshot saved (`CRESCENDO-FIELD.png`). |
| 18:45–19:45 | `783c150`–`2fc7145` | Faster training code; second agent fixed feeder self-chasing, added midfield throw (`G414` fix), fixed pickup stop distance, Source-side foul chasing, and boxing-in. Pre-training checks recorded. |
| 19:59 | `ae6a236` | Mirrored-field 200-gen run (`blind-2024-mirrored`) recorded (champion gen 160; heavy traffic: 39% contact). |
| 20:15–20:39 | `db4aec3`–`84362a4` | Branch `blind3/crescendo-2024`: added `contact-check.mjs`, `crescendo-lanes.js`, `traffic.js`, `crescendo-alliance.js`, `crescendo-plans.js`, and whole-alliance plan evolution (`alliance-plans.js`). |
| 20:47 | `793518e` | Stopped robots freezing at Amp, added defender push-through and Stage return check, recorded quick plan checks and blindness notes. |
| 20:50–21:47 | `blind3-2024` run | 200-generation run `eae23d93-20ef-4fa3-9d78-4e9de344908f` (~56 min; gen 1 replay `20:51:12`, gen 200 saved `21:47:02`). |
| 22:05 | `5abc2e0` | Final `blind3-2024` results appended to `CRESCENDO-BLIND.md`. Run frozen. |
| 22:28 | `9428e6a` (`online-rebuilt`) | **After the run:** `GAME-SETUP.md` updated with section 1A (action table before coding) and AUTO rules. |

---

## 4. Training

### Settings and volume
From `strategy-training-2024.json` and `crescendo-training.js` (commit `5abc2e0`):

| Setting | Value | Notes |
| --- | --- | --- |
| Run ID | `eae23d93-20ef-4fa3-9d78-4e9de344908f` | Saved `2026-12-30T02:47:02Z`, stopped cleanly (`challenge: null`) |
| Generations | 200 | Runtime ~56 minutes (port 4410) |
| Solo policy trials | 36 pairs/robot/gen | `confidence = 1` SE, `mutation = 8` |
| Group challenges | Disabled | `perGeneration = 0`, 0 matches |
| Alliance plan tests | 4/gen (`36` screen pairs, `72` confirm pairs) | `screen = 1` SE, `confidence = 1.64` SE, `branches = 1`, `minimum = 8` |
| Hall of Fame | Every 10 gens, 60 rounds (120 games) | Promotion: ≥ 55% wins (`≥ 66/120`) and positive margin |
| Solo matches | `144,000` | `200 × 10 × 2 × 36` |
| Alliance plan matches | `68,544` | `2 × 28,800` screen + `2 × 5,400` confirm + `2 × 72` audit |
| Hall matches (separate counter) | `2,400` | `20 × 120` |
| **Total matches** | **`214,944`** | *Discrepancy:* `CRESCENDO-BLIND.md` reports `212,544`, which is `state.matches` and omits the `2,400` separate Hall matches |

### How it progressed and when it stopped improving
`strategy-training-2024.json` **does not store per-generation average scores**, and the 110 files in `strategy-replays/eae23d93-.../` contain only `{ generation, robots }` snapshots (gens 1–100 every gen, 110–200 every 10 gens), not match scores. Progression is therefore tracked from three recorded signals:

- **Hall of Fame promotions** (`strategy-training-2024.json`): generations **10, 20, 100, 110, 120, 150, 190**. After generation 20 there was an 80-generation flat gap before gen 100 promoted. The final check (gen 200 vs gen 190) ended `58` wins, `59` losses, `3` ties (mean margin `−0.225`, not promoted).
- **Performance vs built-in robots** (`CRESCENDO-BLIND.md`, commit `5abc2e0`): at **generation 125**, trained robots led built-ins by **`+11.9 ± 2.2` points**; at **generation 190**, the lead was **`+12.3 ± 1.6` points**. The last 75 generations added nothing measurable.
- **Alliance plan search** (`strategy-training-2024.json`):
  - **800 plans tried**, `75` passed screening (mean screening margin across all 28,800 trials: `−6.49`), **`27` accepted** (`773` rejected; mean confirmation gain across accepted/confirmed trials: `+3.27`).
  - Only **1 challenge** ever replaced the current plan: in **generation 1**, `id 1` (`Score, Score, Score`, shared charge, hold 3 for up to 4 s) beat `id 0` (`Own roles`, same charging/saving) on screen (`+7.89 ± 2.29`), confirm (`+9.75 ± 1.94`), and fresh 72-trial audit (`+7.42 ± 1.81`).
  - The other **26 acceptances** were tuning improvements on non-current lines (17 of them on retired branch lines, which had `179` tried, `29` screened, `17` accepted). The largest tuning jump was `id 357` (`Score/Score/Score, shared, hold 1`) beating `id 4` (`none, hold 1`) by `+19.03 ± 2.01`—re-confirming that Amp charging is essential.
  - On line `id 1` itself, **249 mutations were tried**, 10 screened, and **0 accepted**. In the last 100 plan tests (gens 176–200), 25 challenges ran, 1 passed screening (`id 187`, `hold 2`, screen `+3.78 ± 2.05`), and it failed confirmation (`−1.04 ± 1.19`).

### Quick plan checks before the 200-gen run
From `CRESCENDO-BLIND.md` (`5abc2e0`), paired colours on each seed:
- **Saving for Amplification (40 seeds, final code, vs spending at once):** saving 2 gained **`+7.8 [4.8, 10.7]`**, saving 3 **`+5.8 [2.9, 8.7]`**, saving 4 **`+5.6 [2.7, 8.5]`** (no clear difference between 2, 3, and 4; ~`2.2` of 4 Notes scored per window). Wait times 2.5–8 s did not clearly differ in an earlier check, so default stayed `4 s`.
- **Who charges:** earlier code (100 seeds): named charger **`−7`**, never charge **`−15`** vs shared charging. Later code (24 seeds): never charge **`−14`**.
- **Forecast-based opening rule:** lost **`~8` points** to spending at once and was removed.
- **Alternative jobs (24 seeds):** feeding (**`−9`**) and full-time defender (**`−12`**) lost to the default plan, though the note cautions that feeding still had robots waiting for passes.

---

## 5. Results

*Note:* The raw output files for the 160-seed and 30-match post-run evaluations are not stored in `blind3-2024/` or committed at `5abc2e0`; those figures below come solely from `CRESCENDO-BLIND.md` (commit `5abc2e0`).

### Against built-in robots
- **160 unseen seeds** (same hardware, colours swapped): generation 190 champion beat the built-in controllers by **`+12.3 ± 1.6` points** (**`121.9`** vs **`109.6`**; `265` wins, `50` losses, `5` ties).
- Driving/plan overhaul alone (before training, 40 matches on built-in robots) had already raised average alliance score from **`91.7 ± 2.8`** to **`110.2 ± 3.0`** (and old `blind-2024-mirrored` trained robots scored `112.0` on the new driving code).

### Scoring mix (30 champion-vs-champion matches)
| Category | Average per alliance | Notes |
| --- | --- | --- |
| Total score | **131** | |
| AUTO | **33** | Fixed presets; not trained |
| Amplifications opened | **~6** | ~`2.4` of 4 possible Notes scored per window |
| Amplified Speaker Notes | **~14** | ~70 points |
| Normal Speaker Notes | **~3** | ~6 points |
| TELEOP Amp Notes | **~13** | ~13 points |
| Robots Onstage | **2** | ~6 points (plus any Park/Harmony/Spotlight/Trap) |

### Winning plan and robot roles (gen 190 Hall champion)
- **Alliance plan:** `Score, Score, Score`, shared charging (`whoever is nearest`), save `3` Notes for up to `4 s`, no conditional switches.
- **Behaviour:** Upper-tier robots catch at the Source, charge the Amp when nearest, save a Note while the Amp fills, then shoot close to the Speaker. The third robot runs the same cycles with little saving. **No robot passes and nobody defends full time.**
- **Controller state at generation 190** (`strategy-training-2024.json`): 7 of 10 robots evolved linear policy weights (`Overtone` 19 non-default weights, `Tremolo` 21, `Cadence` 191, `Counterpoint` 218, `Verse` 82, `Breakbeat` 113, `Finale` 74). `Staccato` used tuned heuristic sliders `[0.02, 0.27, 0.52]`, while `Coda` and `Bridge` still had default weights (`0` non-default). *(By gen 200, `Coda` had 113 non-default weights, `Bridge` 94, and `Staccato` was `[0.1235, 0.27, 0.52]`.)*

### Driving quality
| Metric | Before overhaul (40 matches, built-in) | After overhaul (40 matches, built-in) | Gen 190 self-play (30 matches) |
| --- | ---: | ---: | ---: |
| Partners touching | 18.6% | 0.5% | **0.5%** |
| Opponents touching (no defender) | 13.1% | 0.3% | **0.3%** |
| Opponents touching (all) | 22.2% | 5.6% | — |
| Slow in contact (robot-s/match) | 141 | 2.5 | — |
| Standing still | — | — | **2.2%** |
| Circling | — | — | **3.4%** |

Longest stops in the 30 champion matches averaged **5.4 s/match at the Source floor** and **3.9 s parked at the end** (`CRESCENDO-BLIND.md`).

---

## 6. What went well

- **Huge driving and contact fix.** Adding `crescendo-lanes.js` and `traffic.js` (with real acceleration limits, dedicated spots, and one-way lanes) cut partner collisions from `18.6%` to `0.5%`, non-defender opponent contact from `13.1%` to `0.3%`, and slow contact time from `141` to `2.5` robot-seconds per match—lifting built-in scores by ~18.5 points (`91.7 → 110.2`).
- **Clean, conservative plan evolution.** Testing whole-alliance plans as units with paired seeds, colour swaps, and fresh confirmation seeds prevented noisy false positives: out of 800 plans tried, 773 were rejected, and the `id 1` starting plan stayed unbeaten instead of churning on noise.
- **Draft legality enforced everywhere.** Both solo and Hall matchups strictly enforced exactly one `Third`-tier robot per alliance (`allianceAllowed`), avoiding unrealistic triple-Elite results.
- **Good scientific self-correction before `blind3-2024`.** Earlier agents caught the invalid rotated field, the G424 late-Stage detour issue, feeder self-chasing, Source-side foul chasing, and pickup stop-distance stalls, and documented each fix honestly.
- **Note conservation and zero-crash run.** All 107 normal Notes were tracked by identity with zero reported runtime errors across 214,944 total matches.
- **Clear gain over heuristics.** Training gained `+12.3 ± 1.6` points on 160 unseen seeds using the exact same hardware.

---

## 7. What went wrong

| Issue | Cause | How noticed | Fixed? |
| --- | --- | --- | --- |
| **Invalid rotated field** (early `blind-2024` runs) | Field was rotated 180° instead of mirrored across `x = 8.27`, putting Sources/Speakers/Amps on wrong rails | Comparing overhead field image against simulator screenshot (`CRESCENDO-FIELD.png`) | **Yes** (`78f0c8e`) |
| **Inflated G424 fouls** (early run 1) | Robots drove straight through occupied opposing Stages in last 20 s | Inspecting large foul counts in replay (15.16 foul pts/match) | **Yes** (`825e140`) |
| **Feeder self-chasing & pickup stalls** (`blind-2024-mirrored`) | Senders chased their own throws; stop distance `0.645 m` > pickup `0.64 m`; robots chased Notes beside protected Source | Pre-training traces and replay checks (`14.7` foul pts/match) | **Yes** (`f4af21e`, `114710a`) |
| **Severe lane congestion** (`blind-2024-mirrored`) | All robots aimed at one line, changed direction instantaneously, and had no Source/Speaker queues | `contact-check.mjs` (`18.6%` partner contact, `141` s slow) | **Yes** (`aed9859`, `0dff4d0`, `3d583b7`) |
| **Robots fleeing defenders & freezing at Amp** | Steering dodged defenders even after contact, dragging Notes away; savers parked in Amp lane | Pre-run checks on `blind3/crescendo-2024` | **Yes** (`793518e`) |
| **Missing legal pass landing spot & 9 m range cap** | Only 3 fixed landing spots existed in `crescendo-rules.js`—none in the Speaker/Amp corner; `passRange` maxed at 9 m | **Found after the run:** user suggested home-corner throws; tested `+6.7 ± 2.4` (82 wins/120) with same robots, `+12.9 ± 2.5` up to 10.5 m (long-range accuracy assumed) | **No** (frozen) |
| **Champion robots chase midfield passes** | Pickup logic lets robots go after landing midfield Notes and collide/interfere with each other | **Found after the run:** investigating uncertain midfield chain results (`+2.6 ± 5.3` vs `+10.0 ± 5.1` earlier) | **No** (frozen) |
| **Poor, untrainable AUTO** | `Cadence` hardcoded to 2-pt Amp in AUTO instead of 5-pt Speaker; Wing AUTO locked to one slot-assigned Note (`id !== 90 + slot*2 + side`) and parks if gone; training never touches `autoPath` | **Found after the run:** user watched AUTO periods | **No** (frozen; guide updated in `9428e6a`) |
| **Unrealistic feeding test** | Feeding plan still had robots standing and waiting for passes, and lacked the home-corner landing spot | Noted in `CRESCENDO-BLIND.md` quick check | **Partial** (noted as caveat) |
| **Stagnation in last 75 gens / no score curve saved** | Once `id 1` won at gen 1, evolution couldn't explore unbuilt actions; `strategy-training-2024.json` doesn't log per-gen average scores | Comparing gen 125 vs 190 lead; inspecting JSON | **No** |
| **Match count & eval-data gaps** | `CRESCENDO-BLIND.md` omitted separate `hall.matches` (`2,400`); post-run 160-seed/30-match JSONs not saved in `blind3-2024/` | Auditing JSON against notes | **Documented here** |

*Also noted as still open in `CRESCENDO-BLIND.md`:* leaving Notes on the carpet near the Speaker for an Amplification window was tried, never triggered, and was removed. Only ~`2.4` of 4 possible Notes scored per Amplification window (a full trip takes ~9 s and a window lasts 10 s).

---

## 8. Blindness record

`CRESCENDO-BLIND.md` (commit `5abc2e0`) documents the following sources, potential memory leaks, and process slips:

1. **Possible memory contamination listed by the first blind agent (§0–1):** The builder explicitly disclosed associating CRESCENDO with *"very fast wing shooting, passing from the far end, third robots playing defense, and traps being hard,"* while stating it did not recall measured distributions and gave rules/physics reasons plus counterfactuals for each.
2. **Engine design choices checked in `blind3-2024` ("Sources and blindness"):**
   - *Feed, finish, defend, and relay jobs:* Inherited from the earlier study (whose record flagged passing and third-robot defence as possible memory). Offered as starting plans with no bonus; they lost in `blind3-2024`.
   - *Leaving Notes on the carpet near the Speaker for an Amplification window:* *"Tried from the four-Note limit, possibly helped by memory of the season."* It never triggered and was removed.
   - *Two Source spots, three Speaker spots, one Amp spot, one-way Stage lanes, 6 ft pin rule:* Justified from bumper width, wall lengths, field geometry, and manual G420.
   - *Shared Amp charging, saving up to 3 Notes:* Justified from the 2-Note charge, 1-Note possession, and 4-Note/10 s window rules.
3. **Out-of-bounds file read during `blind3-2024`:** While checking a number, the `blind3` agent searched its own session log under `~/.claude` (put off limits by its brief). It reported seeing only its own earlier text and output from that checkout and using none of it for design choices.
4. **Minor metadata exposure at start of `blind3-2024`:** Commit subjects from the first branch (mentioning contact check, short test runs, faster matches, field layout check, and a 2022 dry run) and a `package.json` merge conflict showing test filenames from another game were visible; neither contained CRESCENDO strategy information.
5. **External material:** Only the April 2024 consolidated Game Manual PDF and the user-supplied overhead field image (used for geometry) were consulted. No web access was used.
6. **What happened after freeze (not part of the blind run):** The user later suggested home-corner passing after watching replays and watched AUTO replays; commit `9428e6a` updated `GAME-SETUP.md` accordingly. Any future 2024 run incorporating those fixes is no longer fully blind.

---

## 9. Advice for the next blind run

Ordered by impact, each linked directly to a failure in this run:

1. **List every possible action, zone, handoff landing spot, and range from the manual *before* writing engine code.** *(Already codified in `GAME-SETUP.md` section 1A, commit `9428e6a`.)* Here, omitting one legal pass landing spot (Speaker/Amp corner) and capping pass range at 9 m hid a strategy worth `+6.7` points (`+12.9` if the assumed accuracy of throws up to 10.5 m is right) from training completely.
2. **Treat AUTO as a dynamic, re-evaluated decision list targeting the highest AUTO point value, and let training change it.** Here, `Cadence` scored 2-pt Amp instead of 5-pt Speaker in AUTO, Wing AUTO broke and parked when its one assigned Note vanished, and evolution had zero control over AUTO.
3. **Check a side-by-side screenshot of the full field against the official overhead figure before running a single batch.** Here, a rotated-vs-mirrored mistake invalidated two entire 200-generation training runs and hours of pre-training checks.
4. **Build real traffic handling (acceleration limits, separate work spots, queues, one-way lanes, defender push-through) *before* evaluating strategy.** Here, early strategy conclusions were distorted by 18.6% partner collisions and defenders scaring robots across the field; fixing driving alone moved built-in scores by `+18.5` points.
5. **Audit receivers and loose-Note chasing before judging any passing strategy.** Here, senders first chased their own throws, receivers stood still waiting, and **found after the run**, champion robots chased landing midfield Notes and interfered with each other—making feeding comparisons unreliable.
6. **Save per-generation training scores and post-run evaluation JSONs inside the run folder.** Here, `strategy-training-2024.json` lacks a score-over-generations curve, and the raw files for the 160-seed and 30-match summary numbers were not saved alongside the checkpoint.
7. **Always include `hall.matches` in reported totals and audit large foul categories by replaying opponents' legal routes.** Here, `CRESCENDO-BLIND.md` omitted the 2,400 Hall matches from its headline total, and early G424/Source-side fouls inflated defence until route detours fixed them.
8. **Stop or checkpoint long runs earlier when progress flattens—or keep runs shorter until the action table is complete.** Here, generations 125–200 added no measurable gain (`+11.9 ± 2.2` vs `+12.3 ± 1.6`), and `id 1` was never replaced after generation 1.

---

## 10. Open questions

- **How strong is home-corner passing with realistic long-range accuracy and retrained defenders/receivers?** The post-run `+12.9 ± 2.5` result at up to 10.5 m assumed accuracy at that range, and the champion was never trained against it.
- **How good is a midfield passing chain once champion robots stop chasing landing midfield Notes?** Earlier uncertain tests gave `+2.6 ± 5.3` and `+10.0 ± 5.1`.
- **What is the real ceiling per Amplification window?** Champion self-play averaged ~`2.4` of 4 Notes per window (`CRESCENDO-BLIND.md`). With home-corner passing feeding a robot waiting near the Speaker, can an alliance hit 3–4 Notes consistently?
- **Would a staged-on-carpet "staging Notes near the Speaker" action work once passing feeds that area?** It was tried briefly from the four-Note limit, never triggered, and was removed.
- **How much did the hardcoded `Cadence` Amp AUTO and brittle Wing AUTO depress both scores and the draft value of Third-tier robots?**
- **How much of the `+12.3` gain over built-in robots survives when both sides get equal, optimal AUTO routines and the missing pass target?**
- **Does `Staccato`, `Coda`, or `Bridge` actually prefer learned weights over tuned defaults?** Their states flipped between generation 190 (Hall champion) and generation 200 without beating gen 190 (`58–59–3`).
