import {openVideo} from './comparison-video.js'
import {trainingGame} from './training-games.js'
import {draw} from './field.js'

function generationName(n,hall){
 if(n===0)return hall?.source?'Previous run · Gen '+hall.source.generation:'Starting lineup'
 return 'Generation '+n
}

function decisions(robot,actions,game){
 if(!robot[game.policyKey]){
  const tuning=robot[game.tuningKey]
  if(!tuning)return 'Built-in adaptive controller'
  return 'Adaptive'+tuning.map((value,i)=>' · '+game.tuningNames[i]+' '+Math.round(value*100)+'%').join('')
 }
 const total=actions.reduce((sum,count)=>sum+count,0)
 if(!total)return 'No decisions'
 return actions.map((count,i)=>({count,name:game.actions[i]}))
  .filter(item=>item.count).sort((a,b)=>b.count-a.count)
  .map(({count,name})=>name+' '+Math.round(count/total*100)+'%').join(' · ')
}

export function mountTraining(main,{version,api,esc,tryAtR1,save,library,queued}){
 const game=trainingGame(version),endpoint='training?game='+version
 const root=document.createElement('div')
 root.className='training'
 main.append(root)
 const choices=[]
 function cards(robots,source,selected){
  return robots.map(robot=>{
   const index=choices.push(robot)-1
   return `<label><input type="checkbox" value="${index}" ${selected?'checked':''}>
    <span><b>${esc(robot.name)}</b>${source} · ${esc(game.describe(robot))}</span></label>`
  }).join('')
 }
 const presets=game.presets()
 const saved=library.filter(robot=>!queued.some(item=>item.name===robot.name))
 root.innerHTML=`<p role="alert"></p>
  <section class="pad" data-run hidden>
   <div class="row"><h2 data-status></h2><div class="push"></div>
    <button data-a="generations">Compare generations</button>
    <button data-action="toggle" class="primary"></button><button data-action="new">New run</button></div>
   <div class="metrics">
    <span>Matches played<b data-matches></b></span><span>Generation<b data-generation></b></span>
    <span>Last checkpoint<b data-checkpoint></b></span>
   </div>
   <progress aria-label="Generation progress"></progress>
   <p data-last></p>
   <div data-hall hidden>
    <h3>Hall of Fame</h3>
    <p data-champion></p>
    <p data-verdict></p>
    <p>Every 10 generations, the full roster faces the champion on identical hardware and both colors. A challenger needs at least ${Number(((game.hallWinRate??.625)*100).toFixed(1))}% wins and a positive average margin to replace it. Compare generations to watch archived champions.</p>
   </div>
   <div data-groups hidden>
    <h3>Group challenges</h3>
    <p data-tested></p>
    <p data-accepted></p>
    <p>After individual trials, pairs and trios try changes together. Promising groups must then gain at least half a standard error on new seeds. Accepted groups play again to measure each change alone.</p>
   </div>
   <p data-plans hidden></p>
   <h3>Current strategies</h3>
   <div class="result-table"><table><thead><tr><th>Robot</th><th>Promotions</th><th>Last individual challenger</th><th>Current strategy · decisions</th><th>Use strategy</th></tr></thead><tbody></tbody></table></div>
   <p>Challengers face <span data-trials></span> paired trials across all stations. ${game.confidence?'Promotion requires an average gain of at least one standard error.':'Promotion requires a better margin in at least two thirds of them, a positive average gain and an equal or better win–loss record.'}</p>
   <p>Points show the challenger’s average change in alliance score margin. Learned strategies show decision frequencies. Adaptive strategies show controller settings.</p>
  </section>
  <section class="pad" data-setup hidden>
   <h2>Choose robots for self-play</h2>
   <p>Each robot learns its own TELEOP strategy. The simulator fills six stations from your selection, reusing designs as needed. Add custom robots by saving or queuing them in Simulation.</p>
   <div class="grid">${cards(presets,'Preset',true)}${cards(queued,'Queued',true)}${cards(saved,'Saved',false)}</div>
   <label class="row"><input type="checkbox" data-enable-hall checked>Hall of Fame training</label>
   <p>Play against current robots, built-in opponents and past champions. Winning strategies can return as challengers.</p>
   <label class="row">Stop after <input type="number" data-limit min="1" step="1" placeholder="Unlimited"> generations</label>
   <div class="row"><button class="primary" data-action="start">Start training</button><span data-count></span><button data-action="cancel">Cancel</button></div>
  </section>
  <section class="pad"><h2>How training works</h2>
   <p>Each generation tests variations of TELEOP strategies in full ${game.name} matches. Learned action weights compete with the built-in controller and variations of its ${game.tuningNames.map(name=>name.toLowerCase()).join(', ')} settings. Hardware and AUTO stay fixed.</p>
   <p>Training continues on the local server until you pause it or reach the target generation. Progress saves after each challenge. After a server restart, resume from the last checkpoint.</p>
  </section>`
 const q=selector=>root.querySelector(selector)
 const setup=q('[data-setup]')
 const start=q('[data-action=start]')
 const toggle=q('[data-action=toggle]')
 const selected=()=>Array.from(setup.querySelectorAll('input[value]:checked'),input=>choices[input.value])
 let run,editing=false,busy=false,timer,revision=0
 function count(){
  const n=selected().length
  q('[data-count]').textContent=n+' selected · up to 32'
  start.disabled=busy||!n||n>32
 }
 setup.onchange=count
 function display(next){
  const changed=run?.id!==next.id
  if(changed||next.running)editing=false
  run=next
  q('[role=alert]').textContent=run.error||''
  setup.hidden=!!run.id&&!editing
  q('[data-action=cancel]').hidden=!run.id
  q('[data-run]').hidden=!run.id
  count()
  if(!run.id)return
  toggle.textContent=run.running?'Pause':'Resume'
  toggle.disabled=busy||editing
  q('[data-action=new]').hidden=run.running||editing
  q('[data-status]').textContent=run.running?'Training in progress':'Training paused'
  q('[data-matches]').textContent=run.matches.toLocaleString()
  const progress=run.progress??run.matches%run.perGeneration
  q('[data-generation]').textContent=!run.running&&!progress?run.generation+' completed':(run.generation+1)+' · '+progress+' / '+run.perGeneration+(run.perGenerationIsMinimum?'+':'')
  q('[data-groups]').hidden=!run.groups
  if(run.groups){
   const {stats,lastAccepted}=run.groups
   q('[data-tested]').textContent=stats.tested+' groups tested · '+stats.accepted+' accepted'
   const points=({mean})=>(mean>0?'+':'')+mean.toFixed(1)
   const accepted=q('[data-accepted]')
   accepted.textContent=''
   if(lastAccepted){
    const {members,audit}=lastAccepted
    const alone=members.map((name,i)=>name+' '+points(audit.parts[i])).join(', ')
    accepted.textContent='Last accepted group · '+points(audit.group)+' points together. Tested alone, '+alone+'.'
   }
  }
  q('[data-plans]').hidden=!run.plans
  if(run.plans){
   const {stats,current,progress}=run.plans
   q('[data-plans]').textContent='Alliance plan · '+current.description+' · '+stats.tried+' plan tests, '+stats.accepted+' accepted'+
    (progress?' · '+(progress.mean>0?'+':'')+progress.mean.toFixed(1)+' ± '+progress.se.toFixed(1)+' points against the starting plan':'')
  }
  const hall=run.hall
  q('[data-hall]').hidden=!hall
  if(hall){
   const {last,champion,checks,matches,promotions}=hall
   q('[data-champion]').textContent='Champion · '+generationName(champion,hall)+' · '+promotions.length+' promotions in '+checks+' challenges · '+matches.toLocaleString()+' additional matches'
   q('[data-verdict]').textContent=last?
    'Generation '+last.generation+' vs '+generationName(last.opponent,hall)+' · '+last.wins+' wins, '+last.losses+' losses, '+(last.games-last.wins-last.losses)+' ties · '+last.margin.toFixed(1)+' pts per match · '+(last.promoted?'New champion':'Champion retained'):
    'First championship at generation 10'
  }
  q('[data-trials]').textContent=run.trials
  q('progress').max=run.perGeneration
  q('progress').value=progress
  q('[data-checkpoint]').textContent=new Date(run.savedAt).toLocaleTimeString()
  const last=run.last
  q('[data-last]').textContent=last?`Last trial · ${last.name} · Red ${last.red} – ${last.blue} Blue`:'Preparing the first match…'
  if(changed)q('tbody').innerHTML=run.entries.map(({robot},i)=>`<tr>
   <td>${esc(robot.name)}<br><span>${esc(game.describe(robot))}</span></td><td></td><td></td><td></td><td><div class="row">
   <button data-action="save" data-index="${i}">Save copy</button>
   ${hall?'<button data-action="champion" data-index="'+i+'">Save champion</button>':''}
   <button data-action="try" data-index="${i}">Try at R1</button></div></td></tr>`).join('')
  run.entries.forEach(({robot,wins,result,groupActions},i)=>{
   const cells=q('tbody').rows[i].cells
   cells[1].textContent=wins
   cells[2].textContent=result?(result.promoted?'Promoted':'Kept current')+' · '+(result.margin>0?'+':'')+result.margin.toFixed(1)+' pts':'Pending'
   if(result?.improved!==undefined)cells[2].textContent+=' · improved '+result.improved+'/'+result.trials
   cells[3].textContent=result?decisions(robot,groupActions??result.actions,game):'Awaiting first trials'
  })
 }
 async function refresh(command){
  clearTimeout(timer)
  const request=++revision
  busy=!!command
  if(busy){start.disabled=true;toggle.disabled=true}
  try{
   const next=await api(endpoint,command)
   if(request!==revision||!root.isConnected)return
   busy=false
   display(next)
  }catch(e){
   if(request!==revision)return
   busy=false
   count()
   toggle.disabled=editing
   q('[role=alert]').textContent=e.message
   if(command)return
  }
  if(root.isConnected)timer=setTimeout(()=>{if(root.isConnected)refresh()},run?.running?1500:5000)
 }
 root.onclick=async event=>{
  const button=event.target.closest('[data-action]')
  if(!button||busy)return
  const {action,index}=button.dataset
  try{
   if(action==='new'||action==='cancel'){
    editing=action==='new'
    display(run)
    if(editing)setup.scrollIntoView({block:'nearest'})
   }
   if(action==='start'){
    const limit=q('[data-limit]')
    if(!limit.reportValidity())return
    if(run.id&&!confirm('Archive this run and start a new one?'))return
    refresh({action,id:run.id,robots:selected(),hallOfFame:q('[data-enable-hall]').checked,until:limit.value?limit.valueAsNumber:undefined})
   }
   if(action==='champion'){
    const snapshot=await api(endpoint,{action:'replay',id:run.id,generation:run.hall.champion})
    save(snapshot.robots[index])
   }
   if(action==='toggle')refresh({action:run.running?'pause':'resume',id:run.id})
   if(action==='save')save(run.entries[index].robot)
   if(action==='try')await tryAtR1(run.entries[index].robot)
  }catch(e){q('[role=alert]').textContent=e.message}
 }
 refresh()
}

