import {draw} from './field.js'
import {crystalReplay} from './crystal-caverns-view.js'
import {crystalStatus,crystalPhase,crystalClock,crystalSummary,crystalInventory,crystalLabels,crystalSelect,crystalController,readCrystalController} from './crystal-caverns-ui.js'
import {crystalChoices} from './drawing-data.js'
import {configure,trainingGame} from './training-games.js'
import {mountTraining,mountGenerationReplay,resultsOverview,overviewTicks} from './strategy-ui.js'
import {createSimRunPanel} from './sim-run-ui.js'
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

async function api(path,project,count){
 const result=await requestJSON(path,project?{project,count}:undefined)
 if(result.paths)for(const f of result.frames)if(!f.phase)f.paths=result.paths
 return result
}
async function requestJSON(path,body){
 const res=await fetch('/'+path,body?{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}:{})
 const data=await res.json().catch(()=>null)
 if(!res.ok)throw Error(data?.error??'The simulator returned HTTP '+res.status+'.')
 if(data===null)throw Error('The simulator returned an unreadable response.')
 return data
}
const id=i=>(i<3?'R':'B')+(i%3+1),color=i=>i<3?'red':'blue'
const badge=i=>'<b class="badge '+color(i)+'">'+id(i)+'</b>'
const clock=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0')

let p,match,config,runPanel,page,selected=0,tick=0,speed=1,playing=false,paths=true
const workspace=['Simulation','Strategy training','Field Simulator','Robot Builder','Saved runs','Compare generations']
function nav(){
 document.body.classList.toggle('light',localStorage.mode!=='dark')
 $('header').innerHTML='<strong class="app-brand"><img src="/miss-daisy.png" alt="Team 341 Miss Daisy">2D match Sim</strong><div class="push"></div>'+btn('theme','','sun')+
  '<label class="game-picker"><select aria-label="Game"><option>'+p.game.version+' · '+esc(p.game.name)+'</option></select></label>'
 $('aside').innerHTML='<small>Workspace</small>'+workspace.map(l=>btn('go:'+l,l,l.split(' ')[0],page===l?'active':'')).join('')+'<footer><i></i> Local engine</footer>'
}
function heading(extra=''){
 main.innerHTML='<div class="title"><h1>'+page+'</h1><div class="push"></div>'+extra+'</div>'
}
function field(){
 heading(btn('generations','Compare generations','Strategy')+btn('go:Simulation','Edit lineups','Alliance'))
 const last=match.frames.length-1
 main.insertAdjacentHTML('beforeend','<div class="layout"><section class="arena"><div id="score"></div><div class="replay-stage"><canvas aria-label="Match field"></canvas></div><div class="controls"><div class="row"><span id="elapsed"></span><input type="range" aria-label="Match timeline" id="seek" min="0" max="'+last+'"><span>'+clock(last/10)+'</span></div><div class="row">'+btn('reset','','reset')+btn('play','','play','primary')+btn('step','','step')+'<select id="speed" aria-label="Playback speed">'+[.5,1,2,4,8,16].map(n=>'<option '+(n===speed?'selected':'')+' value="'+n+'">'+n+'×</option>').join('')+'</select><div class="push"></div>'+btn('paths','Paths','path',paths?'active':'')+btn('expand','','expand')+'</div></div></section><div class="rail"><section><h3>Alliance monitor</h3><div id="list"></div></section><section id="inspect"></section></div></div>')
  $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory"></div>')
  main.insertAdjacentHTML('beforeend',crystalSummary(match,metrics))
 main.insertAdjacentHTML('beforeend','<section class="pad"><h2>Match events</h2><div class="row events">'+match.events.map(e=>btn('jump:'+e.tick,clock(e.tick/10)+' · '+id(e.i)+' · '+esc(e.msg))).join('')+'</div></section>')
 $('#seek').oninput=e=>{playing=false;tick=+e.target.value;paint()}
 $('#speed').onchange=e=>speed=+e.target.value
 const sections=trainingGame().resultSections
 if(sections&&match.results)$('.replay-stage').append(resultsOverview(match,sections))
 $('canvas').onclick=async e=>{
  const box=e.target.getBoundingClientRect()
  const i=match.frames[tick].bots.findIndex(b=>Math.abs(e.offsetX/box.width*p.game.width-b.x)<.55&&Math.abs(e.offsetY/box.height*p.game.height-b.y)<.55)
  if(i>=0){selected=i;paint(false)}
 }
 paint()
}
let mix=0

