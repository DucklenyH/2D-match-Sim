import test from 'node:test'
import assert from 'node:assert/strict'
import {defaults,simulate,phase} from '../engine.ts'
import {newPolicy,policyActions,policyFeatures} from '../policy.js'
import {batch,summarize} from '../lab.ts'
const project=()=>structuredClone(defaults)
test('game catalog exposes installed FRC years and returns isolated setups',async()=>{
 const {games,gameProject}=await import('../games.js')
 assert.deepEqual(games.map(game=>game.year),[2023,2024,2025,2026])
 const a=gameProject(2026),b=gameProject(2026)
 a.robots[0].capacity=1
 assert.notEqual(a.robots[0].capacity,b.robots[0].capacity)
 assert.notEqual(a.robots[0].capacity,games.find(game=>game.version===2026).project.robots[0].capacity)
 assert.equal(gameProject(2025).game.version,2025)
 assert.throws(()=>gameProject(2022),/not been added/)
})
test('replay and headless match agree',()=>{
  const a=simulate(defaults),b=simulate(defaults,false)
  assert.deepEqual(a.bots,b.bots)
  assert.deepEqual(a.events,simulate(defaults).events)
  assert.equal(a.frames.length,1501)
  assert.deepEqual([0,14.9,15,120,150].map(t=>phase(defaults.game,t)),['Auto','Auto','Teleop','Endgame','Final'])
})
test('parked autonomous, no shots, certain docks',()=>{
  const p=project()
  for(const r of p.robots)Object.assign(r,{auto:false,accuracy:0,dockChance:1,failure:0})
  const m=simulate(p)
  assert.deepEqual(m.score,[36,36])
  assert.equal(m.frames[150].bots[0].x,p.game.start)
  assert.equal(m.events.filter(e=>e.msg.startsWith('Docked')&&e.tick<=1200).length,0)
})
test('auto only points and accounting',()=>{
  const p=project()
  Object.assign(p.game,{points:0,dockPoints:0})
  const m=simulate(p)
  m.bots.forEach((b,i)=>{
    assert.equal(b.points,b.auto)
    assert.equal(b.points,m.frames[150].bots[i].points)
    assert.ok(b.auto>0)
    assert.equal(b.collected,b.scored+b.missed+b.load)
  })
})
test('movement, capacity, field bounds, contact and foul credit',()=>{
  const p=project()
  Object.assign(p.robots[0],{role:'Defense',guard:1.2})
  Object.assign(p.robots[3],{range:.7,alignment:4,throughput:.2,failure:0})
  const m=simulate(p)
  assert.equal(m.frames[1].bots[0].v,.4)
  assert.ok(m.bots[0].fouls>0)
  assert.equal(m.score[1],m.bots.slice(3).reduce((sum,b)=>sum+b.points,0)+5*m.bots[0].fouls)
  for(const f of m.frames)f.bots.forEach((b,i)=>{
    assert.ok(b.x>=.4&&b.x<=15.6)
    assert.ok(b.load>=0&&b.load<=p.robots[i].capacity)
    if(i<3)assert.ok(f.bots[i+3].x-b.x>=.799999)
  })
})
test('reject illegal designs and obstructed lanes',()=>{
  const p=project()
  p.robots[0].capacity=6
  assert.throws(()=>simulate(p),/possession/)
  p.robots[0].capacity=1;p.game.blocks=[[.5,.5]]
  assert.throws(()=>simulate(p),/obstacles/)
})
test('batch seeds, median, ties and mean',()=>{
  const results=batch(defaults,4)
  assert.deepEqual(results.map(x=>x.seed),[42,43,44,45])
  assert.deepEqual(results[2].score,simulate({...defaults,seed:44},false).score)
  const s=summarize([[4,1],[1,2],[2,2],[3,2]].map(score=>({score,bonus:[true]})))
  assert.equal(s.mean,2.5);assert.equal(s.median,2.5);assert.equal(s.wins,.5)
})

import {calculate,rules} from '../rebuilt.js'
test('TU22 alternating hubs, AUTO cap, RP and event thresholds',()=>{
  const a=[20,10,60,40,80,10,20,2,1,1,0,0,0],b=Array(13).fill(0)
  const events=Object.keys(rules.thresholds.events)
  const [red,blue]=calculate([a,b],events[0],0)
  assert.equal(red.fuel,100);assert.equal(red.tower,50);assert.equal(red.rp,5)
  assert.equal(blue.rp,0)
  assert.equal(calculate([a,b],events[1],0)[0].rp,4)
  assert.equal(calculate([b,b],events[2],1)[1].active[2],false)
  assert.equal(calculate([b,b],events[0],0)[0].rp,1)
  b[11]=1;b[12]=1
  assert.equal(calculate([a,b],events[0],0)[0].total,170)
  a[7]=3
  assert.throws(()=>calculate([a,b],events[0],0))
})

import {season,W,zone,boundaries,choices,active,wallX,fuelCapacity,checkSeason} from '../season.js'
const rebuiltProject=()=>structuredClone(season)
test('robot FUEL capacity is derived from bumper width and stowed height',()=>{
 const small=structuredClone(season.robots[0])
 const wide={...small,size:.9,capacity:fuelCapacity({...small,size:.9})}
 const tall={...small,height:.7,capacity:fuelCapacity({...small,height:.7})}
 assert.ok(wide.capacity>small.capacity)
 assert.ok(tall.capacity>small.capacity)
 // A stale saved capacity is refreshed on a copy, leaving the caller's project alone.
 const p=rebuiltProject();p.robots[0].capacity=small.capacity+1
 assert.equal(checkSeason(p).robots[0].capacity,fuelCapacity(small))
 assert.equal(p.robots[0].capacity,small.capacity+1)
 p.robots[0]={...p.robots[0],...wide}
 assert.equal(checkSeason(p).robots[0].capacity,wide.capacity)
 assert.doesNotThrow(()=>simulate(p,false))
 p.robots[0].storageLimit=wide.capacity+1
 assert.throws(()=>simulate(p,false),/storageLimit/)
})
test('TELEOP finishes a crossing before reversing for a changed destination',()=>{
 for(const route of ['Bump','Trench']){
  const p=rebuiltProject()
  p.robots.forEach(r=>Object.assign(r,{auto:false,failure:0,level:0}))
  Object.assign(p.robots[0],{route,orders:[
   {t:230,x:8,y:2.48,intake:false},
   {t:243,x:2.8,y:2.48,intake:false}
  ]})
  const frames=simulate(p).frames
  const crossing=frames.slice(244,270).map(f=>f.bots[0]).filter(b=>b.x>zone&&b.x<zone+1.19&&b.target>zone+1.19)
  assert.ok(crossing.length>0,route+' crosses toward the original destination')
  assert.ok(crossing.every(b=>b.v>.8),route+' maintains crossing speed')
  const exit=frames.slice(244,275).findIndex(f=>f.bots[0].x>zone+1.19+.5)
  assert.ok(exit>=0,route+' clears the barrier after the destination changes')
  for(let j=244;j<244+exit;j++){
   const b=frames[j].bots[0]
   if(b.x>zone)assert.ok(b.target>zone+1.19,route+' does not turn back inside the barrier')
  }
 }
})

