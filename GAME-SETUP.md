# Set up a game and find strong strategies

This guide works for any robotics game with alliances, such as FRC. It takes an agent from a game manual to a simulator whose
robots, alliances and strategies look like late-season playoffs, and shows how to notice when they do not.

The simulator is written in Rust (`cargo build --release`); only the page in `web/` is JavaScript. `RUST.md` lists the commands and explains how to write a new game. Write rules, assumptions, checks and results in `<GAME>.md`.

**The order matters.** Each part uses the one before it.

| Part | Sections | Finished when |
| --- | --- | --- |
| Understand | 0 to 3 | Rules, field, every possible action and the paper sums are written and committed |
| Build | 4 to 7 | Every action works and can be chosen, robots and driving look right |
| Check | 8 | Every check passes on the exact version you will train |
| Train and judge | 9 to 11 | Gains confirmed on unseen seeds, and explained |

If you are asked only to set up a game, stop after section 8. Always hand over `FIELD-TESTS.md` (end of section 4) as well.
If you are asked only for a design, do sections 0 to 4 and describe 5 and 6 in words, exact enough to build from without the manual.

**What good looks like, in any game:** every robot is always doing something useful, drives smoothly and keeps out of the others'
way. A strategy may differ from what you expected. Robots that bump, circle or stand around without a reason are always a fault.

**Four failures to avoid.** All can hide behind realistic total scores.

1. *Missing choices.* Training only picks from the actions you wrote. An action that does not exist, or exists in one form only,
   can never win. Section 2 prevents this.
2. *Wrong numbers in the wrong place.* One doubtful number can decide which strategy wins. Find those numbers and argue about them.
3. *Wrong robots and alliances.* Training never changes hardware. Playoff alliances are drafted: two very good robots and one
   weaker one, not three of the world's best.
4. *Bad habits in the built-in robots.* If a built-in habit loses points, any plan that switches it off looks brilliant.

**Work in a fast loop.** Build something simple, watch a few matches, fix the worst thing you see, repeat. Keep a test only if it
would catch a real fault.

## 0. Decide what evidence is allowed

- **Blind:** the manual, official kickoff material, and anything published before kickoff. Name the manual revision and the cutoff date.
  A later revision is fine for rules, but note what changed. Never open results, videos, robot reveals, code or discussion from the
  season, or other branches, result folders and run write-ups (`*-BLIND-RUN.md`) of this project. An example game in this
  repository may be read for how the code works, never for robot numbers or strategy.
  If a later manual contains facts from the season, such as raised bonus thresholds, record them and use them for no robot number.
- **Informed:** real matches are allowed. Do section 12 as well.

Log every source with its date. List what you may already remember about the season, and give each choice a reason that stands
without that memory. A game that was used to improve this guide is no longer a fully blind test of it. Say so.

A blind run still aims at the *end* of the season. Do not limit robots to what existed before kickoff. This guide quotes 2019, 2022
and 2023 as examples. If you set up one of those games blind, ignore its own figures.

## 1. Read the manual

Record season, revision, digest and updates. For every fact give the page or rule ID and the units. Mark estimates and omitted
rules. Never borrow another year's thresholds. If the manual refers to another manual for some rules, list which ones you used.
If that other manual is missing, assume the ordinary size, contact and safety rules of the sport and list each one as an assumption.

- **Look at the drawings as images**, not only at extracted text. Many positions exist only in figures.
- Draw the field in metres: starts, pieces, obstacles, clear widths and heights, targets with height and opening, protected zones.
- **Work out how the two halves relate before writing coordinates.** Some fields are mirrored across the centre line, others are
  rotated by 180°, and single elements can break the pattern. For each element list the end and the long side for red *and* for blue.
