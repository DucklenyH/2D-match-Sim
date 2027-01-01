# Crescendo and Rebuilt: results and what to run next

Updated 2027-01-01. This covers the Rust simulators for 2024 Crescendo (`rust/seasons/2024`) and 2026 Rebuilt (`rust/seasons/2026`). Every study has a protocol in
[docs/studies](docs/studies/README.md), which also lists the seeds and the compute. Raw results are in the ignored folder `simulation-results/studies/` of the main checkout
and are not on GitHub.

**How to read the numbers.** A margin is average points per match ahead of the named opponent. A fixture is two matches with the colors swapped. "Handwritten" is the scripted
controller, `cycle` in 2024 and `manual` in 2026. An independent coach picks each robot's job separately, a joint coach scores the three jobs together. Intervals are 95% and cover match luck
unless they say "over pairs". "Development" means matches that were looked at while building.

## Main conclusions so far

1. **Joint decisions are better than independent ones** in Crescendo, by 1.5 to 4 points from the same source coach (all six seed pairs, each in two physics settings, sealed matches).
2. **Our coaches miss two plans based on roles that real alliances used.** Laid over them by hand, both win without training:
   - Crescendo, two feeders and a finisher: +8 to +13. One camping opponent beats the fixed plan, and it passes more often than any real alliance that was scouted. Two-feeder alliances were scouted in the divisions. On Einstein only the two final matches are annotated, and they show one main feeder, in Final 1.
   - Rebuilt, the weakest scorer holds the rival zone while that hub is lit: +21 (development). It becomes a loss if real scorers push through the defender. Real Einstein defenders stayed there for most of TELEOP, not only while that hub was lit.
3. **Coaches need the ability, and not only the opponent.** In Rebuilt, a coach that may hold the rival zone gains 16 points over equal practice. A coach that only practises against that plan gains nothing
   (+0.8 ± 1.8, and -0.3 ± 2.4 in Crescendo). My first explanation, that self-play alone was the cause, was wrong.
4. **Seed 31 is confirmed** as a strong Rebuilt coach: +119.5 ± 3.9 against handwritten.

## Status of every idea