test('empty collectors reach the central supply and collect while driving',()=>{
 const p=rebuiltProject()
 p.robots.forEach(r=>Object.assign(r,{auto:false,failure:0,level:0,preload:0,source:'Neutral'}))
 const m=simulate(p)
 const frames=m.frames.slice(230,330)
 assert.ok(frames.some(f=>f.bots.some(b=>Math.abs(b.x-W/2)<1.5&&b.collected>0)))
 assert.ok(frames.some((f,j)=>j>0&&f.bots.some((b,i)=>b.collected>frames[j-1].bots[i].collected&&b.v>1)))
})

test('REBUILT full match, replay, clock, HUB order, six working agents',()=>{
 const a=simulate(season),b=simulate(season,false)
 assert.equal(a.frames.length,1661)
 assert.deepEqual(a.rows,b.rows)
 assert.deepEqual(a.events,simulate(season).events)
 assert.deepEqual(a.results,b.results)
 assert.ok(a.bots.every(b=>b.scored>0&&b.collected>0))
 assert.ok(a.bots.every(b=>(b.time.Traffic||0)<10))
 boundaries.forEach((t,i)=>assert.equal(a.frames[t].phase,i))
 assert.equal(a.frames[229].first,null)
 assert.equal(a.frames[230].first,a.first)
 for(const n of [3,4,5,6]){
  const frame=a.frames[boundaries[n]]
  assert.equal(frame.active[a.first],n%2===0)
  assert.notEqual(frame.active[0],frame.active[1])
  assert.equal(a.rows[frame.active[0]?1:0][n-1],0)
 }
 for(const t of [0,230,1330])assert.deepEqual(a.frames[t].active,[true,true])
 for(const [start,end] of [[200,230],[1630,1660]]){
  for(let t=start+1;t<=end;t++)a.frames[t].bots.forEach((b,i)=>{
   const prev=a.frames[start].bots[i]
   assert.equal(b.x,prev.x);assert.equal(b.y,prev.y)
  })
 }
})
test('REBUILT FUEL conservation, capacity, G403, G407 and contacts every tick',()=>{
 const p=rebuiltProject()
 p.robots[0].role='Raid'
 p.robots[2].role='Overrun'
 const a=simulate(p)
 a.frames.forEach((f,t)=>{
  const data=Buffer.from(f.fuel,'base64')
  let ground=0
  for(let k=0;k<data.length;k+=4){
   const x=data.readUInt16LE(k),y=data.readUInt16LE(k+2)
   if(x){ground++;assert.ok(x>=75&&x<=16465&&y>=75&&y<=7995)}
  }
  const sum=ground+f.chutes[0]+f.chutes[1]+f.bots.reduce((a,b)=>a+b.load,0)+f.flight.length
  assert.equal(sum,504)
  f.bots.forEach((b,i)=>{
   assert.ok(b.load>=0&&b.load<=p.robots[i].capacity)
   const x=wallX(i>=3,b.x)
   if(t<=200)assert.ok(x<=W/2)
   // Shots leave from the position before this tick's motion, which contact can change.
   if(b.action==='Scoring')assert.ok(wallX(i>=3,a.frames[t-1].bots[i].x)<=zone)
   for(let j=0;j<i;j++)assert.ok(Math.hypot(b.x-f.bots[j].x,b.y-f.bots[j].y)>=.79999)
  })
 })
 a.bots.forEach((b,i)=>assert.equal(b.collected+p.robots[i].preload,b.scored+b.missed+b.transferred+b.load))
})
test('REBUILT no successful shots, AUTO L1 capped at two, final L3 additive',()=>{
 const p=rebuiltProject()
 p.robots.forEach(r=>Object.assign(r,{accuracy:0,autoClimb:true,autoReturn:20,dockChance:1,dockTime:3,level:3,failure:0,returnAt:8}))
 const a=simulate(p)
 assert.deepEqual(a.frames[200].score,[30,30])
 assert.deepEqual(a.score,[120,120])
 assert.deepEqual(a.results.map(r=>r.rp),[2,2])
 p.robots.forEach(r=>Object.assign(r,{auto:false,level:0}))
 assert.deepEqual(simulate(p,false).score,[0,0])
})
test('REBUILT design constraints and paired strategy results',()=>{
 const p=rebuiltProject(),r=p.robots[0]
 r.preload=9
 assert.throws(()=>simulate(p),/preload/)
 r.preload=8;r.storageLimit=7
 assert.throws(()=>simulate(p),/Preload exceeds capacity/)
 delete r.storageLimit;r.height=.59
 assert.throws(()=>simulate(p),/clearance/)
 r.route='Bump'
 const a=batch(p,3)
 r.role='Rapid'
 const b=batch(p,3)
 assert.deepEqual(a.map(v=>v.seed),b.map(v=>v.seed))
 assert.notDeepEqual(a.map(v=>v.score),b.map(v=>v.score))
 p.game.event=choices.event[2]
 const c=batch(p,3)
 assert.deepEqual(c.map(v=>v.score),b.map(v=>v.score))
 assert.ok(c.every((v,i)=>v.results[0].rp<=b[i].results[0].rp))
})

test('TU22 sensor delay, AUTO result and deactivation assessment cutoff',()=>{
 const p=rebuiltProject()
 for(const r of p.robots)Object.assign(r,{accuracy:1,role:'Overrun',capacity:40,throughput:1.6,failure:0,level:0})
 const a=simulate(p)
 assert.ok(a.frames[230].score[0]>a.frames[200].score[0])
 assert.deepEqual(a.frames[230].score,a.rows.map(row=>row[0]))
 const off=a.first
 assert.ok(a.frames[360].score[off]>a.frames[330].score[off])
 assert.equal(a.frames[360].score[off],a.frames[580].score[off])
 assert.equal(a.rows[off][2],0)
})

import {Referee} from '../referee.js'
import {Fuel} from '../fuel.js'