- Tabulate points by phase, bonuses, multipliers and tie rules. Separate playoff points from ranking points.
- For every award and deadline write the exact moment at which it is judged, and whether it can still be lost afterwards.
- Give every target its capacity, and what blocks, unlocks or empties it.
- Follow each piece after it is scored, missed or dropped. Who can use it next, and how often can it score?
  Who returns it, through which opening, after how long, and how much of it can robots really pick up again?
- For points that need a state (owned, balanced, full), write what happens at the exact limits, and what a sensor counts after the buzzer.
- Count supplies and preloads. List possession, robot classes, size, reach and human player limits.
- For each foul note the trigger, protected party, duration, reset and award.
- When two passages disagree, quote both, choose one, and list it as an assumption.

**Check the picture.** Draw your field from above, for both alliances, next to the manual's top view. Compare element by element and
save both. A wrong field can still be fair, so no colour-swap test will find it. Repeat this after every change of geometry.

## 2. List every possible action before you build anything

Use only the manual and the field drawing. Do this before you open or write any engine code: an existing engine only shows you what
somebody already thought of. The question is not "what will teams do?" but "what do the rules and the field allow?" Do not judge
yet. An idea that looks bad still gets a row.

**Build the list from tables, not from memory.** Ideas you think of leave gaps. Combinations do not.

1. **Zones.** Split the field into zones: around each pickup and target, each corner, along each wall, the middle, each side of each
   obstacle, every area with its own rule. For each zone and alliance: who may enter, when, what is protected, what may be done from it.
2. **Piece journeys.** For each kind of piece list every place and state: staged, with a human player, on the floor in each zone, held,
   in the air, scored, missed. Then make a table from every zone to every zone, target and partner. In each cell write all ways to
   move the piece: carry, place, throw, roll, push, drop, hand over, human player. Add the distance and the rule that allows or
   forbids it. Group cells that are truly alike. Keep long moves, moves that score nothing, and moves in several steps.
3. **Chains.** From that table list every route from source to target with one, two and three robots, also those where a robot never
   leaves its own part of the field. For each handover: where can the piece land, who can reach it there, can an opponent take it,
   and what does the receiver do while waiting?
4. **Robots without a piece.** Collect, wait, receive, clear, block, guard, push a loose piece, draw a defender away, unlock
   something, prepare the endgame.
5. **Opponents.** For every opposing action, each legal way to slow, deny, steal or undo it, and how the other side avoids that.
6. **Human players and buttons.** What they can send, hold back, throw or press, and when.
7. **Time.** Go through the list again for AUTO, each later period, the last 30 seconds and the endgame. Points often change
   between periods, so rank the targets for each period separately.
8. **Settings.** For each action: from where, to where, how far, by which route, when, how many, for whom. Each useful setting is a
   choice training must be able to change.

**AUTO needs its own list.** For every start position: which orders of pieces are reachable in time, and the best target for each
piece in AUTO points. Then what happens when a piece is gone, a pickup or shot misses, or a partner is in the way. Each case
needs a next step. All three robots keep working while there is something useful to do. Include what human players may do in AUTO.

**Make a time budget in seconds for AUTO:** each drive, pickup, alignment and release for each robot, up to the end. If one more piece
misses by a second or two, find out which part costs the time and whether a top team would accept that.

**Give every row a verdict** in `<GAME>.md`: action, start, end, settings, rule, time and points estimate, verdict.

- *Build.* Describe the action and the choices a plan must be able to make.
- *Impossible.* Quote the rule, or the size or distance that stops it.
- *Dropped.* A calculation shows that another row is better **in every situation**, or that it is worth less than about 1% of a
  typical score. "Teams would not do this" is not a reason. If you are unsure, build it.

End with the 10 to 15 whole-alliance strategies that your numbers say deserve a test, including ones that differ a lot.

**Look for what you missed.** If you can start another agent, give it only the manual, the drawing and this section, not your list.
Settle each difference. Otherwise make the journey table a second time from the targets backwards and compare.

## 3. Work out the game on paper

This tells you what good play should look like, so you can recognise when the simulator disagrees. Use the speeds and handling times
from section 4.