function drawReplay(){draw($('canvas'),p.game,crystalReplay(match.frames,tick,mix),p.robots,paths)}
function paint(reset=true){
 if(reset)mix=0
 const g=p.game,f=match.frames[tick],last=match.frames.length-1
 drawReplay()
 const phase=crystalPhase(tick),remaining=crystalClock(tick)*10
 $('#score').innerHTML='<div class="red"><em></em>Red<span>'+f.score[0]+'</span></div><center>'+clock(Math.ceil(remaining/10))+'<small>'+phase+'</small></center><div class="blue"><span>'+f.score[1]+'</span>Blue<em></em></div>'
  $('.statusbar').innerHTML=crystalStatus(f,tick)
  $('.inventory').innerHTML=crystalInventory(f)
 if($('.result-overview'))$('.result-overview').hidden=tick<last-overviewTicks
 $('#elapsed').textContent=clock(tick/10);$('#seek').value=tick
 $('#seek').style.setProperty('--done',tick/last*100+'%')
 $('[data-a=play]').innerHTML=icon(playing?'pause':'play')
 $('#list').innerHTML=f.bots.map((b,i)=>'<button data-a="bot:'+i+'" class="'+(selected===i?'selected':'')+'">'+badge(i)+esc(p.robots[i].name)+'<span class="push">'+b.action+'</span><u>'+b.points+'</u></button>').join('')
 const b=f.bots[selected],r=p.robots[selected]
 $('#inspect').innerHTML='<h3>'+badge(selected)+esc(r.name)+'<div class="push"></div>'+btn('go:Robot Builder','Edit','chev')+'</h3>'+metrics({'Speed':(b.v/.3048).toFixed(1)+' ft/s','Possession':b.load?'1 CRYSTAL ('+b.loadColor+')':b.hasGemstone?'1 GEMSTONE':'0','Scored':b.scored,'Decision':b.intent,'Collected':b.collected,'Passed':b.passed,'Fouls':b.fouls})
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
   tick=Math.min(match.frames.length-1,tick+steps)
   if(tick===match.frames.length-1){playing=false;mix=0}
   paint(false)
  }else if(now-(run.drawn||0)>33){drawReplay();run.drawn=now}
 }
 requestAnimationFrame(run)
}
requestAnimationFrame(run)

