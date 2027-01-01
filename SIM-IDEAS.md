# Crescendo and Rebuilt: results and what to run next

Written 2026-12-31. This covers the newest Rust drive-coach simulators for 2024 Crescendo and 2026 Rebuilt.
Nothing here starts until the repository cleanup is done (see [CLEANUP-PROMPT.md](CLEANUP-PROMPT.md)).

Paths starting with `R/` mean `simulation-results/discovery/season-es/`. Git ignores that folder, so its code and trained coaches
are not backed up on GitHub.

**How to read the numbers.** A margin is average points per match ahead of the named opponent. A fixture is two matches with the
colors swapped. "Handwritten" is the scripted controller, called `cycle` in 2024 and `manual` in 2026. An independent coach picks
each robot's job separately. A joint coach scores the three jobs together.

## Order of work

1. Score the Crescendo runs that were still training on December 31.
2. Crescendo: give every robot an amp, then teach an amp coach to pass.
3. Crescendo: test passing against a real defender and traffic.
4. Rebuilt: confirm the best coach on fresh matches, then find out which change helped.
5. Both games: work out why the coaches never climb.

## 2024 Crescendo

### What we know

| Coach | Margin against handwritten | Passes? | Uses the amp? |
| --- | ---: | --- | --- |
| Independent, from scratch, seed 21 | +12.0 | No | Yes |
| Independent, from scratch, seed 22 | −16.6 | No | No |
| Older independent, seeds 11, 12, 13 | −2.8, +0.2, +2.1 | No | Yes |
| Joint, from scratch, seeds 21 and 22 | −9.9, −14.4 | Seed 21 only | No |
| Joint, started with a liking for passing, seeds 21 and 22 | −13.3, −13.1 | Dropped it by the first snapshot | No |
| Joint, continued from independent seed 21, seeds 41 and 42 | +16.5, +17.2 | No | Yes |
| Independent, continued from the same coach, seeds 41 and 42 | +14.1, +15.8 | No | Yes |

The last two rows come from only 60 development fixtures, with an error of about ±1.8. The others mostly used 400, or 80 for the
older coaches. Compare across those groups with care.

- **The amp separates good coaches from bad ones.** Four of five from-scratch independent coaches found it. None of four joint
  coaches did. That is suggestive, not proven. No code fault was found that explains it.
- **Passing can be learned and can help.** Joint seed 21 learned about 15 passes and 13 completed relays per match, with fewer than 2
  stolen. Blocking its passes cost it about 5 points. It still lost to handwritten because it never amplified.
- **Starting from a good coach works best so far.** Both continued versions beat their source, by about 6 points (joint) and 4
  (independent). Joint against independent is not settled.
- **Moving the learned crowding penalty to the robot pairs** (`+crowd=pair`) fixes most of the loss from converting an independent
  coach to a joint one. The conversion starts 0.4 behind its source, not 5.4.
- **Scripted passing loses to scripted cycling.** The original relay lost by about 21 and had about 17 notes stolen. Landing notes in
  our own wing cut that to about 12. The `relay2` version lost by 9.6.

### What the recordings showed

- **Amp use.** In the recorded match only Robot 1 had an amp mechanism, so the simulator was following its robot list. S5 and T7
  cannot use the amp. The other eight can. Over 100 matches, every capable robot shared the work: 51/49 with two capable robots and
  39/31/30 with three.
- **That robot list is unrealistic.** You pointed out that all three robots on a playoff alliance can normally use the amp, and the
  two best would do it when cycling.
- **The passing coach throws to the middle.** Of about 16 pass orders per match, 11 landed at source-side midfield, 5 at amp-side
  midfield and almost none in our own amp corner.
- **Your hypothesis:** an amp coach that also learns to pass from midfield into the amp corner will overtake the normal amp coach.

### Test 1: score the finished runs

The December 31 queues trained joint and independent coaches, in normal physics and with midfield speed cut to 60%.

- Linux: `~/.t3/projects/sim-compute/runs/warm24`. Windows: `R/2024/results/followup`.
- Each is ready when its `status.txt` ends with `ALL FINISHED`.
- Use the sealed seeds **970000–970399** once. Nobody has played them. Choose the coaches and comparisons before opening them.
- Play every coach in both physics settings. Report margin, passes and completed relays per training seed.
- Do not pool Windows seeds 41 and 42 with Linux seeds 51 and 52. The joint versions started differently.
- All continued coaches share one source that was picked after seeing its result. Conclusions apply to that source.

### Test 2: amp plus passing

**Question.** Does teaching an amp coach to pass beat giving it the same extra practice?

1. Turn on `TRIAL_ALL_AMP`, which gives S5 and T7 a modest amp mechanism (1.4 s, 88% success). Those numbers are assumed.
   Keep it on for training and testing.
2. Start from the joint coaches `R/2024/results/warm/joint` s41 and s42.
3. **Teaching arm:** 20,000 calls that may change only the passing weights, then 40,000 with everything free. Give no points for passing.
4. **Control arm:** 60,000 ordinary calls from the same coaches with the same seeds.
5. Compare head to head and against handwritten on unused fixtures. Count passes by landing spot, completed relays, stolen notes, amp
   notes per robot and amplified speaker notes.

Two seeds per arm only detect a gap of about 4 points or more. Add seeds if the result is closer.

