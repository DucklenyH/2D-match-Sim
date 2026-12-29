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
// hallRounds, hallWinRate   optional championship length and win share, default 12 and .625
// actions, featureCount     policy weights are one row of features per action
// policyKey, tuningKey      robot fields that hold a learned policy or adaptive settings
// tuningNames, defaultTuning three 0-1 settings for the built-in controller
// initialPolicy(random)     a usable starting policy, {episodes, weights, ...}
// validPolicy, upgradePolicy
// prepareRobot(robot)       a validated copy that keeps hardware and AUTO; throws if invalid
// simulate(project, record, autoOnly, learning)
//                           deterministic for a seed; calls learning.onDecision(i, {action})
// presets()                 robots offered in the training tab
// describe(robot)           short hardware summary
// boundaries, teleopTick    0.1 s replay ticks: phase edges and the TELEOP start
// phase(frame, tick), clock(tick), replay(frames, tick, mix, selected)
const trainingGames=[crescendoTraining,reefTraining,rebuiltTraining]

export const hasTraining=version=>trainingGames.some(game=>game.version===version)
export function trainingGame(version=2026){
 const game=trainingGames.find(game=>game.version===version)
 if(!game)throw Error('Strategy training is not available for this game.')
 return game
}
