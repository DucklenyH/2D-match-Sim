# CHARGED UP 2023 simulator

## Source boundary

The only 2023 game source is the user-supplied `2023FRCGameManual.pdf`. This build does not use online 2023 match data, strategy writeups, team performance, Q&A posts, or later revisions. Details below refer to the supplied manual's printed pages.

## Modeled manual facts

* Field: nominally 54 ft 3¼ in by 26 ft 3½ in (p. 17).
* Match: 15 second AUTO; 3 second transition; 2 minute 15 second TELEOP; final 30 seconds are ENDGAME (p. 44).
* Starting pieces: 54 CONES and 44 CUBES; up to one preload per ROBOT; four staged pieces per ALLIANCE (p. 43).
* Outside an ALLIANCE'S COMMUNITY or LOADING ZONE, a ROBOT may control no more than one GAME PIECE (p. 61).
* Each ALLIANCE has 27 NODES arranged in 3 rows of 9. Bottom nodes accept either piece; upper nodes have 3 CUBE and 6 CONE nodes per row (pp. 25–26).
* GRID scoring: AUTO 3/4/6 and TELEOP 2/3/5 points for bottom/middle/top rows. Each LINK is 5 points; a complete GRID can supercharge nodes for 3 points each (pp. 45–47).
* Charge Station scoring: AUTO 8 DOCKED / 12 ENGAGED (one ROBOT max); TELEOP 6 DOCKED / 10 ENGAGED; PARK is 2 points (p. 47).
* Qualification RPs: 6 LINKS for SUSTAINABILITY (5 when both CO-OP GRID conditions are met), 26 AUTO and/or ENDGAME Charge Station points for ACTIVATION, 2 for a win, and 1 for a tie (p. 48).

## Simulation assumptions and limits

The engine has separate CHARGED UP project validation, match timing, piece types, GRID node placement, scoring, links, bonuses, mobility, and Charge Station decisions. The Robot Builder can set preload type, preferred GRID row, AUTO participation, and Charge Station behavior. Strategy is a simulator policy based on this manual and the user's existing 2026 simulator preferences; it is not historical 2023 strategy research.

Navigation is planar and simplified. Pieces are distributed deterministically from the manual's totals rather than exact venue marks. The model uses one-piece capacity everywhere, a conservative simplification of the manual's protected-volume exception. It does not simulate human player handoffs, physical Charge Station tilt, robot balance forces, referee judgments, or contact fouls other than the G207 calls described below. ENGAGED is probabilistic. Inputs such as speed, scoring success, intake time, row preference, and docking success are estimates, not manual-derived robot performance.

Simulation now supports 2023 saved-design alliance search, all-three-robot row/endgame choices and preselected AUTO instruction sequences. It screens candidates on shared seeds, validates three finalists and the current lineup on separate seeds against three opponent variants, and saves all three robots or applies a finalist lineup. It does not train a policy or prove a globally optimal design.

AUTO executes stored instructions; it cannot choose a different pickup from live supply. Human-player stock remains off the carpet until an allied pickup request. AUTO mobility is checked after movement on every tick, including move-only routes. Earlier results may miss these points. Batch bonus rates now exclude a match win by itself. Scoring includes the manual’s three-second assessment windows. Node placements and supercharging are node-specific.

Reliability limits: driving uses approximate bumper-clearance navigation, without full robot contact dynamics or physical station tilt. Bumper separation and G207 protected-zone contact calls are modeled; intentional damage, extension contact, pinning judgments, and human referee decisions remain outside the model. Charge Station engagement uses docked robot positions and balance tolerance, but not rigid-body tilt physics. Rankings are suitable for exploring this model, not validated predictions of competition results. Hardware effects require measured performance inputs and more validation seeds than the small default samples.
