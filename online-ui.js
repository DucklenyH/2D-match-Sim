import {draw} from './field.js'
import {replayFrame} from './motion.js'
import {boundaries,effectiveCapacity,stages} from './season.js'

const seat=i=>(i<3?'R':'B')+(i%3+1)
const seatColor=i=>i<3?'red':'blue'
const keyControls={
 KeyW:'up',ArrowUp:'up',KeyS:'down',ArrowDown:'down',
 KeyA:'left',ArrowLeft:'left',KeyD:'right',ArrowRight:'right',
 KeyE:'intake',Space:'shoot',KeyC:'climb'
}
const roomKey='drivebase.online.seat'
const playingPhase=phase=>phase==='playing'||phase==='finished'

export function invitedRoom(){
 return (new URL(location.href).searchParams.get('room')||'').toUpperCase()
}
function roomUrl(code){
 const url=new URL(location.href)
 if(code)url.searchParams.set('room',code)
 else url.searchParams.delete('room')
 return url
}
function restoreSeat(){
 try{return JSON.parse(sessionStorage.getItem(roomKey))}catch{return null}
}
function saveSeat(value){
 try{
  if(value)sessionStorage.setItem(roomKey,JSON.stringify(value))
  else sessionStorage.removeItem(roomKey)
 }catch{}
}
async function request(action,body){
 const response=await fetch('/online/'+action,{
  method:'POST',headers:{'Content-Type':'application/json'},
  body:JSON.stringify(body),signal:AbortSignal.timeout(3500)
 })
 const data=await response.json().catch(()=>null)
 if(!response.ok||!data){
  const error=Error(data?.error||'Room server unavailable.')
  error.status=response.status
  throw error
 }
 return data
}
function timerText(tick,phase){
 const end=phase===0?boundaries[1]:phase===1?boundaries[2]:boundaries[8]
 const seconds=Math.max(0,Math.ceil((end-tick)/10))
 return Math.floor(seconds/60)+':'+String(seconds%60).padStart(2,'0')
}

