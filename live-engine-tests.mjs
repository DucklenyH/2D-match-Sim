import test from 'node:test'
import assert from 'node:assert/strict'
import {createLiveSeason,simulateSeason} from './match2026.js'
import {season,W,H,hub,mid,zone,towerY,period,active} from './season.js'

const neutral=()=>({x:0,y:0,intake:false,shoot:false,climb:false})
const idle=()=>Array.from({length:6},neutral)
// Reliable robots keep each test about one control.
function project(change={}){
 const p=structuredClone(season)
 for(const r of p.robots)Object.assign(r,{failure:0,accuracy:1,dockChance:1},change)
 return p
}
const press=(i,input)=>{const inputs=idle();Object.assign(inputs[i],input);return inputs}
const until=(live,tick,inputs=idle())=>{while(live.tick<tick)live.step(inputs)}
// Steer one robot to a point the way a player would, with everyone else neutral.
function goTo(live,i,x,y,extra={},reach=.1){
 for(let k=0;k<200;k++){
  const b=live.frame.bots[i],dx=x-b.x,dy=y-b.y,d=Math.hypot(dx,dy)
  if(d<reach&&b.v<.3)return
  const gain=Math.min(1,d)/(d||1)
  live.step(press(i,{x:dx*gain,y:dy*gain,...extra}))
 }
 assert.fail('robot '+i+' did not reach '+x+', '+y)
}