function scenario(){
 const bots=season.robots.map((r,i)=>({x:i<3?7:7.8,y:3.77,side:+(i>=3),r:.4,mark:-1,v:0,fouls:0}))
 const calls=[],score=[0,0],rows=[Array(13).fill(0),Array(13).fill(0)]
 const ref=new Referee(bots,rows,score,(i,msg)=>calls.push([i,msg]))
 return {ref,bots,score,calls,rows}
}
test('G418 exceeds three seconds, repeats, pauses and resets after separation',()=>{
 const {ref,bots,score}=scenario()
 bots[0].mark=3
 const touch=[8,0,0,1,0,0]
 for(let i=0;i<30;i++)ref.observe(4,touch)
 assert.equal(score[1],0)
 ref.observe(4,touch)
 assert.equal(score[1],5)
 for(let i=0;i<30;i++)ref.observe(4,touch)
 assert.equal(score[1],20)
 bots[0].x=3
 for(let i=0;i<31;i++)ref.observe(4,[0,0,0,0,0,0])
 assert.equal(ref.pins.size,0)
})
test('G420 direct and shared-FUEL tower contact, no double credit while touching',()=>{
 const {ref,bots,score}=scenario()
 Object.assign(bots[3],{x:15.2,docked:true,level:1})
 const touch=[8,0,0,1,0,0],empty=[0,0,0,0,0,0]
 ref.observe(6,touch)
 assert.equal(score[1],0)
 ref.observe(7,touch);ref.observe(7,touch)
 assert.equal(score[1],15)
 assert.equal(bots[3].level,3)
 ref.observe(7,empty);ref.observe(7,empty,touch)
 assert.equal(score[1],30)
})
test('G407 requires full bumper exit and G403 flags AUTO drive order without teleporting',()=>{
 const {ref,bots,score}=scenario()
 bots[0].x=zone+.3;ref.launch(0);assert.equal(score[1],0)
 bots[0].x=zone+.45;ref.launch(0);assert.equal(score[1],15)
 const p=rebuiltProject()
 p.robots[0].orders=[{t:0,x:10,y:2.5}]
 const a=simulate(p)
 assert.ok(a.events.some(e=>e.i===0&&e.msg.startsWith('G403')))
 assert.ok(a.results[1].credit>=15)
 assert.ok(a.frames[79].bots[0].x>9.7)
 assert.ok(Math.abs(a.frames[81].bots[0].x-a.frames[80].bots[0].x)<.5)
 assert.deepEqual(a.score,simulate(p,false).score)
})
test('individual FUEL transfers momentum, wakes a stationary piece and rebounds from walls',()=>{
 const {bots}=scenario()
 const f=new Fuel(bots,season.robots,()=>.5)
 const [a,b]=f.all.filter(q=>q.cell>=0)
 f.remove(a);f.remove(b)
 f.place(a,2,2,1,0);f.place(b,2.17,2);f.step()
 assert.ok(b.vx>0&&a.vx<b.vx)
 f.remove(a);f.place(a,.08,1,-1,0);f.step()
 assert.ok(a.vx>0&&a.x>=.075)
})
test('Defense enters opposing territory and Hybrid switches between marking and offense',()=>{
 const p=rebuiltProject()
 p.robots[0].role='Defense'
 const m=simulate(p)
 assert.ok(m.frames.some(f=>f.bots[0].x>W-zone&&f.bots[0].mark===3))
 assert.equal(m.score[1],m.results[1].fuel+m.results[1].tower+m.results[1].credit)
 p.robots[0].role='Hybrid'
 const h=simulate(p)
 assert.ok(h.frames.some(f=>f.bots[0].mark>=3&&f.bots[0].intent==='Pressure active shooter'))
 assert.ok(h.frames.some(f=>f.phase>1&&f.bots[0].action==='Scoring'))
})

import {surface,elevation,hub,mid} from '../season.js'
import saved from '../legacy/selfplay.json' with {type:'json'}
test('TU22 both raised crests, clear passages and full staging',()=>{
 for(const x of [hub,W-hub]){
  for(const y of [.6,7.46])assert.equal(surface(x,y),'Trench')
  for(const y of [2.4,5.55]){
   assert.equal(surface(x,y),'Bump')
   assert.ok(Math.abs(elevation(x,y)-.1654)<.00001)
   assert.ok(elevation(x-.35,y)<elevation(x,y))
  }
 }
 for(const preload of [0,8]){
  const p=rebuiltProject()
  for(const b of p.robots)b.preload=preload
  const m=simulate(p),floor=Buffer.from(m.frames[0].fuel,'base64')
  let count=0
  for(let j=0;j<floor.length;j+=4){
   const x=floor.readUInt16LE(j)/1000,y=floor.readUInt16LE(j+2)/1000
   if(Math.abs(x-W/2)<3.595){
    count++
    assert.ok(Math.abs(x-W/2)<=.916&&Math.abs(y-mid)<2.615)
   }
  }
  assert.equal(count,408-6*preload)
  if(preload===8)for(const kind of ['Trench','Bump'])assert.ok(m.bots.some(b=>b.time[kind]>0))
 }
})
test('archived finalist policies apply on both colors with the current match engine',()=>{
 const result=saved.finals.rows[0]
 for(const j of [0,1,2,159]){
  const a=result.team,b=saved.finals.opponents[(j>>1)%2]
  const m=simulate({...season,robots:j%2?[...b,...a]:[...a,...b],seed:saved.seeds.finals+(j>>1)})
  const repeated=simulate({...season,robots:j%2?[...b,...a]:[...a,...b],seed:saved.seeds.finals+(j>>1)},false)
  assert.deepEqual(m.score,repeated.score)
  // A policy can intentionally choose the same action in several states.
  const side=j%2
  for(let k=0;k<3;k++){
   const modes=new Set()
   for(let t=240;t<1330;t+=20){
    const frame=m.frames[t],bot=m.frames[t+1].bots[3*side+k]
    if(bot.action==='Repair')continue
    const state=(frame.active[side]?0:2)+Number(frame.score[side]<frame.score[1-side])
    assert.equal(bot.mode,a[k].policy[state])
    modes.add(bot.mode)
   }
   const policy=a[k].policy
   // Only disjoint active/inactive choices guarantee a mode change.
   if(policy.slice(0,2).every(mode=>!policy.slice(2).includes(mode)))assert.ok(modes.size>1)
  }
 }
 assert.equal(saved.total,2*8*12*12+224+480+80+1260+160)
})

