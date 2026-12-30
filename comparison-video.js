import {draw} from './field.js'

const width=1920,height=1080,fps=30
const gold='#ffdb58',aqua='#55eddf',white='#f4f7ff',muted='#99aec6'
const colors=['#ff6d78','#62b2ff']
const generation=(panel,champion)=>panel.generation===0?panel.label??'Starting lineup':
 (panel.generation===champion?'Champion  /  ':'')+'Gen '+panel.generation

async function headToHead(panels,project,api){
 // Each alliance gets the same three designs at corresponding stations.
 return Promise.all([0,3].map(async offset=>{
  const robots=panels.flatMap(panel=>panel.robots.slice(offset,offset+3))
  const match=await api('match',{...project,robots})
  return {robots,match,frames:match.frames}
 }))
}

function broadcast(canvas,training,panels,fields,champion,versus){
 canvas.width=width
 canvas.height=height
 const {boundaries,name,project:{game}}=training
 const fieldHeight=Math.min(426,Math.round(878*game.height/game.width))
 const ctx=canvas.getContext('2d',{alpha:false})
 const arena=document.createElement('canvas')
 const background=ctx.createLinearGradient(0,0,width,height)
 background.addColorStop(0,'#112638')
 background.addColorStop(.52,'#060e1d')
 background.addColorStop(1,'#132339')
 function text(value,x,y,size,color=white,align='left',limit=width,weight=700){
  ctx.fillStyle=color
  ctx.textAlign=align
  ctx.font=weight+' '+size+'px "Segoe UI", Arial, sans-serif'
  ctx.fillText(value,x,y,limit)
 }
 function box(x,y,w,h,color){
  ctx.fillStyle=color
  ctx.fillRect(x,y,w,h)
 }
 // Cover the field and robot list with the final breakdown.
 function overview(match,x){
  const [red,blue]=[0,1].map(side=>training.resultSections(match,side))
  const rows=red.flatMap(([title,value,items],i)=>[
   {title,values:[value,blue[i][1]]},
   ...items.map(([label,...cells],j)=>({label,values:[cells,blue[i][2][j].slice(1)]}))
  ])
  const step=Math.min(44,790/rows.length),size=Math.round(step*.62)
  box(x+12,228,878,805,'#101f31')
  rows.forEach(({title,label,values},i)=>{
   const y=236+i*step
   if(title)box(x+12,y,878,step-2,'#1d3650')
   text(title??label,x+451,y+step*.72,size,title?gold:white,'center',390)
   values.forEach((value,side)=>{
    const [count,points]=title?[null,value]:value,edge=side?x+870:x+32,align=side?'right':'left'
    if(count!=null)text(count,edge,y+step*.72,size,colors[side],align,100,900)
    if(points!=null)text(points+' pts',count==null?edge:side?x+780:x+122,y+step*.72,size*.8,title?gold:muted,align,120)
   })
  })
 }
 const labels=panels.map(p=>generation(p,champion).toUpperCase())
 const last=fields[0].frames.length-1
 return (position,speed)=>{
  const tick=Math.floor(position),frame=fields[0].frames[tick]
  const final=tick===last
  box(0,0,width,height,background)
  for(let i=0;i<6;i++){
   ctx.save()
   ctx.transform(1,0,-.42,1,0,0)
   box(62+i*18,30,11,46,i<3?gold:aqua)
   ctx.restore()
  }
  text(name,172,74,54,white,'left',280,'italic 900')
  text(versus?'HEAD TO HEAD':'GENERATION COMPARISON',464,71,28,muted)
  text(final?'FINAL':training.phase(frame,tick).toUpperCase(),1284,71,34,aqua,'right')
  const seconds=training.clock(tick)
  text(Math.floor(seconds/60)+':'+String(seconds%60).padStart(2,'0'),1470,75,52,white,'right')
  text('REPLAY   /   '+speed+'×',1874,70,28,muted,'right')
  box(44,103,1832,6,'#33465a')
  box(44,103,1832*position/last,6,aqua)
  for(const t of boundaries.slice(1,-1))box(44+1832*t/last,99,3,14,white)
  fields.forEach(({frames,robots,match},column)=>{
   const x=44+column*930
   const view=training.replay(frames,tick,position-tick,2)
   const accent=panels[column].generation===champion?gold:aqua
   box(x,136,902,897,'#101f31')
   box(x,136,902,5,versus?white:accent)
   if(versus){
    text(labels[0],x+18,199,30,colors[0],'left',280)
    text(labels[1],x+884,199,30,colors[1],'right',280)
   }else{
    text(labels[column],x+20,201,38,accent,'left',495,'italic 900')
   }
   const center=x+(versus?451:710)
   text(view.score[0],center-26,204,53,colors[0],'right',122,900)
   text('–',center,201,40,muted,'center')
   text(view.score[1],center+26,204,53,colors[1],'left',122,900)
   draw(arena,game,view,robots,false)
   ctx.drawImage(arena,x+12,228+(426-fieldHeight)/2,878,fieldHeight)
   text(versus?'FIELD '+(column+1):'STATION',x+22,696,19,muted)
   text(final?'RESULT':'LIVE ACTION',x+372,696,19,muted)
   text('HELD',x+710,696,19,muted,'right')
   text('SCORED',x+870,696,19,muted,'right')
   view.bots.forEach((bot,i)=>{
    const side=Number(i>=3),y=710+i*52,col=colors[side]
    box(x+12,y,878,49,i%2?'#142639':'#182d43')
    box(x+12,y,5,49,col)
    text((side?'B':'R')+(i%3+1),x+28,y+34,26,col)
    text(robots[i].name,x+88,y+34,26,white,'left',260)
    const outcome=view.score[side]===view.score[1-side]?'TIE':view.score[side]>view.score[1-side]?'WIN':'LOSS'
    text(final?outcome:bot.action,x+372,y+34,25,final&&outcome==='WIN'?gold:muted,'left',232)
    text(bot.load,x+710,y+34,27,gold,'right')
    text(bot.scored,x+870,y+34,28,white,'right')
   })
   if(training.resultSections&&tick>=last-20)overview(match,x)
  })
 }
}

