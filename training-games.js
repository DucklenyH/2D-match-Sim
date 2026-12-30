import {rebuiltTraining} from './rebuilt-training.js'
import {crescendoTraining} from './crescendo-training.js'
import {reefTraining} from './reef-training.js'

// Everything the shared trainer, training tab, generation replay and video export need
// to know about one game. See rebuilt-training.js for the reference adapter.
//
// version, name, project    game key, display name and a valid six-robot project
// trials                    paired trials per challenger, a multiple of 6
// confidence                optional: promote when the average gain exceeds this many standard
//                           errors, instead of requiring two thirds of trials to improve
// mutation                  optional multiplier on mutation size, default 1
// allianceAllowed(robots)   optional; true if these three robots could be one drafted alliance.
//                           Training and championships then use only such alliances. Group
//                           challenges in runs saved before this was fixed still ignore it.
// groups                    optional, e.g. {perGeneration:4,trioShare:.25,complementary:.5}
//                           New runs with six or more entries opt in. trioShare
//                           and complementary are probabilities per group.
// groupProposal(members,random)
//                           optional coordinated changes for [{robot,strategy}, ...].
//                           Return one strategy per member or null for random proposals.
//                           Strategies are {tuning:[...]}, {tuning:'default'} or {policy}.
// imitate(robot,tuning,random)
//                           optional starting policy that mimics built-in play with
//                           the given settings (an array or 'default'). Only runs
//                           with groups opt in to preserve older random streams.
// alliancePlans             optional plans for all three robots together, trained as units
//                           by alliance-plans.js in new runs. The trainer never looks inside
//                           a plan and rewards only score margin. An object with:
//  key                      robot field that carries the plan. All three robots of an alliance
//                           carry the same one and the engine gives each robot its job.
//                           A robot without the field must play the game's default plan.
//  starts()                 clearly different plans as plain JSON, the default one first
//  valid(plan)              true if the engine can play it
//  mutate(plan,donor,random) a changed plan, optionally taking parts from donor. Use only
//                           random() for chance. Invalid or unchanged results are drawn again.
//  describe(plan)           short text for people
//  perGeneration, trials    optional plan tests per generation, default 4, and paired trials
//                           in the first look, default 36. Multiples of 12 balance opponents
//                           and colours. confirmTrials is optional, default twice trials. So is
//                           branches, the number of extra lines mutated away from the
//                           known plans, default 1.
// hallRounds, hallWinRate   optional championship length and win share, default 12 and .625
// actions, featureCount     policy weights are one row of features per action
// savedFeatureCount         optional: row length of an earlier policy version. Runs saved with
//                           it keep that layout, so they train exactly as they did before
// policyKey, tuningKey      robot fields that hold a learned policy or adaptive settings
// tuningNames, defaultTuning three 0-1 settings for the built-in controller
// initialPolicy(random,version)
//                           a usable starting policy, {episodes, weights, ...}. version is
//                           that of the robot's current policy, for adapters with older runs
// validPolicy, upgradePolicy
// prepareRobot(robot)       a validated copy that keeps hardware and AUTO; throws if invalid
// simulate(project, record, autoOnly, learning)
//                           deterministic for a seed; calls learning.onDecision(i, {action})
// presets()                 robots offered in the training tab
// describe(robot)           short hardware summary
// boundaries, teleopTick    0.1 s replay ticks: phase edges and the TELEOP start
// resultSections(match,side) optional [title, points, [[label, count, points], ...]] list for the
//                           results overview at the end of a replay. Use null for no number.
// phase(frame, tick), clock(tick), replay(frames, tick, mix, selected)
const trainingGames=[crescendoTraining,reefTraining,rebuiltTraining]

export const hasTraining=version=>trainingGames.some(game=>game.version===version)
export function trainingGame(version=2026){
 const game=trainingGames.find(game=>game.version===version)
 if(!game)throw Error('Strategy training is not available for this game.')
 return game
}