import {display,internal,readInput,imperialCopy,readProject,imperialRules} from '../units.js'
test('imperial inputs and exports preserve unchanged projects and old imports',()=>{
 assert.equal(internal('height',22.25),.56515)
 assert.equal(internal('size',30),.762)
 assert.equal(internal('speed',12),3.6576)
 assert.equal(display('acceleration',3.048),10)
 assert.equal(readInput('speed',display('speed',3.8),3.8,[.5,6]),3.8)
 assert.equal(imperialRules(rules).piece.diameterInches,5.91)
 for(const p of [defaults,season]){
  const out=imperialCopy(p)
  assert.equal(out.unitSystem,'imperial')
  assert.ok(out.robots[0].size>30)
  assert.ok(out.game.width>50&&out.game.height<27)
  assert.deepEqual(readProject(JSON.parse(JSON.stringify(out))),p)
  assert.deepEqual(readProject(structuredClone(p)),p)
 }
 const p=rebuiltProject()
 p.robots[0].orders=[{x:3.048,y:1.524,t:0}]
 const out=imperialCopy(p)
 assert.deepEqual(out.robots[0].orders,[{x:10,y:5,t:0}])
 assert.deepEqual(simulate(readProject(out),false).score,simulate(p,false).score)
})

import {saveDesign,designOf,assignDesign,sameDesign} from '../robots.js'
test('saved robot carries strategy, without inheriting old drive orders',()=>{
 const r=rebuiltProject().robots[0]
 const first={...r,role:'Defense',policy:['Cycle','Cycle','Defense','Hybrid'],orders:[{t:0,x:2,y:3}]}
 const list=saveDesign([],{...first,name:'Shared',speed:4.5},2026)
 assert.ok(!('orders' in list[0]));assert.deepEqual(list[0].policy,first.policy)
 const a=assignDesign(first,list[0],2026).robot
 const b=assignDesign(r,list[0],2026).robot
 assert.equal(a.role,'Defense');assert.equal(b.role,'Defense')
 assert.deepEqual(a.policy,first.policy);assert.equal(a.orders,undefined);assert.deepEqual(b.policy,first.policy)
 assert.ok(sameDesign(a,b,2026))
 assert.throws(()=>saveDesign(list,{...r,name:' shared '},2026))
 const changed=saveDesign(list,{...a,speed:5},2026,0)
 assert.equal(changed[0].speed,5);assert.equal(a.speed,4.5)
})
test('hardware swap resolves only incompatible settings and preserves prior project',()=>{
 const p=rebuiltProject(),r=p.robots[0]
 const {robot,changes}=assignDesign(r,{...r,height:.7,storageLimit:4},2026)
 assert.equal(changes.length,2);assert.equal(robot.route,'Bump');assert.equal(robot.preload,4)
 assert.equal(r.route,'Trench');assert.equal(r.preload,8)
 p.robots[0]=robot
 assert.doesNotThrow(()=>simulate(p,false))
 const old=defaults.robots[0]
 assert.deepEqual(assignDesign(old,designOf(old,1),1).robot,old)
})

import {evolve,replayProject} from '../legacy/evolve.js'
test('saved robot search uses only selected hardware and matched opponents',async()=>{
 const robots=season.robots.slice(0,4).map((r,i)=>({...r,capacity:12+i}))
 const snapshot=structuredClone(robots)
 const options={game:season.game,robots,seed:43,repeat:false,population:4,generations:3,pairs:2,objective:'wins'}
 const run=async(jobs,tick)=>jobs.map(({robots:line,seed},i)=>{
  for(const r of line)assert.deepEqual(designOf(r,2026),designOf(robots.find(x=>x.name===r.name),2026))
  if(!options.repeat)assert.equal(new Set(line.slice(0,3).map(b=>b.name)).size,3)
  if(i%2){assert.equal(seed,jobs[i-1].seed);assert.deepEqual(line.slice(0,3),jobs[i-1].robots.slice(3))}
  tick()
  return [line[0].capacity,line[3].capacity,2,3,0,0]
 })
 const search=()=>evolve(options,run,()=>{})
 const a=await search()
 assert.deepEqual(a,await search())
 assert.equal(a.history.length,3)
 assert.equal(a.trainCount,48)
 assert.deepEqual(robots,snapshot)
 const trios=a.results.map(row=>row.team.map(r=>r.name).sort().join('/'))
 assert.equal(new Set(trios).size,4)
 assert.equal(a.completed,112)
 assert.deepEqual(replayProject(a.game,a.results[0].team,a.opponents,a.start,1).robots.slice(3),a.results[0].team)
 options.robots=robots.slice(0,1)
 await assert.rejects(search(),/three/)
 options.repeat=true
 assert.equal((await search()).results[0].team.length,3)
})

import {simulateSeason} from '../match2026.js'
import {H} from '../season.js'
test('timed AUTO targets mirror, ignore FUEL placement and survive library and imperial round trips',()=>{
 const p=structuredClone(season)
 const path=[{x:2.1,y:1.8,seconds:1,action:'Drive'},{x:2.4,y:2.2,seconds:19,action:'Intake'}]
 for(const r of p.robots){r.failure=0;r.auto=false}
 for(const i of [0,3])Object.assign(p.robots[i],{auto:true,autoPath:path})
 const savedRobot=saveDesign([],p.robots[0],2026)[0]
 assert.deepEqual(assignDesign(season.robots[0],savedRobot,2026).robot.autoPath,path)
 const imported=readProject(imperialCopy(p))
 assert.ok(Math.abs(imported.robots[0].autoPath[1].y-2.2)<.001)
 for(const seed of [22,345]){
  const {bots}=simulateSeason({...p,seed},false,true)
  assert.ok(Math.hypot(bots[0].x-2.4,bots[0].y-2.2)<.16)
  assert.ok(Math.abs(bots[0].x+bots[3].x-W)<.001)
  assert.ok(Math.abs(bots[0].y+bots[3].y-H)<.001)
 }
 path[0].seconds=-1
 assert.throws(()=>simulateSeason(p,false,true),/AUTO path/)
})
test('one intake cycle accepts adjacent FUEL up to remaining capacity and pushes excess',()=>{
 const b={x:2,y:3,r:.4,vx:3,vy:0,load:0,collected:0,intakeClock:0,collectTo:2}
 const fuel=new Fuel([b],[{preload:0}],()=>.5)
 const group=fuel.chutes[0].splice(0,3)
 group.forEach((f,j)=>fuel.place(f,2.38,3+(j-1)*.16))
 fuel.push(b,[0],0,1,.1)
 assert.equal(b.cargo.length,2)
 assert.equal(b.collected,2)
 const remaining=group.find(f=>f.cell>=0)
 assert.ok(remaining.vx>0&&remaining.x>2.38)
 fuel.step()
 assert.ok(fuel.moving.has(remaining))
})