async function encode(canvas,paint,last,speed,signal,progress){
 const config={codec:'avc1.42002a',width,height,framerate:fps,bitrate:5400000,latencyMode:'realtime'}
 if(!globalThis.VideoEncoder||!(await VideoEncoder.isConfigSupported(config)).supported)
  throw Error('H.264 export needs a browser with WebCodecs video encoding. Open this local page in Chrome or Edge.')
 const {Muxer,ArrayBufferTarget}=await import('./mp4-muxer.js').catch(()=>{throw Error('Run npm install in the simulator folder to enable MP4 export.')})
 const target=new ArrayBufferTarget()
 const muxer=new Muxer({target,video:{codec:'avc',width,height,frameRate:fps},fastStart:'in-memory'})
 let failure
 const encoder=new VideoEncoder({
  output:(chunk,metadata)=>muxer.addVideoChunk(chunk,metadata),
  error:error=>{failure=error}
 })
 try{
  encoder.configure(config)
  const end=Math.ceil(last*fps/(10*speed))
  const count=end+3*fps
  for(let i=0;i<count;i++){
   signal.throwIfAborted()
   if(failure)throw failure
   if(i<=end)paint(Math.min(last,i*speed*10/fps),speed)
   const timestamp=Math.round(i*1e6/fps)
   const frame=new VideoFrame(canvas,{timestamp,duration:Math.round((i+1)*1e6/fps)-timestamp})
   try{encoder.encode(frame,{keyFrame:i%(2*fps)===0})}finally{frame.close()}
   if(i%10===0||encoder.encodeQueueSize>6){
    progress(Math.floor(i/count*100))
    do{await new Promise(resolve=>setTimeout(resolve,4))}while(encoder.encodeQueueSize>6&&!failure&&!signal.aborted)
   }
  }
  await encoder.flush()
  signal.throwIfAborted()
  muxer.finalize()
  return new Blob([target.buffer],{type:'video/mp4'})
 }finally{if(encoder.state!=='closed')encoder.close()}
}

export function openVideo({panels,training,project,api,champion,position}){
 const dialog=document.createElement('dialog')
 dialog.className='video-export'
 dialog.innerHTML=`<div class="row"><h2>Export match video</h2><button class="push" data-close>Close</button></div>
  <canvas aria-label="Video preview"></canvas>
  <div class="row">
   <label>Layout<select data-mode><option value="compare">Side by side</option><option value="versus">Head to head</option></select></label>
   <label>Playback<select data-speed>${[1,2,4,8].map(n=>'<option '+(n===4?'selected':'')+' value="'+n+'">'+n+'×</option>').join('')}</select></label>
   <button class="push primary" data-export>Export MP4</button>
   <a hidden download>Download MP4</a>
  </div><p role="status"></p>`
 document.body.append(dialog)
 const q=s=>dialog.querySelector(s)
 const mode=q('[data-mode]'),speed=q('[data-speed]'),canvas=q('canvas'),button=q('[data-export]')
 const message=q('p'),link=q('a')
 const controller=new AbortController()
 let duels,paint,url
 function resetLink(){
  if(url)URL.revokeObjectURL(url)
  url=null
  link.hidden=true
 }
 function busy(value){
  mode.disabled=speed.disabled=button.disabled=value
 }
 async function preview(){
  resetLink()
  busy(true)
  message.textContent='Simulating both fields…'
  const versus=mode.value==='versus'
  try{
   if(versus&&!duels)duels=await headToHead(panels,project,api)
   paint=broadcast(canvas,training,panels,versus?duels:panels,champion,versus)
   paint(position,Number(speed.value))
   message.textContent='1080p · 30 fps · Silent · Full match · '+Math.ceil((panels[0].frames.length-1)/10/Number(speed.value)+3)+' seconds'
  }catch(error){paint=null;message.textContent=error.message}
  busy(false)
  button.disabled=!paint
 }
 mode.onchange=speed.onchange=preview
 button.onclick=async()=>{
  resetLink()
  busy(true)
  try{
   const video=await encode(canvas,paint,panels[0].frames.length-1,Number(speed.value),controller.signal,
    percent=>{message.textContent='Rendering full match · '+percent+'%'})
   url=URL.createObjectURL(video)
   link.href=url
   link.download=training.name.replaceAll(' ','-')+'-'+panels.map(p=>'Gen'+p.generation).join('-vs-')+'-'+mode.value+'-'+speed.value+'x.mp4'
   link.hidden=false
   link.click()
   message.textContent='MP4 ready · '+(video.size/1e6).toFixed(1)+' MB'
  }catch(error){message.textContent=error.message}
  finally{busy(false)}
 }
 q('[data-close]').onclick=()=>dialog.close()
 dialog.onclose=()=>{controller.abort();resetLink();dialog.remove()}
 dialog.showModal()
 preview()
}