// The final result, laid over the field for the last two seconds of a replay.
export const overviewTicks=20
export function resultsOverview(match,sections){
 const card=document.createElement('div'),[red,blue]=[0,1].map(side=>sections(match,side))
 const points=value=>value==null?'':value+' pts'
 const cell=([,count,value],side)=>`<td class="${side}">${count==null?points(value):count+(value==null?'':'<small>'+points(value)+'</small>')}</td>`
 card.className='result-overview'
 card.hidden=true
 card.innerHTML=`<table><thead><tr><td class="red">${match.results[0].total}</td><th>FINAL</th><td class="blue">${match.results[1].total}</td></tr></thead>
  ${red.map(([title,value,rows],i)=>`<tbody><tr class="result-section"><td>${points(value)}</td><th>${title}</th><td>${points(blue[i][1])}</td></tr>
  ${rows.map((row,j)=>`<tr>${cell(row,'red')}<th>${row[0]}</th>${cell(blue[i][2][j],'blue')}</tr>`).join('')}</tbody>`).join('')}</table>`
 return card
}

export async function mountGenerationReplay(main,{requestJSON,api,season,esc,badge,clock}){
 const game=trainingGame(season.game.version),endpoint='training?game='+game.version
 const root=document.createElement('div')
 root.className='generation-replay'
 main.append(root)
 root.innerHTML=`<div class="row replay-controls">
  <button class="primary" data-play>Play both</button>
  <button data-teleop>Jump to TELEOP</button>
  <select aria-label="Replay speed" data-rate>${[1,2,4,8,16].map(n=>`<option value="${n}">${n}×</option>`).join('')}</select>
  <input type="range" min="0" value="230" aria-label="Shared match time">
  <output></output>
  <button data-video>Export video</button>
 </div><p role="status">Loading training generations…</p>
 <div class="side-replay-grid"></div>`
 const q=selector=>root.querySelector(selector)
 const play=q('[data-play]'),seek=q('input'),jump=q('[data-teleop]'),rate=q('[data-rate]'),video=q('[data-video]')
 const status=q('[role=status]'),grid=q('.side-replay-grid')
 let panels=[],selected=2,animation,lastTime,position=400
 function pause(){
  cancelAnimationFrame(animation)
  animation=null
  play.textContent='Play both'
 }
 function paint(){
  const tick=Math.floor(position)
  seek.value=tick
  q('output').textContent=clock(tick/10)+' · '+game.phase(panels[0].frames[tick],tick)
  for(const panel of panels){
   const {frames,robots,canvas,rows,score,reason}=panel
   const frame=frames[tick]
   const view=game.replay(frames,tick,position-tick,selected)
   draw(canvas,season.game,view,robots,true)
   const tracked=view.bots[selected]
   const context=canvas.getContext('2d')
   context.save()
   context.beginPath()
   context.arc(tracked.x*100,tracked.y*100,66,0,2*Math.PI)
   context.strokeStyle='#182332'
   context.lineWidth=12
   context.stroke()
   context.strokeStyle='#ffe051'
   context.lineWidth=7
   context.stroke()
   context.restore()
   score.textContent=frame.score.join(' – ')
   if(panel.overview)panel.overview.hidden=tick<frames.length-1-overviewTicks
   frame.bots.forEach((bot,i)=>{
    rows[i].classList.toggle('active',i===selected)
    rows[i].querySelector('span').textContent=bot.intent||bot.action
    rows[i].querySelector('output').textContent=bot.load+' / '+bot.scored
   })
   const bot=frame.bots[selected]
   reason.textContent=robots[selected].name+' · '+bot.action+' · '+(bot.reason||bot.mode||robots[selected].role)
  }
 }
 function advance(now){
  if(!root.isConnected)return
  position=Math.min(+seek.max,position+(now-lastTime)*Number(rate.value)/100)
  lastTime=now
  paint()
  if(position>=+seek.max)pause()
  else animation=requestAnimationFrame(advance)
 }
 function ready(value){
  play.disabled=jump.disabled=seek.disabled=video.disabled=!value
  for(const panel of panels)panel.picker.disabled=!value
 }
 async function loadPanel(panel,id){
  const generation=Number(panel.picker.value)
  const snapshot=await requestJSON(endpoint,{action:'replay',id,generation})
  const pool=snapshot.robots
  // Prefer a benchmark from the opposing alliance when a sixth robot is needed.
  const extra=pool.slice(0,3).find(robot=>robot.name==='Average')??pool[0]
  const robots=Array.from({length:6},(_,i)=>pool[i]??(pool.length===5?extra:pool[i%pool.length]))
  const match=await api('match',{...season,robots}),{frames}=match
  panel.match=match
  panel.frames=frames
  panel.overview?.remove()
  panel.overview=game.resultSections&&resultsOverview(match,game.resultSections)
  if(panel.overview)panel.stage.append(panel.overview)
  panel.robots=robots
  panel.generation=generation
  panel.note.textContent=snapshot.reconstructed?'Reconstructed':''
  panel.canvas.onclick=event=>{
   const rect=panel.canvas.getBoundingClientRect()
   const x=event.offsetX/rect.width*season.game.width
   const y=event.offsetY/rect.height*season.game.height
   const bots=frames[Math.floor(position)].bots
   const index=bots.findIndex(bot=>Math.hypot(bot.x-x,bot.y-y)<.6)
   if(index>=0){selected=index;paint()}
  }
  panel.rows.forEach((row,i)=>{
   row.innerHTML=badge(i)+`<b>${esc(robots[i].name)}</b><span></span><output></output>`
   row.onclick=()=>{selected=i;paint()}
  })
 }
 function panelFor(generations,generation,label,hall){
  const article=document.createElement('article')
  article.innerHTML=`<div class="row"><select aria-label="${label} generation">
   ${generations.map(n=>`<option value="${n}">${generationName(n,hall)}${hall?.champion===n?' · Champion':hall?.promotions.includes(n)?' · Hall of Fame':''}</option>`).join('')}
   </select><span></span><b class="push"></b></div>
   <div class="replay-stage"><canvas aria-label="${label} match field"></canvas>
   <div class="row replay-legend">Robot · Current decision<span class="push">Held / Scored</span></div>
   ${Array.from({length:6},()=>'<button></button>').join('')}<p></p></div>`
  grid.append(article)
  const picker=article.querySelector('select')
  picker.value=generation
  return {picker,stage:article.querySelector('.replay-stage'),canvas:article.querySelector('canvas'),rows:article.querySelectorAll('button'),
   reason:article.querySelector('p'),score:article.querySelector('b'),note:article.querySelector('span')}
 }
 ready(false)
 try{
  const {id,generations=[],hall}=await requestJSON(endpoint)
  if(!generations.length){
   status.textContent='Complete a generation in Strategy training to watch it here.'
   return
  }
  const latest=generations.at(-1)
  const reference=hall&&hall.champion!==latest?hall.champion:generations[0]
  const query=new URLSearchParams(location.search)
  const chosen=(side,fallback)=>query.has(side)&&generations.includes(+query.get(side))?+query.get(side):fallback
  panels=[panelFor(generations,chosen('left',reference),'Left',hall),panelFor(generations,chosen('right',latest),'Right',hall)]
  const description='Same stations and seed '+season.seed+' on both fields. Select a robot below either field to follow its decisions.'
  status.textContent='Simulating both fields…'
  ready(false)
  await Promise.all(panels.map(panel=>loadPanel(panel,id)))
  if(!root.isConnected)return
  for(const panel of panels)panel.picker.onchange=async()=>{
   pause()
   ready(false)
   status.textContent='Simulating generation '+panel.picker.value+'…'
   try{
    await loadPanel(panel,id)
    history.replaceState(null,'','/?compare=training&game='+game.version+'&left='+panels[0].generation+'&right='+panels[1].generation)
    status.textContent=description
    paint()
   }catch(e){
    panel.picker.value=panel.generation
    status.textContent=e.message
   }finally{ready(true)}
  }
  seek.max=panels[0].frames.length-1
  seek.oninput=()=>{pause();position=Number(seek.value);paint()}
  jump.onclick=()=>{pause();position=game.teleopTick;paint()}
  video.onclick=()=>{
   pause()
   openVideo({panels,training:game,season,api,champion:hall?.champion,position})
  }
  play.onclick=()=>{
   if(animation)return pause()
   if(position>=+seek.max)position=0
   lastTime=performance.now()
   play.textContent='Pause both'
   animation=requestAnimationFrame(advance)
  }
  status.textContent=description
  ready(true)
  paint()
 }catch(e){status.textContent=e.message}
}