test('drive orders only collect with intake enabled',()=>{
 for(const intake of [true,false]){
  const p=structuredClone(season)
  p.robots[0].orders=[{intake,t:0,x:.4,y:1.8}]
  const frames=simulateSeason(p,true,true)
  assert.equal(frames.bots[0].load<=p.robots[0].capacity,true)
  const b=simulateSeason(p).frames[79].bots[0]
  assert.equal(b.collected>0,intake)
 }
})

import {curve,replayFrame} from '../motion.js'
test('smooth playback preserves positions, eases stops and avoids overshoot',()=>{
 const frames=[0,1,2,2,1].map(x=>({bots:[{x,y:-x,z:x/10,angle:x}]}))
 for(let j=0;j<frames.length-1;j++){
  const a=frames[j].bots[0].x,b=frames[j+1].bots[0].x
  assert.equal(replayFrame(frames,j,0,0).bots[0].x,a)
  for(let k=0;k<100;k++){
   const bot=replayFrame(frames,j,k/100,0).bots[0]
   assert.ok(bot.x>=Math.min(a,b)&&bot.x<=Math.max(a,b))
   assert.ok(Math.abs(bot.x+bot.y)<1e-10)
   assert.ok(Number.isFinite(bot.angle))
  }
 }
 assert.ok(curve(0,1,2,2,.99)>1.999)
 assert.equal(curve(0,1,2,3,.5),1.5)
})

test('AUTO carries speed through a turn with bounded vector acceleration and brakes to shoot',()=>{
 const p=structuredClone(season)
 for(const r of p.robots){r.auto=false;r.failure=0}
 const r=p.robots[0]
 r.auto=true
 r.autoPath=[{x:2.25,y:1.8,action:'Drive',seconds:1.6},{x:1.6,y:3.2,action:'Intake',seconds:1.7},{x:2.95,y:3.3,action:'Drive',seconds:1.8},{x:3.3,y:2.9,action:'Shoot',seconds:4}]
 const frames=simulateSeason(p).frames
 let vx=0,vy=0
 for(let j=1;j<80;j++){
  const a=frames[j-1].bots[0],b=frames[j].bots[0]
  const dx=(b.x-a.x)*10,dy=(b.y-a.y)*10
  const accel=Math.hypot(dx-vx,dy-vy)*10
  assert.ok(accel<=r.acceleration+1e-8)
  assert.ok(b.v<=r.speed*r.skill+1e-8)
  if(j===16||j===33){
   const w=r.autoPath[j===16?0:1]
   assert.ok(Math.hypot(b.x-w.x,b.y-w.y)<.01)
   assert.ok(b.v>.4)
  }
  if(j===70){assert.equal(b.action,'Scoring');assert.ok(b.v<.01)}
  vx=dx;vy=dy
 }
})

test('AUTO limits speed on reversals and keeps straight pass-throughs moving',async()=>{
 const {planRoute,routePoint}=await import('../auto.js')
 const w=(x,y)=>({x,y,seconds:1,action:'Drive'})
 const junction=next=>planRoute(w(0,0),[w(1,0),next],season.robots[0])
 const line=junction(w(2,0)),corner=junction(w(1,1)),reverse=junction(w(0,0))
 assert.equal(line[1].vx,1)
 assert.equal(reverse[1].vx,0)
 assert.ok(Math.hypot(corner[1].vx,corner[1].vy)<line[1].vx)
 const before=routePoint(corner[0],corner[1],9.999)
 const after=routePoint(corner[1],corner[2],10.001)
 assert.ok(Math.abs(before.x+after.x-2)<1e-6)
 assert.ok(Math.abs(before.y+after.y)<1e-6)
})

test('AUTO preview matches recorded match through assessment without simulating TELEOP',()=>{
 const p=structuredClone(season)
 const short=simulateSeason(p,true,true),full=simulateSeason(p)
 assert.equal(short.frames.length,231)
 assert.deepEqual(short.frames,full.frames.slice(0,231))
 assert.deepEqual(short.score,full.frames[230].score)
})

test('Relay transfers FUEL without awarding points or losing pieces',()=>{
 const p=structuredClone(season)
 p.robots[0].role='Relay'
 p.robots[0].failure=0
 const m=simulateSeason(p,false)
 const b=m.bots[0]
 assert.ok(b.transferred>0)
 assert.equal(b.collected+p.robots[0].preload,b.scored+b.missed+b.transferred+b.load)
 assert.equal(m.remaining+m.bots.reduce((sum,r)=>sum+r.load,0),504)
})

test('moving shots launch before arrival at a legal, speed-limited approach',()=>{
 const p=structuredClone(season)
 for(const r of p.robots){r.auto=false;r.failure=0}
 Object.assign(p.robots[0],{auto:true,movingShotSpeed:1,alignment:0,autoPath:[{action:'Shoot',x:1.8,y:1.8,seconds:5}]})
 const result=simulateSeason(p,true,true)
 assert.ok(result.frames.some(f=>f.flight.some(s=>s[0]===0)&&f.bots[0].v>.65&&f.bots[0].v<=1.00001&&f.bots[0].x>2.1))
 assert.equal(assignDesign(season.robots[0],saveDesign([],p.robots[0],2026)[0],2026).robot.movingShotSpeed,1)
})

test('inactive TELEOP stages loaded robots and sends others after FUEL or opponents',()=>{
 const p=structuredClone(season)
 for(const robot of p.robots){robot.failure=0;robot.auto=false}
 const match=simulateSeason(p)
 const side=match.first
 const frames=match.frames.slice(352,560)
 // Any station can take each job. Assignments depend on live supply and opponents.
 const alliance=frames.flatMap(frame=>frame.bots.slice(side*3,side*3+3))
 for(const mode of ['Raid','Hybrid','Stockpile'])assert.ok(alliance.some(robot=>robot.mode===mode),mode)
 assert.ok(alliance.some(robot=>robot.action==='Staging'||robot.action==='Staged'))
 assert.ok(frames.filter(frame=>frame.bots.slice(side*3,side*3+3).some(robot=>robot.v>.3)).length>frames.length*.5)
 assert.ok(frames.some(frame=>frame.bots.slice(side*3,side*3+3).some(robot=>robot.action==='Feeding')))
 assert.ok(frames.every(frame=>frame.bots.slice(side*3,side*3+3).every(robot=>robot.action!=='Holding')))
})