1. **Trip times** for every pickup-to-target pair, at realistic speed.
2. **Real value of each option:** points, minus what the opponent can gain from it, plus what it unlocks, times its success
   chance. **Then follow a miss:** where does the piece land, who gets it first, and what do they score with it?
3. **Crossovers.** Where two options are close, find the success rate or time at which the better one flips. Those numbers are your
   most important assumptions. Do not simply take the middle value for them: section 4 says how to choose.
4. **Ceiling.** Two excellent robots and one average one, whole match: pieces, targets filled, points. What is the next best use of
   time when the best targets are full?
5. **Endgame.** Points per second of each option, including the drive there, against one more cycle.
6. **Ways to divide the work** between two very good robots and a weaker one, from the chains in section 2. What would make each win?
7. **Predictions.** The scoring mix you expect from a very strong and from a good regional alliance, category by category, with a
   range. Commit it before you run any match.
8. **Many small pieces.** Single trips say little when there are hundreds. Model the flow: pieces in each zone, pickup rate falling with
   density, hopper size, launch rate, return time. Run it with ideal, medium and heavy losses, because one ideal number misleads.
9. **Targets that open and close, or points that can be taken back.** Work out what to prepare while a target is closed, when to be ready,
   and when an attack can no longer be answered. Points nobody can take back are worth more early, attacks more late.

**Test the sheet itself.** Make one input absurd and see whether the result moves as it should. A total can be right because two mistakes
cancel, so compare category by category. A sheet without positions and traffic cannot judge defence, blocking or queues. Never drop
those because it says "about zero".

If you correct a rule or the field later, keep the old sheet with its date and make a new one. Compare results only with the new one.

## 4. Design robots, people and numbers for a late-season playoff

**Start from what one robot can do.** List every job. Design your first robot to do **all** the important ones, then check that it is
buildable inside the size, height and class limits. For each limit you add, name the rule, space or physics that forces it.
"Doing two things makes it slow" and "a specialist would be faster" are guesses. Test them against each other. The same holds for third
robots: at the top level a third robot is a complete robot that is slower and less reliable, not one that lacks a whole mechanism. Three
checks that are easy to forget:

- **Is a limit really forced?** Size limits hold at one moment. Can the robot fold, expand, tilt or carry a net, and be small only where
  it must? Write "A or B, not both" only after you tried a shape that changes during the match.
- **What does an extra mechanism cost?** Weight, room and seconds. Always include one elite robot that leaves out the most expensive side
  job and spends the room on the main one, and compare them. A side job that earns less per second than the main job may vanish.
- **How fast could the main job be?** Design the extreme robot for it: widest intake, largest store, everything released at once. If
  emptying takes 5 seconds, ask what 2 seconds would need. Late-season robots go there.

Kickoff estimates
are usually too low and too specialised: in 2019 and 2023 top teams scored 25 to 38% more at Championship than at their first event.

**Roster of ten:**

| Count | Tier | What it can do |
| --- | --- | --- |
| 4 | Elite | Every important job, fast, high success. They differ in emphasis |
| 2 | Strong | Most jobs, one or two real weaknesses each |
| 4 | Third robot | About the middle of the event's field. Few jobs, slower, less reliable. Make the four different: plain scorer, helper, defender with a tough drive, reliable endgame robot |

If the rules define robot classes, every robot belongs to one and obeys its limits. Cover each class with good and average robots.

**Draft rule:** two robots from the elite and strong tiers plus one third robot. In 2019, 2022 and 2023 playoffs (144 alliances) the
second robot scored about 91% as much as the best, the third mostly 50 to 90%, and three of an event's top eight almost never
played together. Aim for a third robot that scores 50 to 80% as much as the best one when it only scores. Implement the rule as
`allianceAllowed(robots)` in the training adapter, or the trainer mixes robots at random. Order the presets so that the first three and
the next three are legal alliances. For a second level (district championship), use a strong robot as the best one.

