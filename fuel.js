import {W,H,mid,zone,hub,surface,terrain,wallX,wallY} from './season.js'
import {rules} from './rebuilt.js'
import {floorState} from './rebuilt-physics-wasm.js'

const radius=rules.piece.diameterMeters/2
const clamp=(x,l,h)=>Math.min(h,Math.max(l,x))
const cell=(x,y)=>Math.floor(x*5)+90*Math.floor(y*5)
const posts=[1.43,H-1.43]
export const solids=[]
for(const s of [0,1]){
 const x=wallX(s,hub)
 solids.push([x,mid,.595,.595])
 for(const y of posts)solids.push([x,y,.17,.15])
}
export function constrain(b,r,robot=false){
 const rebound=robot?0:.52
 if(b.x<r||b.x>W-r){b.x=clamp(b.x,r,W-r);b.vx*=-rebound}
 if(b.y<r||b.y>H-r){b.y=clamp(b.y,r,H-r);b.vy*=-rebound}
 const local=Math.min(b.x,W-b.x)
 if(local>5.75||local>1.45&&local<3.5)return
 for(const [x,y,a,h] of solids){
  const dx=b.x-x,dy=b.y-y,px=a+r-Math.abs(dx),py=h+r-Math.abs(dy)
  if(px<=0||py<=0)continue
  if(px<py){b.x+=Math.sign(dx||1)*px;b.vx*=-rebound}
  else{b.y+=Math.sign(dy||1)*py;b.vy*=-rebound}
 }
 if(robot&&b.height>.5652&&local>zone-r&&local<zone+1.194+r&&(b.y<1.44||b.y>H-1.44)){
  b.x=wallX(+(b.x>W/2),local<hub?zone-r:zone+1.194+r)
  b.vx=0
 }
}

// Constants for the WebAssembly kernel, in the order lib.rs reads them.
const floorParams=[W,H,hub,radius,terrain.depth/2,mid-.595-terrain.width,mid-.595,.597,terrain.opening,...solids.flat()]