test('turret tracks independently while the chassis drives and the setting saves',()=>{
 const p=structuredClone(season)
 for(const robot of p.robots){robot.auto=false;robot.failure=0}
 Object.assign(p.robots[0],{turret:true,auto:true,movingShotSpeed:1,alignment:0,autoPath:[{action:'Shoot',x:1.8,y:1.8,seconds:5}]})
 const recap=simulateSeason(p,true,true)
 assert.ok(recap.frames.some(frame=>{
  const robot=frame.bots[0]
  return robot.v>.65&&Math.abs(robot.angle-robot.turretAngle)>1&&frame.flight.some(ball=>ball[0]===0)
 }))
 assert.equal(saveDesign([],p.robots[0],2026)[0].turret,true)
})

test('Relay can launch floor passes from outside the bump approach',()=>{
 const p=structuredClone(season)
 Object.assign(p.robots[0],{role:'Relay',failure:0,turret:true,movingShotSpeed:1.2,capacity:8})
 const recap=simulateSeason(p)
 const launch=recap.frames.find((f,i)=>i>230&&f.bots[0].transferred>recap.frames[i-1].bots[0].transferred&&Math.abs(f.bots[0].x-zone-1.6)>.8)
 assert.ok(launch)
})

test('turret ferrying continues moving while unloading on both alliances',()=>{
 for(const slot of [0,3]){
  const p=structuredClone(season)
  Object.assign(p.robots[slot],{role:'Relay',failure:0,turret:true,movingShotSpeed:1.2,capacity:8})
  const m=simulateSeason(p)
  const launches=m.frames.filter((f,i)=>i>230&&f.bots[slot].transferred>m.frames[i-1].bots[slot].transferred)
  assert.ok(launches.length>30)
  assert.ok(launches.filter(f=>f.bots[slot].v>.4).length>launches.length*.75,'ferrying must not park at a sideline')
 }
})

test('partial-load strategies never start HUB shots during inactive shifts',()=>{
 const p=structuredClone(season)
 for(const r of p.robots)Object.assign(r,{failure:0,auto:false,level:0,capacity:40,
  teleopTuning:[.8,0,0],policy:['Cycle','Cycle','Stockpile','Stockpile']})
 const m=simulateSeason(p)
 let checked=0
 for(const [tick,frame] of m.frames.entries()){
  if(frame.phase<3||frame.phase>6||m.frames[tick-1]?.phase!==frame.phase)continue
  frame.bots.forEach((b,i)=>{
   if(!frame.active[Number(i>=3)]){
    checked++
    assert.notEqual(b.action,'Scoring','inactive robot should collect or stage instead of shooting')
   }
  })
 }
 assert.ok(checked>2000)
})

test('reactive decisions change with live FUEL and shooter activity during a single shift',()=>{
 const p=structuredClone(season)
 for(const r of p.robots)r.failure=0
 const m=simulateSeason(p)
 const start=m.first*3
 const frames=m.frames.slice(340,530)
 assert.ok(frames.some(f=>f.bots.slice(start,start+3).some(b=>b.intent==='Pressure active shooter')))
 assert.ok(frames.some(f=>f.bots.slice(start,start+3).some(b=>b.intent==='Recover far-side FUEL'||b.intent==='Collect at home')))
 assert.ok(frames.some((f,i)=>i>=10&&f.bots.slice(start,start+3).some((b,j)=>b.intent!==frames[i-10].bots[start+j].intent)))
})

test('human players can release chute FUEL and score throws without crediting a robot',()=>{
 const p=structuredClone(season)
 p.outpost=['Open chute','Shoot at HUB']
 for(const robot of p.robots)Object.assign(robot,{auto:false,accuracy:0,level:0,failure:0})
 const m=simulateSeason(p),last=m.frames.at(-1)
 assert.equal(last.humans[0].released,24)
 assert.equal(last.humans[0].thrown,0)
 assert.equal(last.humans[1].thrown,24)
 assert.ok(last.humans[1].scored>0)
 assert.ok(last.humans[1].scored<last.humans[1].thrown)
 assert.deepEqual(batch(p,1)[0].humanPlayers,last.humans)
 assert.equal(m.results[1].fuel,last.humans[1].scored)
 assert.ok(m.frames.some(frame=>frame.flight.some(([shooter])=>shooter===-2)))
 assert.equal(m.remaining+m.bots.reduce((total,robot)=>total+robot.load,0),504)
})

test('TOWER footprints are passable to robots and loose FUEL',async()=>{
 const {constrain}=await import('../fuel.js')
 const {wallX,wallY,towerY}=await import('../season.js')
 const {atTower}=await import('../referee.js')
 for(const side of [0,1])for(const robot of [true,false]){
  const r=robot?.42:.075,x=wallX(side,1.05)
  let crossed=false
  for(let local=2.9;local<=5.7;local+=.05){
   const body={x,y:wallY(side,local),r,side,vx:0,vy:1,height:.5}
   constrain(body,r,robot)
   assert.deepEqual([body.x,body.y,body.vy],[x,wallY(side,local),1])
   crossed||=Math.abs(local-towerY)<.03&&atTower(body)
  }
  assert.ok(crossed)
 }
})

test('turrets cap output at 12 FUEL/s, fixed shooters can reach 30',()=>{
 function launches(turret){
  const p=structuredClone(season)
  for(const robot of p.robots){robot.auto=false;robot.failure=0}
  const robot=p.robots[0]
  Object.assign(robot,{auto:true,turret,movingShotSpeed:0,throughput:30,alignment:0,
   autoPath:[{x:zone-robot.size/2-.012,y:1.8,seconds:4,action:'Shoot'}]})
  const frames=simulateSeason(p,true,true).frames
  const first=frames.findIndex(f=>f.bots[0].load<robot.preload)
  assert.ok(first>0)
  // Compare three firing ticks after aiming, not three ticks from an unaligned start.
  return frames[first-1].bots[0].load-frames[first+2].bots[0].load
 }
 assert.equal(launches(false),8)
 assert.ok(launches(true)<=3)
})

test('fixed shooters align their chassis before firing on both colors',()=>{
 const p=structuredClone(season)
 p.robots.forEach(r=>Object.assign(r,{auto:false,failure:0}))
 for(const slot of [0,3]){
  const r=p.robots[slot]
  Object.assign(r,{auto:true,turret:false,alignment:0,throughput:30,
   autoPath:[{x:zone-r.size/2-.012,y:1.8,seconds:4,action:'Shoot'}]})
 }
 const m=simulateSeason(p,true,true)
 for(const slot of [0,3]){
  let shots=0
  for(let tick=1;tick<200;tick++){
   const prev=m.frames[tick-1].bots[slot],b=m.frames[tick].bots[slot]
   if(b.load>=prev.load)continue
   shots++
   const heading=Math.atan2(p.game.height/2-prev.y,wallX(Number(slot>=3),zone+1.19/2)-prev.x)
   assert.ok(Math.abs(Math.atan2(Math.sin(heading-prev.angle),Math.cos(heading-prev.angle)))<=.25)
  }
  assert.ok(shots>0)
 }
})