**Numbers come from parts, not from old cycle times:** travel, alignment, pickup and release.

| Part | Elite playoff robot | Average playoff robot | Evidence |
| --- | --- | --- | --- |
| Drive speed | 15 to 18 ft/s | 12 to 15 ft/s | Good, from team binders |
| Average speed over a trip | 50 to 70% of top speed, lower on short trips | 40 to 55% | Compute it from acceleration |
| Pickup + alignment + release, together | 1.5 to 3 s, part of it while still driving | 4 to 7 s | Thin |
| Success, placing by contact | .93 to .98 | .85 to .93 | Thin |
| Success, shooting or throwing | .90 to .98, falling with distance | .60 to .85 | Thin |
| Rate, many small pieces | Launch width x feed speed / piece size, less 15 to 40% | Half of that | Compute it |
| Endgame success when tried, simple | .85 to .97 | .50 to .85 | Medium |
| Endgame success when tried, hard or in stages | .70 to .90 | .30 to .70 | Thin |
| Endgame time once there | 1.5 to 5 s, plus 1.5 to 3 s for each further stage | 5 to 12 s | Thin |
| AUTO pieces | As many as time and trips allow, minus one | Preload plus one or two | Good |

**People score too.** The best teams choose their best thrower, who practises the same few throws from one spot for months. Calculate
distance, height and opening from your own field coordinates, write them next to the value, and ask how often a trained person hits
that. Early guesses are usually too low. Give playoff human players the upper value and test the lower one, not the other way round.

**People also have a pace.** Accuracy and speed are different numbers. Work out how many pieces one person can fetch, turn and feed per minute
over a whole match, with drops, tiredness and a queue when many arrive at once. Compare the total number of pieces handled per match with
that pace. A strategy that keeps one person at the limit from start to end is suspicious.

**Give every robot bad days:** jams, a failed climb, a slow or inaccurate day of the driver, a short breakdown. Without them the best alliance
wins every match and long chains of robots look too good, because a chain stops when one link stops.

For each estimate write a low, middle and high value and one line of reason. For shots give a success at a near and a far distance. Elite robots sit between middle and high, but no robot gets
the high value for everything. **For a number that decides which option wins,** use the value that fits the level you study, say why, and
report the other side of the flip too.

### Ask people to measure what you cannot know: `FIELD-TESTS.md`

This work happens around kickoff, when the team soon has a few real game pieces and simple wooden copies of the targets. Some
of your numbers cannot be found in the manual, only guessed, but a few people can measure them in an hour. **Give the team a short list of such tests.**
It is a result of the setup, as important as the simulator. Write a first version as soon as the paper sums are done, because the team can start
the same day. Update it after checks B and G, when you know which numbers really change the strategy.

**What belongs on it.** A number that is uncertain, that can change which strategy wins, and that people can measure by hand with pieces,
a mock-up, a tape measure, a scale and a stopwatch. Go through these questions for every piece and target:

- **How much really fits?** Place pieces by hand, neatly and then carelessly, until they fall off. How many stay on, and does one more push others out?
- **How does it get harder as it fills up?** Try each next piece 10 to 20 times: success with the target empty, half full and nearly full.
- **How good and how fast are the human players?** The real throw or hand-over from the real place, by several people, also after practice and when
  tired: hit rate, and pieces per minute.
- **What does a piece do after a miss, a drop or a throw?** Where does it bounce and roll, how long until it lies still, can it get stuck?
- **How do pieces behave together?** Do they jam, stick, stack or wedge in a hopper, a chute, a corner or under a robot-sized box?
- **How hard are they to hold and to pull away?** Grip, squeeze, weight, wear after many uses, difference between new and used pieces.
- **How does a moving target react?** How many pieces or how much weight tip it, how long until it settles, does it swing back?
- **What fits past what?** Push a box of robot size through the gaps, under the bars and beside a second box.