| Idea | Status | Evidence | What is missing |
| --- | --- | --- | --- |
| **Crescendo 1.** Score the finished runs | **Done** | [Protocol and results](docs/studies/crescendo-1-followup.md). 21 coaches, sealed panel used once | |
| **Crescendo 2.** Amp plus passing against equal practice | **Done.** The passing-only stage failed | [Results](docs/studies/crescendo-2-amp-pass.md). 0 of 4 taught coaches pass. 1 of 4 ordinary runs found passing unaided, and 2 of 4 runs that started with a passing nudge kept it. These three are the best Crescendo coaches (+27 to +43 against handwritten) | |
| **Crescendo 3.** Real defender and traffic | **Done** with a provisional defender | [Results](docs/studies/crescendo-3-defender.md). Learned passing +3 to +8 over its control at a real pace, the fixed plan -7 to -9 | Real delay data is thin: two annotated matches |
| **Crescendo 7, new.** Train at a real pace | **Done** | [Results](docs/studies/crescendo-7-pace.md). A coach that already passes beats equal practice by 19.3 ± 3.3. A push towards passing taught it to 0 of 4. The passers still pass more than any real alliance | |
| **Crescendo 8, new.** Do jobs appear from basic commands? | Running | [Answer key](docs/studies/crescendo-8-commands.md), closed to the builder | Human estimates, then about 7 hours on both PCs |
| **Crescendo 4, new.** Two feeders and a finisher | **Done** | [Results](docs/studies/crescendo-4-feeding.md). Hand-made plan +8 to +13 over cycling, training inside it +7.7 ± 5.3 more. One camper beats both | No real data on how passes scatter and roll |
| **Crescendo 5, new.** Switch between feeding and cycling | **Done** for the hand-set switch | [Results](docs/studies/crescendo-5-switch.md). Worst case -3 against seven opponents, cycling -14, feeding -18 | A learned switch was no better in development |
| Climb and trap | **Done** | [Results](docs/studies/climb.md). Two hand-written rows +4.1 ± 0.5, training around them only +0.5 ± 0.2 more | |
| Another source coach | **Done** | [Results](docs/studies/crescendo-6-sources.md), three sources. Joint training adds 3, 19 and 7 points, and beats independent training each time | More sources for a general number |
| Shortlist size | **Done:** costs nothing | [Check A](docs/studies/small-checks.md) | |
| Pass recovery | **Blocked** | [Real pass counts](docs/studies/crescendo-4-feeding.md#real-pass-data-found-2027-01-01), no published measurements | Somebody must time real robots and notes on carpet |
| Stuck robots at 60% midfield | **Done:** not caused by the midfield | [Check C](docs/studies/small-checks.md) | |
| Why joint runs from scratch miss the amp, new | **Done** | [Check D](docs/studies/small-checks.md) | |
| **Rebuilt 1.** Confirm seed 31 | **Done** | [Results](docs/studies/rebuilt-1-seed31.md) | |
| **Rebuilt 2.** Separate the changes | **Done** | [Results](docs/studies/rebuilt-2-ablation.md). Longer training +30 ± 24. Shooting while collecting +12 ± 18 and joint decisions +43 ± 80 are not settled | Many more seeds for the two open parts |
| **Rebuilt 3, new.** Hold the rival zone | **Done:** helps | [Results](docs/studies/rebuilt-3-zone.md). Five of five pairs, +16.2 ± 7.1 over equal practice, +6.5 ± 5.6 over the handwritten rule | Whether real scorers give way or push through: match video |
| Learn to climb | **Done:** worth almost nothing for seed 31 | [Results](docs/studies/climb.md): +1.6 ± 1.3 | |
| Check the pass count | Partly answered | See below | Nobody has published fuel passed per alliance |
| Vary the wheel-lock numbers | **Done:** they do not change the order | [Check B](docs/studies/small-checks.md) | |
| Rerun old browser searches | Fault fixed, nothing to rerun | Replay version 4. No saved search with moving-shot turrets was found | |
| AUTO collects while shooting | **Decided:** yes | [Check E](docs/studies/small-checks.md) | A combined step in the browser's editor, if wanted |
| **Both, new.** Practice opponents | **Done:** no gain in either game | [Results](docs/studies/practice-opponents.md): Rebuilt +0.8 ± 1.8, Crescendo -0.3 ± 2.4 against the practised plan | |

## 2024 Crescendo

- **The amp separates good coaches from bad ones.** From scratch, two of eight joint runs found it, and only those two beat handwritten. Four of five independent runs found it. So train
  independent robots first, then continue them as a joint coach.
- **Training with a slower midfield does not teach passing.** None of those coaches passes.
- **Passing pays only at the pace of the fastest real feeders.** With about 27 passes per match it gains 4 to 15 points in direct play, with about 23 it gains nothing. In the simulator's normal pace
  a feeder is faster than any real one counted, so gains measured there are too high.
- **Ordinary practice rarely finds passing unaided**, in 1 of 4 runs here. With a passing nudge at the start, 2 of 4 runs kept it. (This line said "3 of 8 by itself" until 2027-01-01. That was wrong.)
- **Feeding beats cycling when nobody stops it.** With rougher landings or a camper the gain shrinks or turns. Switching between the two plans is the safe choice.
- **Real alliances pass less than our plan:** 18.6 passes for two-feeder alliances in one championship division, 28 at most, against about 34 in the simulator. So +12 is probably too high.
- **G414:** a robot must be fully out of the opponent's wing before passing into its own. The simulator caps passes at 9 m.

## 2026 Rebuilt

- **Fuel is too high:** 805 per alliance with seed 31 against itself, 620 at Einstein. A scripted defender on each side brings it to 509-637, without any other change.
- **Finding the pass separates good seeds from bad ones.** Two of five independent runs and one of eight joint runs never pass fuel, and those are the weakest of their kind, except that
  joint seed 35 still wins with defense. Train at least three seeds.
- **No Einstein alliance climbed.** Seed 31 is right to skip it.
- **Passes.** Seed 31 passes about 350 fuel per match. Real counts are missing. One tracker saw 168 by a single robot in one qualification match, and a video dataset that admits to missing many
  saw 24 to 127. So 300 per alliance is possible, and 350 is at the upper end. Treat the strategy as plausible and the exact rate as unproven.
- **Which robots are assumed matters.** With hoppers 1.9 times larger, seed 35 beats seed 31 (development).
- **Low robots lost time in the trench** through a fault. `TRIAL26_TRENCH_FIX=1` repairs it and is off by default, so that old results stay comparable.

## Next, after the running studies

1. Time real robots: passes that bounce and roll (Crescendo), and what scorers do when a defender stands in their way (Rebuilt). Both decide the sign of a main conclusion.
2. Crescendo: train a coach inside the feed-or-cycle switch, with practice opponents, once landings are known better.
3. Rebuilt: train with robots like those at Einstein (`TRIAL26_SHOOT=1.6 TRIAL26_HOPPER=1.9`).

## Rules for every test

- Write down the question, arms, seeds and success measure before training.
- Give the control the same starting coach, seeds, budget and physics. Change one thing.
- Reward only the official match margin.
- Keep training seeds outside 900000-999999. Take evaluation seeds from the [ledger](docs/studies/README.md) and use each panel once.
- Report every training seed. Do not show only the best.
- Save the physics settings, source version and command with each result.
- Watch several matches before believing a margin.

## Where things are

| Item | Location |
| --- | --- |
| Trainers and tracked coaches | `rust/seasons/2024`, `rust/seasons/2026` (`policies/`) |
| Protocols, results and seeds | [docs/studies](docs/studies/README.md) |
| Raw study results, programs and coaches | `simulation-results/studies/` |
| Comparison with real Einstein matches | `simulation-results/studies/dev/einstein-2024/`, `dev/einstein-2026/` |
| Replays and viewer | `simulation-results/studies/dev/replay-audit/replays/`, `scripts/viewer.html` beside it |
| Original queues, kept unchanged | `simulation-results/discovery/season-es/`, Linux `~/.t3/projects/sim-compute/runs/warm24` |
