import {crystalChoices} from './drawing-data.js'
// Replay ticks are 0.1 s: AUTO (0-15), Transition (15-18), TELEOP (18-138), Endgame (138-153), Final (153-156).
export const crystalBoundaries=[0,150,180,1380,1530,1560]
const phases=['Autonomous','Transition','Teleop','Endgame','Final']
const phaseIndex=tick=>tick<150?0:tick<180?1:tick<1380?2:tick<1530?3:4
export const crystalPhase=tick=>phases[phaseIndex(tick)]
export const crystalClock=tick=>Math.ceil(((tick<150?150:tick<180?180:tick<1530?1530:1560)-tick)/10)

export const crystalGroups={
 scoring:['intake','mineTime','placeTime','placeAccuracy','shotRange','passAccuracy','maxCaveLevel'],
 climbing:['gemstoneTime','gemstoneChance']
}
export const crystalLabels={
 tier:'Draft tier',
 role:'Strategy preference',
 autoPlan:'AUTO program',
 endgame:'Endgame plan',
 mineTime:'MINE loading time (s)',
 placeTime:'CAVE placement time (s)',
 placeAccuracy:'CAVE / place accuracy (0–1)',
 shotRange:'CLASSIFIER shot range (ft, 0 off)',
 passAccuracy:'Passing accuracy (0–1)',
 maxCaveLevel:'Max CAVE level (1 or 2)',
 gemstoneTime:'GEMSTONE handle time (s, 0 off)',
 gemstoneChance:'GEMSTONE success (0–1)',
 dockTime:'CAVE EXIT climb time (s)',
 dockChance:'CAVE EXIT climb success (0–1)',
 preload:'Preload one CRYSTAL (0 or 1)',
 preloadColor:'Preload color',
 returnAt:'Climb lead time (s)'
}
export const crystalHidden=['autoPath','crystalTuning','learnedCrystalPolicy']
export const crystalGuidance='Robots hold one CRYSTAL (Rule 3). They choose between the MINE, loose CRYSTALS, Level 2/Level 1 CAVE poles (color-matched for +1 pt), the CLASSIFIER (1 pt + recycles to MINE + race for the 30-pt GEMSTONE), passing, defense, GEMSTONE scoring, and CAVE EXIT climbing.'

export function crystalSelect(key,value){
 return '<label>'+(crystalLabels[key]||key)+'<select name="'+key+'">'+crystalChoices[key].map(x=>'<option '+(x===value?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
}

export function crystalController(robot){
 if(robot.learnedCrystalPolicy)return '<p><b>Learned TELEOP policy</b> · '+robot.learnedCrystalPolicy.episodes+' self-play trials. It chooses every activity in TELEOP. Hardware and AUTO remain editable.</p>'
 const values=robot.crystalTuning??[.5,.35,.5]
 return '<h3>Built-in TELEOP controller</h3><div class="grid">'+['Classifier focus','Defense','Ferry'].map((name,i)=>
  '<label>'+name+' (0–1)<input required type="number" name="tuning'+i+'" min="0" max="1" step="any" value="'+values[i]+'"></label>').join('')+'</div>'
}
export const readCrystalController=form=>[0,1,2].map(i=>form.elements.namedItem('tuning'+i).valueAsNumber)

export function crystalStatus(frame,tick){
 const win=frame.gemstoneWinner
 const gem=win===0?' · Red GEMSTONE':win===1?' · Blue GEMSTONE':''
 return '<b class="red">Red Classifier '+(frame.classifier?.[0]??0)+'</b><span>15 s AUTO · 3 s transition · 2:00 TELEOP · 15 s Endgame · '+crystalPhase(tick)+gem+'</span><b class="blue">Blue Classifier '+(frame.classifier?.[1]??0)+'</b>'
}
export function crystalInventory(frame){
 return '<strong>'+frame.pieces.length+' CRYSTALS on the floor</strong><span>Red MINE '+frame.supply[0]+'</span><span>Blue MINE '+frame.supply[1]+'</span>'
}

export function crystalSummary(match,metrics){
 return '<section class="pad"><h2>CRYSTAL CAVERNS · Playoff result</h2>'+match.results.map((r,s)=>
  '<h3 class="'+(s?'blue':'red')+'">'+(s?'Blue':'Red')+' · '+r.total+' points</h3>'+metrics({
   'Auto Leave':r.leave,'AUTO CRYSTALS':r.autoCrystals,'TELEOP CRYSTALS':r.teleopCrystals,
   'CAVE L2 (Auto/Teleop)':r.crystals.autoL2+' / '+r.crystals.caveL2,
   'CAVE L1 (Auto/Teleop)':r.crystals.autoL1+' / '+r.crystals.caveL1,
   'CLASSIFIER':r.classifierCount,'GEMSTONE':r.gemstoneScored?'Scored (+30)':r.gemstoneWinner?'Unlocked (missed)':'Locked',
   'CAVE EXIT Climbs':r.climbed+' ('+r.climb+' pts)','Foul credit':r.credit,
   'Passes / Stolen':r.passes+' / '+r.stolen,
   'Qual RP (separate)':r.qualRp+' (Win '+r.winRp+', Move '+r.movement+', Sort '+r.colorSort+', Co-op '+r.coopertition+')'
  })).join('')+
  '<p>Playoffs are decided by match score. Qualification Ranking Points (Win, Movement ≥26, Color-Sort, Coopertition) are reported separately.</p></section>'
}
