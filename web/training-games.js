import {crystalPhase,crystalClock,crystalBoundaries} from './crystal-caverns-ui.js'
import {crystalReplay} from './crystal-caverns-view.js'
import {crystalActions} from './drawing-data.js'
let game
export function trainingGame(){return game}
export function configure({season,presets,descriptions}){
 const labels=new Map(presets.map((r,i)=>[r.name,descriptions[i]]))
 game={
 ...season.game,project:season,confidence:1,hallWinRate:.55,
 presets:()=>structuredClone(presets),describe:r=>labels.get(r.name)??r.role,
 policyKey:'learnedCrystalPolicy',actions:crystalActions,tuningKey:'crystalTuning',
 tuningNames:['Classifier focus','Defense','Ferry'],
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
 teleopTick:181,
 phase:(_,tick)=>crystalPhase(tick),
 clock:crystalClock,
 replay:crystalReplay
}
}
