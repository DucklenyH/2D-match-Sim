import {crescendoAssumptions,crescendoChoices} from './crescendo.js'
import {crescendoRobots} from './crescendo-robots.js'

// Replay ticks are 0.1 s: AUTO, scoring delay, TELEOP, last 20 s, final scoring.
export const crescendoBoundaries=[0,150,180,1330,1530,1580]
const phases=['Autonomous','Transition','Teleop','Endgame','Final']
const phaseIndex=tick=>tick<150?0:tick<180?1:tick<1330?2:tick<1530?3:4
export const crescendoPhase=tick=>phases[phaseIndex(tick)]
export const crescendoClock=tick=>Math.ceil(((tick<150?150:tick<180?180:tick<1530?1530:1580)-tick)/10)

export const crescendoGroups={
 scoring:['intake','sourceTime','alignment','shotRange','movingShot','ampTime','ampAccuracy','passAccuracy'],
 climbing:['trapTime','trapChance','harmony']
}
export const crescendoLabels={
 role:'Strategy preference',autoPlan:'AUTO program',endgame:'Endgame plan',sourceTime:'SOURCE loading time (s)',shotRange:'SPEAKER shooting range (ft)',
 movingShot:'Moving shot limit (ft/s, 0 off)',ampTime:'AMP scoring time (s)',ampAccuracy:'AMP success (0–1)',passAccuracy:'Passing accuracy (0–1)',
 trapTime:'TRAP scoring time (s)',trapChance:'TRAP success (0–1)',harmony:'Shared chain success (0–1)',dockTime:'Climb time (s)',dockChance:'Climb success (0–1)',
 preload:'Preload one NOTE (0 or 1)',returnAt:'Climb lead time (s)'
}
export const crescendoHidden=['autoPath','crescendoTuning','learnedCrescendoPolicy']
export const crescendoGuidance='Robots hold one NOTE. They choose between the SOURCE, loose NOTES, the AMP, the SPEAKER, passing over the field, defense and climbing by comparing expected points per second. The strategy preference shifts those choices. Two AMP NOTES are banked, then the HUMAN PLAYER amplifies the SPEAKER for 10 seconds or four NOTES. AUTO programs split the staged NOTES between partners: Near notes clears the wing, Centre race goes to the centre line, and Adaptive lets the alliance choose.'
export function crescendoSelect(key,value){
 return '<label>'+(crescendoLabels[key]||key)+'<select name="'+key+'">'+crescendoChoices[key].map(x=>'<option '+(x===value?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
}
// The three controller settings are edited as a group.
export function crescendoController(robot){
 if(robot.learnedCrescendoPolicy)return '<p><b>Learned TELEOP policy</b> · '+robot.learnedCrescendoPolicy.episodes+' self-play matches. It chooses every activity in TELEOP. Hardware and AUTO remain editable.</p>'
 const values=robot.crescendoTuning??[.5,.35,.5]
 return '<h3>Built-in TELEOP controller</h3><div class="grid">'+['Amp focus','Defense','Ferry'].map((name,i)=>
  '<label>'+name+' (0–1)<input required type="number" name="tuning'+i+'" min="0" max="1" step="any" value="'+values[i]+'"></label>').join('')+'</div>'
}
export const readCrescendoController=form=>[0,1,2].map(i=>form.elements.namedItem('tuning'+i).valueAsNumber)

export function crescendoStatus(frame,tick){
 return '<b class="red">'+light(frame,0)+'</b><span>15 s AUTO · 3 s transition · 2:15 TELEOP · '+crescendoPhase(tick)+'</span><b class="blue">'+light(frame,1)+'</b>'
}
const light=(frame,s)=>(s?'Blue':'Red')+(frame.amplified[s]?' AMPLIFIED '+frame.amplified[s].toFixed(1)+' s':' AMP '+frame.bank[s]+' / 2')
export function crescendoInventory(frame){
 return '<strong>'+frame.pieces.length+' NOTES on the floor</strong><span>Red SOURCE '+frame.supply[0]+'</span><span>Blue SOURCE '+frame.supply[1]+'</span>'
}
export function crescendoSummary(match,metrics){
 return '<section class="pad"><h2>CRESCENDO · Playoff result</h2>'+match.results.map((r,s)=>'<h3 class="'+(s?'blue':'red')+'">'+(s?'Blue':'Red')+' · '+r.total+' points</h3>'+metrics({
  'LEAVE':r.leave,'AUTO NOTES':r.autoNotes,'TELEOP NOTES':r.teleopNotes,'STAGE':r.stage,'Foul credit':r.credit,'AMP NOTES':r.notes.amp+r.notes.autoAmp,
  'SPEAKER plain / amplified':(r.notes.speaker+r.notes.autoSpeaker)+' / '+r.notes.amplified,'Amplifications':r.amplifications,'ONSTAGE / HARMONY':r.onstage+' / '+r.harmonyCount,
  'TRAP':r.notes.trap,'Passes':r.passes,'MELODY / ENSEMBLE':(r.melody?'Yes':'No')+' / '+(r.ensemble?'Yes':'No')})).join('')+
  '<p>Rules follow the 2024 Game Manual. Orange rings are NOTES. A yellow SPEAKER is amplified, and the lights beside the AMP show banked NOTES. Robot performance values are estimates unless CRESCENDO.md names a source.</p></section>'
}
export function crescendoManual(metrics){
 return '<section class="pad"><h2>CRESCENDO · 2024 Game Manual</h2><p>Rules come from the official 2024 manual, sections 5 to 7. Playoff averages come from published match breakdowns for 135 championship playoff matches.</p>'+metrics({
  'Field':'54 ft 3¼ in × 26 ft 11¼ in','Match':'15 s AUTO + 3 s delay + 2:15 TELEOP','NOTES':'107: 45 per SOURCE, 11 staged, 6 preloaded','Possession':'1 NOTE','LEAVE':'2',
  'AMP, AUTO / TELEOP':'2 / 1','SPEAKER, AUTO / TELEOP':'5 / 2','Amplified SPEAKER':'5','PARK / ONSTAGE':'1 / 3, 4 when SPOTLIT','HARMONY':'2 per extra robot','TRAP':'5','Foul / tech foul':'2 / 5'})+
  '<h3>Amplification</h3><p>Two AMP NOTES let the HUMAN PLAYER amplify the SPEAKER for 10 seconds or four NOTES. NOTES scored in the AMP during an amplification do not count toward the next one.</p>'+
  '<h3>Protected areas</h3><p>Opponents may not touch a robot at its PODIUM before the last 20 seconds, in its SOURCE or AMP zone, or in its STAGE zone during the last 20 seconds. The model calls '+Math.round(crescendoAssumptions.contactCalls*100)+'% of these contacts, chosen to approximate the foul points in real playoffs.</p>'+
  '<h3>What the model simplifies</h3><p>Shots, climbs and TRAP attempts use success chances. There is no NOTE flight physics, chain physics or card system. Coopertition is not modeled because playoffs do not use it.</p></section>'
}

// Simulation page: pick archetypes, save them, and build an alliance.
export function crescendoLab(container,{getLibrary,save,saveAlliance,tryAtR1,describe,esc,notify}){
 const panel=document.createElement('section')
 panel.className='pad'
 container.append(panel)
 const pool=[...crescendoRobots,...getLibrary()]
 const option=(robot,i,chosen)=>'<option value="'+i+'" '+(i===chosen?'selected':'')+'>'+esc(robot.name)+'</option>'
 panel.innerHTML='<h2>2024 playoff robots</h2><p>These robots approximate types that reached the 2024 championship playoffs. Try one at R1, save an editable copy, or combine three into a saved alliance.</p>'+
  '<div class="result-table"><table><thead><tr><th>Robot</th><th>Hardware</th><th>Climb and TRAP</th><th></th></tr></thead><tbody>'+
  crescendoRobots.map((robot,i)=>'<tr><td><b>'+esc(robot.name)+'</b></td><td>'+esc(describe(robot))+'</td><td>'+Math.round(robot.dockChance*100)+'% climb · '+Math.round(robot.trapChance*100)+'% TRAP</td>'+
   '<td><div class="row"><button type="button" data-try="'+i+'">Try at R1</button><button type="button" data-save="'+i+'">Save copy</button></div></td></tr>').join('')+'</tbody></table></div>'+
  '<h3>Build an alliance</h3><div class="grid">'+[5,6,3].map((chosen,slot)=>'<label>Robot '+(slot+1)+'<select data-member>'+pool.map((robot,i)=>option(robot,i,chosen)).join('')+'</select></label>').join('')+'</div>'+
  '<div class="row"><button type="button" class="primary" data-alliance>Save alliance</button></div>'
 panel.onclick=async event=>{
  const button=event.target.closest('button')
  if(!button)return
  try{
   if(button.dataset.try)await tryAtR1(crescendoRobots[+button.dataset.try])
   if(button.dataset.save)save(crescendoRobots[+button.dataset.save])
   if('alliance' in button.dataset)saveAlliance(Array.from(panel.querySelectorAll('[data-member]'),select=>pool[+select.value]))
  }catch(error){notify(error.message)}
 }
}