test('live match starts ready, has recorded frame shape and advances synchronously',()=>{
 const p=project(),saved=structuredClone(p),live=createLiveSeason(p),recorded=simulateSeason(p,true,true).frames[0]
 assert.equal(live.tick,0);assert.equal(live.done,false)
 assert.deepEqual(live.frame,recorded)
 const before=live.frame,copy=structuredClone(before)
 assert.equal(live.step(press(0,{x:1})),undefined)
 assert.equal(live.tick,1);assert.equal(live.done,false)
 assert.notEqual(live.frame,before)
 assert.deepEqual(before,copy,'a published frame must never change')
 assert.deepEqual(Object.keys(live.frame),Object.keys(recorded))
 assert.deepEqual(p,saved,'the caller project is not modified')
 assert.throws(()=>createLiveSeason({...p,seed:-1}),/seed/)
})
test('neutral robots never act, through the whole match',()=>{
 const p=project()
 // Settings that drive policy robots must have no effect on players.
 for(const r of p.robots)Object.assign(r,{autoClimb:true,orders:[{t:0,x:8,y:4}],autoPath:[{x:2,y:2,seconds:5,action:'Drive'}]})
 const live=createLiveSeason(p),start=live.frame.bots
 while(!live.done){
  live.step(idle())
  live.frame.bots.forEach((b,i)=>{
   assert.equal(b.x,start[i].x);assert.equal(b.y,start[i].y)
   assert.equal(b.load,8);assert.equal(b.level,0);assert.equal(b.fouls,0)
  })
 }
 assert.equal(live.tick,1660);assert.deepEqual(live.frame.score,[0,0]);assert.equal(live.frame.phase,9)
 const last=live.frame
 live.step(idle())
 assert.equal(live.tick,1660);assert.equal(live.frame,last)
})
test('each input moves only its own robot along world axes',()=>{
 for(let i=0;i<6;i++){
  const live=createLiveSeason(project()),start=live.frame.bots,dir=i<3?-1:1
  // Both alliances use the same axes: left is always toward the red wall.
  for(let k=0;k<6;k++)live.step(press(i,{x:dir}))
  live.frame.bots.forEach((b,j)=>{
   if(j===i){assert.ok((b.x-start[j].x)*dir>.4);assert.ok(Math.abs(b.y-start[j].y)<1e-9)}
   else{assert.equal(b.x,start[j].x);assert.equal(b.y,start[j].y)}
  })
 }
})
test('speed is capped on diagonals and malformed input is neutral',()=>{
 const p=project(),top=p.robots[1].speed*p.robots[1].skill,live=createLiveSeason(p),start=live.frame.bots
 for(const inputs of [undefined,[],[null],press(1,{x:NaN,y:'1'}),press(1,{x:Infinity})])live.step(inputs)
 assert.deepEqual(live.frame.bots.map(b=>[b.x,b.y]),start.map(b=>[b.x,b.y]))
 let fastest=0
 for(let k=0;k<12;k++){live.step(press(0,{x:-50,y:50}));fastest=Math.max(fastest,live.frame.bots[0].v)}
 assert.ok(fastest>1);assert.ok(fastest<=top+1e-9)
})
test('AUTO holds both alliances on their own half, even when a teammate pushes',()=>{
 const live=createLiveSeason(project({size:.9}))
 const inputs=idle()
 inputs[0]={...neutral(),x:1,y:.2};inputs[1]={...neutral(),x:1};inputs[4]={...neutral(),x:-1};inputs[3]={...neutral(),x:-1,y:-.2}
 let reached=0
 while(live.tick<200){
  live.step(inputs)
  live.frame.bots.forEach((b,i)=>{
   const local=i<3?b.x:W-b.x
   reached=Math.max(reached,local)
   assert.ok(local<=W/2-.45+1e-9,'robot '+i+' crossed at '+live.tick)
  })
 }
 assert.ok(reached>W/2-.46,'a robot reached the line')
 assert.ok(live.frame.bots.every(b=>b.fouls===0))
})
test('driving stops during both assessment periods and resumes in TELEOP',()=>{
 const live=createLiveSeason(project()),left=press(0,{x:-.3,y:0})
 until(live,200)
 const held=live.frame.bots[0].x
 while(live.tick<230){live.step(left);assert.equal(live.frame.bots[0].x,held);assert.equal(live.frame.bots[0].v,0)}
 live.step(left);live.step(left)
 assert.ok(live.frame.bots[0].x<held)
 until(live,1630)
 const end=live.frame.bots[0].x
 while(!live.done){live.step(press(0,{x:1}));assert.equal(live.frame.bots[0].x,end)}
})
test('FUEL is collected only while intake is held',()=>{
 const run=intake=>{
  const live=createLiveSeason(project({preload:0}))
  goTo(live,0,.6,1.9,{intake});return live.frame.bots[0]
 }
 assert.equal(run(false).load,0)
 const b=run(true)
 assert.ok(b.load>0);assert.equal(b.collected,b.load)
})
test('legal shots score for the shooter; out of zone or range they keep the FUEL',()=>{
 const live=createLiveSeason(project())
 for(let k=0;k<40;k++)live.step(press(1,{shoot:true}))
 const {score,bots}=live.frame
 assert.ok(score[0]>0);assert.equal(score[1],0);assert.equal(bots[1].scored,score[0]);assert.equal(bots[0].scored,0)
 assert.equal(bots[1].load,0)

 const p=project();p.robots[1].shotRange=1.5
 const ranged=createLiveSeason(p),distance=()=>Math.hypot(ranged.frame.bots[1].x-hub,ranged.frame.bots[1].y-mid)
 goTo(ranged,1,2.6,mid,{shoot:true})
 assert.ok(ranged.frame.bots[1].x<zone&&distance()>1.5)
 for(let k=0;k<20;k++)ranged.step(press(1,{shoot:true}))
 assert.equal(ranged.frame.bots[1].load,8)
 goTo(ranged,1,3.3,mid)
 assert.ok(distance()<1.5)
 for(let k=0;k<40;k++)ranged.step(press(1,{shoot:true}))
 assert.ok(ranged.frame.score[0]>0)

 const outside=createLiveSeason(project())
 goTo(outside,1,zone+.4,2.4,{},.2)
 assert.ok(outside.frame.bots[1].x>zone)
 for(let k=0;k<20;k++)outside.step(press(1,{shoot:true}))
 assert.equal(outside.frame.bots[1].load,8);assert.equal(outside.frame.bots[1].fouls,0)
})
test('shooting waits for the HUB to be active',()=>{
 const live=createLiveSeason(project())
 until(live,330)
 const off=live.frame.active.indexOf(false),i=off*3+1
 assert.ok(off>=0);assert.equal(live.frame.phase,3)
 until(live,580,press(i,{shoot:true}))
 assert.equal(live.frame.bots[i].load,8);assert.deepEqual(live.frame.score,[0,0])
 until(live,620,press(i,{shoot:true}))
 assert.ok(active(period(live.tick),off,live.frame.first))
 assert.ok(live.frame.score[off]>0);assert.equal(live.frame.score[1-off],0)
})
test('only a turret with a moving-shot limit fires while moving, within that limit',()=>{
 const run=turret=>{
  const p=project()
  if(turret)Object.assign(p.robots[0],{turret:true,movingShotSpeed:1})
  const live=createLiveSeason(p)
  // Build speed first, then hold shoot. Drive away from the HUB inside the zone.
  for(let k=0;k<4;k++)live.step(press(0,{x:-1}))
  let moving=0
  for(let k=0;k<20&&live.frame.bots[0].x>.6;k++){
   const load=live.frame.bots[0].load,v=live.frame.bots[0].v
   live.step(press(0,{x:-1,shoot:true}))
   if(live.frame.bots[0].load<load){assert.ok(v<=1+1e-6);if(v>.35)moving++}
  }
  return moving
 }
 assert.equal(run(false),0)
 assert.ok(run(true)>0)
})
test('climb needs a held input, the TOWER and the right phase',()=>{
 const live=createLiveSeason(project({level:3,dockTime:2}))
 const hold=press(2,{climb:true}),x=1.45
 for(let k=0;k<30;k++)live.step(hold)
 assert.equal(live.frame.bots[2].autoUp,false,'not at the TOWER')
 goTo(live,2,x,towerY+.4)
 for(let k=0;k<10;k++)live.step(hold)
 live.step(idle())
 for(let k=0;k<15;k++)live.step(hold)
 assert.equal(live.frame.bots[2].autoUp,false,'releasing the control restarts the climb')
 for(let k=0;k<6;k++)live.step(hold)
 assert.equal(live.frame.bots[2].autoUp,true)
 until(live,200)
 assert.deepEqual(live.frame.score,[15,0])
 until(live,231);assert.equal(live.frame.bots[2].autoUp,false)
 until(live,1330,hold)
 assert.equal(live.frame.bots[2].level,0,'no final climb before End game')
 until(live,1355,hold)
 const {x:heldX,level}=live.frame.bots[2]
 assert.equal(level,3)
 until(live,1660,press(2,{x:1}))
 assert.equal(live.frame.bots[2].x,heldX);assert.deepEqual(live.frame.score,[45,0])
})
test('a player who holds an opponent against a wall draws a pin call',()=>{
 const live=createLiveSeason(project())
 // After AUTO, blue drives across the field and pushes a parked red robot to the wall.
 until(live,230)
 goTo(live,3,hub+2,H-2.48,{},.3);goTo(live,3,hub-1.6,H-2.48,{},.3)
 const target=()=>live.frame.bots[2]
 for(let k=0;k<200&&!live.frame.bots[3].fouls;k++){
  const b=live.frame.bots[3],o=target(),d=Math.hypot(o.x-b.x,o.y-b.y)
  live.step(press(3,{x:(o.x-b.x)/d,y:(o.y-b.y)/d}))
 }
 assert.equal(live.frame.bots[3].fouls,1);assert.deepEqual(live.frame.score,[5,0])
})
test('live matches repeat exactly and do not disturb each other or policy matches',()=>{
 const script=tick=>Array.from({length:6},(_,i)=>({x:Math.sin(tick/17+i),y:Math.cos(tick/23+i*2),intake:tick%50<35,shoot:tick%50>=30,climb:tick>1500}))
 const policy=()=>{const {frames,events,score}=simulateSeason(p,true,true);return {frames,events,score}}
 const p=project(),expected=policy(),alone=createLiveSeason(p),frames=[]
 while(!alone.done){alone.step(script(alone.tick));frames.push(alone.frame)}
 const a=createLiveSeason(p),b=createLiveSeason({...p,seed:7})
 while(!a.done){
  if(a.tick===300)assert.deepEqual(policy(),expected)
  a.step(script(a.tick));b.step(idle())
  assert.deepEqual(a.frame,frames[a.tick-1])
 }
 for(const {bots,fuel,chutes,flight} of frames.filter((_,k)=>k%100===0)){
  const bytes=Buffer.from(fuel,'base64')
  let floor=0
  for(let k=0;k<bytes.length;k+=4)if(bytes.readUInt32LE(k))floor++
  assert.equal(floor+chutes[0]+chutes[1]+flight.length+bots.reduce((n,b)=>n+b.load,0),504)
  bots.forEach((b,i)=>assert.ok(b.load>=0&&b.load<=season.robots[i].capacity))
 }
})
test('AI slots play the policy match exactly when every slot is AI',()=>{
 const p=project(),aiSlots=[0,1,2,3,4,5],live=createLiveSeason(p,{aiSlots}),{frames}=simulateSeason(p)
 aiSlots.length=0
 // Inputs for AI slots are ignored, and later changes to the caller's array have no effect.
 while(!live.done){live.step(press(live.tick%6,{x:1,shoot:true}));assert.deepEqual(live.frame,frames[live.tick])}
 assert.throws(()=>createLiveSeason(p,{aiSlots:3}),/aiSlots/)
 for(const slot of [-1,6,1.5,'1',null])assert.throws(()=>createLiveSeason(p,{aiSlots:[slot]}),/aiSlots/)
 assert.throws(()=>createLiveSeason(p,{aiSlots:Array(1)}),/aiSlots/)
})
test('AI robots collect and score while neutral human slots are never driven',()=>{
 const p=project()
 for(const r of p.robots)Object.assign(r,{autoClimb:true,orders:[{t:0,x:8,y:4}]})
 for(const i of [1,3,5])p.robots[i].orders=[]
 const aiSlots=[1,3,5],live=createLiveSeason(p,{aiSlots}),scorers=new Set()
 const load=live.frame.bots.map(b=>b.load)
 while(!live.done){
  const before=live.frame.bots
  live.step(idle())
  live.frame.bots.forEach((b,i)=>{
   if(aiSlots.includes(i)){if(live.frame.phase>=3&&b.scored>before[i].scored)scorers.add(i)}
   else{
    // AI robots may bump a parked player, but nothing else may act for them.
    assert.ok(['Ready','Assessment'].includes(b.action),b.action)
    assert.equal(b.mode,undefined)
    assert.equal(b.scored,0);assert.equal(b.level,0);assert.equal(b.autoUp,false);assert.equal(b.load,load[i])
   }
  })
 }
 assert.deepEqual([...scorers].sort(),aiSlots)
 for(const i of aiSlots){const b=live.frame.bots[i];assert.ok(b.collected>8);assert.ok(b.mode)}
})
test('a human beside AI robots keeps control, the AUTO line and legal shots',()=>{
 const live=createLiveSeason(project({shotRange:4}),{aiSlots:[0,2,3,4,5]}),start=live.frame.bots[1]
 for(let k=0;k<40;k++)live.step(press(1,{shoot:true}))
 assert.ok(live.frame.bots[1].scored>0);assert.equal(live.frame.bots[1].x,start.x)
 let reached=0
 while(live.tick<200){
  live.step(press(1,{x:1,y:.2}))
  reached=Math.max(reached,live.frame.bots[1].x)
  assert.ok(live.frame.bots[1].x<=W/2-.4+1e-9)
 }
 assert.ok(reached>W/2-.41);assert.equal(live.frame.bots[1].fouls,0)
 until(live,230)
 // The player collects in the neutral zone, then cannot shoot from there.
 let held=0
 while(live.tick<330){
  const before=live.frame.bots[1]
  live.step(press(1,{intake:true,shoot:true}))
  const b=live.frame.bots[1]
  if(before.x>zone){assert.ok(b.load>=before.load);held++}
 }
 assert.ok(held>0)
})
test('AI defenders react to a scoring player, and mixed matches repeat exactly',()=>{
 const p=project({failure:.02,accuracy:.8});p.robots[3].role='Defense';p.robots[1].capacity=64
 const run=()=>{
  const live=createLiveSeason(p,{aiSlots:[0,2,3,4,5]}),frames=[]
  while(!live.done){live.step(press(1,{x:Math.sin(live.tick/40)*.4,intake:true,shoot:live.tick%80>40}));frames.push(live.frame)}
  return frames
 }
 const frames=run()
 assert.ok(frames.some(f=>f.phase>=3&&f.bots[3].mark===1),'the AI marked the player')
 assert.deepEqual(run(),frames)
})
