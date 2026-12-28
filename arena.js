import {routine,planRoute,routeControls} from './auto.js'
import {W,H,hub,zone,wallX,wallY,intakeY,mid,towerY} from './season.js'

export function arena(c,frame,robots,paths){
 const w=W*100,h=H*100
 function box(x,y,w,h,fill,stroke,width=2){
  c.fillStyle=fill;c.fillRect(x,y,w,h)
  if(stroke){c.lineWidth=width;c.strokeStyle=stroke;c.strokeRect(x,y,w,h)}
 }
 function line(x,y,a,b,color,size=3,dash=[]){
  c.beginPath();c.moveTo(x,y);c.lineTo(a,b);c.strokeStyle=color;c.lineWidth=size
  c.setLineDash(dash);c.stroke();c.setLineDash([])
 }
 function ball(x,y,r=6.8){
  c.beginPath();c.arc(x,y,r,0,2*Math.PI);c.fillStyle='#ffe25b';c.fill()
  c.lineWidth=1.3;c.strokeStyle='#a66b15';c.stroke()
 }
 function text(x,y,v,col='#fff',size=20){
  c.textAlign='center';c.font='bold '+size+'px Segoe UI';c.fillStyle=col;c.fillText(v,x,y)
 }
 box(0,0,w,h,c.createPattern(floorTexture(),'repeat'))
 for(let x=0;x<w;x+=100)line(x,0,x,h,'#09152324',2)
 for(let y=0;y<h;y+=100)line(0,y,w,y,'#09152324',2)
 for(let x=0;x<w;x+=115)for(const y of [4,h-12]){
  box(x,y,111,8,'#82909d','#d8e2e7')
  box(x+45,y,15,12,'#344455')
 }
 line(w/2,0,w/2,h,'#eef5ff',4)
 for(const s of [0,1]){
  const col=s?'#3e98ff':'#ff5164',face=s?'#2863a6':'#a63046',on=frame.active[s]
  c.save()
  if(s){c.translate(w,h);c.rotate(Math.PI)}
  const z=zone*100,y=towerY*100
  box(0,0,z,h,col+'16')
  box(z-5,0,5,h,col)
  for(const a of [mid*100-59.5-185.4,mid*100+59.5]){
   const ramp=c.createLinearGradient(z+3,0,z+116,0)
   const tones=s?['#103578','#2458b8','#3177e0','#69afff','#2876d5']:['#811528','#c32632','#e63844','#ff6b68','#ed293e']
   ;[0,.05,.49,.51,1].forEach((v,j)=>ramp.addColorStop(v,tones[j]))
   box(z+7,a+5,114,185,'#09162280')
   box(z+3,a,113,185.4,ramp,'#222f3e',2)
   line(z+59,a,z+59,a+185,'#ffffffaa',3)
   for(const x of [z+10,z+49,z+69,z+108])for(const j of [9,59,126,177]){
    box(x-2,a+j,4,4,'#12223799','#fff7',1)
   }
   for(const dir of [-1,1]){
    const x=z+59+dir*36
    line(x,a+33,x-dir*16,a+45,'#fff9',5)
    line(x,a+57,x-dir*16,a+45,'#fff9',5)
   }
  }
  for(const a of [0,h-128]){
   box(z,a,119,128,'#09132144','#dce7f6aa',2)
   for(let j=0;j<6;j++)line(z+6,a+12+j*20,z+23,a+4+j*20,'#ffdb66',6)
  }
  box(z,mid*100-59.5,119,119,'#202b38',on?col:'#8b96a2',8)
  c.beginPath()
  for(let j=0;j<6;j++){
   const a=Math.PI/3*j
   c.lineTo(hub*100+49*Math.cos(a),mid*100+49*Math.sin(a))
  }
  c.closePath();c.fillStyle=on?face:'#354152';c.fill()
  c.strokeStyle=on?'#fff':'#798492';c.lineWidth=5;c.stroke()
  box(0,y-50,114,100,'#111b29','#8798ab',3)
  for(let yy of [y-44,y+44])line(0,yy,104,yy,'#b5c5d6',7)
  line(96,y-62,96,y+62,col,9)
  box(0,156,69,107,'#111c28','#afbdce',4)
  box(0,695,34,81,face,col,4)
  for(let k=0;k<frame.chutes[s];k++)ball(8+k%3*11,688+Math.floor(k/3)*13,5)
  c.restore()
  const x=wallX(s,hub)*100
  for(const y of [mid*100-152,mid*100+152]){
   box(x-48,y-17,96,34,'#071626bb')
   text(x,y+8,'BUMP','#ffffff',23)
  }
  text(x,mid*100-2,'HUB','#fff',22);text(x,mid*100+21,on?'ON':'OFF',on?'#fff':'#bec9d4',16)
  text(wallX(s,2)*100,43,s?'BLUE ZONE':'RED ZONE',s?'#abd4ff':'#ffb8bc',20)
  text(wallX(s,.53)*100,wallY(s,towerY)*100+6,'TOWER','#d6dfed',15)
  text(wallX(s,.59)*100,wallY(s,1.38)*100,'DEPOT','#d6dfed',15)
  text(wallX(s,.94)*100,wallY(s,7.36)*100,'OUTPOST','#d6dfed',15)
 }
 const data=unpack(frame.source??frame),next=frame.next?unpack(frame.next):data
 for(let k=0;k<data.length;k+=2){
  if(!data[k])continue
  const t=next[k]?frame.mix||0:0
  const x=(data[k]+(next[k]-data[k])*t)/10
  const y=(data[k+1]+(next[k+1]-data[k+1])*t)/10
  c.drawImage(sprite(),x-9,y-9)
 }
 if(paths&&frame.phase===0)for(const i of [0,1,2,3,4,5].filter(i=>i!==frame.selected).concat(frame.selected)){
  const r=robots[i],side=Number(i>=3)
  if(!r?.auto)continue
  const selected=i===frame.selected
  const ink=['#ff7382','#ffad65','#ffa2d4','#53baff','#68f1ef','#b7abff'][i]
  const points=planRoute({x:zone-r.size/2-.012,y:[1.8,3.05,6.18][i%3]},r.autoPath??routine(r,i),r)
  c.save()
  if(side){c.translate(w,h);c.scale(-1,-1)}
  c.beginPath();c.moveTo(points[0].x*100,points[0].y*100)
  for(let j=1;j<points.length;j++){
   const b=points[j]
   if(b.action==='Shoot')c.lineTo(b.x*100,b.y*100)
   else c.bezierCurveTo(...routeControls(points[j-1],b).map(v=>v*100))
  }
  c.strokeStyle='#101927';c.lineWidth=selected?12:8;c.stroke()
  c.strokeStyle=ink;c.lineWidth=selected?7:4;c.stroke()
  for(const b of points.slice(1))box(b.x*100-7,b.y*100-7,14,14,selected?'#ffe051':ink,'#152038')
  c.restore()
 }
 if(paths)frame.bots.forEach((b,i)=>{
  if(frame.phase===0&&i!==frame.selected)return
  line(b.x*100,b.y*100,b.target*100,b.ty*100,i<3?'#ff9ba9':'#90ccff',5,[12,9])
 })
 box(0,0,w,4,'#97a9ba');box(0,h-4,w,4,'#97a9ba')
}