**It is partly built.** The builder was stopped on purpose, and its edits are untested:

- `R/2024/rust/trial/src` contains `TRIAL_ALL_AMP`, continuing from a joint coach, and `+train=passing`.
- `R/2024/results/amp-pass` holds the original source (`src-before`), the edits (`paused-amp-pass.patch`) and hand-set trial coaches.
- Early hand-set trials could make a strong amp coach throw 6 to 15 notes per match into the amp corner. The highest pass settings
  lost heavily. Robots also bounced notes back and forth at home, so a start that favors throws from the far half looked best.
- Those trials are a handful of matches. They are leads, not results.

**Rule to respect.** Under G414, a robot must be fully out of the opponent's wing before passing into its own wing. The simulator
also caps passes at 9 m.

### Test 3: realistic pressure on cyclers

- Undefended cycling is about right. Handwritten scores 29 TELEOP notes, against 27 to 33 for strong, lightly defended alliances.
- Einstein finals averaged about 16, from a small sample of four alliance scores. Our robots touch opponents only about 0.2 s per
  side per match, so the simulator is missing most of that pressure.
- Slowing midfield narrows the gap. The `relay2` script lost by 4.3 at 60% speed and won by 1.7 at 40%. The slowdown is a guess, and
  it favors passing by design, so **do not tune it until passing wins**.
- Build a real defender and traffic instead. Let defenders intercept passes as well as slow cyclers.

### Smaller Crescendo tests

- **Climb and trap.** Handwritten gets about 10 stage points. The coaches do not climb.
- **Another source coach.** Repeat the continued training from a different good coach.
- **Shortlist size.** The joint coach considers 14 options per robot. Test whether that hides useful combinations.
- **Pass recovery.** Time real robots collecting passed notes, including bounces and misses.
- **Stuck robots.** One test fails with midfield at 60%: a random, untrained controller stays stuck 6.4 s against a 6 s limit.

## 2026 Rebuilt

### What we know

The large run included three fixes: contact cuts accuracy to 85% without slowing fire, robots lock their wheels under defense, and
turrets shoot while moving and collecting. Each row is 400 fixtures.

| Seed | Against handwritten | Against old coaches 11, 12, 13 | Defense, robot-seconds per match | Passes per match |
| --- | ---: | ---: | ---: | ---: |
| 31 | **+115.0** | +59.6, +48.3, +33.1 | 0.1 | 354 |
| 32 | +109.1 | +57.3, +38.0, +27.6 | 0 | 320 |
| 33 | +108.0 | +55.3, +40.1, +31.6 | 0 | 333 |
| 34 | +97.9 | +51.3, +38.6, +17.4 | 0 | 324 |
| 35 | +62.2 | +43.1, +34.0, +15.9 | 97 | 0 |

- **Four of five coaches dropped defense for passing.** The old coaches spent about 120 robot-seconds per match defending.
- **Seed 35 kept defense and was weakest against handwritten.** In 60 direct fixtures each, seeds 31, 32 and 33 beat it by 21 to 24 and seed 34 tied it.
- **The old lead was partly the defense bug.** Fixing the physics alone cut the old coaches' average lead from 49.3 to 30.0.
- **We cannot say which change helped.** Physics, moving shots, joint decisions and a doubled training budget all changed together.
- **No coach climbs.** Handwritten gets about 47 points there.

### Tests to run

1. **Confirm seed 31 on fresh fixtures.** It was picked after seeing the scores.
2. **Separate the changes.** Retrain with one removed at a time: moving shots, joint decisions, then the extra budget. Use the same
   seeds and keep the corrected physics in every arm.
3. **Learn to climb.** First confirm that the coach can choose a climb with time to finish. Then start from seed 31 with a climb
   taught in the same two-stage way as Crescendo passing. Use no extra reward for climbing.
4. **Check the pass count.** About 330 passes per match drives the whole strategy. Compare feeding rate, landing spread and pickup
   speed with real robots.
5. **Vary the wheel-lock numbers.** The 1.5 m trigger, 0.25 m/s threshold and 4:1 resistance are assumptions. See whether defense
   comes back within a believable range.
6. **Rerun old browser searches that use moving-shot turrets.** Their results predate the fix.
7. **Decide whether AUTO should collect while shooting.** The browser's AUTO Shoot step does not.

## Rules for every test

- Write down the question, arms, seeds and success measure before training.
- Give the control the same starting coach, seeds, budget and physics. Change one thing.
- Reward only the official match margin.
- Keep training seeds outside 900000–999999. Seeds 965300–965699 have been used for many comparisons, so they are no longer fresh.
- Report every training seed. Do not show only the best.
- Save the physics settings, source version and command with each result.
- Watch several matches before believing a margin.

## Where things are

| Item | Location |
| --- | --- |
| Crescendo trainer and results | `R/2024` |
| Rebuilt trainer | `R/2026` |
| New Rebuilt coaches, seeds 31 to 35 | `R/2026/results/turret-joint` |
| Recorded MP4s, four files, each under 10 MB | `R/watch/new/video` |
| Replay data and viewer | `R/watch/new` |
| Match recorders, video maker and relay experiments | `R/tools/recorders` |
| Crescendo realism changes | `R/2024/results/realism/crescendo-2024-realism.patch` |
