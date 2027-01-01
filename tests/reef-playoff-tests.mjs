import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {reefscape,simulateReef,checkReef,compileReefAuto,stationAutos,localToWorld} from '../reefscape.js'
import {barge,reefTarget,coralMarks,blockedByAlgae,inReefZone,fieldRoute,approach} from '../reef-field.js'
import {reefPlayActions,newReefPolicy,newReefPlayPolicy,upgradeReefPolicy,validReefPolicy,reefPlayFeatures} from '../reef-policy.js'
import {reefPresets,reefPresetBasis} from '../reef-robots.js'
import {trainingGame,hasTraining} from '../training-games.js'
import {createEvolution,enableHall,evaluateChallenger,playTrial,strategyRobot} from '../evolution.js'
import {presetOf,assignDesign} from '../robots.js'
import {startServer} from './server-helper.mjs'

const presets=reefPresets(),elite=[0,1,8,2,4,3].map(i=>presets[i])
const lineup=(robots,seed=42)=>({...structuredClone(reefscape),seed,robots:structuredClone(robots)})
const batch=(robots,count,first=1,record=false,learning=null)=>Array.from({length:count},(_,k)=>simulateReef(lineup(robots,first+k),record,false,learning))
const mean=a=>a.reduce((x,y)=>x+y,0)/a.length

// Audited field and rule errors. Each test fails on the simulator as it was before the audit.
test('PROCESSOR is on the drivers\' right; NET, CAGES and BARGE ZONE are on their left',()=>{
 const y=action=>reefTarget({action},reefscape.robots[0],0).y
 assert.ok(y('processor')>7);assert.ok(y('net')<4);assert.ok(y('climb')<4)
 for(const cage of barge.cages)assert.ok(cage<barge.length)
 // The two alliances' ends of the BARGE do not overlap.
 assert.ok(localToWorld({x:barge.x,y:barge.length},1).y>barge.length)
})
test('low ALGAE blocks L2 and L3, high ALGAE blocks only L3, and L4 and L1 stay open',()=>{
 for(let face=0;face<6;face++){
  assert.ok(blockedByAlgae(3,face));assert.ok(!blockedByAlgae(4,face)&&!blockedByAlgae(1,face))
  assert.equal(blockedByAlgae(2,face),face%2===0)
 }
})
test('staged CORAL marks are 1.829 m apart',()=>{
 assert.ok(coralMarks.every(mark=>mark.x===1.22))
 for(const k of [0,1])assert.ok(Math.abs(coralMarks[k+1].y-coralMarks[k].y-1.829)<.001)
})
test('the REEF ZONE is a hexagon: nearer at a face than at a corner',()=>{
 const at=(angle,d)=>inReefZone({x:4.49+Math.cos(angle)*d,y:4.025+Math.sin(angle)*d},0)
 assert.ok(at(0,1.18)&&!at(0,1.2));assert.ok(at(Math.PI/6,1.36)&&!at(Math.PI/6,1.38))
})
test('consecutive seeds do not share their first random draws',()=>{
 // Certain breakdown: the first draw after it sets when each robot stops.
 const robots=reefscape.robots.map(r=>({...r,failure:1})),starts=[]
 for(let seed=1;seed<=12;seed++){
  const frames=simulateReef(lineup(robots,seed)).frames
  starts.push(frames.findIndex(f=>f.bots[0].action==='Repair'))
 }
 assert.ok(Math.max(...starts)-Math.min(...starts)>300,starts.join())
})
test('midfield routes pass between the alliance\'s own CAGES, never its rivals\'',()=>{
 for(const side of [0,1])for(const y of [1,3,5,7]){
  const start=localToWorld({x:6.8,y},side),end=localToWorld({x:11,y:8.05-y},side)
  let previous=start
  for(const point of fieldRoute(start,end,.86,side)){
   const a=localToWorld(previous,side),b=localToWorld(point,side)
   if((a.x-barge.x)*(b.x-barge.x)<0){const u=(barge.x-a.x)/(b.x-a.x);assert.ok(a.y+u*(b.y-a.y)<4.03)}
   previous=point
  }
 }
})
test('a piece resting against any wall can be reached',()=>{
 for(const p of [{x:.15,y:3},{x:9,y:.15},{x:.9,y:.9},{x:17.4,y:7.9},{x:4.49,y:3}]){
  const q=approach(p,.9)
  assert.ok(q.x>=.45&&q.y>=.45&&q.x<=17.1&&q.y<=7.6)
  assert.ok(simulateRoute({x:7,y:1.2},q))
 }
 function simulateRoute(a,b){return fieldRoute(a,b,.9,0).length>0}
})
test('identical lineups play evenly from either color',()=>{
 for(const team of [reefscape.robots.slice(0,3),elite.slice(0,3)]){
  const margins=batch([...team,...team],40,500).map(m=>m.score[0]-m.score[1]),average=mean(margins)
  const error=Math.sqrt(mean(margins.map(n=>(n-average)**2))/margins.length)
  assert.ok(Math.abs(average)<3*error+1,average+' ± '+error)
 }
})
test('partners never wedge together, and nothing scores after TELEOP except the BARGE',()=>{
 const stations=Array.from({length:6},()=>structuredClone(reefscape.robots[0]))
 for(const robots of [stations,elite,[5,6,7,5,8,9].map(i=>presets[i])])for(const m of batch(robots,3,77,true)){
  for(let i=0;i<6;i++){
   let still=0
   for(let k=181;k<1530;k++){
    const a=m.frames[k-1].bots[i],b=m.frames[k].bots[i]
    still=b.action==='Driving'&&Math.hypot(a.x-b.x,a.y-b.y)<.004?still+1:0
    assert.ok(still<60,'robot '+i+' stuck at '+k/10+' s')
   }
  }
  const end=m.frames[1531],last=m.frames.at(-1)
  assert.deepEqual(last.nodes,end.nodes);assert.deepEqual(last.score,end.score)
  assert.deepEqual(m.frames[179].nodes,m.frames[151].nodes)
 }
})
test('defenders defend, and pins and zone contact cost points',()=>{
 const robots=structuredClone(reefscape.robots);robots[0].role='Defense'
 const rules={}
 let time=0
 for(const m of batch(robots,10,20,true)){
  time+=(m.bots[0].time.Defending??0)/10
  for(const e of m.events)if(/^G4/.test(e.msg)){const rule=e.msg.slice(0,4);(rules[rule]??=[]).push(+e.msg.match(/(\d) points/)[1])}
 }
 assert.ok(time>20,'defended for '+time+' s')
 assert.ok(rules.G427?.every(n=>n===6));assert.ok(rules.G425?.includes(2))
 assert.ok(rules.G427.length/10<4,'zone fouls stay occasional')
})

