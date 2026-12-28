# REEFSCAPE 2025

Source: the user-supplied `C:\Users\decla\Downloads\2025GameManual.pdf`. No web game knowledge, match data, or later-season rule updates were used.

## Rule traceability

- Field envelope, REEF, stations, PROCESSORS, BARGE and CAGES: pages 19–32, especially Figure 5-4. Nominal 57 ft 6⅞ in by 26 ft 5 in.
- Initial pieces and preloads: pages 45–46. 126 CORAL and 18 ALGAE; six staged CORAL, six staged floor ALGAE, twelve REEF ALGAE, up to one CORAL preloaded per robot.
- Timing, scoring and qualification bonuses: pages 46–50. 15 s AUTO, 3 s transition, 135 s TELEOP, 3 s assessment. CORAL AUTO 3/4/6/7 and TELEOP 2/3/4/5. PROCESSOR 6; NET 4; LEAVE 3; PARK/shallow/deep 2/6/12. Supplied-edition thresholds: 7 CORAL per level, 16 BARGE points, and 3 win RP.
- Possession: G409 (one of each type); programmed AUTO: G402; own-REEF CORAL scoring: G412; opponent-side restrictions: G421; protected contacts: G403/G427/G428. Card and subjective rules are not represented completely.
- Processor-to-opponent human-player transfer: page 28. No human ALGAE entry during AUTO (G404); only PROCESSOR AREA entry (G433); four-piece storage bound (G435).

## Implementation

`reefscape.js` owns validated game data, deterministic fixed-step simulation, route compilation and scoring. Engine and worker dispatch use the same implementation. `reef-view.js` draws the field and caches compiled route overlays. `reef-planner.js` edits fixed command sequences and runs the actual six-robot AUTO engine through `/auto`. `reef-lab.js` evolves all three designs, task preferences and route commands together, repairs duplicate branch reservations, validates three finalists on fresh paired seeds on both alliance colors and runs paired attribute-group reversions. All displayed distances and speeds are imperial.

Search includes Quick/Normal/Massive/Custom counts, editable bounds, three opponent profiles, nine attribute-group comparisons, top-three build cards, saving robots/alliance/routes, and a separate saved-robot 3-on-3 matchup. Runs continue while changing pages. Storage is partitioned by season. Saved alliance members are editable through Robot Builder.

## Explicit assumptions and limits

This is a comparative 2D model, not a certified recreation of match physics. The manual's drawings supply nominal placement rather than complete CAD measurements. REEF obstacles use a conservative circular envelope around a drawn hexagon; center upright and corner walls are solid. Robots use planar acceleration, braking, traffic avoidance and bumper separation, with circular clearance. Intermediate AUTO drive commands pass through without an alignment pause; actual pickup/placement commands stop and align. Routes are compiled before AUTO, with no new task or game-piece selection during AUTO; a command has a fixed eight-second timeout.

Success probabilities, removal times, station transfer times, driver speed, cage success and human shot accuracy are user/model inputs, not measured team data. Upper-branch misses return CORAL to the floor; no 3D falling-piece solver is claimed. Cages are probabilistic attachment attempts, not articulated hanging bodies. ALGAE blocks alternating L2/L3 face pairs, and never L4. Floor piece positions are discrete; NET misses re-enter near the shooting area. Opponent contacts and multiple-defender fouls are approximate; pin, entanglement, cards and subjective rulings are incomplete.

The optimizer evolves hardware and fixed AUTO instructions, then trains all three TELEOP policies using outcome-based policy-gradient updates. The league alternates alliance colors and mixes baseline opponents with archived versions of the learning alliance. Each policy sees time, score, held pieces, REEF availability and teammate tasks. Learned policies are retained only when validation beats or matches the corresponding untrained finalist. The game-specific action set is CORAL cycle, ALGAE collection, PROCESSOR, NET, defense and cage return; low-level path following remains a controller, not a learned motor policy. Its results depend on these assumptions and the chosen opponents. It cannot promise a global optimum or that every independent hardware capability can coexist in an actual legal mechanism. This distinction is shown in the app.

## Verification

`node --test reef-tests.mjs` covers record/headless/AUTO parity, input immutability, piece conservation across 12 seeded matches and human-player modes, upper-branch occupancy, fixed AUTO behavior, manual RP thresholds, 80 generations of valid joint mutations, saved-route isolation, action masking, outcome updates, training across both colors, cancellation, source immutability, and learned-policy AUTO/replay parity.

Browser checks exercised year selection, field drawing, AUTO preview, complete Quick searches (360 matches before the learning stage was added) while navigating to Robot Builder, saving an alliance, route autosave, and loading it into a 20-match 3-on-3 comparison. The game-catalog regression was updated for 2025. The broader legacy suite still reports 11 failures concerning 2026 behavior/learning; they are not hidden by these tests.

The integrated learning search also completed its 528-match browser check (before adding color-paired validation). Self-play is included in the displayed match estimate. Quick now runs 960 matches including both colors.

Final browser verification: the paired-color custom search completed exactly 240 matches (4 candidates, 1 screening seed, 2 validation seeds, 8 self-play matches per finalist), rendered all nine attribute comparisons and three finalists, and returned to the 2025 field without console errors. The local server was launched as a hidden background process independent of the chat tool session.