**What does not belong on it.** Anything that needs a finished robot or a full match ("test whether defence works"), anything the
manual already answers, and numbers that change nothing. Keep it to the 5 to 10 tests that matter most, the most important first.

**Write each test so that a student can do it without asking you:**

| Part | Example of the level of detail |
| --- | --- |
| Question | How many pieces stay on the raised plate? |
| Why it matters | I assume 16. If it is 10 or fewer, the first alliance to fill it cannot be overtaken, and the plan changes from X to Y |
| You need | 12 or more pieces, a plate of the size on manual page N at the right height, 2 people |
| Do this | Numbered steps, how often to repeat, what counts as a success |
| Write down | A small empty table to fill in |
| I assume now | Low, used and high value, and the value at which the best strategy changes |

**Use the answers.** Keep each of these numbers in one named place in the code, so that a measurement can replace the guess in a minute. Measurements by the
own team are allowed in a blind run: log them with date, number of tries and who measured. Careful people by hand are better than a robot at some
things and worse at others, so say how you turn their result into a robot's number. Then repeat the checks that depend on it, and train again if the
best strategy changes. Until a test is done, call every conclusion that rests on it open.

**A target seldom goes from easy to full at one exact number.** Let the success chance fall with every piece already there, and let a careless or late
piece fall off or push another one out. If you assume that the last piece goes in as easily as the first, you miss races in which the first alliance to
fill a target has won it.

## 5. Build a match engine you can trust

Write the game as its own crate next to `rust/crystal`, implementing the `Game` and `Match` traits in `rust/sim-core/src/lib.rs`: seeded
randomness, fixed steps, every scoring category in the results. Keep drawing out of game decisions. Start from the skeleton that `RUST.md` describes, and read the example crate for the pattern.

**Keep it fast,** because training plays hundreds of thousands of matches: plain structs, small enums and fixed arrays; no allocation, text
or map lookup in the step loop; routes on the fixed field computed once; no replay data unless recording. Measure with `sim benchmark`.

- Give each target its own handling time and success chance, and check that the robot can reach it.
- Time is travel plus alignment plus handling. Respect acceleration and turning. **Good robots prepare while they drive:** they raise,
  aim and open before they arrive. Only what is left after arriving costs extra time.
- Missed, dropped and returned pieces land somewhere plausible, take time to recover, and can be picked up again by anyone.
- **A miss must cost something.** Count how many missed passes and shots are recovered and how long that takes. If nearly every missed pass
  still arrives because the receiver reaches a wide circle, pass accuracy means nothing and passing chains look far too strong.
- An award that is judged at the end can still be lost before the end.
- Fouls need a clear case that triggers them and one that just does not.

**Driving**

- Call the steering in `sim-core/src/traffic.rs` between your router and your motion step, with every robot's true velocity from one snapshot. Partners
  may share where they are going. Guess opponents' goals only from what a driver can see.
- **Give partners different places to go.** Space the working spots at each pickup and target by the real robot width, and give robots
  without a spot a waiting place off the route. Look in `sim-core` for helpers.
- Only one partner goes for each loose piece, and only if it can get there first and it is worth the trip.
- A robot must not flee from a defender. After about half a second of being held up it pushes past. Contact costs time.
- Test that a defender cannot freeze a working robot just by touching it. Training finds and uses that at once.
- Test the other side too: a good defender in the way must cost clearly more than a short bump. It blocks lanes, turns robots, spoils aim
  while shooting and forces detours. It also makes fouls, and so do the robots that push past it. If no form of defence ever pays, and fouls
  are almost zero, the model of contact is probably too kind to the attacker.
- Picking up from the floor must not be faster than loading at a station through the same mechanism. If it is, loose pieces look far too valuable.
- When two robots meet exactly evenly, the first in the list goes first. Let the seed decide which alliance is first, partners keeping their
  order. Then play identical alliances against each other: red minus blue must be zero within its range, also for AUTO alone.