// Playoff controller, presets and policy.
test('playoff presets are valid, clearly named approximations with separate AUTO branches',()=>{
 assert.ok(presets.length>=6&&presets.length<=10)
 assert.equal(new Set(presets.map(r=>r.name)).size,presets.length)
 for(const r of presets){assert.match(r.name,/-style /);assert.ok(reefPresetBasis(r.name));assert.equal(r.basis,undefined);checkReef(lineup(Array(6).fill(r)))}
 for(let k=0;k+2<presets.length;k++){
  const claims=presets.slice(k,k+3).flatMap((r,i)=>compileReefAuto(r,i)).filter(c=>c.action==='score').map(c=>c.level+':'+c.branch)
  assert.equal(new Set(claims).size,claims.length)
 }
 assert.throws(()=>checkReef(lineup([{...presets[0],coralIntake:'Magnet'},...elite.slice(1)])))
 assert.throws(()=>checkReef(lineup([{...presets[0],reefTuning:[0,1,2]},...elite.slice(1)])))
})
test('playoff matches are deterministic, match headless results and conserve every piece',()=>{
 for(const policy of [undefined,newReefPlayPolicy()])for(let seed=1;seed<=3;seed++){
  const robots=elite.map(r=>({...r,accuracy:.7,netAccuracy:.6,humanPlan:'Return to field',algaeGoal:'Processor',reefTuning:[.8,.6,.9],...(policy?{learnedReefPolicy:policy}:{})}))
  const full=simulateReef(lineup(robots,seed)),fast=simulateReef(lineup(robots,seed),false)
  assert.deepEqual(full.score,fast.score);assert.deepEqual(full.results,fast.results)
  for(const f of full.frames){
   const type=name=>f.pieces.filter(p=>p[2]===name).length
   assert.equal(f.supply[0]+f.supply[1]+type('Coral')+f.bots.reduce((n,b)=>n+b.coral,0)+f.nodes.flat(2).reduce((a,b)=>a+b,0),126)
   assert.ok(f.bots.every(b=>b.coral<=1&&b.algae<=1))
  }
  const last=full.frames.at(-1)
  assert.equal(last.reefAlgae.flat().filter(Boolean).length+last.pieces.filter(p=>p[2]==='Algae').length+last.bots.reduce((n,b)=>n+b.algae,0)+full.humanPlayers.reduce((n,h)=>n+h.held,0)+full.results.reduce((n,r)=>n+r.net,0),18)
 }
})
test('AUTO uses the route for the robot\'s station and an edited route replaces all three',()=>{
 const robots=Array(6).fill(presets[0]),routes=robots.map((r,i)=>compileReefAuto(r,i).map(c=>c.action+(c.branch??'')).join())
 assert.equal(new Set(routes.slice(0,3)).size,3);assert.deepEqual(routes.slice(0,3),routes.slice(3))
 const flat=stationAutos(robots);assert.ok(flat.every(r=>!r.autoRoutes))
 assert.deepEqual(flat.map((r,i)=>compileReefAuto(r,i).map(c=>c.action+(c.branch??'')).join()),routes)
})
test('human players roll CORAL to ground intakes and never exceed their supply',()=>{
 const m=simulateReef(lineup(elite,9))
 assert.ok(m.frames.some(f=>f.pieces.filter(p=>p[2]==='Coral').length>6))
 assert.ok(m.frames.every(f=>f.supply.every(n=>n>=0)))
 const stationOnly=elite.map(r=>({...r,coralIntake:'Station'}))
 assert.ok(simulateReef(lineup(stationOnly,9),true,true).frames.every(f=>f.pieces.filter(p=>p[2]==='Coral').length<=6))
})
test('every policy action is legal when chosen, and each one is chosen when favored',()=>{
 const width=reefPlayFeatures.length
 for(const [action,name] of reefPlayActions.entries()){
  const policy=newReefPlayPolicy();policy.weights[action*width]+=8
  const robots=elite.map((r,i)=>i===1?{...r,coralIntake:'Both',learnedReefPolicy:policy}:r)
  let chosen=0
  const bots=[]
  batch(robots,2,60,false,{side:-1,onDecision(i,decision){if(i===1){bots.push(decision);chosen+=decision.action===action}}})
  assert.ok(chosen>0,name+' was never chosen')
  for(const {probabilities,action:picked} of bots){assert.ok(probabilities[picked]>0);assert.ok(Math.abs(probabilities.reduce((a,b)=>a+b,0)-1)<1e-9)}
 }
})
test('feasibility masks follow possession, field state and time',()=>{
 const seen=[]
 const robots=elite.map(r=>({...r,learnedReefPolicy:newReefPlayPolicy()}))
 const f=name=>reefPlayFeatures.indexOf(name),a=name=>reefPlayActions.indexOf(name)
 batch(robots,3,30,false,{side:0,random:()=>.5,onDecision:(i,d)=>seen.push(d)})
 assert.ok(seen.length>300)
 for(const {features,probabilities:p} of seen){
  const coral=features[f('coral')],algae=features[f('algae')]
  assert.ok(features.every(Number.isFinite))
  if(!coral)assert.equal(p[a('Score L4')]+p[a('Score L2 / L3')]+p[a('Score L1')],0)
  else assert.equal(p[a('Station CORAL')]+p[a('Floor CORAL')],0)
  if(!algae)assert.equal(p[a('NET')]+p[a('PROCESSOR')],0)
  else assert.equal(p[a('Clear own ALGAE')]+p[a('Loose ALGAE')]+p[a('Raid ALGAE')],0)
  if(coral||algae)assert.equal(p[a('Defend scorer')]+p[a('Block station')],0)
  if(!features[f('openL4')])assert.equal(p[a('Score L4')],0)
  if(!features[f('ownAlgae')])assert.equal(p[a('Clear own ALGAE')],0)
  if(features[f('timeLeft')]*135>45)assert.equal(p[a('Climb')],0)
 }
})
test('the built-in settings change play: Defense, Raid and Algae each move their own jobs',()=>{
 const count=(tuning,action)=>{
  let n=0
  const robots=[5,6,9,5,6,8].map((id,i)=>({...presets[id],...(i<3?{reefTuning:tuning}:{})}))
  batch(robots,3,10,false,{side:-1,onDecision:(i,d)=>{if(i<3&&action.includes(reefPlayActions[d.action]))n++}})
  return n
 }
 assert.ok(count([.5,.9,.3],['Defend scorer','Block station'])>count([.5,0,.3],['Defend scorer','Block station'])+5)
 assert.ok(count([.5,.3,1],['Raid ALGAE'])>count([.5,.3,0],['Raid ALGAE'])+5)
 assert.ok(count([1,0,0],['NET','PROCESSOR'])>count([0,0,0],['NET','PROCESSOR']))
})
test('version 1 policies still play, and upgrade to a valid version 2 policy',()=>{
 const old=newReefPolicy('Algae specialist'),robots=reefscape.robots.map(r=>({...r,learnedReefPolicy:structuredClone(old)}))
 const actions=new Set()
 const m=simulateReef(lineup(robots),true,false,{side:-1,onDecision:(i,d)=>{actions.add(d.action);assert.equal(d.probabilities.length,6)}})
 assert.ok(actions.size>=3&&m.score.every(n=>n>60))
 const next=upgradeReefPolicy({...old,episodes:7})
 assert.ok(validReefPolicy(old)&&validReefPolicy(next));assert.equal(next.version,2);assert.equal(next.episodes,7)
 assert.deepEqual(upgradeReefPolicy(next),next)
 assert.ok(!validReefPolicy({...next,version:3})&&!validReefPolicy({...next,weights:next.weights.slice(1)}))
})
test('the untrained policy already plays a sensible scoring cycle',()=>{
 const learned=elite.slice(0,3).map(r=>({...r,learnedReefPolicy:newReefPlayPolicy()})),matches=batch([...learned,...elite.slice(0,3)],8)
 assert.ok(mean(matches.map(m=>m.score[0]))>.85*mean(matches.map(m=>m.score[1])))
 assert.ok(mean(matches.map(m=>m.results[0].levels.reduce((a,b)=>a+b,0)))>35)
})
test('one 2025 generation trains, exports a robot and keeps its AUTO and hardware',async()=>{
 const game=trainingGame(2025);assert.ok(hasTraining(2025));assert.equal(game.trials%6,0)
 const state=createEvolution(game.presets().slice(0,2).map(game.prepareRobot),game);enableHall(state)
 while(state.generation<1)await evaluateChallenger(state,job=>playTrial(job,game.project.game))
 assert.equal(state.matches,4*game.trials);assert.equal(state.version,2025)
 const robot=strategyRobot(state.entries[0],state.entries[0],game),saved=presetOf(robot,2025),assigned=assignDesign(reefscape.robots[0],saved,2025).robot
 checkReef(lineup(Array(6).fill(assigned)))
 assert.deepEqual(assigned.reefTuning,robot.reefTuning);assert.deepEqual(assigned.learnedReefPolicy,robot.learnedReefPolicy)
 assert.deepEqual(assigned.autoRoutes,presets[0].autoRoutes);assert.equal(assigned.coralIntake,'Both')
 const plain=assignDesign(assigned,presetOf(reefscape.robots[1],2025),2025).robot
 for(const key of ['reefTuning','learnedReefPolicy','coralIntake','autoRoutes'])assert.equal(plain[key],undefined)
 // A robot saved before CORAL pickups existed can still enter training.
 assert.equal(game.prepareRobot(reefscape.robots[0]).coralIntake,'Both')
})
test('2025 replay phases, clock and served files are complete',async t=>{
 const game=trainingGame(2025)
 assert.deepEqual([0,160,200,1400,1545,1560].map(t=>game.phase(null,t)),['AUTO','Transition','TELEOP','Endgame','Assessment','Final'])
 assert.deepEqual([0,150,180,1530].map(game.clock),[15,135,135,0])
 const server=await startServer()
 t.after(server.close)
 for(const name of ['reef-field.js','reef-tactics.js','reef-robots.js','reef-training.js']){
  const res=await server.send('/'+name)
  assert.equal(res.status,200,name)
  assert.equal(res.headers['content-type'],'text/javascript; charset=utf-8',name)
  assert.ok(res.bytes.equals(readFileSync(new URL('../'+name,import.meta.url))),name)
 }
})