// step() and push() have a bit-identical port in rust/rebuilt-physics. When that kernel
// is loaded it owns the grid, moving set and velocities, and pieces here mirror it.
// Change both implementations together.
export class Fuel {
 constructor(bots,config,random){
  this.all=[];this.air=[];this.chutes=[[],[]];this.random=random
  const total=Math.max(504,96+config.reduce((n,r)=>n+r.preload,0))
  this.floor=floorState(this.all,total,floorParams)
  this.grid=this.floor?null:Array.from({length:90*43},()=>[])
  this.moving=this.floor??new Set()
  if(!this.floor)this.visits=new Uint8Array(total)
  const make=()=>{const f={id:this.all.length,x:0,y:0,z:0,vx:0,vy:0,cell:-1};this.all.push(f);return f}
  bots.forEach((b,i)=>{b.cargo=Array.from({length:config[i].preload},make)})
  for(let s=0;s<2;s++){
   for(let k=0;k<24;k++){
    this.place(make(),wallX(s,.102+k%4*.156),wallY(s,1.69+Math.floor(k/4)*.158))
    this.chutes[s].push(make())
   }
  }
  const count=504-this.all.length
  // Two sides of the 1.83 m × 5.23 m corral, divider removed before play.
  for(let s=0;s<2;s++){
   const slots=Array.from({length:204},(_,j)=>j)
   for(let i=0;i<Math.floor((count+1-s)/2);i++){
    const k=Math.floor(random()*slots.length),j=slots[k]
    const last=slots.pop();if(k<slots.length)slots[k]=last
    const x=.101+(j%6)*.151+random()*.001
    const y=mid+(Math.floor(j/6)-16.5)*.1535+(random()-.5)*.003
    this.place(make(),wallX(s,W/2-x),y)
   }
  }
 }
 remove(f){
  if(this.floor){this.floor.remove(f);f.cell=-1;return}
  if(f.cell>=0){
   const a=this.grid[f.cell]
   a.splice(a.indexOf(f),1)
   f.cell=-1
  }
  this.moving.delete(f)
 }
 place(f,x,y,vx=0,vy=0){
  f.x=x;f.y=y;f.vx=vx;f.vy=vy;f.z=0
  f.cell=cell(x,y)
  if(this.floor){this.floor.place(f);return}
  this.grid[f.cell].push(f)
  if(vx||vy)this.moving.add(f)
 }
 feed(s){
  const f=this.chutes[s].pop()
  if(!f)return false
  this.place(f,wallX(s,.1),wallY(s,7.2+this.random()*.35),s?-2:2,this.random()-.5)
  return true
 }
 launch(b,i,window,tick,accurate){
  const f=b.cargo.pop(),theta=b.aim()*2*Math.PI
  delete f.human;delete f.senseAt
  const offset=accurate?.36*Math.sqrt(b.aim()):.63+b.aim()*.85
  const tx=wallX(b.side,hub)+Math.cos(theta)*offset,ty=mid+Math.sin(theta)*offset
  Object.assign(f,{x:b.x,y:b.y,z:.65,vx:(tx-b.x)/.6,vy:(ty-b.y)/.6,vz:(1.83-.65)/.6+9.81*.3,
   i,window,start:tick,miss:window===-1})
  this.air.push(f)
 }
 relay(b,i,tick,x,y){
  const f=b.cargo.pop()
  delete f.human;delete f.senseAt
  const flight=Math.max(.9,Math.ceil(Math.hypot(x-b.x,y-b.y)/.7)/10)
  Object.assign(f,{x:b.x,y:b.y,z:.65,vx:(x-b.x)/flight,vy:(y-b.y)/flight,
   vz:(radius-.65)/flight+9.81*flight/2,i,window:-1,start:tick,miss:true})
  this.air.push(f)
 }
 launchHuman(side,window,tick,random){
  const f=this.chutes[side].pop()
  if(!f)return false
  const x=wallX(side,.12),y=wallY(side,7.35),z=1.85,flight=.9
  const theta=random()*2*Math.PI
  const offset=random()<.55?.42*Math.sqrt(random()):.62+.85*random()
  const tx=wallX(side,hub)+Math.cos(theta)*offset,ty=mid+Math.sin(theta)*offset
  Object.assign(f,{x,y,z,vx:(tx-x)/flight,vy:(ty-y)/flight,vz:(1.83-z)/flight+9.81*flight/2,
   i:-1-side,human:side,window,start:tick,senseAt:9,miss:false})
  this.air.push(f)
  return true
 }
 advanceAir(t,bots,credit,creditHuman){
  for(let k=this.air.length-1;k>=0;k--){
   const f=this.air[k],b=bots[f.i],age=t-f.start
   f.x+=f.vx*.1;f.y+=f.vy*.1;f.z+=f.vz*.1-.04905;f.vz-=.981
   if(age===(f.senseAt??6)&&f.window!==-1){
    const side=f.human??b.side,dx=f.x-wallX(side,hub),dy=f.y-mid
    if(dx*dx+dy*dy<=(.53-radius)**2){
     if(f.human!==undefined)creditHuman(f.human,f.window)
     else credit(f.i,f.window)
     const random=b?.eject??this.random
     const outlet=Math.floor(random()*4)
     this.place(f,wallX(side,zone+1.3),mid+(outlet-1.5)*.25,
      (1-2*side)*(1.5+random()*2),(outlet-1.5)*1.3+random()-.5)
     this.air.splice(k,1)
    }else{
     f.miss=true;if(b)b.missed++
     f.vx*=.35;f.vy*=.35
    }
   }else if(f.miss&&f.z<=radius){
    constrain(f,radius)
    this.place(f,f.x,f.y,f.vx*.6,f.vy*.6)
    this.air.splice(k,1)
   }
  }
 }
 // Only moving pieces visit the 20 cm spatial hash. A collision wakes sleepers.
 step(){
  if(this.floor){this.floor.step();return}
  this.visits.fill(0)
  for(const f of this.moving){
   // Repeated collisions can wake the same sleeping pair forever. Leave
   // excessively requeued pieces moving for the next 50 ms step.
   if(++this.visits[f.id]>16)continue
   if(surface(f.x,f.y)==='Bump')f.vx+=Math.sign(f.x-(f.x<W/2?hub:W-hub))*9.81*.259*.05*5/7
   f.x+=f.vx*.05;f.y+=f.vy*.05
   f.vx*=.94;f.vy*=.94
   constrain(f,radius)
   const c=cell(f.x,f.y)
   for(let row=c-90;row<=c+90;row+=90)for(let j=row-1;j<=row+1;j++){
    const bucket=this.grid[j]
    if(!bucket)continue
    for(const g of bucket){
     if(g===f)continue
     const dx=f.x-g.x,dy=f.y-g.y,d2=dx*dx+dy*dy
     if(d2>=.0225||d2===0)continue
     const d=Math.sqrt(d2),nx=dx/d,ny=dy/d
     const impulse=.76*Math.min(0,(f.vx-g.vx)*nx+(f.vy-g.vy)*ny)
     f.x+=nx*(.15-d)*.76;f.y+=ny*(.15-d)*.76
     f.vx-=nx*impulse;f.vy-=ny*impulse
     if(impulse<-.015){g.vx+=nx*impulse;g.vy+=ny*impulse;this.moving.add(g)}
    }
   }
   constrain(f,radius)
   const next=cell(f.x,f.y)
   if(next!==f.cell){
    const prev=this.grid[f.cell];prev.splice(prev.indexOf(f),1)
    this.grid[next].push(f);f.cell=next
   }
   if(f.vx*f.vx+f.vy*f.vy<.004){f.vx=f.vy=0;this.moving.delete(f)}
  }
 }
 collect(f,b,tick){
  f.cell=-1
  b.cargo.push(f);b.load++;b.collected++;b.lastPickup=tick;b.pick=-1;b.intakeClock=0
 }
 push(b,contacts,i,tick,cycle){
  // One roller cycle can take a row of side-by-side pieces.
  const width=Math.max(1,Math.floor(b.r/radius))
  b.intakeClock=Math.min(cycle,b.intakeClock+.1)
  let slots=b.intakeClock+1e-8>=cycle?Math.min(width,b.collectTo-b.load):0
  const c=cell(b.x,b.y),span=Math.ceil((b.r+(slots>0?.35:radius))*5)
  if(this.floor){
   const taken=this.floor.push(b,radius,span,slots,contacts,i,tick)
   for(let k=0;k<taken;k++)this.collect(this.floor.picked(k),b,tick)
   return
  }
  for(let row=c-span*90;row<=c+span*90;row+=90)for(let j=row-span;j<=row+span;j++){
   const bucket=this.grid[j]
   if(!bucket)continue
   for(let k=bucket.length-1;k>=0;k--){
    const f=bucket[k],dx=f.x-b.x,dy=f.y-b.y,d2=dx*dx+dy*dy
    if(slots>0&&d2<=(b.r+.35)**2){
     this.remove(f);this.collect(f,b,tick);slots--;continue
    }
    if(d2>(b.r+radius)**2)continue
    if(f.last===tick&&f.touch>=0&&f.touch!==i){contacts[i]|=1<<f.touch;contacts[f.touch]|=1<<i}
    f.touch=i;f.last=tick
    const d=Math.sqrt(d2),nx=d?dx/d:Math.cos(b.angle),ny=d?dy/d:Math.sin(b.angle)
    f.x=b.x+nx*(b.r+radius);f.y=b.y+ny*(b.r+radius);constrain(f,radius)
    const impulse=clamp((b.vx-f.vx)*nx+(b.vy-f.vy)*ny+(b.r+radius-d)*8,0,4)
    f.vx+=nx*impulse;f.vy+=ny*impulse
    this.moving.add(f)
   }
  }
 }
 snapshot(){
  // Stable identity by byte offset. Zero denotes stored or airborne FUEL.
  const bytes=Buffer.alloc(this.all.length*4)
  for(const f of this.all)if(f.cell>=0){
   bytes.writeUInt16LE(Math.round(f.x*1000),4*f.id)
   bytes.writeUInt16LE(Math.round(f.y*1000),4*f.id+2)
  }
  return bytes.toString('base64')
 }
}
