import {installedGame} from './games.js'
import {presetOf,strategyKeys,sameDesign,saveDesign,assignDesign} from './robots.js'
import {display,limitsFor,readInput} from './units.js'
import {draw} from './field.js'
import {createSimRunPanel} from './sim-run-ui.js'
import {mountTraining,mountGenerationReplay,resultsOverview,overviewTicks} from './strategy-ui.js'
import {hasTraining,trainingGame} from './training-games.js'

const $=s=>document.querySelector(s), main=$('main'), dialog=$('dialog')
const esc=v=>String(v).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;')
const icons={
 Field:'M2 5h20v14H2z M12 5v14 M2 9h4v6H2 M22 9h-4v6h4 M15 12a3 3 0 1 0-6 0a3 3 0 1 0 6 0',
 Robot:'M4 7h16v13H4z M12 7V3 M10 3h4 M8 12v2 M16 12v2 M2 11v5 M22 11v5',
 Alliance:'M15 21v-2a6 5 0 0 0-12 0v2 M13 7a4 4 0 1 0-8 0a4 4 0 1 0 8 0 M17 4q6 3 0 7 M17 15q5 1 4 6',
 Strategy:'M8 17a3 3 0 1 0-6 0a3 3 0 1 0 6 0 M8 17h4q5 0 5-6V3 M12 8l5-5 5 5 M3 3l5 5 M8 3L3 8',
 Simulation:'M8 3h8 M10 3v7l-7 10q0 1 2 1h14q2 0 2-1l-7-10V3 M7 15h10',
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
function btn(action,label,symbol='',cls=''){return '<button type="button" class="'+cls+'" data-a="'+action+'" title="'+(label||action)+'" aria-label="'+(label||action)+'">'+(symbol?icon(symbol):'')+label+'</button>'}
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
 const {defaults,games,local}=await api('config')
 let p=structuredClone(defaults),match=null,tick=0,selected=0,playing=false,speed=1,paths=true,page='Field Simulator',timer
 const gameSessions=new Map()
 const gameUI=()=>installedGame(p.game.version).page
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
 $('header').innerHTML='<strong class="app-brand">2D match Sim</strong><div class="push"></div>'+btn('theme','Theme','sun')+
  '<label class="game-picker"><select id="gameYear" aria-label="Installed game">'+
  games.map(game=>'<option value="'+game.version+'" '+(game.version===p.game.version?'selected':'')+'>'+game.year+' · '+esc(game.name)+'</option>').join('')+
  '</select></label>'
 $('#gameYear').onchange=async e=>{
  const picker=e.target,game=games.find(game=>game.version===+picker.value)
  if(!game||game.version===p.game.version)return
  picker.disabled=true
  try{await load(structuredClone(gameSessions.get(game.version)??game.project),page==='Strategy training'&&!hasTraining(game.version)?'Field Simulator':page)}
  catch(error){alertText(error.message)}
  finally{if(picker.isConnected){picker.value=p.game.version;picker.disabled=false}}
 }
 const workspace=local?['Field Simulator','Simulation',...(hasTraining(p.game.version)?['Strategy training']:[]),'Robot Builder','Manual']:['Manual']
 $('aside').innerHTML=workspace.map(label=>btn('go:'+label,label,label.split(' ')[0],page===label?'active':'')).join('')+'<footer><i></i> Local engine</footer>'
}
function heading(extra=''){
 main.innerHTML='<div class="title"><h1>'+page+'</h1><div class="push"></div>'+extra+'</div>'
}
function field(){
 heading((hasTraining(p.game.version)?btn('generations','Compare generations','Strategy'):'')+btn('lineups','Edit lineups','Alliance'))
 const last=match.frames.length-1
 main.insertAdjacentHTML('beforeend','<div class="layout"><section class="arena"><div id="score"></div><div class="replay-stage"><canvas aria-label="Match field"></canvas></div><div class="controls"><div class="row"><span id="elapsed"></span><input type="range" aria-label="Match timeline" id="seek" min="0" max="'+last+'"><span>'+clock(last/10)+'</span></div><div class="row">'+btn('reset','','reset')+btn('play','','play','primary')+btn('step','','step')+'<select id="speed" aria-label="Playback speed">'+[.5,1,2,4,8,16].map(n=>'<option '+(n===speed?'selected':'')+' value="'+n+'">'+n+'×</option>').join('')+'</select><div class="push"></div>'+btn('paths','Paths','path',paths?'active':'')+btn('expand','','expand')+'</div></div></section><div class="rail"><section><h3>Alliance monitor</h3><div id="list"></div></section><section id="inspect"></section></div></div>')
 alliancePanel()
 $('#score').insertAdjacentHTML('afterend','<div class="statusbar"></div><div class="inventory"></div>')
 main.insertAdjacentHTML('beforeend',gameUI().summary(match,metrics))
 $('#seek').oninput=e=>{playing=false;tick=+e.target.value;paint()}
 $('#speed').onchange=e=>speed=+e.target.value
 const sections=hasTraining(p.game.version)?trainingGame(p.game.version).resultSections:null
 if(sections&&match.results)$('.replay-stage').append(resultsOverview(match,sections))
 $('canvas').onclick=e=>{
  const box=e.target.getBoundingClientRect()
  const i=match.frames[tick].bots.findIndex(b=>Math.abs(e.offsetX/box.width*p.game.width-b.x)<.55&&Math.abs(e.offsetY/box.height*p.game.height-b.y)<.55)
  if(i>=0){selected=i;paint(false)}
 }
 paint()
}
let mix=0
function drawReplay(){
 const frame=gameUI().replay(match.frames,tick,mix,selected)
 draw($('canvas'),p.game,frame,p.robots,paths)
}
function paint(reset=true){
 if(reset)mix=0
 const f=match.frames[tick],last=match.frames.length-1
 drawReplay()
 const ui=gameUI(),phase=ui.phase(tick)
 $('#score').innerHTML='<div class="red"><em></em>Red<span>'+f.score[0]+'</span></div><center>'+clock(ui.clock(tick))+'<small>'+phase+'</small></center><div class="blue"><span>'+f.score[1]+'</span>Blue<em></em></div>'
 $('.statusbar').innerHTML=ui.status(f,tick)
 $('.inventory').innerHTML=ui.inventory(f)
 if($('.result-overview'))$('.result-overview').hidden=tick<last-overviewTicks
 $('#elapsed').textContent=clock(tick/10);$('#seek').value=tick
 $('#seek').style.setProperty('--done',tick/last*100+'%')
 $('[data-a=play]').innerHTML=icon(playing?'pause':'play')
 $('#list').innerHTML=f.bots.map((b,i)=>'<button data-a="bot:'+i+'" class="'+(selected===i?'selected':'')+'">'+badge(i)+esc(p.robots[i].name)+'<span class="push">'+b.action+'</span><u>'+b.points+'</u></button>').join('')
 const b=f.bots[selected],r=p.robots[selected]
 $('#inspect').innerHTML='<h3>'+badge(selected)+esc(r.name)+'<div class="push"></div>'+btn('go:Robot Builder','Edit','chev')+'</h3>'+metrics({
  Speed:display('speed',Math.abs(b.v)).toFixed(1)+' ft/s',Possession:ui.possession(b),Scored:b.scored,
  Decision:b.intent||r.role,Why:b.reason||'Following the match plan',Collected:b.collected,Passed:b.passed,Fouls:b.fouls
 })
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
const labels={name:'Robot name',auto:'Run AUTO',height:'Stowed height (in)',speed:'Top speed (ft/s)',
 acceleration:'Acceleration (ft/s?)',size:'Bumper width (in)',skill:'Driver speed factor',throughput:'Scoring cycles per second',
 accuracy:'Scoring success (0?1)',failure:'Failure probability',recovery:'Recovery (s)',seed:'Match seed'}
const bounds=key=>key==='seed'?[0,2147483647,1]:gameUI().ranges[key]
function input(key,val){
 const ui=gameUI()
 if(ui.hidden.includes(key))return ''
 if(ui.choices[key])return ui.select(key,val)
 const [min,max,int]=limitsFor(key,bounds(key))
 const base='name="'+key+'" '
 const label=ui.labels[key]||labels[key]||key.replace(/[A-Z]/g,l=>' '+l.toLowerCase())
 const field=typeof val==='boolean'?'<input '+base+'type="checkbox" '+(val?'checked':'')+'>':
  '<input required '+base+(min!=null?'type="number" min="'+min+'" max="'+max+'" step="'+(int||'any')+'"':'maxlength="36"')+' value="'+esc(display(key,val))+'">'
 return '<label>'+label+field+'</label>'
}
const libraryKey=(version=p.game.version)=>'drivebase.robots.'+version
function library(version=p.game.version){
 const base=(games.find(game=>game.version===version)?.project??defaults).robots[0]
 return readSavedList(libraryKey(version),isNamedRobot).map(r=>assignDesign(base,r,version).robot)
}
function saveRobotCopy(robot,version=p.game.version){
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
 return readSavedList(allianceKey(version),entry=>typeof entry?.name==='string'&&
  Array.isArray(entry.robots)&&entry.robots.length===3&&entry.robots.every(robot=>robot===null||isNamedRobot(robot)))
}
function completeAlliances(version=p.game.version){
 return savedAlliances(version).filter(alliance=>alliance.robots.length===3&&alliance.robots.every(Boolean))
}
function saveAlliance(team,version=p.game.version){
 const list=savedAlliances(version)
 let index=1
 while(list.some(alliance=>alliance.name==='Alliance '+index))index++
 const name='Alliance '+index
 list.push({name,robots:team.map(robot=>presetOf(robot,version))})
 localStorage.setItem(allianceKey(version),JSON.stringify(list))
 alertText('Saved '+name+'. Load it under Alliance lineups in Field Simulator.')
 return name
}
function robotBuilder(openIndex=-1,template=p.robots[selected],allianceSlot=null){
 const list=library(),version=p.game.version
 const alliances=savedAlliances()
 const alliance=allianceSlot?alliances[allianceSlot.index]:null
 const allianceRobot=alliance?.robots[allianceSlot.slot]
 const original=alliance?allianceRobot??{...games.find(g=>g.version===version).project.robots[allianceSlot.slot],name:''}:openIndex<0?template:list[openIndex]
 const model=presetOf(original,version)
 const editing=Boolean(allianceRobot)||openIndex>=0
 heading(btn('lineups','Edit alliances','Alliance'))
 const ui=gameUI()
 const groups=[
  ['Drivetrain',['size','height','speed','acceleration','skill']],
  ['Intake and scoring',['throughput','accuracy',...ui.groups.scoring]],
  ['Climbing and reliability',['dockTime','dockChance',...ui.groups.climbing,'failure','recovery']],
  ['Match strategy',strategyKeys(version)]
 ]
 const options=list.map((r,i)=>'<div class="saved-robot-row"><button type="button" data-design="'+i+'" class="'+(openIndex===i?'active':'')+'">'+esc(r.name)+'</button><button type="button" class="remove-design" data-remove-design="'+i+'" aria-label="Delete '+esc(r.name)+'">×</button></div>').join('')
 const allianceOptions=alliances.map((entry,index)=>'<div class="alliance-design-group"><div class="saved-alliance-row"><b>'+esc(entry.name)+(entry.robots.every(Boolean)?'':' · Incomplete')+'</b><button type="button" class="rename-alliance" data-rename-alliance="'+index+'" aria-label="Rename '+esc(entry.name)+'" title="Rename alliance">'+icon('pencil')+'</button><button type="button" class="remove-design" data-remove-alliance="'+index+'" aria-label="Delete '+esc(entry.name)+'">×</button></div>'+entry.robots.map((robot,slot)=>
  '<div class="saved-robot-row"><button type="button" data-alliance-edit="'+index+':'+slot+'" class="'+(allianceSlot?.index===index&&allianceSlot.slot===slot?'active':'')+'">'+badge(slot)+esc(robot?.name??'Empty station · New robot')+'</button>'+
  (robot?'<button type="button" class="remove-design" data-remove-alliance-robot="'+index+':'+slot+'" aria-label="Delete '+esc(robot.name)+' from '+esc(entry.name)+' R'+(slot+1)+'">×</button>':'')+'</div>'+
  (!robot&&list.length?'<select class="fill-alliance-slot" data-fill-alliance-slot="'+index+':'+slot+'" aria-label="Fill '+esc(entry.name)+' R'+(slot+1)+'"><option value="">Fill with a saved robot</option>'+list.map((design,i)=>'<option value="'+i+'">'+esc(design.name)+'</option>').join('')+'</select>':'')).join('')+'</div>').join('')
 const libraryPanel='<section class="designs"><h3>Saved robots</h3><button id="fresh">'+icon('plus')+'New robot</button>'+options+
  (list.length?'':'<p>Save your first design to use it on either alliance.</p>')+
  (allianceOptions?'<h3>Saved alliance robots</h3>'+allianceOptions:'')+
  '<h3>Copy from lineup</h3>'+p.robots.map((r,i)=>'<button data-copy="'+i+'">'+badge(i)+esc(r.name)+'</button>').join('')+'</section>'
 const fields=groups.map(([title,keys])=>'<h3>'+title+'</h3>'+(title==='Match strategy'?'<p>'+ui.guidance+'</p>':'')+'<div class="grid">'+keys.filter(k=>k in model).map(k=>input(k,model[k])).join('')+'</div>').join('')
 main.innerHTML+='<div class="workshop">'+libraryPanel+'<section class="pad"><h2>'+(alliance?'Edit '+esc(alliance.name)+' · R'+(allianceSlot.slot+1):openIndex<0?'New design':'Edit saved robot')+'</h2>'+
  (alliance?'<p>'+(allianceRobot?'Edits save automatically to this station in the saved alliance.':'Build a robot for this empty station. The alliance is available for matches when all three stations are filled.')+'</p>':'<p>Hardware and strategy are saved together in this browser. Assign a saved design in Field Simulator. Existing lineups keep their copies.</p>')+
  '<form id="designForm">'+input('name',model.name)+fields+ui.controller(model)+'<div class="row">'+(editing?'<span id="autosaveStatus" role="status">Edits save automatically</span>':'<button class="primary">'+icon('save')+'Save robot</button>')+
  '<button type="button" id="applyStation">Apply to '+id(selected)+'</button>'+(allianceRobot?'<button type="button" id="duplicate">Copy as new robot</button>':openIndex<0?'':'<button type="button" id="duplicate">Duplicate</button>')+'</div></form></section></div>'
 function show(index,source,slot=null){main.innerHTML='';robotBuilder(index,source,slot)}
 $('#fresh').onclick=()=>show(-1,{...p.robots[selected],name:''})
 for(const el of main.querySelectorAll('[data-copy]'))el.onclick=()=>show(-1,p.robots[+el.dataset.copy])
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
 $('#applyStation').onclick=async()=>{
  if(!form.reportValidity())return
  const next=structuredClone(p)
  next.robots[selected]=assignDesign(next.robots[selected],read(),version).robot
  try{await load(next)}catch(err){alertText(err.message)}
 }
 function read(){
  const r={...model}
  for(const k of Object.keys(model)){
   const field=form.elements.namedItem(k)
   if(!field)continue
   r[k]=field.type==='checkbox'?field.checked:field.type!=='number'?field.value:readInput(k,field.valueAsNumber,model[k],bounds(k))
  }
   ui.readController(r,form)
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
 }
 form.onsubmit=e=>{e.preventDefault();persist()}
}
function alliancePanel(){
 const list=library(),version=p.game.version
 const profiles=gameUI().presets
 const alliances=completeAlliances()
 const staged=[null,null]
 function savedLineupSelector(side){
  if(!alliances.length)return ''
  return '<label class="alliance-picker">Saved alliance<select id="savedAlliance'+side+'"><option value="">Choose a saved alliance</option>'+alliances.map((alliance,i)=>'<option value="'+i+'">'+esc(alliance.name)+'</option>').join('')+'</select></label>'
 }
 function station(r,i){
  const current=list.findIndex(d=>sameDesign(d,r,version))
  const profile=profiles.findIndex(d=>sameDesign(d,r,version))
  const profileOptions=profiles.map((d,j)=>'<option value="profile:'+j+'" '+(current<0&&profile===j?'selected':'')+'>'+esc(d.name)+'</option>').join('')
  const savedOptions=list.map((d,j)=>'<option value="'+j+'" '+(current===j?'selected':'')+'>'+esc(d.name)+'</option>').join('')
  return '<div class="station"><div class="row">'+badge(i)+'<select aria-label="'+id(i)+' robot" id="slot'+i+'">'+
   (current<0&&profile<0?'<option value="-1">Current · '+esc(r.name)+'</option>':'')+
   (profileOptions?'<optgroup label="Game presets">'+profileOptions+'</optgroup>':'')+
   (profiles.length&&savedOptions?'<optgroup label="Saved robots">'+savedOptions+'</optgroup>':savedOptions)+
   '</select></div><p id="spec'+i+'"></p></div>'
 }
 main.insertAdjacentHTML('beforeend','<section class="pad alliance-panel" id="alliancePanel"><h2>Alliance lineups</h2><form id="lineup"><div class="lineups">'+
  [0,3].map(start=>'<section><h3 class="'+color(start)+'">'+(start?'Blue':'Red')+' alliance</h3>'+savedLineupSelector(start/3)+
   p.robots.slice(start,start+3).map((r,i)=>station(r,start+i)).join('')+'</section>').join('')+
  '</div><details class="match-conditions"><summary>Match settings</summary><div class="grid">'+input('seed',p.seed)+'</div></details>'+
  '<div class="row alliance-actions"><button class="primary">Apply and simulate</button>'+btn('go:Robot Builder','Robot Builder','Robot')+'</div></form></section>')
 const next=structuredClone(p)
 const form=$('#lineup')
 function preview(){
  next.seed=form.elements.seed.valueAsNumber
  p.robots.forEach((r,i)=>{
   const selection=$('#slot'+i).value
   const fromAlliance=selection==='saved-alliance'
   const design=fromAlliance?staged[Math.floor(i/3)].robots[i%3]:
    selection.startsWith('profile:')?profiles[Number(selection.slice(8))]:list[+selection]||r
   const {robot}=assignDesign(r,design,version)
   next.robots[i]=robot
   $('#spec'+i).textContent=hasTraining(version)?trainingGame(version).describe(robot):robot.role
  })
 }
 for(const side of [0,1]){
  const select=$('#savedAlliance'+side)
  if(!select)continue
  select.onchange=()=>{
   if(select.value==='')return
   const alliance=alliances[+select.value]
   staged[side]=alliance
   alliance.robots.forEach((robot,j)=>{
    const slot=$('#slot'+(side*3+j))
    slot.querySelector('option[value="saved-alliance"]')?.remove()
    slot.add(new Option(robot.name+' · saved alliance','saved-alliance'))
    slot.value='saved-alliance'
   })
  }
 }
 form.onchange=event=>{
  if(event.target.id.startsWith('slot')){
   const side=Math.floor(Number(event.target.id.slice(4))/3)
   const select=$('#savedAlliance'+side)
   if(select)select.value=''
  }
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
let simRunPanel
function ensureSimRunPanel(){
 if(!simRunPanel){
  simRunPanel=createSimRunPanel({
   getCurrentProject:()=>p,
   getLibrary:library,
   getAlliances:completeAlliances,
   onOpenProject:next=>load(next,'Field Simulator'),
   onNotify:alertText
  })
 }
 return simRunPanel
}
async function tryAtR1(robot){
 const next=structuredClone(p)
 next.robots[0]=assignDesign(next.robots[0],robot,p.game.version).robot
 if(await load(next,'Field Simulator')){selected=0;paint()}
}
function lab(){
 const version=p.game.version
 heading(btn('jump-runs','Large runs','Saved'))
 gameUI().lab(main,{getLibrary:library,save:saveRobotCopy,saveAlliance,tryAtR1,
  describe:hasTraining(version)?trainingGame(version).describe:robot=>robot.role,esc,notify:alertText})
 const panel=ensureSimRunPanel()
 main.append(panel.element)
 panel.refresh()
}
function compareGenerations(){
 playing=false
 loadVersion++
 page='Field Simulator'
 document.body.classList.remove('focus')
 nav()
 heading(btn('go:Strategy training','Strategy training','Strategy')+btn('go:Field Simulator','Single field','Field'))
 window.scrollTo(0,0)
 mountGenerationReplay(main,{requestJSON,api,project:games.find(game=>game.version===p.game.version).project,esc,badge,clock})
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
 if(!local)next='Manual'
 if(next!==page){loadVersion++;window.scrollTo(0,0)}
 playing=false;page=next;document.body.classList.remove('focus');nav()
 if(page==='Field Simulator')return openField()
 if(page==='Manual'){heading();main.insertAdjacentHTML('beforeend',gameUI().manual(metrics));return}
 if(page==='Robot Builder')return robotBuilder()
 if(page==='Simulation')return lab()
 if(page==='Strategy training'&&hasTraining(p.game.version)){
  heading()
  return mountTraining(main,{
   version:p.game.version,api:requestJSON,esc,tryAtR1,save:saveRobotCopy,library:library()
  })
 }
 heading()
 main.insertAdjacentHTML('beforeend','<section class="pad"></section>')
}
async function load(project,destination='Field Simulator'){
 const version=++loadVersion
 const data=destination==='Field Simulator'?await api('match',project):null
 if(version!==loadVersion)return false
 if(project.game.version!==p.game.version){
  gameSessions.set(p.game.version,structuredClone(p))
 }
 p=project;match=data;tick=0;render(destination)
 return true
}
document.addEventListener('click',async e=>{
 const el=e.target.closest('[data-a]')
 if(!el)return
 const [a,k]=el.dataset.a.split(':'),i=+k
 try{
  switch(a){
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
   case 'play':{
    if(tick===match.frames.length-1)tick=0
    playing=!playing
    run.last=performance.now();paint(false);break
   }
   case 'step':playing=false;tick=Math.min(match.frames.length-1,tick+1);paint();break
   case 'paths':paths=!paths;el.classList.toggle('active',paths);paint(false);break
   case 'expand':document.body.classList.toggle('focus');break
   case 'close':dialog.close();break
  }
 }catch(err){alertText(err.message)}
})
// ?game=2027&versus=1&trio=First,Second,Third&plan=cave,cave,cave sets three robots of a saved generation
// (red) against its leading alliance (blue). Optional settings include name, tuning, policy=none, and seed.
async function openVersus(link,training,project){
 const endpoint='training?game='+training.version,generation=Number(link.get('versus'))
 const {id}=await requestJSON(endpoint)
 const {robots}=await requestJSON(endpoint,{action:'replay',id,generation})
 const list=key=>link.get(key)?.split(',').map(value=>value.trim())
 const red=list('trio')?.map(name=>robots.find(robot=>robot.name===name))
 if(red?.length!==3||red.includes(undefined))throw Error('Choose three robots of generation '+generation+' for trio.')
 const plans=training.alliancePlans,plan=plans?.starts()[0]
 if(plan&&link.has('plan'))plan.jobs=list('plan')
 const named=(robot,team)=>({...structuredClone(robot),name:team+' · '+robot.name})
 const challengers=red.map(robot=>{
  const next=named(robot,link.get('name')??'Challenger')
  if(plan)next[plans.key]=plan
  if(link.get('policy')==='none')delete next[training.policyKey]
  if(link.has('tuning'))next[training.tuningKey]=list('tuning').map(Number)
  return next
 })
 await load({...structuredClone(project),seed:Number(link.get('seed')??project.seed),
  robots:[...challengers,...robots.slice(0,3).map(robot=>named(robot,'Gen '+generation))]})
}
const link=new URLSearchParams(location.search)
if(local&&link.get('compare')==='training'){
 const linked=games.find(game=>game.version===Number(link.get('game'))&&hasTraining(game.version))
 if(linked)p=structuredClone(linked.project)
 compareGenerations()
}
else if(local&&link.has('versus')&&hasTraining(Number(link.get('game')))){
 const training=trainingGame(Number(link.get('game')))
 main.innerHTML='<p class="pad" role="status">Simulating the match…</p>'
 await openVersus(link,training,games.find(game=>game.version===training.version).project)
}
else render(local?page:'Manual')
}
initialize().catch(error=>{
 main.innerHTML='<section class="pad"><h1>Could not open the simulator</h1><p role="alert"></p><button type="button" class="primary">Try again</button></section>'
 main.querySelector('[role=alert]').textContent=error.message
 main.querySelector('button').onclick=()=>location.reload()
})