test('a defended turret fires while pushed above its normal moving-shot limit',()=>{
 // Whether a hard shove lands during a burst depends on the seed, so look at several.
 let shoved=0
 for(let seed=40;seed<46;seed++){
  const p=structuredClone(season);p.seed=seed
  for(const r of p.robots)Object.assign(r,{auto:false,failure:0,level:0,preload:0,role:'Defense'})
  Object.assign(p.robots[0],{turret:true,movingShotSpeed:1.3,throughput:30,capacity:8,preload:8,role:'Rapid',orders:[{t:230,x:2.85,y:2.3}]})
  Object.assign(p.robots[3],{orders:[{t:230,x:2.35,y:2.3}],speed:5,acceleration:10})
  const m=simulateSeason(p)
  // Cargo can rise in the same tick, so count launches instead of a falling load.
  shoved+=new Set(hubShots(m,0).filter(s=>s.i===0&&s.after.defended&&s.after.v>1.3).map(s=>s.t)).size
 }
 assert.ok(shoved>10,'ticks fired while shoved: '+shoved)
})

// Red shoots while three fast defenders chase it for the whole match.
function defendedMatches(shooter,count=4){
 return Array.from({length:count},(_,seed)=>{
  const p=structuredClone(season);p.seed=seed
  p.robots.forEach((r,i)=>Object.assign(r,{failure:0,level:0},i<3?{throughput:10,accuracy:1,...shooter}:
   {policy:Array(4).fill('Defense'),speed:5,acceleration:8}))
  return {p,m:simulateSeason(p)}
 })
}
// Smallest bumper gap between a red robot and any defender.
const defenderGap=(p,frame,i)=>Math.min(...[3,4,5].map(j=>
 Math.hypot(frame.bots[i].x-frame.bots[j].x,frame.bots[i].y-frame.bots[j].y)-(p.robots[i].size+p.robots[j].size)/2))

for(const [name,shooter] of [['fixed',{turret:false}],['turret',{turret:true,movingShotSpeed:1.2}],['short-range',{turret:false,shotRange:3}]])
 test('contact never slows or displaces a loaded '+name+' shooter',()=>{
  let touching=0,launched=0,slide=0
  for(const {p,m} of defendedMatches(shooter))for(let t=332;t<1629;t++)for(let i=0;i<3;i++){
   const before=m.frames[t-1].bots[i],b=m.frames[t].bots[i],after=m.frames[t+1].bots[i]
   // Stay inside one unloading run, past its first 0.1 s alignment. An empty robot may leave.
   if(m.frames[t-2].bots[i].action!=='Scoring'||before.action!=='Scoring'||before.load<1||defenderGap(p,m.frames[t-1],i)>.003)continue
   const range=Math.hypot(before.x-(zone+1.19/2),before.y-p.game.height/2)
   if(before.x>zone||shooter.shotRange&&range>shooter.shotRange||m.frames[t-1].phase!==m.frames[t-2].phase)continue
   assert.equal(b.action,'Scoring','a pushed shooter keeps firing instead of leaving')
   touching++;launched+=before.load-b.load
   slide+=Math.hypot(after.x-b.x,after.y-b.y)
  }
  assert.ok(touching>300,'defenders must reach the shooter: '+touching)
  assert.equal(launched,touching,'10 FUEL/s is one piece every tick')
  assert.ok(slide/touching<.06,'locked wheels resist the push: '+slide/touching)
 })

for(const [name,shooter] of [['fixed',{turret:false}],['moving turret',{turret:true,movingShotSpeed:1.2}]])
 test('enemy contact multiplies accuracy by 0.85 and shots pass over the defender: '+name,()=>{
 const tally={touched:[0,0,0],free:[0,0,0]};let over=0
 for(const {p,m} of defendedMatches(shooter,8))for(let t=231;t<1600;t++){
  const start=m.frames[t],earlier=new Set(start.flight.map(f=>f[1]))
  // Window -1 shots cannot score, so check only while the HUB is active.
  if(!start.active[0]||start.phase!==m.frames[t+1].phase)continue
  const missed=new Set(m.frames[t+6].flight.map(f=>f[1]))
  for(const [i,id] of m.frames[t+1].flight){
   if(i<0||i>2||earlier.has(id))continue
   const b=start.bots[i],gap=defenderGap(p,start,i)
   if(gap>.003&&gap<.1)continue // Too close to tell from rounded passes.
   const dx=zone+1.19/2-b.x,dy=p.game.height/2-b.y,d=Math.hypot(dx,dy)
   const row=tally[gap<=.003?'touched':'free'],hit=!missed.has(id)
   row[0]++;row[1]+=hit;row[2]+=1-Math.min(.28,Math.max(0,d*3.28084-8)*.008)
   // A defender whose bumper crosses the straight line to the HUB does not block it.
   if(hit&&start.bots.slice(3).some(o=>{
    const along=((o.x-b.x)*dx+(o.y-b.y)*dy)/d
    return along>0&&along<d&&Math.abs((o.x-b.x)*dy-(o.y-b.y)*dx)/d<.2
   }))over++
  }
 }
 const [n,hits,base]=tally.touched
 assert.ok(n>1000&&tally.free[0]>1000,JSON.stringify(tally))
 assert.ok(Math.abs(hits/base-.85)<.04,'contact multiplier '+hits/base)
 assert.ok(Math.abs(tally.free[1]/tally.free[2]-1)<.02,'free shots keep full accuracy')
 assert.ok(over>50,'scored over a defender '+over)
})