- Two robots that block each other must both have a way out, and neither colour may always yield.

**Tests worth having:** deadlines just before, at and after; pieces always add up; the same seed gives the same match, recorded or not;
swapping colours over several hundred matches favours nobody; each scoring action, bonus and foul once for each colour.

## 6. Give the controller every choice a real team has

Build every *Build* row of section 2 with its settings, row by row. For each: target, start conditions, completion, interruption
and fallback. Mask impossible actions, and recheck when acting. Include both halves of every handoff, helping a partner, and standing
still when nothing else is useful. Keep the order of actions and features stable across saves.

The built-in controller compares expected net points per second, including what the opponent gains and what happens after a miss.
Give no action a made-up reward. Give it three settings that shift its priorities.

**Make the three robots one alliance.**

- Keep one shared state, updated a few times a second: jobs, claimed pieces and spots, who feeds whom, what the alliance is saving for.
  Use only what a drive team could see or say. Let jobs change, with some resistance so they do not flip back and forth.
- Hand a piece over only to a partner who has agreed to fetch it, and who is already on the way.
- For a timed or charged bonus, decide charging, saving and spending together.
- Do not start a trip that cannot finish before time runs out.

**Put the choices in a plan:** a small JSON object with jobs, where and to whom pieces go, when jobs change, bonus and endgame policy,
and each robot's AUTO start and route. If a robot's class is declared for each match, the class is a plan setting too. The engine gives each job to the robot that suits it. Write several clearly different starting
plans, from the list in section 2. **Go through the action table once more: every *Build* row needs a plan setting and a starting plan, also defence. Blocking
a passage is a choice of its own, with place, time and robot. A top robot may be the best defender, so let every robot take that job.** Every setting needs validation, a readable description, a starting plan that uses it, and a mutation
that can switch it on, off and change it. When two conditions are true at once, say which wins.

**AUTO is a list of choices, checked again after every step, not a script.** The partners share out the pieces before the start and again
whenever one is gone, a pickup or shot fails, or somebody is late. AUTO may use every action that TELEOP has, unless a rule forbids it.

**Fill in three more columns of the action table:**

- **Works:** a forced test showed the action from start to finish, with a partner if it needs one.
- **Can be chosen:** a starting plan or policy uses it, **and** training can switch it on, off and change it.
- **Forced result:** the best alliance you can build around it, against your best other plan (section 8E).

## 7. Connect the game

Use one numeric version throughout. Search for the example game's version and name, and follow every place where they appear: workspace,
binary, HTTP server, robot fields, page, drawing and tests. A complete game has a crate for rules, engine, controller, robots, plans and
replay, and page files in `web/` for drawing, robot editor, clock, phases and results overview.

The `Game` trait asks for presets, validation, description, legal alliances, starting plans, plan check, plan mutation, plan description and
robot mutation. Plans or mutations that are missing or too narrow are never trained, without a warning.

Check in the viewer: a full match, the jump to TELEOP, the last frame, the results overview, the generation comparison, and saving
and loading a robot.

## 8. Pass these checks before training

Use the built-in controller. Pair every comparison: same seeds, both colours, one change at a time, with a 95% range. About 40 seeds are
enough for a first look, 400 only where the answer is close and matters. Save the raw output next to the results.

**A failed check stops the work.** Correct the engine, the number or the paper sum, and run it again. After any change to driving,
actions, plans or rules, repeat A, C and E. A result that surprises you is not a pass because the rules allow it.

**A. Scoring mix.** Print every category for the best legal alliance and for a typical one. Compare with the ceiling and predictions from
section 3. Would a coach accept each line? Are the most valuable limited targets nearly full? Is a low-value option used a lot? Does
an option hand the opponent something?

**B. Hardware.** Give one robot a better value for each limit and doubtful number, and rank the gains. A number that gains more than about 2%
of a typical score is deciding your results. Justify it, or report the range.

