import {reefChoices,reefRanges,coralIntakes} from './reefscape.js'
import {reefPresets,reefPresetBasis} from './reef-robots.js'
import {mountReefPlanner} from './reef-planner.js'
import {reefLab} from './reef-lab.js'
import {crescendoChoices,crescendoRanges} from './crescendo.js'
import {crescendoRobots} from './crescendo-robots.js'
import {crescendoReplay} from './crescendo-view.js'
import {crescendoTraining} from './crescendo-training.js'
import {crescendoClock,crescendoController,crescendoGroups,crescendoGuidance,crescendoHidden,crescendoInventory,crescendoLab,crescendoLabels,crescendoManual,crescendoPhase,crescendoSelect,crescendoStatus,crescendoSummary,readCrescendoController} from './crescendo-ui.js'
import {chargedLab} from './charged-lab.js'
import {mountChargedPlanner} from './charged-planner.js'
import {replayFrame} from './motion.js'
import {mountPlanner} from './planner.js'
import {presetOf,strategyKeys,sameDesign,saveDesign,assignDesign} from './robots.js'
import {choices,ranges,stages,boundaries,outpostPlans,hasTurret,shotLimit,terrain,fuelCapacity,effectiveCapacity} from './season.js'
import {setupCombinationSearch,setupRobotMatchup} from './compare.js'
import {display,limitsFor,readInput,internal} from './units.js'
import {neutralCount} from './arena.js'
import {draw} from './field.js'
import {createSimRunPanel} from './sim-run-ui.js'
import {createRobotStudyWorkspace} from './robot-study-ui.js'
import {mountTraining,mountGenerationReplay} from './strategy-ui.js'
import {hasTraining} from './training-games.js'
import {studyProfiles} from './robot-study-model.js'
import {initRebuiltPhysics} from './rebuilt-physics-wasm.js'
import {createMatchCues} from './match-cues.js'
import {createOnlineWorkspace,invitedRoom} from './online-ui.js'
const $=s=>document.querySelector(s), main=$('main'), dialog=$('dialog')
const esc=v=>String(v).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;')
const icons={
 Field:'M2 5h20v14H2z M12 5v14 M2 9h4v6H2 M22 9h-4v6h4 M15 12a3 3 0 1 0-6 0a3 3 0 1 0 6 0',
 Robot:'M4 7h16v13H4z M12 7V3 M10 3h4 M8 12v2 M16 12v2 M2 11v5 M22 11v5',
 Alliance:'M15 21v-2a6 5 0 0 0-12 0v2 M13 7a4 4 0 1 0-8 0a4 4 0 1 0 8 0 M17 4q6 3 0 7 M17 15q5 1 4 6',
 Strategy:'M8 17a3 3 0 1 0-6 0a3 3 0 1 0 6 0 M8 17h4q5 0 5-6V3 M12 8l5-5 5 5 M3 3l5 5 M8 3L3 8',
 Simulation:'M8 3h8 M10 3v7l-7 10q0 1 2 1h14q2 0 2-1l-7-10V3 M7 15h10',
 Online:'M3 9a14 14 0 0 1 18 0 M6 12a9 9 0 0 1 12 0 M9 15a4.5 4.5 0 0 1 6 0 M12 19h.01',
 Optimization:'M3 5h18 M3 12h18 M3 19h18 M7 3v4 M17 10v4 M9 17v4',
 Compare:'M4 20v-7 M11 20V4 M18 20V9',
 Saved:'M2 6h8l2 3h10l-2 11H2z',
 Manual:'M5 3h10l4 4v14H5z M9 11h6 M9 15h6 M14 3v5h5',
 pencil:'M4 20l4-1 12-12-3-3L5 16z M14 7l3 3',
 save:'M4 3h13l4 4v14H4z M8 3v6h8V3 M8 21v-8h9v8',
 sun:'M16 12a4 4 0 1 0-8 0a4 4 0 1 0 8 0 M12 2v2 M12 20v2 M2 12h2 M20 12h2 M5 5l1 1 M18 18l1 1 M5 19l1-1 M18 6l1-1',
 reset:'M4 10a8 8 0 1 1 1 7 M4 4v6h6',
 step:'M5 5l11 7-11 7z M19 5v14',play:'M6 4l13 8-13 8z',pause:'M8 5v14 M16 5v14',
 plus:'M12 4v16 M4 12h16',expand:'M3 9V3h6 M21 9V3h-6 M3 15v6h6 M21 15v6h-6',
 path:'M3 18h5q5 0 5-5t5-5h3 M17 4l4 4-4 4',chev:'M8 5l7 7-7 7'}
