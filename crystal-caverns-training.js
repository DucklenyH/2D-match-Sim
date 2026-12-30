import {crystalCaverns,checkCrystal,simulateCrystal} from './crystal-caverns.js'
import {crystalActions,crystalFeatures,imitateCrystal,newCrystalPolicy,upgradeCrystalPolicy,validCrystalPolicy} from './crystal-caverns-policy.js'
import {crystalPlans,describePlan,mutatePlan,validPlan} from './crystal-caverns-alliance.js'
import {crystalRobots} from './crystal-caverns-robots.js'
import {crystalBoundaries,crystalClock,crystalPhase} from './crystal-caverns-ui.js'
import {crystalReplay} from './crystal-caverns-view.js'

export const crystalTraining={
 version:2027,
 name:'CRYSTAL CAVERNS',
 project:crystalCaverns,
 trials:36,
 confidence:1,
 mutation:2,
 hallRounds:60,
 hallWinRate:.55,
 allianceAllowed(robots){
  if(!Array.isArray(robots)||robots.length!==3)return false
  const upper=robots.filter(r=>r?.tier==='Elite'||r?.tier==='Strong').length
  const third=robots.filter(r=>r?.tier==='Third').length
  return upper===2&&third===1
 },
 actions:crystalActions,
 featureCount:crystalFeatures.length,
 policyKey:'learnedCrystalPolicy',
 initialPolicy:newCrystalPolicy,
 validPolicy:validCrystalPolicy,
 upgradePolicy:upgradeCrystalPolicy,
 imitate:imitateCrystal,
 groups:{perGeneration:0,trioShare:.25,complementary:.5},
 alliancePlans:{key:'alliancePlan',starts:crystalPlans,valid:validPlan,mutate:mutatePlan,describe:describePlan},
 tuningKey:'crystalTuning',
 tuningNames:['Classifier focus','Defense','Ferry'],
 defaultTuning:[.5,.35,.5],
 prepareRobot(robot){
  const copy=structuredClone(robot)
  checkCrystal({...crystalCaverns,robots:Array(6).fill(copy)})
  return copy
 },
 simulate:simulateCrystal,
 presets:()=>structuredClone(crystalRobots),
 describe:robot=>robot.tier+' · '+robot.role+' · '+(robot.speed/.3048).toFixed(1)+' ft/s · L'+robot.maxCaveLevel+' CAVE'+
  (robot.gemstoneChance>0?' · Gemstone':'')+' · '+Math.round(robot.dockChance*100)+'% climb',
 // [title, points, [[label, count, points], ...]] for the results overview.
 resultSections({results},s){
  const r=results[s],c=r.crystals
  return [
   ['AUTO',r.leave+r.autoCrystals,[['LEAVE',r.leave/2,r.leave],['CAVE L2',c.autoL2],['CAVE L1',c.autoL1],['CLASSIFIER',c.autoClassifier]]],
   ['TELEOP',r.teleopCrystals,[['CAVE L2',c.caveL2],['CAVE L1',c.caveL1],['CLASSIFIER',c.classifier]]],
   ['ENDGAME',r.climb+r.gemstone,[['CAVE EXIT climbs',r.climbed,r.climb],['GEMSTONE',c.gemstone,r.gemstone]]],
   ['Opponent fouls',r.credit,[]]
  ]
 },
 boundaries:crystalBoundaries,
 teleopTick:crystalBoundaries[2]+1,
 phase:(_,tick)=>crystalPhase(tick),
 clock:crystalClock,
 replay:crystalReplay
}