**C. Repeats.** Follow single pieces through a match. If a piece scores twice because of somebody's miss, that miss rate is deciding your
results. Check it before you accept the strategy.

**D. Value of each robot.** Idle the third robot, then also the second. If the third scorer is worth as much as the first, nothing is
running out: no full targets, no queues, no traffic. Explain it or fix it.

**E. Force every strategy** from section 2 against the others, with suitable robots and settings, and partners doing their half.
- When one does badly, first watch how well it is carried out: robots waiting, dropped passes, pieces nobody fetches, two robots at one
  spot. Fix that before you believe the result.
- **Judge a plan against many other alliances, never only against a copy of itself.** Test it separately with weak, average and strong
  alliances: an average hides plans that suit only some. Include plans that give up a target the alliance would lose anyway.
- An option that looks worthless may only lack the plan in which it pays. If paper and engine disagree, measure where the time and the
  pieces really go before you drop it.
- For defence, measure what the opponents lose and what the defender gives up, fouls included. Let the third robot defend.
- **Switch off every built-in role and habit, one at a time.** If the score rises, it must be off by default.
  A habit that costs 3 points shows only with about 150 seeds and ten line-ups.
- When a plan wins, split the gain by line-up, then remove its parts one at a time and name the part that wins.
- Print how long each job and phase of a plan was in force over 40 matches. One that never runs is a fault.

**F. AUTO.** Watch one from every start position. Take away one planned piece at a time and watch again. Every piece goes to the best AUTO
target it can reach in time, and no robot stands still while there is something to do. Compare with your calculated ceiling.

**G. What would flip your conclusions.** For the two or three closest decisions, the value at which the answer changes, and whether it
is plausible.

**H. Driving.** Run `sim contact --count 40`. Partners touching under 1% of TELEOP is reachable. Look at the longest stops and
circles, and explain or fix each.
Look for robots that change their mind at every decision, loaded robots that one defender keeps from their target for more than about
10 seconds, and partners in the way at the endgame place. A good driver has a way out: the other side, another spot, another target.

**I. Watch 5 to 10 recorded matches** from both colours with varied plans and robots, against the manual and not against your own code.
Count the points of one full match by hand.

| Per alliance, playoffs in earlier seasons | District champs | Einstein | To question, not to hit |
| --- | --- | --- | --- |
| Share of pieces by best / second / third robot | 40 / 34 / 26% | similar | With a defender the third falls below 10% |
| Robots with the top endgame result | 45 to 85% | 54 to 88% | High when it is easy or very valuable |
| Points given away in fouls | 2 to 3 | 2 to 6 | If nobody ever does, force a foul |
| 10th to 90th percentile of score | 15 to 30% either side of the median | 5 to 25% | Much narrower: do robots miss, fail and get in each other's way? |

Repeat these checks after the last change of behaviour, not before it. Look also at the end of the match: pieces still held, trips started too
late, and seconds without work at the end of AUTO.

Then run `cargo test --release`. Compare the imitated policy with its built-in parent on matched seeds: they must play the same.

**The setup is finished** when the action table has no empty cell, every check above has a written result for this exact version, and
the open doubts are listed. Commit it.

## 9. Train

**Test run first:** 10 generations in its own results folder. Check that the count advances, the checkpoint reloads, only legal alliances play,
and that you can explain two or three accepted changes from replays. Then start the long run fresh. An error in field or rules found
later makes the results invalid: stop, fix, restart.

**Settings.** A change is first tested on 36 match pairs. If it gains at least one standard error, it must win again on 144 fresh pairs (72 for a
plan) by 1.64 standard errors. This keeps lucky changes out. A robot change that alters nothing in its first six pairs is replaced by another.
A Hall of earlier champions supplies part of the opponents.
- **Choose the mutation size by test.** Play about 30 random changes of a robot against their parent. If the average change loses more than about
  1 point in 100, halve it and test again. Changes that are too big only test broken robots.
