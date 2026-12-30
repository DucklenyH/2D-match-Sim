import {reefscape,simulateReef,checkReef} from './reefscape.js'
import {newReefPlayPolicy,upgradeReefPolicy,validReefPolicy,reefPlayActions,reefPlayFeatures} from './reef-policy.js'
import {reefTuningNames,defaultReefTuning} from './reef-tactics.js'
import {reefPresets} from './reef-robots.js'
import {replayFrame} from './motion.js'

// Frames are 0.1 s: AUTO, scoring delay, TELEOP, last 20 s, scoring assessment, final.
const boundaries=[0,150,180,1330,1530,1560]
export const reefTraining={
 version:2025,name:'REEFSCAPE',project:reefscape,trials:36,confidence:1,mutation:8,hallRounds:60,hallWinRate:.55,
 actions:reefPlayActions,featureCount:reefPlayFeatures.length,
 policyKey:'learnedReefPolicy',initialPolicy:newReefPlayPolicy,validPolicy:validReefPolicy,upgradePolicy:upgradeReefPolicy,
 tuningKey:'reefTuning',tuningNames:reefTuningNames,defaultTuning:defaultReefTuning,
 prepareRobot(robot){
  // Robots saved before CORAL intakes were modeled could pick up from either place.
  const checked=structuredClone({coralIntake:'Both',...robot})
  checkReef({...reefscape,robots:Array(6).fill(checked)})
  return checked
 },
 simulate:simulateReef,
 presets:reefPresets,
 describe:robot=>'L'+robot.maxLevel+' · '+(robot.coralIntake==='Both'||!robot.coralIntake?'Floor + station':robot.coralIntake)+' CORAL · NET '+Math.round(robot.netAccuracy*100)+'% · '+(robot.cage==='None'?'Park':robot.cage+' climb '+robot.dockTime.toFixed(1)+' s'),
 // [title, points, [[label, count, points], ...]] for the results overview.
 resultSections({results,frames},s){
  const r=results[s]
  return [
   ['AUTO',null,[['LEAVE',r.leave/3,r.leave],['Score after AUTO',null,frames[180].score[s]]]],
   ['CORAL, with AUTO',r.coral,[4,3,2,1].map(n=>['CORAL L'+n,r.levels[n-1]])],
   ['ALGAE',r.algae,[['NET',r.net],['PROCESSOR',r.processor]]],
   ['BARGE',r.barge,[]],
   ['Opponent fouls',r.credit,[]]
  ]
 },
 boundaries,teleopTick:181,
 phase:(frame,tick)=>['AUTO','Transition','TELEOP','Endgame','Assessment','Final'][boundaries.findLastIndex(start=>tick>=start)],
 clock:tick=>Math.ceil(Math.max(0,tick<150?150-tick:1530-Math.max(180,tick))/10),
 replay:replayFrame
}
