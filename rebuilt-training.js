import {season,checkSeason,effectiveCapacity,hasTurret,stages,boundaries} from './season.js'
import {simulateSeason} from './match2026.js'
import {newPolicy,policyActions,policyFeatures,upgradePolicy,validPolicy} from './policy.js'
import {studyProfiles} from './robot-study-model.js'
import {replayFrame} from './motion.js'

function initialPolicy(random){
 // Start with a usable scoring cycle so new mutations can compete with adaptive play.
 const policy=newPolicy(random)
 function bias(action,features){
  const offset=policyActions.indexOf(action)*policyFeatures.length
  for(const [name,value] of Object.entries(features))policy.weights[offset+policyFeatures.indexOf(name)]+=value
 }
 bias('Collect home',{nearestHomeFuel:.22,homeFuel:.06})
 bias('Collect center',{nearestCenterFuel:.22,neutralFuel:.06})
 bias('Collect far',{nearestFarFuel:.22})
 bias('Shoot',{ownHub:.12,loadWhileActive:.34,previousShoot:.24,windowLeft:-.08})
 bias('Defend scorer',{bias:.12,enemiesShooting:.22,load:-.15})
 bias('Ferry',{loadWhileInactive:.15,homeX:.14})
 return policy
}

export const rebuiltTraining={
 version:2026,name:'REBUILT',project:season,trials:6,
 actions:policyActions,featureCount:policyFeatures.length,
 policyKey:'learnedPolicy',initialPolicy,validPolicy,upgradePolicy,
 tuningKey:'teleopTuning',tuningNames:['Tempo','Defense','Raid'],defaultTuning:[0,.5,.5],
 prepareRobot(robot){
  const checked=checkSeason({...season,robots:Array(6).fill(robot)}).robots[0]
  delete checked.orders
  return checked
 },
 simulate:simulateSeason,
 presets:()=>Object.values(studyProfiles()),
 describe:robot=>effectiveCapacity(robot)+' FUEL · '+(hasTurret(robot)?'Turret':'Fixed'),
 boundaries,teleopTick:231,
 phase:frame=>stages[frame.phase],
 clock:tick=>Math.ceil(Math.max(0,(tick<200?200:1630)-tick)/10),
 replay:replayFrame
}