- List which choices training can change: policy, tuning, plan, AUTO. If an important one is missing, add it first.
- Ten robots with 17 plans play about 3,000 matches per generation at first, later about 1,850. A plan test plays the same robots with both
  plans, 36 pairs and then 72 fresh pairs. Give no plan a bonus for being the one you expect.
- Every legal alliance plays the plan that suits its three robots; the trainer finds that out from matches. So add starting plans that only suit
  special robots, such as passing chains. A plan with different jobs must choose who does what by hardware, never by driver station.

**Run it.** Every run needs its own empty folder. From the repository root:

```powershell
target\release\sim.exe train start --until 10 --dir simulation-results\trial-01 --threads 8
target\release\sim.exe train resume --until 200 --dir simulation-results\trial-01 --threads 8
target\release\sim.exe serve --dir simulation-results\trial-01
```

A run is finished only when the printed `generation` equals the target. A process that ends early is a failure: write its error to a log,
look at the checkpoint, then resume.

**Watch progress by direct matches** against the built-in robots with the same hardware, unseen seeds and swapped colours: at generation 10,
25, and every 40 after that. Save each raw result in the run folder. Do not judge by the average score: when both sides learn to
race or block each other, scores fall although the robots play better. **Stop when these matches show no gain for 40 generations** and look
for the cause: wrong mutation size, a missing choice, a full target, or a strategy that is simply found.

## 10. Judge on unseen seeds

Freeze the start, champion and latest roster. Play each fresh seed twice with swapped colours, identical hardware on both sides and varied
line-ups. Average the two margins per seed and give mean ± 1.96 × standard deviation / √pairs. A range that crosses zero is inconclusive.
A gain that got a change accepted is biased upward, so never quote it.

- **Best alliance:** every legal alliance against six varied opponents, then the best eight against each other. Rank by wins, then margin.
- **Draft:** rank robots by contribution and let eight alliances pick 1 to 8 and back. Which third robot should the top seeds want, and why?
- Repeat checks A, C and E with the trained robots. For each behaviour that took over or vanished, find the cause by switching one thing
  at a time. "It scores less here" is not a cause. If the cause is a missing action, a limit or a flaw, fix it and train again.
- Name the part of the winning strategy that wins, as in 8E.

## 11. Report

Give the best legal alliance, what each robot does through the match, AUTO included, its scoring mix, the assumptions it depends on, and how it
changed during training. Call it the strongest strategy found in this simulator. List what did not help and what you could not check.

Copy this list into `<GAME>.md` with the evidence for each line. The work is not finished while a line is empty.

- [ ] Field drawing compared with the manual for both alliances, after the last change of geometry.
- [ ] Every action has a verdict. Every built one works, can be chosen and changed by training, and has a forced result.
- [ ] Every number that decides a strategy has a reason, a range and the value where the answer flips. Human players included.
- [ ] `FIELD-TESTS.md` lists the 5 to 10 numbers that people should measure with real pieces and mock-ups, the most important first, with the value at which the strategy changes.
- [ ] No built-in habit loses points. The winning part of the winning plan is named.
- [ ] AUTO uses the best targets, carries on when a piece is gone, and has a time budget for each robot.
- [ ] Partners rarely touch, and every long stop or circle is explained.
- [ ] Checks A to I on this exact version. A, C and E again after training.
- [ ] Every alliance follows the draft rule, and the third robot really is weaker.
- [ ] Sources dated, possible memories listed.
- [ ] Settings, seeds, match budget, raw results and commit saved.

## 12. When real matches exist

Compare only after the blind result is committed. Take score breakdowns from strong events, and compare every category, the spread, and winners
with losers. Read match analysis for roles. For each gap change one thing in the simulator and measure whether the gap closes. Fix causes, never
tune numbers until the total matches. Separate mistakes the checks should have caught from facts nobody could know at kickoff, and add only the
first kind to this guide, worded for any game.