function icon(k){return '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+icons[k]+'"/></svg>'}
function btn(action,label,symbol='',cls=''){return '<button type="button" class="'+cls+'" data-a="'+action+'" title="'+(label||action)+'">'+(symbol?icon(symbol):'')+label+'</button>'}
function api(path,project,count){
 return requestJSON(path,project?{project,count}:undefined)
}
async function requestJSON(path,body){
 const res=await fetch('/'+path,body?{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}:{})
 const data=await res.json().catch(()=>null)
 if(!res.ok)throw Error(data?.error??'The simulator returned HTTP '+res.status+'.')
 if(data===null)throw Error('The simulator returned an unreadable response.')
 return data
}
async function initialize(){
 const [{defaults,limits,roles,season,games,local}]=await Promise.all([
  api('config'),
  initRebuiltPhysics().catch(()=>{})
 ])
const rebuilt=()=>p.game.version===2026
const chargedUp=()=>p.game.version===2023
const reef=()=>p.game.version===2025
const crescendo=()=>p.game.version===2024
let directing=false
let p=structuredClone(season),match=null,tick=0,selected=0,playing=false,speed=1,paths=true,page='Simulation',timer
const matchCues=createMatchCues()
let onlineWorkspace
const gameSessions=new Map()
const storageWarnings=new Set()
function readSavedList(key,valid){
 try{
  const data=JSON.parse(localStorage.getItem(key)??'[]')
  if(!Array.isArray(data))throw Error('Expected a saved list')
  const entries=data.filter(valid)
  if(entries.length!==data.length)notifyStorageIssue(key)
  return entries
 }catch(error){notifyStorageIssue(key);return []}
 }
function notifyStorageIssue(key){
 if(storageWarnings.has(key))return
 storageWarnings.add(key)
 queueMicrotask(()=>alertText('Some saved data could not be opened.'))
}
const isNamedRobot=entry=>entry!==null&&typeof entry==='object'&&typeof entry.name==='string'&&entry.name.trim().length>0
let loadVersion=0
const id=i=>(i<3?'R':'B')+(i%3+1),color=i=>i<3?'red':'blue'
const badge=i=>'<b class="badge '+color(i)+'">'+id(i)+'</b>'
const clock=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0')
function alertText(msg){$('#toast').textContent=msg;clearTimeout(timer);timer=setTimeout(()=>$('#toast').textContent='',4200)}
function nav(){
 document.body.classList.toggle('light',localStorage.mode!=='dark')
 $('header').innerHTML='<strong class="app-brand"><img src="/miss-daisy.png" alt="Team 341 Miss Daisy">2D match Sim</strong><div class="push"></div>'+btn('theme','','sun')+
  '<label class="game-picker"><select id="gameYear" aria-label="FRC game" title="Choose an installed game. Add another year by providing its manual in chat.">'+
  (!games.some(game=>game.version===p.game.version)?'<option value="'+p.game.version+'">Legacy demo project</option>':'')+
  games.map(game=>'<option value="'+game.version+'" '+(game.version===p.game.version?'selected':'')+'>'+game.year+' · '+esc(game.name)+'</option>').join('')+
  '<option disabled>More years added through chat</option></select></label>'
 $('#gameYear').onchange=async e=>{
  const picker=e.target,game=games.find(game=>game.version===+picker.value)
  if(!game||game.version===p.game.version)return
  picker.disabled=true
  try{await load(structuredClone(gameSessions.get(game.version)?.project??game.project),page==='Field Simulator'?page:'Simulation')}
  catch(error){alertText(error.message)}
  finally{if(picker.isConnected){picker.value=p.game.version;picker.disabled=false}}
 }
 $('.game-picker').hidden=local===false||page==='Online play'
 const libraryNav=rebuilt()||local===false?{}:{Library:['Manual '+p.game.version]}
 const workspace=local===false?['Online play']:['Simulation',...(hasTraining(p.game.version)?['Strategy training']:[]),'Field Simulator','Online play',...(rebuilt()?[]:['Robot Builder'])]
 $('aside').innerHTML=Object.entries({Workspace:workspace,...libraryNav}).map(([k,v])=>'<small>'+k+'</small>'+v.map(l=>btn('go:'+l,l,l.split(' ')[0],page===l?'active':'')).join('')).join('')+'<footer><i></i> Local engine</footer>'
}
function heading(extra=''){
 main.innerHTML='<div class="title"><h1>'+page+'</h1><div class="push"></div>'+extra+'</div>'
}
function field(){
 directing=false
 heading((hasTraining(p.game.version)?btn('generations','Compare generations','Strategy'):'')+(rebuilt()?btn('match-sound',matchCues.enabled?'Sound on':'Sound off')+btn('lineups','Edit lineups','Alliance'):''))
 const last=match.frames.length-1
 main.insertAdjacentHTML('beforeend','<div class="layout"><section class="arena"><div id="score"></div><canvas aria-label="Match field"></canvas><div class="controls"><div class="row"><span id="elapsed"></span><input type="range" aria-label="Match timeline" id="seek" min="0" max="'+last+'"><span>'+clock(last/10)+'</span></div><div class="row">'+btn('reset','','reset')+btn('play','','play','primary')+btn('step','','step')+'<select id="speed" aria-label="Playback speed">'+[.5,1,2,4,8,16].map(n=>'<option '+(n===speed?'selected':'')+' value="'+n+'">'+n+'×</option>').join('')+'</select><div class="push"></div>'+btn('paths','Paths','path',paths?'active':'')+btn('expand','','expand')+'</div></div></section><div class="rail"><section><h3>Alliance monitor</h3><div id="list"></div></section><section id="inspect"></section></div></div>')
 if(rebuilt())$('.arena').insertAdjacentHTML('beforeend',strategyTimelineMarkup(match,p.robots))
 alliancePanel()
 if(rebuilt()){
  $('.controls').insertAdjacentHTML('afterend','<div class="row orders"></div>')
  $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory"></div>')
  main.insertAdjacentHTML('beforeend','<section class="pad"><h2>Qualification result · Final</h2>'+summary()+humanPlayerSummary()+'<h3>Referee log · Full match</h3>'+(match.events.filter(e=>e.msg.startsWith('G')).map(e=>btn('jump:'+e.tick,clock(e.tick/10)+' · '+id(e.i)+' · '+e.msg)).join('')||'<p>No automatic calls.</p>')+'<p>Model estimates using TU22. Click a robot to inspect it. Yellow numbers show carried FUEL. Orange rings indicate defenders.</p></section>')
 }else if(reef()){
  $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory"></div>')
  main.insertAdjacentHTML('beforeend',reefSummary())
 }else if(crescendo()){
  $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory"></div>')
  main.insertAdjacentHTML('beforeend',crescendoSummary(match,metrics))
 }else if(chargedUp()){
  $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory charged-inventory"></div>')
  main.insertAdjacentHTML('beforeend',chargedSummary())
 }
 $('#seek').oninput=e=>{directing=false;playing=false;tick=+e.target.value;paint()}
 $('.strategy-timeline')?.addEventListener('click',e=>{
  const segment=e.target.closest('[data-strategy-tick]')
  if(segment){directing=false;playing=false;selected=Number(segment.dataset.strategyRobot);tick=Number(segment.dataset.strategyTick);paint()}
 })
 $('#speed').onchange=e=>speed=+e.target.value
 $('canvas').onclick=async e=>{
  const box=e.target.getBoundingClientRect()
  if(directing){
   const next=structuredClone(p),r=next.robots[selected],start=tick
   r.orders=(r.orders||[]).filter(o=>o.t!==start)
   r.orders.push({t:start,intake:directing==="collect",x:e.offsetX/box.width*p.game.width,y:e.offsetY/box.height*p.game.height})
   directing=false
   try{if(await load(next)){tick=start;playing=true;run.last=performance.now();paint()}}
   catch(err){alertText(err.message);if(page==='Field Simulator')paint()}
   return
  }
  const i=match.frames[tick].bots.findIndex(b=>Math.abs(e.offsetX/box.width*p.game.width-b.x)<.55&&Math.abs(e.offsetY/box.height*p.game.height-b.y)<.55)
  if(i>=0){selected=i;paint(false)}
 }
 paint()
}
let mix=0
function drawReplay(){
 let frame=match.frames[tick]
 if((chargedUp()||reef())&&mix>0&&tick<match.frames.length-1){
  const next=match.frames[tick+1]
  frame={...frame,bots:frame.bots.map((b,i)=>({...b,x:b.x+(next.bots[i].x-b.x)*mix,y:b.y+(next.bots[i].y-b.y)*mix,angle:b.angle+(next.bots[i].angle-b.angle)*mix}))}
 }
 draw($('canvas'),p.game,rebuilt()?replayFrame(match.frames,tick,mix,selected):crescendo()?crescendoReplay(match.frames,tick,mix):frame,p.robots,paths)
}
const strategyKinds=['AUTO','Collect','Shoot','Ferry','Defend','Travel','Align','Wait','Recover','Climb','Other']
function strategyKind(frame,robot){
 const mode=robot.mode??'',intent=robot.intent??'',action=robot.action??''
 if(frame.phase===0)return 'AUTO'
 if(action==='Climbing'||action==='Climbed')return 'Climb'
 if(action==='Repair')return 'Recover'
 if(action==='Waiting'||action==='Assessment')return 'Wait'
 if(action==='Aiming'||action==='Aligning')return 'Align'
 if(mode==='Relay'||action==='Feeding'||/relay|supply teammate/i.test(intent))return 'Ferry'
 if(mode==='Defense'||/defend|disrupt|pressure active/i.test(intent)||/defending|pressing|guarding/i.test(action))return 'Defend'
 if(action==='Intaking'||action==='Loading'||/collect|reserve|stockpile/i.test(intent))return 'Collect'
 if(action==='Scoring'||/deliver|scoring allowance/i.test(intent))return 'Shoot'
 if(/driving|returning|staging|outpost|releasing|searching|collecting/i.test(action))return 'Travel'
 if(frame.phase>=8)return 'Other'
 return 'Other'
}
function strategyTimelineMarkup(data,robots){
 const last=data.frames.length-1
 const labels=[[0,'0:00'],[200,'0:20'],[230,'0:23'],[330,'0:33'],[580,'0:58'],[830,'1:23'],[1080,'1:48'],[1330,'2:13'],[1630,'2:43'],[last,'2:46']]
 const lanes=robots.map((robot,i)=>{
  const frames=data.frames,segments=[],kinds=frames.map(frame=>strategyKind(frame,frame.bots[i]))
  // Ignore brief one or two frame action transitions so the overview stays readable.
  for(let pass=0;pass<3;pass++){
   let start=0
   for(let t=1;t<=kinds.length;t++)if(t===kinds.length||kinds[t]!==kinds[start]){
    if(t-start<=8&&start>0&&t<kinds.length)kinds.fill(kinds[start-1],start,t)
    start=t
   }
  }
  let start=0,kind=kinds[0]
  for(let t=1;t<kinds.length;t++){
   const next=kinds[t]
   if(next!==kind){segments.push({start,end:t,kind});start=t;kind=next}
  }
  segments.push({start,end:kinds.length,kind})
  return '<div class="strategy-lane-row"><span class="strategy-name">'+badge(i)+esc(robot.name)+'</span><span class="strategy-lane" role="group" aria-label="'+esc(robot.name)+' strategy timeline">'+segments.map(segment=>{
   const width=(segment.end-segment.start)/last*100
   const reason=frames[segment.start]?.bots[i]?.reason||frames[segment.start]?.bots[i]?.intent||segment.kind
   return '<button type="button" class="strategy-segment kind-'+segment.kind.toLowerCase()+'" style="left:'+segment.start/last*100+'%;width:'+width+'%" data-strategy-tick="'+segment.start+'" data-strategy-robot="'+i+'" aria-label="'+esc(robot.name)+': '+segment.kind+', '+clock(segment.start/10)+' to '+clock(Math.min(last,segment.end)/10)+'. Why: '+esc(reason)+'" title="'+segment.kind+' · '+clock(segment.start/10)+'–'+clock(Math.min(last,segment.end)/10)+' · '+esc(reason)+'"></button>'
  }).join('')+'<i class="strategy-cursor"></i></span><span class="strategy-current" data-current-robot="'+i+'"></span></div>'
 }).join('')
 const ticks=labels.map(([at,label])=>'<span style="left:'+at/last*100+'%">'+label+'</span>').join('')
 return '<section class="strategy-timeline"><div class="strategy-timeline-head"><h3>Robot strategy timeline</h3><span>Click a segment to jump to that match moment</span></div><div class="strategy-legend">'+strategyKinds.map(kind=>'<span><i class="kind-'+kind.toLowerCase()+'"></i>'+kind+'</span>').join('')+'</div><div class="strategy-lanes">'+lanes+'</div><div class="strategy-tick-row">'+ticks+'</div></section>'
}
function paint(reset=true){
 if(reset)mix=0
 const g=p.game,f=match.frames[tick],last=match.frames.length-1
 drawReplay()
 const phase=rebuilt()?stages[f.phase]:crescendo()?crescendoPhase(tick):(chargedUp()||reef())?tick<150?'Autonomous':tick<180?'Transition':tick<1530?tick>=(reef()?1330:1230)?'Endgame':'Teleop':'Final':tick===last?'Final':tick<g.auto*10?'Autonomous':tick<(g.auto+g.teleop)*10?'Teleop':'Endgame'
 const remaining=crescendo()?crescendoClock(tick)*10:reef()?(tick<150?150:tick<180?180:tick<1530?1530:1560)-tick:rebuilt()?(tick<230||tick>=1630?(boundaries[f.phase+1]??1660):1630)-tick:last-tick
 if(rebuilt())$('.statusbar').innerHTML='<b class="red">Red HUB '+(f.active[0]?'active':'off')+'</b><span>'+ (f.phase===9?'Complete':Math.ceil((boundaries[f.phase+1]-tick)/10)+'s left in '+phase)+(f.phase===2?' · '+(f.first?'Blue':'Red')+' off first':'')+'</span><b class="blue">Blue HUB '+(f.active[1]?'active':'off')+'</b>'
 $('#score').innerHTML='<div class="red"><em></em>Red<span>'+f.score[0]+'</span></div><center>'+clock(Math.ceil(remaining/10))+'<small>'+phase+'</small></center><div class="blue"><span>'+f.score[1]+'</span>Blue<em></em></div>'
 if(rebuilt())$('.inventory').innerHTML='<strong><i></i>'+neutralCount(f)+' neutral FUEL</strong><span>4 BUMPs · 15°</span><span>4 TRENCHES · 22.25 in clearance</span>'
 if(reef()){
  $('.statusbar').innerHTML='<b>REEFSCAPE</b><span>15 s AUTO · 3 s transition · 2:15 TELEOP</span><b>'+phase+'</b>'
  $('.inventory').innerHTML='<strong>Live supply</strong><span>Red '+f.supply[0]+' CORAL</span><span>Blue '+f.supply[1]+' CORAL</span><span>'+f.pieces.filter(piece=>piece[2]==='Algae').length+' floor ALGAE</span>'
 }
 if(crescendo()){
  $('.statusbar').innerHTML=crescendoStatus(f,tick)
  $('.inventory').innerHTML=crescendoInventory(f)
 }
 if(chargedUp()){
  const phaseName=tick<150?'AUTO':tick<180?'TRANSITION':tick<1230?'TELEOP':tick<1530?'ENDGAME':'SCORING ASSESSMENT'
  $('.statusbar').innerHTML='<b>CHARGED UP</b><span>15 s AUTO · 3 s TRANSITION · 2:15 TELEOP</span><b>'+phaseName+'</b>'
  const pieces=f.pieces||[],held=f.bots.reduce((sum,b)=>{if(b.loadType==='Cone')sum.cones+=b.load;else if(b.loadType==='Cube')sum.cubes+=b.load;return sum},{cones:0,cubes:0})
  const cones=pieces.filter(piece=>piece[2]==='Cone').length+held.cones,cubes=pieces.filter(piece=>piece[2]==='Cube').length+held.cubes
  $('.charged-inventory').innerHTML='<strong>GAME PIECES</strong><span><i class="cone-piece"></i> CONES <b>'+cones+'</b></span><span><i class="cube-piece"></i> CUBES <b>'+cubes+'</b></span><span>54 CONES · 44 CUBES AT START</span>'
 }
 $('#elapsed').textContent=clock(tick/10);$('#seek').value=tick
 $('#seek').style.setProperty('--done',tick/last*100+'%')
 if(rebuilt()){
  document.querySelectorAll('.strategy-cursor').forEach(cursor=>cursor.style.left=tick/last*100+'%')
  document.querySelectorAll('[data-current-robot]').forEach(label=>{
   const i=Number(label.dataset.currentRobot),bot=f.bots[i]
   label.textContent=strategyKind(f,bot)
   label.className='strategy-current kind-'+strategyKind(f,bot).toLowerCase()
  })
 }
 $('[data-a=play]').innerHTML=icon(playing?'pause':'play')
 $('#list').innerHTML=f.bots.map((b,i)=>'<button data-a="bot:'+i+'" class="'+(selected===i?'selected':'')+'">'+badge(i)+esc(p.robots[i].name)+'<span class="push">'+b.action+'</span><u>'+b.points+'</u></button>').join('')
 const b=f.bots[selected],r=p.robots[selected]
 if(rebuilt()){
  $('.orders').innerHTML=btn('direct',directing?'Cancel':(tick===0?'8 s override ':'Drive ')+id(selected),'path',directing?'active':'')+(!directing&&(tick===0||tick>=230&&tick<1630)?btn('collect','Drive + intake','plus'):'')+(tick===0?btn('go:Robot Builder','Edit AUTO','path'):'')+'<span>'+(directing?'Click the field for an 8 s target':(r.orders?.length||0)+(r.orders?.length===1?' order':' orders')+' · 8 s each')+'</span>'+(r.orders?.length?btn('clear','Clear '+id(selected)):'')
  $('canvas').style.cursor=directing?'crosshair':'pointer'
 }
 $('#inspect').innerHTML='<h3>'+badge(selected)+esc(r.name)+'<div class="push"></div>'+btn('go:Robot Builder','Edit','chev')+'</h3>'+metrics({'Speed':display('speed',Math.abs(b.v)).toFixed(1)+' ft/s','Possession':reef()?(b.coral??0)+' CORAL · '+(b.algae??0)+' ALGAE':b.load+' / '+r.capacity,'Scored':b.scored,'Decision':b.intent||b.mode||r.role,...(crescendo()?{'Why':b.reason||'Following the match plan','Collected':b.collected,'Passed':b.passed,'Fouls':b.fouls}:{}),...(rebuilt()?{'Why':b.reason||'Following the current TELEOP role','Collected':b.collected,...(b.transferred?{'Relayed':b.transferred}:{}),'Fouls':b.fouls,'Surface':b.surface}:{})})
}
function metrics(data){return '<div class="metrics">'+Object.entries(data).map(([k,v])=>'<div><span>'+k+'</span><b>'+v+'</b></div>').join('')+'</div>'}
function run(now){
 if(playing){
  // Preserve the sub-tick time even when a frame spans multiple ticks.
  const elapsed=Math.max(0,now-run.last)
  run.last=Math.max(now,run.last)
  mix+=elapsed*speed/100
  const steps=Math.floor(mix)
  mix-=steps
  if(steps){
   const previous=tick
   tick=Math.min(match.frames.length-1,tick+steps)
   if(rebuilt())matchCues.advance(previous,tick)
   if(tick===match.frames.length-1){playing=false;mix=0}
   paint(false)
  }else if((rebuilt()||chargedUp()||reef()||crescendo())&&now-(run.drawn||0)>33){drawReplay();run.drawn=now}
 }
 requestAnimationFrame(run)
}
requestAnimationFrame(run)
const labels={maxLevel:'Highest CORAL level (1–4)',algaeTime:'ALGAE removal time (s)',netAccuracy:'NET scoring success (0–1)',humanAccuracy:'Human NET accuracy (0–1)',turret:'Rotating turret (12 FUEL/s max)',movingShotSpeed:'Moving shot limit (ft/s, 0 off)',name:'Robot name',capacity:'Capacity',accuracy:'Scoring success (0–1)',auto:'Run AUTO',role:'Strategy preference',route:'Preferred crossing',preload:'Preload one game piece',height:'Stowed height (in)',source:'First supply',autoClimb:'AUTO L1 attempt',autoReturn:'AUTO return lead (s)',level:'Final climb level (0 off)',dockTime:'Charge Station time (s)',dockChance:'Charge Station success (0–1)',returnAt:'Endgame return lead (s)',speed:'Top speed (ft/s)',acceleration:'Acceleration (ft/s²)',size:'Bumper width (in)',skill:'Driver speed factor',intake:'Intake cycle (s)',throughput:'Scoring cycles per second',alignment:'Alignment (s)',range:'Shot distance (ft)',guard:'Guard distance (ft)',failure:'Failure probability',recovery:'Recovery (s)',start:'Start distance (ft)',width:'Field length (ft)',blockSize:'Block side (ft)',protectedDepth:'Protected depth (ft)'}
const unitKey=k=>!rebuilt()&&!crescendo()&&k==='height'?'fieldHeight':k
const bounds=k=>crescendo()&&k==='preload'?[0,1,1]:crescendo()&&crescendoRanges[k]?crescendoRanges[k]:reef()&&k==='preload'?[0,1,1]:reef()&&reefRanges[k]?reefRanges[k]:k==='movingShotSpeed'?[0,3]:chargedUp()&&k==='returnAt'?[1,30]:(rebuilt()?ranges[k]:null)||limits[k]
function input(key,val){
 if(['autoPath','learnedReefPolicy','reefTuning','autoRoutes',...crescendoHidden].includes(key))return ''
 if(key==='coralIntake')return '<label>CORAL pickup<select name="coralIntake"><option value="">Original play style</option>'+coralIntakes.map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select><small>A pickup choice turns on the playoff controller.</small></label>'
 if(crescendo()&&crescendoChoices[key])return crescendoSelect(key,val)
 if(reef()&&reefChoices[key])return '<label>'+({coralLevel:'Preferred CORAL level',algaeGoal:'ALGAE goal',stationPreference:'Supply station',cage:'Cage height',humanPlan:'Human-player ALGAE plan',role:'Strategy preference'}[key]||key)+'<select name="'+key+'">'+reefChoices[key].map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
 if(rebuilt()&&choices[key])return '<label>'+(labels[key]||key)+'<select name="'+key+'">'+choices[key].map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
 if(chargedUp()&&key==='feedPlan')return '<label>Human player supply<select name="feedPlan">'+['Hold for handoff','Single station feed'].map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
 if(chargedUp()&&key==='preloadType')return '<label>Preload type<select name="preloadType">'+['Cone','Cube'].map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
 if(chargedUp()&&key==='nodePreference')return '<label>Preferred GRID row<select name="nodePreference">'+['Bottom','Middle','Top'].map(x=>'<option '+(x===val?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'
 const [min,max,int]=limitsFor(unitKey(key),bounds(key))
 val=display(unitKey(key),val)
 const base='name="'+key+'" '
 return '<label>'+(crescendo()&&crescendoLabels[key]?crescendoLabels[key]:(!rebuilt()&&!crescendo()&&key==='height'?'Field width (ft)':(reef()&&key==='dockTime'?'Cage climb time (s)':reef()&&key==='dockChance'?'Cage climb success (0–1)':labels[key]))||key.replace(/[A-Z]/g,l=>' '+l.toLowerCase()))+(key==='role'?'<select '+base+'>'+roles.map(r=>'<option '+(val===r?'selected':'')+'>'+r+'</option>').join('')+'</select>':typeof val==='boolean'?'<input '+base+'type="checkbox" '+(val?'checked':'')+'>':'<input required '+base+(min!=null?'type="number" min="'+min+'" max="'+max+'" step="'+(int||'any')+'"':'maxlength="36"')+' value="'+esc(val)+'">')+'</label>'
}
function humanPlayerSummary(){
 const humans=match.frames.at(-1)?.humans
 if(!humans?.some(human=>human.released||human.thrown))return ''
 return '<h3>Human players</h3>'+humans.map((human,side)=>'<p><b class="'+(side?'blue':'red')+'">'+(side?'Blue':'Red')+'</b> · '+human.released+' released · '+human.scored+' / '+human.thrown+' FUEL scored from throws</p>').join('')
}
function summary(){
 return match.results.map((r,s)=>'<h3 class="'+(s?'blue':'red')+'">'+(s?'Blue':'Red')+' · '+r.total+' pts</h3>'+metrics({FUEL:r.fuel,TOWER:r.tower,'Foul credit':r.credit,RP:r.rp,Energized:r.bonus[0]?'Yes':'No',Supercharged:r.bonus[1]?'Yes':'No',Traversal:r.bonus[2]?'Yes':'No'})).join('')
}
function reefSummary(){
 return '<section class="pad"><h2>REEFSCAPE · Match result</h2>'+match.results.map((r,s)=>'<h3 class="'+(s?'blue':'red')+'">'+(s?'Blue':'Red')+' · '+r.total+' points</h3>'+metrics({'CORAL':r.coral,'ALGAE':r.algae,'LEAVE':r.leave,'BARGE':r.barge,'Foul credit':r.credit,'Ranking points':r.rp,'L1 / L2 / L3 / L4':r.levels.join(' / '),'PROCESSOR / NET':r.processor+' / '+r.net,'Coopertition':r.coop?'Yes':'No'})).join('')+'<p>Rules from the 2025 manual with Team Updates. Navigation, mechanism success and human-player accuracy are simulation assumptions.</p></section>'
}
function manualReef(){
 heading()
 main.insertAdjacentHTML('beforeend','<section class="pad"><h2>2025 REEFSCAPE · manual</h2><p>Rules follow the 2025 game manual with Team Updates 01–21. Playoff presets are approximations built from public match data and team documents, listed in REEFSCAPE.md.</p>'+metrics({'Field':'57 ft 6⅞ in × 26 ft 5 in','Match':'15 s AUTO + 3 s transition + 135 s TELEOP','CORAL at start':'126','ALGAE at start':'18','Possession':'1 CORAL and 1 ALGAE','AUTO CORAL L1–L4':'3 / 4 / 6 / 7','TELEOP CORAL L1–L4':'2 / 3 / 4 / 5','PROCESSOR / NET':'6 / 4','LEAVE':'3 per robot','Park / shallow / deep':'2 / 6 / 12','Minor / major foul':'2 / 6'})+'<h3>Qualification bonuses</h3><p>AUTO: all three robots LEAVE and at least one CORAL. CORAL: seven at each level, or seven at three levels with Coopertition. Coopertition: two ALGAE in each PROCESSOR. BARGE: 16 points. Win: 3 RP; tie: 1 RP. These are the thresholds in the supplied edition (pages 47–50).</p><h3>What the model simplifies</h3><p>Nominal layout comes from pages 19–28 and staging from pages 45–46. REEF clearance uses a conservative circular collision envelope around the hexagon. Robot dynamics use planar acceleration, braking and bumper separation. Placement, NET shots and cage attachment use editable success probabilities; there is no 3D manipulator or hanging-body solver. Failed CORAL lands on the floor. Human players receive ALGAE from the opposing PROCESSOR and hold, return or shoot it during TELEOP.</p><p>Automatic contact checks cover protected REEF/BARGE zones, protected cage interaction, AUTO crossing contact and multiple defenders. Subjective referee judgments, cards and entanglement are not modeled. Pins count only while a defender holds a robot still. The search evolves builds and AUTO routes, then learns TELEOP decisions through self-play against baseline and archived alliances. Learned policies are checked against the untrained finalists on fresh seeds. The search ranks policies inside this model; it does not establish real-world optimality.</p></section>')
}

function chargedSummary(){
 return '<section class="pad"><h2>CHARGED UP · Qualification result</h2>'+match.results.map((r,s)=>'<h3 class="'+(s?'blue':'red')+'">'+(s?'Blue':'Red')+' · '+r.total+' pts</h3>'+metrics({'GRID points':r.grid,'Charge Station points':r.charge,Mobility:r.mobility,Links:r.links,'CO-OP GRID pieces':r.coop,'Ranking Points':r.rp,'Sustainability bonus':r.bonus[0]?'Yes':'No','Activation bonus':r.bonus[1]?'Yes':'No'})).join('')+'<p>Simulated from the supplied 2023 CHARGED UP Game Manual. Performance and strategy are model assumptions.</p></section>'
}
const libraryKey=(version=p.game.version)=>'drivebase.robots.'+version
function library(version=p.game.version){
 const base=(games.find(game=>game.version===version)?.project??defaults).robots[0]
 return readSavedList(libraryKey(version),isNamedRobot).map(r=>assignDesign(base,r,version).robot)
}
function saveSearchBuild(robot,version=2026){
 const list=library(version)
 let index=1,name
 do{name=robot.name.slice(0,23)+' · Build '+index++}while(list.some(saved=>saved.name.toLowerCase()===name.toLowerCase()))
 const updated=saveDesign(list,{...robot,name},version)
 localStorage.setItem(libraryKey(version),JSON.stringify(updated))
 alertText('Saved '+name+' to Robot Builder. Select it under Edit alliances in Field Simulator.')
 return name
}
const allianceKey=(version=p.game.version)=>'drivebase.alliances.'+version
function savedAlliances(version=p.game.version){
 return readSavedList(allianceKey(version),entry=>typeof entry?.name==='string'&&(version===2025?reefChoices.humanPlan:version===2024?['Standard']:outpostPlans).includes(entry.plan)&&
  Array.isArray(entry.robots)&&entry.robots.length===3&&entry.robots.every(robot=>robot===null||isNamedRobot(robot)))
  .map(entry=>({...entry,id:entry.id??'legacy:'+entry.name}))
}
function completeAlliances(version=p.game.version){
 return savedAlliances(version).filter(alliance=>alliance.robots.length===3&&alliance.robots.every(Boolean))
}
function saveSearchAlliance(team,plan,version=2026){
 const list=savedAlliances(version)
 let index=1
 while(list.some(alliance=>alliance.name==='Optimized alliance '+index))index++
 const name='Optimized alliance '+index
 list.push({id:crypto.randomUUID(),name,plan,robots:team.map(robot=>presetOf(robot,version))})
 localStorage.setItem(allianceKey(version),JSON.stringify(list))
 alertText('Saved '+name+'. Load it under Alliance lineups in Field Simulator.')
 return name
}
function designStats(r){
 return display('speed',r.speed).toFixed(1)+' ft/s · '+r.capacity+' capacity · '+(rebuilt()?Math.min(r.throughput,shotLimit(r)):r.throughput)+(reef()?' placements/s · ':' shots/s · ')+Math.round(r.accuracy*100)+'% accuracy'
}
function robotBuilder(openIndex=-1,template=p.robots[selected],allianceSlot=null){
 const list=library(),version=p.game.version
 const alliances=[2024,2025,2026].includes(version)?savedAlliances():[]
 const alliance=allianceSlot?alliances[allianceSlot.index]:null
 const allianceRobot=alliance?.robots[allianceSlot.slot]
 const original=alliance?allianceRobot??{...games.find(g=>g.version===version).project.robots[allianceSlot.slot],name:''}:openIndex<0?template:list[openIndex]
 const model=presetOf(original,version)
 const editing=Boolean(allianceRobot)||openIndex>=0
 heading(btn('lineups','Edit alliances','Alliance'))
 const groups=[
  ['Drivetrain',['size','height','speed','acceleration','skill']],
  ['Intake and scoring',['throughput','accuracy',...(reef()?['intake','alignment','maxLevel','algaeTime','netAccuracy']:crescendo()?crescendoGroups.scoring:[]),...((chargedUp()||reef()||crescendo())?[]:['range']),'turret','movingShotSpeed']],
  ['Climbing and reliability',['dockTime','dockChance',...(crescendo()?crescendoGroups.climbing:[]),'failure','recovery']],
  ['Match strategy',strategyKeys(version)]
 ]
 if(rebuilt()){
  model.capacity=effectiveCapacity(model);model.alignment=.1;model.intake=.05;model.returnAt=Math.min(8,model.returnAt)
  model.preload=Math.min(model.preload,model.capacity)
  model.turret??=Boolean(model.movingShotSpeed)
  model.movingShotSpeed??=internal('movingShotSpeed',4)
  model.throughput=Math.min(model.throughput,shotLimit(model))
 }
 if(reef())model.coralIntake??=''
 const r=model
 const guidance=crescendo()?crescendoGuidance:reef()?'REEFSCAPE robots align to individual branches, clear ALGAE, cycle through CORAL STATIONS, and time their cage climb. One CORAL and one ALGAE may be held at once. The alliance human-player plan is taken from its first robot. AUTO executes only your programmed commands.':rebuilt()?'Robots read FUEL supply, teammate activity and opposing shooters to choose their next job. The strategy preference guides those choices. Cycle fills capacity. Rapid targets six FUEL. Stockpile collects and stages for the next scoring window. Raid favors far-side FUEL. Defense tracks an opponent. Hybrid scores when active and defends when inactive. Relay launches FUEL from its current location toward the home zone. Longer shots lose accuracy. Turrets can shoot while driving. Intake is fixed at 0.05 s and auto-alignment at 0.1 s.':chargedUp()?'Robots collect one CONE or CUBE at a time outside the COMMUNITY and LOADING ZONE, carry it to a compatible GRID NODE, then score. Node preference, AUTO, mobility, and endgame Charge Station behavior are modeled for CHARGED UP.':'Cycle fills capacity. Rapid delivers one piece. Defense guards after AUTO. Adaptive defends when ahead by more than eight points.'
  const policy=crescendo()?crescendoController(r):reef()&&r.learnedReefPolicy?'<p><b>Learned TELEOP policy</b> · '+r.learnedReefPolicy.episodes+' self-play matches. '+(r.learnedReefPolicy.version===2?'It chooses CORAL levels, pickups, ALGAE, defense and the climb':'Decisions use time remaining, score, held pieces, REEF availability and teammate activity')+'. AUTO remains your programmed route.</p>':rebuilt()?'<h3>TELEOP decisions</h3>'+(r.learnedPolicy?'<p><b>Learned policy active</b> · '+r.learnedPolicy.episodes+' training matches. It chooses fuel regions, shooting, defensive targets, and ferrying from live match conditions, and commits for about three seconds. Motion and aiming still use the simulator controllers. Hardware and AUTO remain editable.</p>':r.teleopTuning?'<p>Uses decision priorities tested in Simulation.</p>':'')+'<label class="adaptive"><input type="checkbox" name="adaptive" '+(r.policy?'checked':'')+'>Use a custom playbook by HUB activity and score</label><div class="grid modes">'+
    ['Active · tied or ahead','Active · behind','Inactive · tied or ahead','Inactive · behind'].map((name,j)=>'<label>'+name+'<select name="mode'+j+'">'+choices.role.map(x=>'<option '+(x===(r.policy?.[j]||r.role)?'selected':'')+'>'+x+'</option>').join('')+'</select></label>').join('')+'</div>':''
 const options=list.map((r,i)=>'<div class="saved-robot-row"><button type="button" data-design="'+i+'" class="'+(openIndex===i?'active':'')+'">'+esc(r.name)+'</button><button type="button" class="remove-design" data-remove-design="'+i+'" aria-label="Delete '+esc(r.name)+'">×</button></div>').join('')
 const allianceOptions=alliances.map((entry,index)=>'<div class="alliance-design-group"><div class="saved-alliance-row"><b>'+esc(entry.name)+(entry.robots.every(Boolean)?'':' · Incomplete')+'</b><button type="button" class="rename-alliance" data-rename-alliance="'+index+'" aria-label="Rename '+esc(entry.name)+'" title="Rename alliance">'+icon('pencil')+'</button><button type="button" class="remove-design" data-remove-alliance="'+index+'" aria-label="Delete '+esc(entry.name)+'">×</button></div>'+entry.robots.map((robot,slot)=>
  '<div class="saved-robot-row"><button type="button" data-alliance-edit="'+index+':'+slot+'" class="'+(allianceSlot?.index===index&&allianceSlot.slot===slot?'active':'')+'">'+badge(slot)+esc(robot?.name??'Empty station · New robot')+'</button>'+
  (robot?'<button type="button" class="remove-design" data-remove-alliance-robot="'+index+':'+slot+'" aria-label="Delete '+esc(robot.name)+' from '+esc(entry.name)+' R'+(slot+1)+'">×</button>':'')+'</div>'+
  (!robot&&list.length?'<select class="fill-alliance-slot" data-fill-alliance-slot="'+index+':'+slot+'" aria-label="Fill '+esc(entry.name)+' R'+(slot+1)+'"><option value="">Fill with a saved robot</option>'+list.map((design,i)=>'<option value="'+i+'">'+esc(design.name)+'</option>').join('')+'</select>':'')).join('')+'</div>').join('')
 const libraryPanel='<section class="designs"><h3>Saved robots</h3><button id="fresh">'+icon('plus')+'New robot</button>'+options+
  (list.length?'':'<p>Save your first design to use it on either alliance.</p>')+
  (allianceOptions?'<h3>Saved alliance robots</h3>'+allianceOptions:'')+
  (reef()?'<h3>Playoff presets</h3>'+reefPresets().map((r,i)=>'<button data-preset="'+i+'">'+esc(r.name)+'</button>').join(''):'')+
  '<h3>Copy from lineup</h3>'+p.robots.map((r,i)=>'<button data-copy="'+i+'">'+badge(i)+esc(r.name)+'</button>').join('')+'</section>'
 const shotRangeField=rebuilt()?'<label>Shooting range (ft)<input type="number" name="shotRange" min="0" max="'+display('shotRange',ranges.shotRange[1])+'" step="any" value="'+(display('shotRange',model.shotRange)??'')+'" placeholder="Default"><small>0 removes the distance limit. All shots must start in the alliance zone.</small></label>':''
 const fields=groups.map(([title,keys])=>'<h3>'+title+'</h3>'+(title==='Match strategy'?'<p>'+guidance+'</p>':'')+'<div class="grid">'+keys.filter(k=>k in model).map(k=>input(k,model[k])).join('')+(title==='Intake and scoring'?shotRangeField:'')+'</div>').join('')
 main.innerHTML+='<div class="workshop">'+libraryPanel+'<section class="pad"><h2>'+(alliance?'Edit '+esc(alliance.name)+' · R'+(allianceSlot.slot+1):openIndex<0?'New design':'Edit saved robot')+'</h2>'+
  (alliance?'<p>'+(allianceRobot?'Edits save automatically to this station in the saved alliance.':'Build a robot for this empty station. The alliance is available for matches when all three stations are filled.')+'</p>':'<p>Hardware and strategy are saved together in this browser. Assign a saved design in Field Simulator. Existing lineups keep their copies.</p>')+
  '<form id="designForm">'+input('name',model.name)+fields+(rebuilt()?'<p data-capacity-readout></p>':'')+policy+'<div class="row">'+(editing?'<span id="autosaveStatus" role="status">Edits save automatically</span>':'<button class="primary">'+icon('save')+'Save robot</button>')+
  '<button type="button" id="applyStation">Apply to '+id(selected)+'</button>'+(allianceRobot?'<button type="button" id="duplicate">Copy as new robot</button>':openIndex<0?'':'<button type="button" id="duplicate">Duplicate</button>')+'</div></form></section></div>'
 function show(index,source,slot=null){main.innerHTML='';robotBuilder(index,source,slot)}
 $('#fresh').onclick=()=>show(-1,{...(rebuilt()?season.robots[0]:p.robots[selected]),name:''})
 for(const el of main.querySelectorAll('[data-copy]'))el.onclick=()=>show(-1,p.robots[+el.dataset.copy])
 for(const el of main.querySelectorAll('[data-preset]'))el.onclick=()=>show(-1,reefPresets()[+el.dataset.preset])
 for(const el of main.querySelectorAll('[data-design]'))el.onclick=()=>show(+el.dataset.design)
 for(const button of main.querySelectorAll('[data-remove-design]'))button.onclick=()=>{
  const index=+button.dataset.removeDesign,saved=library(version)
  const name=saved[index].name
  if(!confirm('Delete '+name+' from Saved robots?'))return
  saved.splice(index,1)
  localStorage.setItem(libraryKey(version),JSON.stringify(saved))
  if(alliance)show(-1,undefined,allianceSlot)
  else show(index===openIndex?-1:openIndex-Number(index<openIndex))
 }
 for(const button of main.querySelectorAll('[data-rename-alliance]'))button.onclick=()=>{
  const index=+button.dataset.renameAlliance
  dialog.innerHTML='<h2>Rename alliance</h2><form><label>Alliance name<input name="allianceName" required maxlength="36"></label><p role="status"></p><div class="row"><button class="primary">Save name</button><button type="button" data-a="close">Cancel</button></div></form>'
  const form=dialog.querySelector('form'),field=form.elements.allianceName
  field.value=alliances[index].name
  form.onsubmit=event=>{
   event.preventDefault()
   const name=field.value.trim(),saved=savedAlliances()
   const status=form.querySelector('[role=status]')
   if(!name){status.textContent='Enter an alliance name.';return}
   if(saved.some((entry,i)=>i!==index&&entry.name.toLowerCase()===name.toLowerCase())){
    status.textContent='An alliance already uses this name.'
    return
   }
   try{
    saved[index].name=name
    localStorage.setItem(allianceKey(version),JSON.stringify(saved))
    alliances[index].name=name
    button.closest('.saved-alliance-row').querySelector('b').textContent=name+(saved[index].robots.every(Boolean)?'':' · Incomplete')
    button.setAttribute('aria-label','Rename '+name)
    main.querySelector('[data-remove-alliance="'+index+'"]').setAttribute('aria-label','Delete '+name)
    if(allianceSlot?.index===index)main.querySelector('.workshop .pad h2').textContent='Edit '+name+' · R'+(allianceSlot.slot+1)
    dialog.close()
   }catch(error){status.textContent=error.message}
  }
  dialog.showModal()
  field.select()
 }
 for(const button of main.querySelectorAll('[data-remove-alliance]'))button.onclick=()=>{
  const index=+button.dataset.removeAlliance,saved=savedAlliances()
  if(!confirm('Delete '+saved[index].name+' and its three saved slots?'))return
  saved.splice(index,1)
  try{localStorage.setItem(allianceKey(version),JSON.stringify(saved))}catch(error){alertText(error.message);return}
  if(allianceSlot&&allianceSlot.index!==index){
   show(-1,undefined,{...allianceSlot,index:allianceSlot.index-Number(index<allianceSlot.index)})
  }else show(openIndex)
 }
 for(const picker of main.querySelectorAll('[data-fill-alliance-slot]'))picker.onchange=()=>{
  if(picker.value==='')return
  const [index,slot]=picker.dataset.fillAllianceSlot.split(':').map(Number)
  const saved=savedAlliances()
  saved[index].robots[slot]=presetOf(library(version)[+picker.value],version)
  try{localStorage.setItem(allianceKey(version),JSON.stringify(saved))}catch(error){alertText(error.message);return}
  show(-1,undefined,{index,slot})
 }
 for(const button of main.querySelectorAll('[data-remove-alliance-robot]'))button.onclick=()=>{
  const [index,slot]=button.dataset.removeAllianceRobot.split(':').map(Number)
  const saved=savedAlliances(),entry=saved[index]
  if(!confirm('Remove '+entry.robots[slot].name+' from '+entry.name+' R'+(slot+1)+'?'))return
  entry.robots[slot]=null
  try{localStorage.setItem(allianceKey(version),JSON.stringify(saved))}catch(error){alertText(error.message);return}
  if(allianceSlot)show(-1,undefined,allianceSlot)
  else show(openIndex)
 }
 for(const el of main.querySelectorAll('[data-alliance-edit]'))el.onclick=()=>{
  const [index,slot]=el.dataset.allianceEdit.split(':').map(Number)
  show(-1,undefined,{index,slot})
 }
 const form=$('#designForm')
 const previewProject=alliance?{...p,robots:[...alliance.robots.map((robot,i)=>robot??games.find(g=>g.version===version).project.robots[i]),...p.robots.slice(3)],outpost:[alliance.plan,p.outpost?.[1]??outpostPlans[0]]}:p
 const planner=rebuilt()?mountPlanner(form,model,allianceSlot?.slot??selected,read,previewProject,api):reef()?mountReefPlanner(form,model,allianceSlot?.slot??selected,read,previewProject,api):chargedUp()?mountChargedPlanner(form,model,selected,read,p,api):null
 if(rebuilt()){
  const f=form.elements
  function sync(){
   form.querySelector('.modes').style.display=f.adaptive.checked?'grid':'none'
   const tall=+f.height.value>display('height',terrain.clearance)
   Array.from(f.route.options).find(option=>option.value==='Trench').disabled=tall
   if(tall&&f.route.value==='Trench')f.route.value='Bump'
   f.movingShotSpeed.disabled=!f.turret.checked
   f.throughput.max=f.turret.checked?12:30
   if(f.turret.checked&&+f.throughput.value>12)f.throughput.value=12
   model.size=internal('size',+f.size.value,model.size)
   model.height=internal('height',+f.height.value,model.height)
   const physical=fuelCapacity(model)
   model.capacity=Math.min(physical,model.storageLimit??physical)
   form.querySelector('[data-capacity-readout]').textContent=model.capacity+' FUEL · '+(model.storageLimit===undefined?'size-derived':'storage limit')+' · 0.05 s intake · 0.1 s auto-alignment'
   f.preload.max=Math.min(8,model.capacity)
  }
  form.addEventListener('input',sync)
  sync()
 }
 $('#applyStation').onclick=async()=>{
  if(!form.reportValidity())return
  const next=structuredClone(p)
  next.robots[selected]=assignDesign(next.robots[selected],read(),version).robot
  try{await load(next)}catch(err){alertText(err.message)}
 }
 function read(){
  const r={...model}
  for(const k of Object.keys(model)){
   if(k==='policy'||k==='autoPath'||k==='teleopTuning'||k==='learnedPolicy'||k==='learnedReefPolicy'||k==='reefTuning'||k==='autoRoutes'||crescendoHidden.includes(k))continue
   if(rebuilt()&&['capacity','intake','alignment','shotRange'].includes(k))continue
   const field=form.elements.namedItem(k)
   if(!field)continue
   r[k]=field.type==='checkbox'?field.checked:field.type!=='number'?field.value:readInput(unitKey(k),field.valueAsNumber,model[k],bounds(k))
  }
  if(rebuilt()){
   if(r.storageLimit!==undefined)r.storageLimit=Math.min(r.storageLimit,fuelCapacity(r))
   r.capacity=effectiveCapacity(r);r.intake=.05;r.alignment=.1
   const range=form.elements.shotRange
   if(range.value==='')delete r.shotRange
   else r.shotRange=readInput('shotRange',range.valueAsNumber,model.shotRange,ranges.shotRange)
  }
  if(rebuilt()&&form.elements.adaptive.checked)r.policy=Array.from({length:4},(_,j)=>form.elements.namedItem('mode'+j).value)
  else delete r.policy
  if(!r.turret){delete r.turret;delete r.movingShotSpeed}
  if(crescendo()&&form.elements.tuning0)r.crescendoTuning=readCrescendoController(form)
  if(planner){delete r.autoPath;if(planner.path)r.autoPath=planner.path}
  if(reef()){
   if(!r.coralIntake)delete r.coralIntake
   // An edited route replaces the preset's routes for all three starting positions.
   if(planner?.changed)delete r.autoRoutes
  }
  return r
 }
 if(allianceRobot||openIndex>=0)$('#duplicate').onclick=()=>{if(form.reportValidity()){const robot=read();show(-1,{...robot,name:robot.name.trim().slice(0,29)+' copy'})}}
 const autosaveStatus=$('#autosaveStatus')
 let lastSaved=JSON.stringify(presetOf(original,version))
 function persist(){
  if(!form.checkValidity()){
   if(autosaveStatus)autosaveStatus.textContent='Finish editing to save'
   return
  }
  try{
   const robot=read()
   if(robot.preload>robot.capacity)throw Error('FUEL capacity must cover preloaded FUEL.')
   if(alliance){
    const saved=savedAlliances()
    const design=saveDesign([],robot,version)[0]
    const json=JSON.stringify(design)
    if(json!==lastSaved){
     saved[allianceSlot.index].robots[allianceSlot.slot]=design
     localStorage.setItem(allianceKey(version),JSON.stringify(saved))
     lastSaved=json
    }
    if(!editing){show(-1,undefined,allianceSlot);return}
    const entry=main.querySelector('[data-alliance-edit="'+allianceSlot.index+':'+allianceSlot.slot+'"]')
    entry.innerHTML=badge(allianceSlot.slot)+esc(design.name)
    entry.nextElementSibling?.setAttribute('aria-label','Delete '+design.name+' from '+alliance.name+' R'+(allianceSlot.slot+1))
   }else{
    const saved=library(version)
    const updated=saveDesign(saved,robot,version,openIndex)
    const design=updated[openIndex<0?saved.length:openIndex]
    const json=JSON.stringify(design)
    if(json!==lastSaved||!editing){
     localStorage.setItem(libraryKey(version),JSON.stringify(updated))
     lastSaved=json
    }
    if(!editing){show(saved.length);return}
    main.querySelector('[data-design="'+openIndex+'"]').textContent=design.name
    main.querySelector('[data-remove-design="'+openIndex+'"]').setAttribute('aria-label','Delete '+design.name)
   }
   autosaveStatus.textContent='Saved'
  }catch(error){
   if(autosaveStatus)autosaveStatus.textContent=error.message
   else alertText(error.message)
  }
 }
 if(editing){
  form.addEventListener('input',persist)
  form.addEventListener('change',persist)
  form.addEventListener('autopathchange',persist)
 }
 form.onsubmit=e=>{e.preventDefault();persist()}
}
function alliancePanel(){
 const list=library(),version=p.game.version
 const profiles=version===2026?Object.values(studyProfiles()):version===2025?reefPresets():version===2024?crescendoRobots:[]
 const alliances=[2024,2025,2026].includes(version)?completeAlliances():[]
 const staged=[null,null]
 function savedLineupSelector(side){
  if(!alliances.length)return ''
  return '<label class="outpost-picker">Saved alliance<select id="savedAlliance'+side+'"><option value="">Choose a saved alliance</option>'+alliances.map((alliance,i)=>'<option value="'+i+'">'+esc(alliance.name)+' · '+esc(alliance.plan)+'</option>').join('')+'</select></label>'
 }
 function station(r,i){
  const current=list.findIndex(d=>sameDesign(d,r,version))
  const profile=profiles.findIndex(d=>sameDesign(d,r,version))
  const profileOptions=profiles.map((d,j)=>'<option value="profile:'+j+'" '+(current<0&&profile===j?'selected':'')+'>'+esc(d.name)+'</option>').join('')
  const savedOptions=list.map((d,j)=>'<option value="'+j+'" '+(current===j?'selected':'')+'>'+esc(d.name)+'</option>').join('')
  return '<div class="station"><div class="row">'+badge(i)+'<select aria-label="'+id(i)+' robot" id="slot'+i+'">'+
   (current<0&&profile<0?'<option value="-1">Current · '+esc(r.name)+'</option>':'')+
   (profileOptions?'<optgroup label="'+(version===2025?'Playoff presets':'Concept presets')+'">'+profileOptions+'</optgroup>':'')+
   (profiles.length&&savedOptions?'<optgroup label="Saved robots">'+savedOptions+'</optgroup>':savedOptions)+
   '</select></div><p id="spec'+i+'"></p><div id="warn'+i+'"></div></div>'
 }
 main.insertAdjacentHTML('beforeend','<section class="pad alliance-panel" id="alliancePanel"><h2>Alliance lineups</h2><p>'+(profiles.length?'Choose a preset or saved robot for any station. Keep the same seed and lineup to compare one swap at a time.':list.length?'Choose a robot for each station. You can use the same design more than once. Saved strategies follow each robot. Replacing a robot clears that station’s drive orders.':'Save designs in Robot Builder to add them to the six selectors below. Your current lineup is still available.')+'</p><form id="lineup"><div class="lineups">'+
  [0,3].map(start=>'<section><h3 class="'+color(start)+'">'+(start?'Blue':'Red')+' alliance</h3>'+savedLineupSelector(start/3)+(version===2026?
    '<label class="outpost-picker">Human player strategy<select id="outpost'+(start/3)+'">'+outpostPlans.map(plan=>'<option '+(plan===(p.outpost?.[start/3]??outpostPlans[0])?'selected':'')+'>'+plan+'</option>').join('')+'</select></label>':'')+p.robots.slice(start,start+3).map((r,i)=>station(r,start+i)).join('')+'</section>').join('')+
  '</div><details class="match-conditions"><summary>Match settings</summary><div class="grid">'+input('seed',p.seed)+(version===2026?input('event',p.game.event):'')+'</div></details>'+
  '<div class="row alliance-actions"><button class="primary">Apply and simulate</button>'+(version===2026?btn('go:Simulation','Robot concepts','Robot'):btn('go:Robot Builder','Robot Builder','Robot'))+'</div></form></section>')
 const next=structuredClone(p)
 const form=$('#lineup')
 function preview(){
  let adjustments=false
  next.seed=form.elements.seed.valueAsNumber
  if(version===2026){
   next.game.event=form.elements.event.value
   next.outpost=[0,1].map(side=>$('#outpost'+side).value)
  }
  p.robots.forEach((r,i)=>{
   const selection=$('#slot'+i).value
   const fromAlliance=selection==='saved-alliance'
   const design=fromAlliance?staged[Math.floor(i/3)].robots[i%3]:
    selection.startsWith('profile:')?profiles[Number(selection.slice(8))]:list[+selection]||r
   const {robot,changes}=assignDesign(r,design,version)
   if(fromAlliance)delete robot.orders
   next.robots[i]=robot
   $('#spec'+i).textContent=designStats(robot)+' · '+robot.role+(robot.policy?' · Adaptive TELEOP':'')
   if(version===2025&&design.name)$('#spec'+i).textContent+=reefPresetBasis(design.name)?' · '+reefPresetBasis(design.name):''
   else if(profiles.length){
    const range=robot.shotRange>0?display('shotRange',robot.shotRange)+' ft range':'No distance limit'
    $('#spec'+i).textContent+=' · '+range+(hasTurret(robot)?' · Turret':'')
   }
   $('#warn'+i).textContent=changes.join(' ')
   adjustments ||= changes.length>0
  })
  form.querySelector('.primary').textContent=adjustments?'Apply adjustments and simulate':'Apply and simulate'
 }
 for(const side of [0,1]){
  const select=$('#savedAlliance'+side)
  if(!select)continue
  select.onchange=()=>{
   if(select.value==='')return
   const alliance=alliances[+select.value]
   staged[side]=alliance
   if($('#outpost'+side))$('#outpost'+side).value=alliance.plan
   alliance.robots.forEach((robot,j)=>{
    const slot=$('#slot'+(side*3+j))
    slot.querySelector('option[value="saved-alliance"]')?.remove()
    slot.add(new Option(robot.name+' · saved alliance','saved-alliance'))
    slot.value='saved-alliance'
   })
  }
 }
 form.onchange=event=>{
  const changed=event.target.id
  const side=changed.startsWith('slot')?Math.floor(Number(changed.slice(4))/3):
   changed.startsWith('outpost')?Number(changed.slice(7)):-1
  const select=$('#savedAlliance'+side)
  if(select)select.value=''
  preview()
 }
 preview()
 form.onsubmit=async e=>{
  e.preventDefault()
  try{
   preview()
   form.querySelector('.primary').disabled=true
   await load(structuredClone(next))
  }catch(err){alertText(err.message)}
  finally{form.querySelector('.primary').disabled=false}
 }
}
function manualCharged(){
 heading()
 const rows=[
  ['Field','54 ft 3¼ in × 26 ft 3½ in (p. 17)'],['Pieces','54 CONES and 44 CUBES (p. 43)'],
  ['Match','15 s AUTO, 3 s transition, 2:15 TELEOP; last 30 s is ENDGAME (pp. 44–45)'],
  ['GRID','3 rows of 9 NODES per alliance; 3 bottom HYBRID, 3 CUBE and 6 CONE nodes in each upper row (pp. 25–26)'],
  ['Scoring','AUTO: 3 / 4 / 6 points for bottom / middle / top. TELEOP: 2 / 3 / 5 points. LINKS score 5 each (p. 47)'],
  ['Charge Station','AUTO: 8 DOCKED / 12 ENGAGED. TELEOP: 6 DOCKED / 10 ENGAGED. PARK: 2 (p. 47)'],
  ['Bonuses','SUSTAINABILITY: 6 LINKS, or 5 when both CO-OP GRID conditions are met. ACTIVATION: 26 Charge Station points (p. 48)'],
  ['Possession','Outside COMMUNITY or LOADING ZONE, control is limited to 1 GAME PIECE (p. 61)']
 ]
 main.insertAdjacentHTML('beforeend','<section class="pad"><h2>CHARGED UP · 2023 Game Manual</h2><p>This game is modeled from the 2023 manual you supplied. No online game data or 2023 strategy findings are used.</p><div class="metrics">'+rows.map(([name,value])=>'<div><span>'+name+'</span><b>'+value+'</b></div>').join('')+'</div><h3>Simulation assumptions</h3><p>Robot speed, intake, scoring success, node preference, AUTO choices, and Charge Station success are model inputs. Charge Station engagement, scoring order, and robot navigation are simplified. This is a comparison simulator, not an official scorekeeper.</p></section>')
}
let labView,labProject,refreshMatchup,simRunPanel,studyWorkspace,advancedToolsOpen=false
function ensureSimRunPanel(){
 if(!simRunPanel){
  simRunPanel=createSimRunPanel({
   getCurrentProject:()=>p,
   getLibrary:version=>version===2025?[...library(version),...reefPresets()]:library(version),
   getAlliances:version=>[2024,2025,2026].includes(version)?completeAlliances(version):[],
   onOpenProject:next=>load(next,'Field Simulator'),
   onNotify:alertText
  })
 }
 return simRunPanel
}
function renderLab(container){
 if(labView){
  container.prepend(labView)
  if(labView.querySelector('[data-lab-update]'))labView.querySelector('[data-lab-update]').hidden=labProject===p
  refreshMatchup?.()
 }else{
  labProject=p
  labView=document.createElement('div')
  container.prepend(labView)
  const $=selector=>labView.querySelector(selector)
  const project=labProject
  const isRebuilt=project.game.version===2026
  labView.insertAdjacentHTML('beforeend','<div class="row" data-lab-update hidden><p>This lab is using a previous lineup.</p><button type="button" id="updateLab">Use current lineup</button></div>')
  $('#updateLab').onclick=()=>{
   if($('[data-search]')?.disabled||$('[data-start]')?.disabled||$('[data-stop-matchup]:not([hidden])'))return alertText('Stop the active lab runs or let them finish before changing lineups.')
   labView.remove();labView=null;renderLab(container)
  }
  refreshMatchup=null
  if(project.game.version===2025){
   reefLab(labView,project,api,()=>library(2025),robot=>saveSearchBuild(robot,2025),(team,plan)=>saveSearchAlliance(team,plan,2025),next=>load(next,'Field Simulator'),()=>completeAlliances(2025))
  }else if(project.game.version===2024){
   crescendoLab(labView,{getLibrary:()=>library(2024),save:robot=>saveSearchBuild(robot,2024),saveAlliance:team=>saveSearchAlliance(team,'Standard',2024),tryAtR1,describe:crescendoTraining.describe,esc,notify:alertText})
  }else if(!isRebuilt){
   chargedLab(labView,project,api,()=>library(2023),robot=>{const list=library(2023);let name=robot.name+' optimized',n=1;while(list.some(r=>r.name===name))name=robot.name.slice(0,20)+' optimized '+n++;localStorage.setItem(libraryKey(2023),JSON.stringify(saveDesign(list,{...robot,name},2023)))},next=>load(next,'Field Simulator'))
  }else{
   labView.insertAdjacentHTML('beforeend','<section class="pad lab-workspace"><div class="row lab-switch" aria-label="Simulation views"><button type="button" id="labSearch" aria-pressed="true">Automatic build search</button><button type="button" id="labMatchup" aria-pressed="false">Robot matchup</button></div><section id="labSearchView"><div id="buildSearch"></div></section><section id="labMatchupView" hidden></section></section>')
   setupCombinationSearch($('#buildSearch'),project,api,()=>library(2026),saveSearchBuild,saveSearchAlliance,replay=>load(replay,'Field Simulator'))
   refreshMatchup=setupRobotMatchup($('#labMatchupView'),project,api,()=>library(2026),completeAlliances)
   function showMatchup(show){
    $('#labSearchView').hidden=show
    $('#labMatchupView').hidden=!show
    $('#labSearch').setAttribute('aria-pressed',String(!show))
    $('#labMatchup').setAttribute('aria-pressed',String(show))
    if(show)refreshMatchup()
   }
   $('#labSearch').onclick=()=>showMatchup(false)
   $('#labMatchup').onclick=()=>showMatchup(true)
  }
 }
 const panel=ensureSimRunPanel()
 container.append(panel.element)
 panel.refresh()
}
async function tryAtR1(robot){
 const next=structuredClone(p)
 next.robots[0]=assignDesign(next.robots[0],robot,p.game.version).robot
 delete next.robots[0].orders
 if(await load(next,'Field Simulator')){selected=0;paint()}
}
function lab(){
 if(!rebuilt()){
  heading(btn('jump-runs','Large runs','Saved'))
  renderLab(main)
  return
 }
 heading()
 if(!studyWorkspace){
  studyWorkspace=createRobotStudyWorkspace({
   getLibrary:()=>library(2026),
   openOnField:tryAtR1,
   saveRobot(robot,{previousName}={}){
    const list=library(2026)
    const index=previousName===undefined?-1:list.findIndex(item=>item.name.toLowerCase()===previousName.toLowerCase())
    if(previousName!==undefined&&index<0)throw Error('This robot is no longer in the library.')
    const updated=saveDesign(list,robot,2026,index)
    localStorage.setItem(libraryKey(2026),JSON.stringify(updated))
    return {...robot,name:updated[index<0?updated.length-1:index].name}
   },
   openAdvanced(){
    const tools=$('#advancedSimulation')
    if(!tools)return
    tools.open=true
    tools.scrollIntoView({block:'start',behavior:'smooth'})
   },
   onNotify:alertText,
  })
 }
 main.append(studyWorkspace.root)
 studyWorkspace.refresh()
 const tools=document.createElement('details')
 tools.id='advancedSimulation'
 tools.className='pad'
 tools.open=advancedToolsOpen
 tools.innerHTML='<summary>Advanced simulation tools</summary><div class="row">'+
  btn('go:Robot Builder','Advanced robot editor','Robot')+btn('jump-runs','Saved lineup runs','Saved')+
  '</div><div data-advanced-lab></div>'
 main.append(tools)
 const mount=()=>{
  const container=tools.querySelector('[data-advanced-lab]')
  if(!container.firstChild)renderLab(container)
 }
 if(tools.open)mount()
 tools.addEventListener('toggle',()=>{
  advancedToolsOpen=tools.open
  if(tools.open)mount()
 })
}
function compareGenerations(){
 playing=false
 loadVersion++
 page='Field Simulator'
 document.body.classList.remove('focus')
 nav()
 heading(btn('go:Strategy training','Strategy training','Strategy')+btn('go:Field Simulator','Single field','Field'))
 window.scrollTo(0,0)
 mountGenerationReplay(main,{requestJSON,api,season:games.find(game=>game.version===p.game.version).project,esc,badge,clock})
}
async function openField(){
 if(match){field();return}
 const version=++loadVersion
 heading()
 main.insertAdjacentHTML('beforeend','<p class="pad" role="status">Simulating the field replay…</p>')
 try{
  const data=await api('match',p)
  if(version!==loadVersion||page!=='Field Simulator')return
  match=data
  field()
 }catch(error){
  if(version!==loadVersion||page!=='Field Simulator')return
  main.querySelector('[role=status]').textContent=error.message
  main.append(document.createRange().createContextualFragment(btn('go:Field Simulator','Retry replay')))
 }
}
function render(next=page){
 if(local===false)next='Online play'
 if(page==='Online play'&&next!==page)onlineWorkspace?.hide()
 if(next!==page){loadVersion++;window.scrollTo(0,0)}
 playing=false;page=next;document.body.classList.remove('focus');nav()
 if(page==='Online play'){
  heading()
  onlineWorkspace??=createOnlineWorkspace(matchCues)
  main.append(onlineWorkspace.root)
  onlineWorkspace.show()
  return
 }
 if(page==='Field Simulator')return openField()
 if(page==='Manual 2023')return manualCharged()
 if(page==='Manual 2024'){heading();main.insertAdjacentHTML('beforeend',crescendoManual(metrics));return}
 if(page==='Manual 2025')return manualReef()
 if(page==='Robot Builder')return robotBuilder()
 if(page==='Simulation')return lab()
 if(page==='Strategy training'&&hasTraining(p.game.version)){
  heading()
  return mountTraining(main,{
   version:p.game.version,api:requestJSON,esc,tryAtR1,save:robot=>saveSearchBuild(robot,p.game.version),library:library(),
   queued:rebuilt()?studyWorkspace?.queuedRobots()??[]:[]
  })
 }
 heading()
 main.insertAdjacentHTML('beforeend','<section class="pad"></section>')
}
async function load(project,destination='Field Simulator'){
 const version=++loadVersion
 if(project.game.version===2026)for(const robot of project.robots){
  robot.capacity=effectiveCapacity(robot)
  robot.alignment=.1;robot.intake=.05;robot.returnAt=Math.min(8,robot.returnAt)
  robot.preload=Math.min(robot.preload,robot.capacity)
 }
 const data=destination==='Field Simulator'?await api('match',project):null
 if(version!==loadVersion)return false
 if(project.game.version!==p.game.version){
  gameSessions.set(p.game.version,{project:structuredClone(p),labView,labProject,refreshMatchup})
  const previous=gameSessions.get(project.game.version)
  labView=previous?.labView;labProject=previous?.labProject;refreshMatchup=previous?.refreshMatchup
 }
 p=project;match=data;tick=0;render(destination)
 return true
}
document.addEventListener('click',async e=>{
 const el=e.target.closest('[data-a]')
 if(!el)return
 const [a,k]=el.dataset.a.split(':'),i=+k
 try{
  if(a!=='direct'&&a!=='collect')directing=false
  switch(a){
   case 'rebuilt':await load(structuredClone(season));break
   case 'collect':case 'direct':
    if(!directing&&((tick>0&&tick<230)||tick>=1630)){alertText('Plan AUTO at 0:00 or drive during TELEOP (0:23 to 2:43).');break}
    playing=false;directing=directing?false:a;paint();if(directing)$('canvas').scrollIntoView({block:'center'});break
   case 'clear':{
    const next=structuredClone(p),start=tick
    delete next.robots[selected].orders
    if(await load(next)){tick=start;paint()}break
   }
   case 'jump':playing=false;tick=+k;paint();$('canvas').scrollIntoView({block:'center'});break
   case 'theme':localStorage.mode=localStorage.mode==='dark'?'light':'dark';nav();break
   case 'lineups':{
    if(page!=='Field Simulator')await render('Field Simulator')
    const panel=$('#alliancePanel')
    panel?.scrollIntoView({block:'start',behavior:'smooth'})
    break
   }
   case 'jump-runs':{
    const panel=$('#simRunsPanel')
    panel?.scrollIntoView({block:'start',behavior:'smooth'})
    break
   }
   case 'go':render(k);break
   case 'generations':compareGenerations();break
   case 'bot':selected=i;if(page==='Field Simulator')paint(false);else render();break
   case 'reset':playing=false;tick=0;paint();break
   case 'match-sound':{
    matchCues.setEnabled(!matchCues.enabled);matchCues.unlock()
    el.textContent=matchCues.enabled?'Sound on':'Sound off';el.title=el.textContent
    break
   }
   case 'play':{
    if(tick===match.frames.length-1)tick=0
    playing=!playing
    if(rebuilt()&&playing){
     matchCues.unlock()
     if(tick===0)matchCues.advance(-1,0)
    }
    run.last=performance.now();paint(false);break
   }
   case 'step':playing=false;tick=Math.min(match.frames.length-1,tick+1);paint();break
   case 'paths':paths=!paths;el.classList.toggle('active',paths);paint(false);break
   case 'expand':document.body.classList.toggle('focus');break
   case 'close':dialog.close();break
  }
 }catch(err){alertText(err.message)}
})
const link=new URLSearchParams(location.search)
if(local&&link.get('compare')==='training'){
 const linked=games.find(game=>game.version===Number(link.get('game'))&&hasTraining(game.version))
 if(linked)p=structuredClone(linked.project)
 compareGenerations()
}
else render(invitedRoom()?'Online play':page)
}
initialize().catch(error=>{
 main.innerHTML='<section class="pad"><h1>Could not open the simulator</h1><p role="alert"></p><button type="button" class="primary">Try again</button></section>'
 main.querySelector('[role=alert]').textContent=error.message
 main.querySelector('button').onclick=()=>location.reload()
})