export function createOnlineWorkspace(cues){
 const root=document.createElement('div')
 root.className='online-workspace'
 root.innerHTML=`
  <section class="pad online-join" data-join>
   <h2>REBUILT · 3 vs 3</h2>
   <form>
    <label>Player name<input name="player" required maxlength="24" autocomplete="nickname"></label>
    <label>Room code<input name="room" maxlength="12" autocomplete="off" autocapitalize="characters" spellcheck="false"></label>
    <div class="row">
     <button type="submit" name="action" value="create">Create room</button>
     <button type="submit" class="primary" name="action" value="join">Join room</button>
    </div>
   </form>
  </section>
  <div class="online-match" data-match hidden>
   <section class="arena online-arena">
    <div class="online-score">
     <div class="red"><span>Red</span><b data-red-score>0</b><small data-red-hub></small></div>
     <div><b data-clock>0:20</b><small data-phase>Waiting for players</small></div>
     <div class="blue"><span>Blue</span><b data-blue-score>0</b><small data-blue-hub></small></div>
    </div>
    <div class="online-field">
     <canvas aria-label="Live REBUILT field" tabindex="0" hidden></canvas>
     <p data-overlay>Empty seats fill with AI at match start.</p>
    </div>
    <div class="online-controls" data-controls hidden>
     <div class="row online-drivers">
      <b data-driver></b><span data-fuel></span><span data-action></span>
     </div>
     <div class="row online-inputs">
      <div class="online-dpad" aria-label="Drive controls" role="group">
       <button type="button" data-control="up" aria-label="Drive up">↑</button>
       <button type="button" data-control="left" aria-label="Drive left">←</button>
       <button type="button" data-control="down" aria-label="Drive down">↓</button>
       <button type="button" data-control="right" aria-label="Drive right">→</button>
      </div>
      <button type="button" data-control="intake">Intake <kbd>E</kbd></button>
      <button type="button" data-control="shoot">Shoot <kbd>Space</kbd></button>
      <button type="button" data-control="climb">Climb <kbd>C</kbd></button>
     </div>
     <p>Use WASD or the arrow keys to drive. Hold Intake, Shoot, or Climb to operate your robot.</p>
    </div>
   </section>
   <section class="pad online-roster">
    <div class="row"><h2 data-room-title>Room</h2><button type="button" data-sound aria-pressed="true">Sound on</button></div>
    <ul data-players></ul>
    <label>Invite link<input data-link readonly></label>
    <div class="row">
     <button type="button" data-copy>Copy link</button>
     <button type="button" class="primary" data-start disabled>Start match</button>
     <button type="button" data-leave>Leave room</button>
    </div>
   </section>
  </div>
  <p class="online-status" data-status role="status"></p>`
 const q=selector=>root.querySelector(selector),form=q('form'),canvas=q('canvas')
 const rows=Array.from({length:6},(_,i)=>{
  const row=document.createElement('li')
  row.innerHTML='<b class="badge '+seatColor(i)+'">'+seat(i)+'</b><span></span>'
  q('[data-players]').append(row)
  return row
 })
 let current=null,state=null,viewOpen=false,reconnecting=false,busy=false,pollTimer,drawTimer,previousFrame,frameAt
 const keys=new Set(),pointers=new Map()
 const status=message=>{if(q('[data-status]').textContent!==message)q('[data-status]').textContent=message}
 const put=(name,value)=>{const el=q('[data-'+name+']');if(el.textContent!==String(value))el.textContent=value}
 function controls(){
  const active=new Set([...keys].map(key=>keyControls[key]).concat([...pointers.values()]))
  return {x:Number(active.has('right'))-Number(active.has('left')),y:Number(active.has('down'))-Number(active.has('up')),
   intake:active.has('intake'),shoot:active.has('shoot'),climb:active.has('climb')}
 }
 function clearInputs(){keys.clear();pointers.clear();markControls()}
 function markControls(){
  const active=new Set([...keys].map(key=>keyControls[key]).concat([...pointers.values()]))
  for(const button of root.querySelectorAll('[data-control]'))button.classList.toggle('active',active.has(button.dataset.control))
 }
 const canDrive=()=>viewOpen&&!document.hidden&&state?.phase==='playing'&&!reconnecting
 root.addEventListener('pointerdown',()=>cues.unlock())
 window.addEventListener('keydown',event=>{
  if(!canDrive()||!Object.hasOwn(keyControls,event.code)||event.target.closest?.('input,select,textarea,button,[contenteditable]'))return
  event.preventDefault()
  cues.unlock()
  keys.add(event.code);markControls()
 })
 window.addEventListener('keyup',event=>{if(keys.delete(event.code))markControls()})
 window.addEventListener('blur',clearInputs)
 document.addEventListener('visibilitychange',clearInputs)
 for(const button of root.querySelectorAll('[data-control]')){
  button.addEventListener('pointerdown',event=>{
   if(!canDrive()||event.button!==0)return
   event.preventDefault()
   button.setPointerCapture(event.pointerId)
   pointers.set(event.pointerId,button.dataset.control);markControls()
  })
  for(const type of ['pointerup','pointercancel','lostpointercapture']){
   button.addEventListener(type,event=>{if(pointers.delete(event.pointerId))markControls()})
  }
 }
 function drawView(now){
  if(!viewOpen||!state?.frame)return
  const frame=state.frame
  const mix=Math.min(1,(now-frameAt)/100)
  const shown=previousFrame&&mix<1?replayFrame([previousFrame,frame],0,mix,current.slot):frame
  draw(canvas,state.game,{...shown,playerSlot:current.slot},state.robots,false)
  if(state.phase==='playing'&&mix<1)drawTimer=requestAnimationFrame(drawView)
 }
 function show(next){
  const old=state
  if(old&&next.matchId<old.matchId)return
  if(old&&next.matchId===old.matchId&&next.tick<old.tick&&playingPhase(next.phase))return
  const waiting=next.phase==='lobby',countdown=next.phase==='countdown'
  const frame=next.frame,tick=next.tick
  if(old?.frame&&old.matchId===next.matchId&&old.tick<tick)previousFrame=old.frame
  else if(!old?.frame||old.matchId!==next.matchId||!frame)previousFrame=null
  state=next
  q('[data-join]').hidden=true
  q('[data-match]').hidden=false
  put('room-title','Room '+next.code)
  rows.forEach((row,i)=>{
   const player=next.players[i]
   row.classList.toggle('online-you',i===current.slot)
   row.lastElementChild.textContent=player?player.name+(i===current.slot?' (you)':'')+(player.connected?'':' · Disconnected'):
    next.aiSlots?.includes(i)?next.robots[i].name+' · AI':'Open seat'
  })
  q('[data-start]').disabled=!next.canStart||busy
  const drivers=next.players.filter(player=>player?.connected).length
  const bots=next.players.length-drivers
  put('start',next.phase==='finished'?'Rematch':bots?'Start with '+bots+(bots===1?' bot':' bots'):'Start match')
  const url=roomUrl(next.code).href
  if(q('[data-link]').value!==url)q('[data-link]').value=url
  canvas.hidden=!frame
  q('[data-controls]').hidden=!playingPhase(next.phase)
  q('[data-overlay]').hidden=!waiting&&!countdown&&next.phase!=='finished'
  const red=frame?.score[0]??0,blue=frame?.score[1]??0
  put('overlay',waiting?drivers+' '+(drivers===1?'driver':'drivers')+' · Empty seats fill with AI':countdown?'Starting in '+next.countdown:
   red===blue?'Match tied':(red>blue?'Red':'Blue')+' wins')
  put('red-score',red);put('blue-score',blue)
  put('red-hub',frame?(frame.active[0]?'HUB active':'HUB inactive'):'')
  put('blue-hub',frame?(frame.active[1]?'HUB active':'HUB inactive'):'')
  put('clock',frame?timerText(tick,frame.phase):'0:20')
  put('phase',waiting?'Lobby':countdown?'Countdown':next.phase==='finished'?'Final':stages[frame.phase])
  if(frame){
   const bot=frame.bots[current.slot],robot=next.robots[current.slot]
   put('driver',seat(current.slot)+' · '+robot.name)
   put('fuel',bot.load+' / '+effectiveCapacity(robot)+' FUEL')
   put('action',bot.reason||bot.action)
  }
  if(viewOpen&&next.phase==='playing'&&(old?.phase==='countdown'||!old&&tick<=2)){
   cues.advance(-1,tick)
   canvas.focus({preventScroll:true})
  }else if(viewOpen&&old?.phase==='playing'&&old.matchId===next.matchId){
   cues.advance(old.tick,tick)
  }
  if(viewOpen&&frame&&(!old?.frame||old.tick!==tick||old.matchId!==next.matchId)){
   frameAt=performance.now()
   cancelAnimationFrame(drawTimer)
   drawTimer=requestAnimationFrame(drawView)
  }
 }
 function setSeat(session){
  current=session
  saveSeat(session)
  if(viewOpen)history.replaceState(null,'',roomUrl(session?.code))
 }
 function reset(){
  clearTimeout(pollTimer)
  clearInputs()
  state=null;previousFrame=null
  setSeat(null)
  q('[data-join]').hidden=false
  q('[data-match]').hidden=true
 }
 async function poll(){
  if(!current)return
  const session=current,begin=performance.now()
  try{
   const input=canDrive()?controls():{}
   const next=await request('poll',{code:session.code,token:session.token,input})
   if(current!==session)return
   if(reconnecting)status('')
   reconnecting=false
   show(next)
  }catch(error){
   if(current!==session)return
   if(error.status===404||error.status===403){reset();status(error.message);return}
   reconnecting=true;clearInputs();status('Connection interrupted. Reconnecting…')
  }
  if(current===session){
   const interval=reconnecting?900:state?.phase==='playing'?100:260
   pollTimer=setTimeout(poll,Math.max(0,interval-(performance.now()-begin)))
  }
 }
 form.onsubmit=async event=>{
  event.preventDefault()
  if(busy||current)return
  const action=event.submitter?.value||'join',code=form.elements.room.value.trim().toUpperCase()
  if(action==='join'&&!code){status('Enter a room code.');form.elements.room.focus();return}
  cues.unlock()
  busy=true
  for(const button of form.querySelectorAll('button'))button.disabled=true
  try{
   const {state:next,...session}=await request(action,{code,name:form.elements.player.value.trim()})
   setSeat(session)
   reconnecting=false;status('')
   show(next)
   poll()
  }catch(error){status(error.message)}
  finally{
   busy=false
   for(const button of form.querySelectorAll('button'))button.disabled=false
  }
 }
 q('[data-start]').onclick=async()=>{
  if(busy||!current)return
  busy=true;q('[data-start]').disabled=true
  cues.unlock()
  const session=current
  try{
   const next=await request('start',{code:session.code,token:session.token})
   if(current===session){clearInputs();status('');show(next)}
  }catch(error){status(error.message)}
  finally{busy=false;q('[data-start]').disabled=!state?.canStart}
 }
 q('[data-leave]').onclick=async()=>{
  if(!current)return
  const {code,token}=current
  reset();status('')
  try{await request('leave',{code,token})}catch(error){status(error.message)}
 }
 q('[data-copy]').onclick=async()=>{
  const link=q('[data-link]')
  try{await navigator.clipboard.writeText(link.value);status('Invite link copied.')}
  catch{link.select();status('Copy the selected invite link.')}
 }
 q('[data-sound]').onclick=()=>{
  cues.setEnabled(!cues.enabled)
  cues.unlock()
  updateSound()
 }
 function updateSound(){
  put('sound',cues.enabled?'Sound on':'Sound off')
  q('[data-sound]').setAttribute('aria-pressed',String(cues.enabled))
 }
 return {
  root,
  show(){
   viewOpen=true
   updateSound()
   if(current){
    history.replaceState(null,'',roomUrl(current.code))
    if(state?.frame){frameAt=performance.now()-100;drawView(performance.now())}
    return
   }
   const invite=invitedRoom(),saved=restoreSeat()
   form.elements.room.value=invite
   if(saved?.token&&(!invite||saved.code===invite)){
    setSeat(saved)
    q('[data-join]').hidden=true
    reconnecting=true
    status('Reconnecting to room '+saved.code+'…')
    poll()
   }
  },
  hide(){
   viewOpen=false;clearInputs();cancelAnimationFrame(drawTimer)
   history.replaceState(null,'',roomUrl(null))
  }
 }
}