const decoded=new WeakMap()
function unpack(frame){
 if(!decoded.has(frame)){
  const raw=atob(frame.fuel)
  const a=new Uint16Array(raw.length/2)
  for(let i=0;i<a.length;i++)a[i]=raw.charCodeAt(2*i)+256*raw.charCodeAt(2*i+1)
  decoded.set(frame,a)
 }
 return decoded.get(frame)
}
let orb
function sprite(){
 if(!orb){
  orb=document.createElement('canvas');orb.width=orb.height=18
  const c=orb.getContext('2d')
  const glow=c.createRadialGradient(6,5,1,9,9,8)
  glow.addColorStop(0,'#ffffba');glow.addColorStop(.52,'#ffde34');glow.addColorStop(1,'#c88909')
  c.fillStyle=glow;c.beginPath();c.arc(9,9,7.5,0,2*Math.PI);c.fill()
 }
 return orb
}
export function airborne(c,frame){
 for(const [,id,x,y,z] of frame.flight){
  const n=frame.next?.flight.find(q=>q[1]===id),t=frame.mix||0
  const u=100*(n?x+(n[2]-x)*t:x),v=100*(n?y+(n[3]-y)*t:y)
  const height=n?z+(n[4]-z)*t:z,r=7.5+height*2.5
  c.fillStyle='#0008';c.beginPath();c.ellipse(u,v,8,5,0,0,2*Math.PI);c.fill()
  c.drawImage(sprite(),u-r,v-r-height*11,r*2,r*2)
 }
}

// Draw the crossing arms after the robot layer, as they are above bumper height.
export function overhead(c){
 for(const s of [0,1])for(const bottom of [false,true]){
  c.save()
  c.translate(wallX(s,hub)*100,bottom?H*100:0)
  if(bottom)c.scale(1,-1)
  c.fillStyle='#0a15247a';c.fillRect(-5,0,27,156)
  c.fillStyle=s?'#13439b':'#861724';c.fillRect(-11,0,22,156)
  c.fillStyle=s?'#428fff':'#ff3847';c.fillRect(-10,0,16,153)
  c.fillStyle='#fff8';c.fillRect(-10,0,3,153)
  c.fillStyle='#142432';c.fillRect(-21,127,42,32)
  c.fillStyle='#bbc6cd';c.fillRect(-18,129,36,26)
  c.fillStyle='#192432';c.fillRect(-12,132,24,20)
  c.fillStyle='#fff';c.fillRect(-7,136,6,6);c.fillRect(1,141,7,6)
  c.restore()
  c.save()
  c.translate(wallX(s,hub)*100,bottom?H*100-35:35)
  c.fillStyle='#0b1722dd';c.fillRect(-66,-16,132,32)
  c.font='800 22px Segoe UI';c.textAlign='center';c.fillStyle='white';c.fillText('TRENCH',0,8)
  c.restore()
 }
}
let carpet
function floorTexture(){
 if(carpet)return carpet
 carpet=document.createElement('canvas');carpet.width=256;carpet.height=256
 const c=carpet.getContext('2d'),pixels=c.createImageData(256,256)
 let seed=341
 for(let i=0;i<pixels.data.length;i+=4){
  seed=(Math.imul(seed,1664525)+1013904223)>>>0
  const v=(seed>>>27)+49
  pixels.data.set([v,v+8,v+15,255],i)
 }
 c.putImageData(pixels,0,0)
 return carpet
}
export function neutralCount(frame){
 const a=unpack(frame)
 let n=0
 for(let j=0;j<a.length;j+=2)if(Math.abs(a[j]-W*500)<=3595)n++
 return n
}
