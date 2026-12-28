import {draw as drawField} from './field.js'
import {replayFrame} from './motion.js'
import {W,H,zone,hub,mid} from './season.js'
import {routine,planRoute,routeControls} from './auto.js'
import {display,internal} from './units.js'

export function mountPlanner(form,model,index,read,p,api){
 const box=document.createElement('section')
 box.className='planner'
 form.lastElementChild.before(box)
 box.innerHTML=`<h3>AUTO path · 20 seconds</h3>
 <p>Drag a numbered waypoint to move it. Click open space to append a target. Drive and Intake flow through connected targets. Give tight turns more time. Shoot slows to the configured firing speed. AUTO climb takes priority during the return window. Blue rotates the route 180°.</p>
 <p>Intake capacity per cycle is estimated from bumper width. Loose FUEL gets pushed when the intake is off or full.</p>
 <div class="row"><label>Preview and optimize<select id="station">${p.robots.map((_,i)=>'<option value="'+i+'" '+(i===index?'selected':'')+'>'+(i<3?'Red ':'Blue ')+(i%3+1)+'</option>').join('')}</select></label><button type="button" class="primary" id="testAuto">Test AUTO</button><button type="button" id="standard">Station default</button><button type="button" id="clearPath">Clear</button><button type="button" id="optimize">Optimize path</button><button type="button" id="accept" hidden>Use optimized path</button></div>
 <p role="status"></p>
 <section class="autoTest" hidden>
  <div class="row"><strong id="testTitle"></strong><button type="button" id="closeTest">Close preview</button></div>
  <canvas aria-label="AUTO preview"></canvas>
  <div class="row"><button type="button" id="testPlay">Pause</button><input aria-label="AUTO timeline" id="testSeek" type="range" min="0" max="230" step="1" value="0"><strong id="testTime"></strong>
  <select aria-label="AUTO speed" id="testSpeed"><option value=".5">0.5×</option><option selected value="1">1×</option><option value="2">2×</option><option value="4">4×</option></select></div>
  <p id="testStats"></p>
 </section><div class="routeGrid"><div><svg viewBox="0 0 ${W*50} ${H*100}" aria-label="AUTO route from alliance wall to center"></svg><p class="duration"></p></div><div class="steps"></div></div>`
 const q=s=>box.querySelector(s),svg=q('svg'),status=q('[role=status]'),opt=q('#optimize')
 let path=model.autoPath??routine(model,index),custom=!!model.autoPath,worker,candidate
 let revision=0,animation
 const panel=q('.autoTest'),test=q('#testAuto')
 function closePreview(){
  revision++;cancelAnimationFrame(animation);panel.hidden=true
  test.disabled=false;test.textContent='Test AUTO'
 }
 q('#closeTest').onclick=closePreview
 test.onclick=async()=>{
  for(const field of form.elements){
   if(field.name!=='name'&&field.willValidate&&!field.reportValidity())return
  }
  closePreview()
  const robot=read(),project=structuredClone(p),version=revision
  if(!robot.name.trim())robot.name="Test robot"
  if(!robot.auto){status.textContent='Enable Run AUTO to test your route.';return}
  if(!worker&&!candidate)status.textContent=''
  project.robots[index]={...robot,autoPath:structuredClone(path)}
  test.disabled=true;test.textContent='Simulating…'
  try{
   const result=await api('auto',project)
   if(version!==revision||!box.isConnected)return
   panel.hidden=false
   q('#testTitle').textContent=q('#station').selectedOptions[0].text+' · Current lineup · 20 s AUTO + 3 s assessment'
   playPreview(panel,result,project,index,id=>animation=id)
   panel.scrollIntoView({block:'nearest'})
  }catch(err){if(version===revision)status.textContent=err.message}
  finally{if(version===revision){test.disabled=false;test.textContent='Test AUTO'}}
 }
 function stop(){
  worker?.terminate();worker=null;opt.textContent='Optimize path'
 }
 function invalidate(){
  closePreview();stop();q('#accept').hidden=true;status.textContent=''
 }
 function draw(){
  const start={x:zone-internal('size',+form.elements.size.value)/2-.012,y:[1.8,3.05,6.18][index%3]}
  const fields=form.elements
  const drive={speed:internal('speed',+fields.speed.value),skill:+fields.skill.value,acceleration:internal('acceleration',+fields.acceleration.value)}
  const points=planRoute(start,path,drive)
  const trace=points.slice(1).map((b,i)=>{
   const a=points[i]
   return b.action==='Shoot'?'L'+b.x*100+' '+b.y*100:'C'+routeControls(a,b).map(v=>v*100).join(' ')
  }).join(' ')
  const rect=(x,y,w,h,color)=>'<rect x="'+x*100+'" y="'+y*100+'" width="'+w*100+'" height="'+h*100+'" fill="'+color+'"/>'
  const label=(x,y,t)=>'<text x="'+x*100+'" y="'+y*100+'" fill="white" text-anchor="middle" font-size="23">'+t+'</text>'
  // Offset only the handles when a route retraces a waypoint.
  const handles=[],leaders=[]
  function marker(w,i){
   let x=w.x,y=w.y
   const fits=()=>x>=.24&&y>=.24&&x<=W/2-.24&&y<=H-.24&&handles.every(h=>Math.hypot(h.x-x,h.y-y)>.49)
   for(let k=0;k<160&&!fits();k++){
    const angle=k*Math.PI/4,r=.54*(1+Math.floor(k/8))
    x=w.x+r*Math.cos(angle);y=w.y+r*Math.sin(angle)
   }
   if(drag?.i===i&&drag.moved){x=w.x+drag.offsetX;y=w.y+drag.offsetY}
   handles.push({x,y})
   const lead=x===w.x&&y===w.y?'':'<line x1="'+w.x*100+'" y1="'+w.y*100+'" x2="'+x*100+'" y2="'+y*100+'" stroke="#fff" stroke-width="3"/>'
   leaders.push(lead)
   return '<g data-point="'+i+'"><circle cx="'+x*100+'" cy="'+y*100+'" r="22" fill="#111827" stroke="white" stroke-width="2"/>'+label(x,y+.08,i<0?'S':i+1)+'</g>'
  }
  const markers=path.map(marker),origin=marker(start,-1)
  svg.innerHTML=rect(0,0,W/2,H,'#223248')+rect(0,0,zone,H,'#533040')+rect(zone,0,1.19,H,'#256678')+
   [1.58,H-3.434].map(y=>rect(zone,y,1.19,1.854,'#66542f')+label(hub,y+1,'BUMP')).join('')+
   label(hub,.7,'TRENCH')+label(hub,H-.56,'TRENCH')+rect(zone,mid-.595,1.19,1.19,'#b63440')+label(hub,mid,'HUB')+
   rect(.38,3.86,.54,.88,'#ad4f58')+rect(0,1.6,.65,.95,'#ac8135')+rect(W/2-.915,mid-2.615,.915,5.23,'#937434')+label(W/2-.47,mid,'FUEL')+
   '<path fill="none" stroke="#ffd340" stroke-width="5" d="M'+start.x*100+' '+start.y*100+' '+trace+'"/>'+
   leaders.join('')+origin+markers.join('')
  const tooFast=[]
  points.slice(1).forEach((b,i)=>{
   const a=points[i],step=q('.steps').children[i]
   if(step){
    const speed=b.action==='Shoot'?0:Math.hypot(b.vx,b.vy)
    step.querySelector('strong').title='Planned exit speed '+display('speed',speed).toFixed(1)+' ft/s'
   }
   if(Math.hypot(b.x-a.x,b.y-a.y)>drive.speed*drive.skill*b.duration)tooFast.push(i+1)
  })
  const t=path.reduce((s,w)=>s+w.seconds,0),end=form.elements.autoClimb.checked?20-form.elements.autoReturn.value:20
  q('.duration').textContent=(custom?'Custom':'Station '+(index%3+1))+' · '+t.toFixed(1)+' s programmed'+(!form.elements.auto.checked?' · AUTO disabled':t>end?' · Cut off at '+end+' s':'')+' · X from wall, Y from top'+(tooFast.length?' · More travel time needed for steps '+tooFast.join(', '):'')
 }
 function render(){
  q('.steps').innerHTML=path.map((w,i)=>`<div><strong>${i+1}</strong><select aria-label="Action ${i+1}">${['Intake','Drive','Shoot'].map(a=>'<option '+(w.action===a?'selected':'')+'>'+a+'</option>').join('')}</select>${['x','y','seconds'].map(k=>'<label>'+({x:'X ft',y:'Y ft',seconds:'Sec'})[k]+'<input required type="number" min="'+(k==='seconds'?.1:0)+'" max="'+(k==='seconds'?20:display(k,k==='x'?W/2:H))+'" step="'+(k==='seconds'?'.1':'any')+'" value="'+display(k,w[k])+'" data-key="'+k+'"></label>').join('')}<button type="button" aria-label="Delete step ${i+1}">×</button></div>`).join('')
  draw()
  Array.from(q('.steps').children).forEach((row,i)=>{
   row.querySelector('button').onclick=()=>change(path.filter((_,j)=>j!==i))
   row.oninput=e=>{
    const el=e.target,k=el.dataset.key
    if(!el.validity.valid)return
    path[i][k||'action']=k?Math.min(k==='y'?H:k==='x'?W/2:20,internal(k,+el.value)):el.value
    custom=true;draw()
   }
  })
 }
 function notifyPathChange(){form.dispatchEvent(new Event('autopathchange'))}
 function change(next,fixed=true){invalidate();path=next;custom=fixed;render();notifyPathChange()}
 let drag=null
 function position(e){
  const b=svg.getBoundingClientRect()
  const bounded=v=>Math.max(0,Math.min(1,v))
  return {x:bounded((e.clientX-b.left)/b.width)*W/2,y:bounded((e.clientY-b.top)/b.height)*H}
 }
 svg.onpointerdown=e=>{
  if(e.button!==0||drag)return
  const i=Number(e.target.closest('[data-point]')?.dataset.point??-1)
  const handle=e.target.closest('[data-point]')?.querySelector('circle')
  drag={i,id:e.pointerId,start:position(e),original:path[i],moved:false,
   offsetX:i<0?0:handle.cx.baseVal.value/100-path[i].x,offsetY:i<0?0:handle.cy.baseVal.value/100-path[i].y}
  svg.setPointerCapture(e.pointerId)
  if(i>=0){
   const row=q('.steps').children[i]
   row.classList.add('moving')
   const list=q('.steps')
   list.scrollTop+=row.getBoundingClientRect().top-list.getBoundingClientRect().top-list.clientHeight/2
  }
 }
 svg.onpointermove=e=>{
  if(!drag||drag.id!==e.pointerId)return
  const {i,start,original}=drag,pt=position(e),dx=pt.x-start.x,dy=pt.y-start.y
  if(!drag.moved&&Math.hypot(dx,dy)<.035)return
  drag.moved=true
  if(i<0)return
  invalidate();custom=true
  const w=path[i]={...original,x:Math.min(W/2,Math.max(0,original.x+dx)),y:Math.min(H,Math.max(0,original.y+dy))}
  const row=q('.steps').children[i]
  for(const k of ['x','y'])row.querySelector('[data-key='+k+']').value=display(k,w[k])
  draw()
 }
 svg.onpointercancel=svg.onlostpointercapture=svg.onpointerup=e=>{
  if(!drag||e.pointerId!==drag.id)return
  const {i,moved,start}=drag
  drag=null
  q('.moving')?.classList.remove('moving')
  if(i>=0&&moved){draw();notifyPathChange()}
  if(e.type!=='pointerup'||i>=0||moved)return
  if(path.length>=40){status.textContent='Maximum 40 steps';return}
  change([...path,{...start,seconds:2,action:'Intake'}])
  q('.steps').scrollTop=q('.steps').scrollHeight
 }
 form.addEventListener('input',e=>{
  if(panel.contains(e.target))return
  invalidate()
  if(!box.contains(e.target)){
   if(!custom&&form.checkValidity()&&e.target.id!=='station'){path=routine(read(),index);render()}else draw()
  }
 })
 q('#station').onchange=e=>{
  invalidate()
  index=+e.target.value
  if(!custom)change(routine(read(),index),false)
  else draw()
 }
 q('#standard').onclick=()=>change(routine(read(),index),false)
 q('#clearPath').onclick=()=>change([])
 q('#accept').onclick=()=>change(candidate)
 opt.onclick=()=>{
  if(worker){invalidate();return}
  for(const field of form.elements){
   if(field.name!=='name'&&field.willValidate&&!field.reportValidity())return
  }
  invalidate()
  const project=structuredClone(p),robot=read()
  if(!robot.name.trim())robot.name='Test robot'
  if(!robot.auto||!path.length){status.textContent='Enable AUTO and add a step first.';return}
  project.robots[index]={...robot,autoPath:path}
  worker=new Worker('/auto-worker.js',{type:'module'})
  opt.textContent='Cancel';status.textContent='Testing timing and target positions…'
  worker.onerror=e=>{stop();status.textContent=e.message}
  worker.onmessage=({data:d})=>{
   if(d.progress){status.textContent='Testing routes · '+d.progress+' / 4 rounds';return}
   stop();candidate=d.path;q('#accept').hidden=!candidate
   status.textContent=d.error||('Alliance AUTO average over 10 fresh layouts · original '+d.before.toFixed(1)+' / candidate '+d.after.toFixed(1)+(candidate?' · Select Use optimized path to apply it.':' · No improvement.'))
  }
  worker.postMessage({project,index})
 }
 render()
 return {get path(){return custom?path:undefined}}
}