// A learned policy that prefers one action whenever it is available, else collects at home.
function preferring(action){
 const policy=newPolicy()
 policy.weights[policyActions.indexOf(action)*policyFeatures.length]=6
 policy.weights[policyActions.indexOf('Collect home')*policyFeatures.length]+=3
 return policy
}
// Every HUB shot by one alliance: the tick, the robot and its state when it fired.
function hubShots(m,side){
 const shots=[]
 for(let t=231;t<m.frames.length;t++){
  const before=m.frames[t-1],after=m.frames[t],earlier=new Set(before.flight.map(f=>f[1]))
  for(const [i,id] of after.flight)if(i>=0&&Number(i>=3)===side&&!earlier.has(id)&&after.bots[i].action==='Scoring')
   shots.push({t,i,b:before.bots[i],after:after.bots[i],active:before.active[side],changed:before.phase!==after.phase})
 }
 return shots
}
for(const [name,setup] of [
 ['manual',{role:'Cycle'}],['playbook',{policy:['Rapid','Cycle','Stockpile','Raid']}],['short-range',{shotRange:3}],
 ['learned Shoot',{learnedPolicy:preferring('Shoot')}],['learned Collect home',{learnedPolicy:preferring('Collect home')}]])
 test('a moving turret shoots while intaking within every limit: '+name,()=>{
  for(const side of [0,1]){
   const p=structuredClone(season),limit=1.2
   p.robots.forEach((r,i)=>Object.assign(r,{failure:0,level:0},Number(i>=3)===side?
    {turret:true,movingShotSpeed:limit,throughput:30,...structuredClone(setup)}:{}))
   const m=simulateSeason(p),shots=hubShots(m,side),perTick=new Map()
   const both=shots.filter(({b,after})=>b.v>.4&&after.v>.4&&after.collected>b.collected)
   assert.ok(both.length>15,'shots while driving and collecting: '+both.length)
   for(const {t,i,b,after,active,changed} of shots){
    const key=i+':'+t;perTick.set(key,(perTick.get(key)||0)+1)
    const dx=wallX(side,zone+1.19/2)-b.x,dy=p.game.height/2-b.y,heading=Math.atan2(dy,dx)
    assert.ok(wallX(side,b.x)<=zone,'legal zone')
    if(setup.shotRange)assert.ok(Math.hypot(dx,dy)<=setup.shotRange,'hardware range')
    // Contact snaps a turret onto target and may shove a robot past its limit.
    if(m.frames[t].bots[i].defended)continue
    assert.ok(Math.abs(Math.atan2(Math.sin(heading-b.turretAngle),Math.cos(heading-b.turretAngle)))<=.25,'aimed')
    const pushed=m.frames[t-1].bots.some((o,j)=>j!==i&&Math.hypot(o.x-b.x,o.y-b.y)<(p.robots[i].size+p.robots[j].size)/2+.1)
    if(!pushed&&m.frames[t-2].bots[i].action==='Scoring')assert.ok(b.v<=limit+1e-6,'moving-shot limit '+b.v)
    if(after.intent==='Learned · Collect home'&&!changed)assert.ok(active,'collecting never fires at a closed HUB')
   }
   // 12 FUEL/s over any second of one robot, and no shot on the first tick of a run.
   for(const key of perTick.keys()){
    const [i,t]=key.split(':').map(Number);let sum=0
    for(let k=0;k<10;k++)sum+=perTick.get(i+':'+(t+k))||0
    assert.ok(sum<=12,'launcher throughput '+sum)
    assert.equal(m.frames[t-1].bots[i].action,'Scoring','0.1 s alignment comes first')
   }
   for(let t=230;t<m.frames.length;t+=50){
    const f=m.frames[t],bytes=Buffer.from(f.fuel,'base64');let loose=0
    for(let k=0;k<bytes.length;k+=4)loose+=Number(bytes.readUInt32LE(k)!==0)
    assert.equal(loose+f.flight.length+f.chutes[0]+f.chutes[1]+f.bots.reduce((n,b)=>n+b.load,0),504)
   }
   assert.ok(m.frames.every(f=>f.bots.every((b,i)=>b.load>=0&&b.load<=p.robots[i].capacity)))
   assert.equal(m.remaining+m.bots.reduce((n,b)=>n+b.load,0),504)
  }
 })

test('an unobstructed moving turret keeps its full fire rate while it collects',()=>{
 const p=structuredClone(season)
 p.robots.forEach((r,i)=>Object.assign(r,{failure:0,level:0,auto:false},i?{policy:Array(4).fill('Stockpile')}:{turret:true,movingShotSpeed:1.2,throughput:10}))
 const m=simulateSeason(p),fired=new Set(hubShots(m,0).filter(s=>s.i===0).map(s=>s.t))
 let ticks=0,moving=0
 for(let t=232;t<1629;t++){
  const [older,before,b]=[t-2,t-1,t].map(k=>m.frames[k].bots[0])
  if([older,before,b].some(x=>x.action!=='Scoring')||before.load<1)continue
  ticks++;moving+=Number(before.v>.4)
  assert.ok(fired.has(t),'10 FUEL/s is one piece every tick, missed at '+t)
 }
 assert.ok(ticks>100&&moving>50,ticks+' '+moving)
})

test('fixed shooters and turrets without a moving-shot limit never shoot while intaking',()=>{
 for(const setup of [{turret:false},{turret:true,movingShotSpeed:0},{turret:false,movingShotSpeed:1.2}]){
  const p=structuredClone(season)
  p.robots.forEach((r,i)=>Object.assign(r,{failure:0},i<3?setup:{}))
  const m=simulateSeason(p)
  assert.ok(hubShots(m,0).length>100)
  assert.ok(hubShots(m,0).every(({b,after})=>after.collected===b.collected))
 }
})

test('learned TELEOP priorities survive saving and lineup assignment',()=>{
 const robot={...season.robots[0],teleopTuning:[.2,.8,.5]}
 const saved=saveDesign([],robot,2026)[0]
 assert.deepEqual(assignDesign(season.robots[1],saved,2026).robot.teleopTuning,robot.teleopTuning)
})

test('a robot does not wait at an OUTPOST whose human player is assigned to shoot',()=>{
 const p=structuredClone(season)
 p.outpost=['Shoot at HUB','Feed on request']
 Object.assign(p.robots[2],{source:'Home first',role:'Cycle',failure:0,auto:false,preload:0,level:0})
 const m=simulateSeason(p)
 assert.ok(m.frames.some(f=>f.bots[2].collected>0))
 assert.ok(m.frames.slice(230).every(f=>!['Outpost','Loading'].includes(f.bots[2].action)))
})

test('partial saved robot designs preserve hardware defaults',()=>{
 const p=structuredClone(season)
 p.robots[0]=assignDesign(p.robots[0],{name:'Partial design',speed:4},2026).robot
 assert.equal(p.robots[0].throughput,season.robots[0].throughput)
 assert.equal(p.robots[0].speed,4)
 assert.doesNotThrow(()=>simulate(p,false))
})

test('qualification calculator rejects non-event names and malformed rows',()=>{
 const rows=[Array(13).fill(0),Array(13).fill(0)]
 assert.throws(()=>calculate(rows,'toString',0),/Select an event/)
 assert.throws(()=>calculate([rows[0],null],season.game.event,0),/Check counts/)
})