let library=[],timer
function notify(message){
 clearTimeout(timer)
 $('#toast').textContent=message
 timer=setTimeout(()=>$('#toast').textContent='',4500)
}
function save(robot){
 library=[structuredClone(robot),...library.filter(r=>r.name!==robot.name)]
 localStorage.nativeLibrary=JSON.stringify(library)
 notify('Saved '+robot.name)
}
async function load(project){
 const next=await api('match',project)
 p=project
 match=next
 tick=0
 show('Field Simulator')
}
function simulation(){
 heading(btn('go:Saved runs','Saved runs','Saved'))
 const choices=[...config.presets,...library]
 main.insertAdjacentHTML('beforeend','<section class="pad"><h2>Match lineup</h2><form><div class="grid">'+p.robots.map((r,i)=>
  '<label>'+badge(i)+'<select aria-label="'+id(i)+' robot"><option value="">'+esc(r.name)+' · Current</option>'+
  choices.map((robot,n)=>'<option value="'+n+'">'+esc(robot.name)+(n>=config.presets.length?' · Saved':'')+'</option>').join('')+
  '</select>'+btn('edit:'+i,'Edit','pencil')+'</label>').join('')+
  '</div><div class="row"><label>Seed<input name="seed" type="number" min="0" max="2147483647" required value="'+p.seed+'"></label><button class="primary">Play match</button><label>Matches<input name="count" type="number" min="1" max="1000" required value="40"></label><button value="batch">Run batch</button></div></form><div id="summary"></div></section>')
 const form=$('form')
 const lineup=()=>({...p,seed:form.elements.seed.valueAsNumber,robots:Array.from(form.querySelectorAll('select'),(s,i)=>s.value===''?p.robots[i]:choices[s.value])})
 form.onchange=()=>{if(form.checkValidity()){p=lineup();match=null}}
 form.onsubmit=async event=>{
  event.preventDefault()
  const button=event.submitter
  button.disabled=true
  try{
   if(button.value!=='batch')return await load(lineup())
   const {summary:s}=await api('batch',lineup(),form.elements.count.valueAsNumber)
   form.nextElementSibling.innerHTML=metrics({'Matches':s.n,'Red mean':s.mean.toFixed(1),'Median':s.median,'Standard deviation':s.sd.toFixed(1),'Red wins':Math.round(s.wins*100)+'%'})
  }catch(e){notify(e.message)}finally{button.disabled=false}
 }
}
function builder(){
 const robot=p.robots[selected]
 heading(btn('go:Simulation','Lineups','Alliance'))
 const inputs=Object.entries(robot).map(([key,v])=>{
  if(crystalChoices[key])return crystalSelect(key,v)
  if(v===null||typeof v==='object'||key==='capacity')return ''
  const type=typeof v==='number'?'type="number" step="any" required':typeof v==='boolean'?'type="checkbox" '+(v?'checked':''):'required maxlength="36"'
  return '<label>'+(key==='shotRange'?'CLASSIFIER shot range (m)':crystalLabels[key]??key)+'<input name="'+key+'" '+type+' value="'+esc(v)+'"></label>'
 }).join('')
 main.insertAdjacentHTML('beforeend','<section class="pad"><div class="row">'+p.robots.map((_,i)=>btn('edit:'+i,id(i),'',i===selected?'active':'')).join('')+'</div><h2>'+esc(robot.name)+'</h2><form><div class="grid">'+inputs+'</div>'+crystalController(robot)+'<div class="row"><button class="primary">Apply and play</button><button value="save">Save copy</button></div></form></section>')
 const form=$('form')
 form.onsubmit=async event=>{
  event.preventDefault()
  const next=structuredClone(p),r=next.robots[selected]
  for(const key of Object.keys(r)){
   const input=form.elements.namedItem(key)
   if(input)r[key]=input.type==='number'?input.valueAsNumber:input.type==='checkbox'?input.checked:input.value
  }
  if(!r.learnedCrystalPolicy)r.crystalTuning=readCrystalController(form)
  try{
   await api('validate',next)
   if(event.submitter.value==='save')save(r)
   else await load(next)
  }catch(e){notify(e.message)}
 }
}
function show(name){
 playing=false
 document.body.classList.remove('focus')
 runPanel?.destroy()
 runPanel=null
 page=name
 nav()
 heading()
 if(page==='Field Simulator'){
  if(match)field()
  else load(p).catch(e=>notify(e.message))
 }else if(page==='Simulation')simulation()
 else if(page==='Robot Builder')builder()
 else if(page==='Saved runs'){
  runPanel=createSimRunPanel({getCurrentProject:()=>p,getLibrary:()=>[...config.presets,...library],getAlliances:()=>[],onOpenProject:load,onNotify:notify})
  main.append(runPanel.element)
  runPanel.refresh()
 }else if(page==='Strategy training'){
  mountTraining(main,{version:p.game.version,api:requestJSON,esc,save,library,queued:[],
   tryAtR1:robot=>load({...p,robots:[robot,...p.robots.slice(1)]})})
 }else if(page==='Compare generations'){
  mountGenerationReplay(main,{requestJSON,api,season:config.season,esc,badge,clock})
 }
}
document.addEventListener('click',event=>{
 const button=event.target.closest('[data-a]')
 if(!button)return
 const [action,value]=button.dataset.a.split(':')
 if(action==='theme'){localStorage.mode=document.body.classList.contains('light')?'dark':'light';return nav()}
 if(action==='generations'||action==='go'){
  const destination=action==='generations'?'Compare generations':value
  history.replaceState(null,'',destination==='Compare generations'?'/?compare=training&game='+p.game.version:'/')
  return show(destination)
 }
 if(action==='edit'){selected=+value;return show('Robot Builder')}
 if(page!=='Field Simulator'||!match)return
 if(action==='expand')return document.body.classList.toggle('focus')
 if(action==='paths'){paths=!paths;button.classList.toggle('active',paths)}
 if(action==='bot')selected=+value
 if(action==='play'){
  if(tick===match.frames.length-1)tick=0
  playing=!playing
  run.last=performance.now()
 }
 if(['jump','step','reset'].includes(action)){
  playing=false
  tick=Math.min(match.frames.length-1,action==='step'?tick+1:action==='jump'?+value:0)
 }
 paint()
})
async function initialize(){
 config=await requestJSON('config')
 configure(config)
 p=structuredClone(config.season)
 library=JSON.parse(localStorage.nativeLibrary??'[]')
 const query=new URLSearchParams(location.search)
 if(query.get('compare')==='training'){
  if(query.has('game')&&+query.get('game')!==p.game.version)throw Error('This game is not installed.')
  show('Compare generations')
 }else await load(p)
}
initialize().catch(e=>main.textContent=e.message)