function playPreview(panel,{frames},project,index,schedule){
 const q=s=>panel.querySelector(s)
 const canvas=q('canvas'),seek=q('#testSeek'),play=q('#testPlay'),speed=q('#testSpeed')
 const end=frames.length-1
 let cursor=0,last=performance.now(),playing=true
 function paint(){
  const tick=Math.floor(cursor),frame=replayFrame(frames,tick,cursor-tick,index)
  drawField(canvas,project.game,frame,project.robots,true)
  const b=frame.bots[index],ctx=canvas.getContext('2d')
  ctx.beginPath();ctx.arc(b.x*100,b.y*100,project.robots[index].size*76,0,Math.PI*2)
  ctx.strokeStyle='#ffe046';ctx.lineWidth=6;ctx.stroke()
  seek.value=tick
  q('#testTime').textContent=(cursor/10).toFixed(1)+' s'+(cursor>=200?' · Assessment':'')
  q('#testStats').textContent=b.action+' · '+display('speed',b.v).toFixed(1)+' ft/s · '+b.collected+' collected · '+b.load+' held · '+b.scored+' scored · '+b.points+' pts · Red '+frame.score[0]+' / Blue '+frame.score[1]
  play.textContent=playing?'Pause':cursor===end?'Replay':'Play'
 }
 function run(now){
  if(!panel.isConnected||panel.hidden||!playing)return
  cursor=Math.min(end,cursor+Math.max(0,now-last)*Number(speed.value)/100)
  last=now
  if(cursor>=end)playing=false
  paint()
  if(playing)queue()
 }
 let request
 function queue(){request=requestAnimationFrame(run);schedule(request)}
 seek.oninput=()=>{playing=false;cancelAnimationFrame(request);cursor=+seek.value;paint()}
 play.onclick=()=>{
  cancelAnimationFrame(request)
  if(cursor>=end)cursor=0
  playing=!playing;last=performance.now();paint()
  if(playing)queue()
 }
 paint();queue()
}
