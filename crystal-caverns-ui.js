import {crystalAssumptions,crystalChoices,crystalRanges,crystalTiming} from './crystal-caverns.js'
import {crystalRobots} from './crystal-caverns-robots.js'
import {crystalReplay} from './crystal-caverns-view.js'

// Replay ticks are 0.1 s: AUTO (0-15), Transition (15-18), TELEOP (18-138), Endgame (138-153), Final (153-156).
export const crystalBoundaries=[0,...Object.values(crystalTiming).map(seconds=>seconds*10)]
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
const crystalHidden=['autoPath','crystalTuning','learnedCrystalPolicy','alliancePlan']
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

export function crystalManual(metrics){
 return '<section class="pad"><h2>CRYSTAL CAVERNS rules</h2>'+metrics({
  'Field':'54 ft 2 in × 26 ft 11 in (16.51 m × 8.21 m)','Match':'15 s AUTO + 3 s delay + 2:00 TELEOP + 15 s Endgame','CRYSTALS':'112: 48 per MINE (12/color), 16 staged',
  'Possession':'1 CRYSTAL (no bulldozing)','Auto Leave':'2','CLASSIFIER':'1 (recycles to MINE); wins 30-pt GEMSTONE access',
  'CAVE L1 / L2 (mismatch)':'AUTO 3 / 4 · TELEOP 2 / 3','CAVE L1 / L2 (color match)':'AUTO 4 / 5 · TELEOP 3 / 4',
  'GEMSTONE':'30 in Endgame (JEWELRY center)','CAVE EXIT Climb':'20 per robot (distinct brown rung)','Contact fouls':'Minor 5 / Major 15'
 })+
 '<h3>Protected zones &amp; placement</h3><p>CAVE CRYSTALS must be directly placed inside the CAVE protected zone (never shot). Robots inside protected zones (CAVE, MINE, CLASSIFIER, CAVE EXIT) are protected from opposing contact ('+Math.round(crystalAssumptions.contactCalls*100)+'% glancing contact call rate, 100% on deep entry / Climb zone / pins).</p></section>'
}

export function crystalLab(container,{getLibrary,save,saveAlliance,tryAtR1,describe,esc,notify}){
 const panel=document.createElement('section')
 panel.className='pad'
 container.append(panel)
 const pool=[...crystalRobots,...getLibrary()]
 const option=(robot,i,chosen)=>'<option value="'+i+'" '+(i===chosen?'selected':'')+'>'+esc(robot.name)+'</option>'
 panel.innerHTML='<h2>CRYSTAL CAVERNS playoff presets</h2><p>Preset roster of Elite, Strong, and Third robots. Drafted alliances require 2 upper-tier (Elite/Strong) robots + 1 Third robot.</p>'+
  '<div class="result-table"><table><thead><tr><th>Robot</th><th>Specs</th><th>Endgame</th><th></th></tr></thead><tbody>'+
  crystalRobots.map((robot,i)=>'<tr><td><b>'+esc(robot.name)+'</b></td><td>'+esc(describe(robot))+'</td><td>'+Math.round(robot.dockChance*100)+'% climb'+(robot.gemstoneChance>0?' · '+Math.round(robot.gemstoneChance*100)+'% Gemstone':'')+'</td>'+
   '<td><div class="row"><button type="button" data-try="'+i+'">Try at R1</button><button type="button" data-save="'+i+'">Save copy</button></div></td></tr>').join('')+'</tbody></table></div>'+
  '<h3>Build an alliance</h3><div class="grid">'+[0,1,2].map((chosen,slot)=>'<label>Robot '+(slot+1)+'<select data-member>'+pool.map((robot,i)=>option(robot,i,chosen)).join('')+'</select></label>').join('')+'</div>'+
  '<div class="row"><button type="button" class="primary" data-alliance>Save alliance</button></div>'
 panel.onclick=async event=>{
  const button=event.target.closest('button')
  if(!button)return
  try{
   if(button.dataset.try)await tryAtR1(crystalRobots[+button.dataset.try])
   if(button.dataset.save)save(crystalRobots[+button.dataset.save])
   if('alliance' in button.dataset)saveAlliance(Array.from(panel.querySelectorAll('[data-member]'),select=>pool[+select.value]))
  }catch(error){notify(error.message)}
 }
}

export const crystalPage={
 presets:crystalRobots,
 ranges:{...crystalRanges,preload:[0,1,1]},
 choices:crystalChoices,
 labels:crystalLabels,
 hidden:crystalHidden,
 groups:crystalGroups,
 guidance:crystalGuidance,
 select:crystalSelect,
 controller:crystalController,
 readController(robot,form){
  if(form.elements.tuning0)robot.crystalTuning=readCrystalController(form)
 },
 phase:crystalPhase,
 clock:crystalClock,
 status:crystalStatus,
 inventory:crystalInventory,
 replay:crystalReplay,
 summary:crystalSummary,
 manual:crystalManual,
 lab:crystalLab,
 possession:bot=>bot.load?'1 CRYSTAL ('+bot.loadColor+')':bot.hasGemstone?'1 GEMSTONE':'0'
}
