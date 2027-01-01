import test from 'node:test'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {seededRandom} from '../learn.js'
import {crescendo,crescendoAuto,crescendoHardware,crescendoNotes,crescendoPartners,crescendoResults,crescendoSolids,crescendoStart,crescendoRoute,checkCrescendo,simulateCrescendo,toWorld} from '../crescendo.js'
import {crescendoActions,crescendoChoice,crescendoFeatures,crescendoPolicySize,newCrescendoPolicy,validCrescendoPolicy} from '../crescendo-policy.js'
import {crescendoRobots} from '../crescendo-robots.js'
import {crescendoTraining} from '../crescendo-training.js'
import {crescendoClock,crescendoPhase} from '../crescendo-ui.js'
import {crescendoReplay} from '../crescendo-view.js'
import {simulate,validate} from '../engine.ts'
import {batch} from '../lab.ts'
import {presetOf,assignDesign,saveDesign} from '../robots.js'
import {createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial} from '../evolution.js'
import {trainingGame} from '../training-games.js'
import {startServer} from './server-helper.mjs'

const project=(changes={})=>({...structuredClone(crescendo),...changes})
const learned=()=>{const p=project();for(const r of p.robots)r.learnedCrescendoPolicy=newCrescendoPolicy();return p}
const only=(name,extra={})=>{
 const policy=newCrescendoPolicy(),width=crescendoFeatures.length
 for(const [action,bias] of Object.entries({[name]:15,...extra}))policy.weights[crescendoActions.indexOf(action)*width]=bias
 return policy
}
const total=x=>x.supply[0]+x.supply[1]+x.floor+x.air+x.held+x.out+x.scored
const lineup=ids=>ids.map(i=>structuredClone(crescendoRobots[i]))
function legacyPolicy(random){
 const {weights}=newCrescendoPolicy(random)
 return {version:1,episodes:7,weights:weights.filter((_,i)=>i%crescendoFeatures.length<30)}
}

test('original saved robots, v1 policies and their upgrades reproduce the reviewed results',()=>{
 // Full unrecorded matches from 8714719. Only seed 42 changed when AUTO notes
 // started counting toward MELODY. Check the corrected result and the old record.
 const fixtures=[
  [7,'b41d7c7ffe8c2d00e37b600d23f7fd8883a0d85bcd515ac49001151378f79fc4'],
  [42,'c226c31538144135767baae3daa983701ab7454a61dc7db8e72078c7eeb28962'],
  [2024,'95bbd5e836be9a0c37e49ca5e90a54114aa51442159ea2821c4d5861b83f0383'],
  [97431,'573d8a5965ec5348f5191b0478c54ebb9fcb66fba3364a7b8d29c31fe601108e']
 ]
 for(const [seed,hash] of fixtures){
  const robots=lineup([2,6,0,3,1,8]),random=seededRandom(seed)
  robots[0].role='Balanced'
  for(const i of [1,4,5])robots[i].learnedCrescendoPolicy=legacyPolicy(random)
  const match=()=>simulateCrescendo(project({robots,seed}),false)
  const original=match()
  if(seed===42){
   // Restore only the old blue ranking decision. All other fields must still match.
   const previous=structuredClone(original),blue=previous.results[1]
   assert.equal(blue.melody,true)
   blue.melody=blue.bonus[0]=false
   blue.rp--
   previous.bonus[1]=blue.bonus.some(Boolean)
   assert.equal(createHash('sha256').update(JSON.stringify(previous)).digest('hex'),
    'a632818fea87d18db396b7a7394e56c7989c0b53447c67e8e05c824eb2fd774c')
  }
  assert.equal(createHash('sha256').update(JSON.stringify(original)).digest('hex'),hash)
  for(const i of [1,4,5]){
   const policy=crescendoTraining.upgradePolicy(robots[i].learnedCrescendoPolicy)
   assert.ok(validCrescendoPolicy(policy))
   assert.equal(policy.interval,2);assert.equal(policy.adviser,null);assert.equal(policy.episodes,7)
   assert.ok(policy.weights.every((w,k)=>k%crescendoFeatures.length<30||w===0))
   robots[i].learnedCrescendoPolicy=policy
  }
  assert.deepEqual(match(),original)
 }
})
test('imitating all six built-ins preserves passes, AMP NOTES, points and endgame exactly',()=>{
 const robots=lineup([3,0,6,2,8,1]),random=seededRandom(184)
 robots[5].crescendoTuning=[.72,.1,.85]
 const copies=robots.map(r=>{
  const policy=crescendoTraining.imitate(r,r.crescendoTuning??'default',random)
  assert.equal(policy.interval,.5);assert.ok(validCrescendoPolicy(policy))
  return {...r,crescendoTuning:[0,1,0],learnedCrescendoPolicy:policy}
 })
 let passes=0
 for(let seed=1;seed<=12;seed++){
  const expected=simulateCrescendo(project({robots,seed}),false)
  passes+=expected.bots[0].passed
  assert.deepEqual(simulateCrescendo(project({robots:copies,seed}),false),expected)
 }
 assert.ok(passes>120)
})
test('partner inputs distinguish free receivers, claims, air traffic and nearby thieves on either side',()=>{
 const act=name=>crescendoActions.indexOf(name)
 for(const side of [0,1]){
  const home=(x,y=6.55)=>toWorld({x,y},side)
  const b={side,...home(12)},p=home(2)
  const mate={side,...home(3),act:act('Clean up wing'),target:p},free={side,...home(4),act:act('Collect source')}
  const enemy={side:1-side,...home(4.7)}
  const floor=[p,home(3.5),home(10)],air=[{side,kind:'pass'},{side,kind:'speaker'},{side:1-side,kind:'pass'}]
  const read=()=>crescendoPartners(b,[b,mate,free,enemy],floor,air)
  const inputs=read()
  assert.deepEqual({...inputs,stealRisk:0},{incomingPasses:.5,freeReceivers:.5,alliesCollectingWing:.5,unclaimedWing:.25,stealRisk:0,alliesShooting:0,alliesStealing:0})
  assert.ok(Math.abs(inputs.stealRisk-.5)<1e-9)
  enemy.load=1;assert.equal(read().stealRisk,0)
  free.load=1;free.act=act('Speaker')
  assert.equal(read().freeReceivers,0);assert.equal(read().alliesShooting,.5)
  free.load=0;free.act=act('Defend source');assert.equal(read().freeReceivers,0)
  free.act=act('Climb');assert.equal(read().freeReceivers,0)
  free.act=act('Steal notes');assert.equal(read().alliesStealing,.5)
  mate.action='Recovering';assert.equal(read().unclaimedWing,.5)
  floor.push(...Array(6).fill(p));air.push(...Array(4).fill(air[0]))
  assert.equal(read().unclaimedWing,1);assert.equal(read().incomingPasses,1)
  assert.ok(Object.values(read()).every(v=>v>=0&&v<=1))
 }
})
test('1678 ferries with collectors and holds back with two defenders',()=>{
 const passes=(role,defend=false)=>{
  const robots=lineup([2,0,6,1,3,5])
  robots[0].role=role
  if(defend)for(const i of [1,2])Object.assign(robots[i],{auto:false,preload:0,learnedCrescendoPolicy:only('Defend scorer')})
  let n=0
  for(let seed=1;seed<=10;seed++)n+=simulateCrescendo(project({robots,seed}),false).bots[0].passed
  return n
 }
 const role=crescendoRobots[2].role
 assert.ok(passes(role)>passes('Balanced')+10)
 assert.equal(passes(role,true),0)
})
test('complementary pairs and trios change every policy without modifying the parents',()=>{
 const random=seededRandom(123)
 const strategies=[{tuning:'default'},{tuning:[.4,.2,.6]},{policy:legacyPolicy(random)},{policy:newCrescendoPolicy(random)}]
 for(const n of [2,3])for(let k=0;k<120;k++){
  const members=lineup([3,0,6].slice(0,n)).map((robot,i)=>({robot,strategy:strategies[(k+i)%4]}))
  const before=structuredClone(members)
  const proposal=crescendoTraining.groupProposal(members,random)
  assert.equal(proposal.length,n);assert.deepEqual(members,before)
  proposal.forEach(({policy},i)=>{
   assert.ok(validCrescendoPolicy(policy));assert.equal(policy.version,2)
   const {robot,strategy}=members[i]
   const base=strategy.policy?crescendoTraining.upgradePolicy(strategy.policy):crescendoTraining.imitate(robot,strategy.tuning)
   assert.ok(policy.weights.some((w,j)=>Math.abs(w-base.weights[j])>.1))
   assert.equal(policy.interval,base.interval);assert.deepEqual(policy.adviser,base.adviser)
  })
 }
})
test('a ferry plan defers to the adviser without support or with a thief nearby',()=>{
 const members=lineup([3,0]).map(robot=>({robot,strategy:{tuning:'default'}}))
 const draws=[0,.75,0]
 const [passer,collector]=crescendoTraining.groupProposal(members,()=>draws.shift()??.5)
 const decide=({policy},advice,alternative,values,masked=false)=>{
  const features=crescendoFeatures.map(name=>values[name]??0)
  const allowed=crescendoActions.map(name=>name===advice||name===alternative&&!masked)
  const choice=crescendoChoice(policy,features,allowed,-1,undefined,crescendoActions.indexOf(advice))
  return crescendoActions[choice.action]
 }
 const pass=(values,masked)=>decide(passer,'Amp','Ferry',values,masked)
 assert.equal(pass({}),'Amp')
 assert.equal(pass({freeReceivers:.5}),'Ferry')
 assert.equal(pass({freeReceivers:.5,stealRisk:.8}),'Amp')
 assert.equal(pass({freeReceivers:.5},true),'Amp')
 assert.equal(decide(collector,'Collect source','Clean up wing',{}),'Collect source')
 assert.equal(decide(collector,'Collect source','Clean up wing',{incomingPasses:.5}),'Clean up wing')
})

test('CRESCENDO matches repeat exactly and agree with and without a recording',()=>{
 for(const p of [project({seed:9}),{...learned(),seed:9}]){
  const before=structuredClone(p),a=simulateCrescendo(p),b=simulateCrescendo(p,false),auto=simulateCrescendo(p,true,true)
  assert.deepEqual(p,before)
  assert.deepEqual(a.score,b.score);assert.deepEqual(a.results,b.results);assert.deepEqual(a.bots,b.bots)
  assert.deepEqual(simulateCrescendo(p).frames,a.frames)
  assert.equal(a.frames.length,1581);assert.equal(auto.frames.length,181)
  assert.deepEqual(a.frames.slice(0,150),auto.frames.slice(0,150))
  assert.deepEqual(simulate(p,false).score,a.score)
  assert.deepEqual(batch(p,2)[0].score,a.score)
 }
})
test('all 107 NOTES stay accounted for and robots never hold more than one',()=>{
 for(let seed=1;seed<=10;seed++){
  const p=seed%2?project({seed}):{...learned(),seed}
  p.robots.forEach((r,i)=>{r.accuracy=.6;r.ampAccuracy=.5;r.preload=+(i!==seed%6)})
  const m=simulateCrescendo(p)
  assert.equal(total(m.inventory),crescendoNotes.total)
  for(const f of m.frames){
   const scored=f.scored.reduce((n,s)=>n+Object.values(s).reduce((a,b)=>a+b,0),0),held=f.bots.reduce((n,b)=>n+b.load,0)
   assert.equal(f.supply[0]+f.supply[1]+f.pieces.length+f.flight.length+held+f.out+scored,107,'frame '+f.t)
   for(const b of f.bots){assert.ok(b.load===0||b.load===1);assert.ok(b.x>0&&b.x<16.54&&b.y>0&&b.y<8.21)}
  }
 }
})
test('points equal NOTES times their manual values, plus fouls and the STAGE',()=>{
 for(let seed=1;seed<=8;seed++)simulateCrescendo(project({seed}),false).results.forEach((r,s,all)=>{
  const n=r.notes
  assert.equal(r.autoNotes,n.autoSpeaker*5+n.autoAmp*2)
  assert.equal(r.teleopNotes,n.amp+n.speaker*2+n.amplified*5)
  assert.ok(r.leave<=6&&r.leave%2===0)
  assert.equal(r.total,r.leave+r.autoNotes+r.teleopNotes+r.stage+r.credit)
  // Each amplification covers four NOTES plus shots already in the air.
  assert.ok(n.amplified<=r.amplifications*5)
  assert.ok(r.amplifications*2<=n.amp+n.autoAmp)
  assert.ok(n.trap<=3&&all.length===2&&s<2)
 })
})
test('without AMP NOTES the SPEAKER is never amplified',()=>{
 const p=project();for(const r of p.robots)r.ampAccuracy=0
 for(const r of simulateCrescendo(p,false).results){assert.equal(r.amplifications,0);assert.equal(r.notes.amplified,0);assert.ok(r.notes.speaker>0)}
})
test('climbs, HARMONY, PARK and TRAP use playoff values',()=>{
 const p=project();for(const r of p.robots)Object.assign(r,{dockChance:1,harmony:1,failure:0,trapChance:0,endgame:'Climb'})
 let onstage=0
 for(let seed=1;seed<=10;seed++)for(const r of simulateCrescendo({...p,seed},false).results){onstage+=r.onstage;assert.ok(r.stage>=r.onstage*3+r.harmonyCount*2&&r.stage<=r.onstage*4+r.harmonyCount*2+3-r.onstage)}
 assert.ok(onstage>=54,onstage+' of 60 certain climbers finished')
 for(const r of p.robots)Object.assign(r,{endgame:'None'})
 for(const r of simulateCrescendo(p,false).results){assert.equal(r.onstage,0);assert.ok(r.stage<=3)}
 for(const r of p.robots)Object.assign(r,{endgame:'Trap',trapChance:1,trapTime:1,dockTime:2})
 let traps=0
 for(let seed=1;seed<=6;seed++)for(const r of simulateCrescendo({...p,seed},false).results){traps+=r.notes.trap;assert.ok(r.stage>=r.notes.trap*5+r.onstage*3)}
 assert.ok(traps>0)
})
test('MELODY and ENSEMBLE use championship thresholds',()=>{
 const pair=(a,b)=>[a,b],state={points:pair({stage:10},{stage:10}),scored:pair({amp:10,speaker:3,amplified:12},{amp:10,speaker:3,amplified:11}),amplifications:[3,3],onstage:[2,1],harmony:[0,0],passes:[0,0],stolen:[0,0]}
 const [red,blue]=crescendoResults(state,[90,90])
 assert.deepEqual(red.bonus,[true,true]);assert.equal(red.rp,3)
 assert.deepEqual(blue.bonus,[false,false]);assert.equal(blue.rp,1)
})
test('AUTO programs share staged NOTES, start clear of obstacles and validate custom paths',()=>{
 for(let shift=0;shift<crescendoRobots.length;shift++){
  const robots=Array.from({length:6},(_,i)=>crescendoRobots[(i+shift)%crescendoRobots.length])
  for(const side of [0,1]){
   const claims=crescendoAuto(robots,side).flat().filter(c=>c.slot!==undefined).map(c=>c.action+c.slot)
   assert.equal(new Set(claims).size,claims.length)
  }
  const m=simulateCrescendo(project({robots}),false,true)
  for(const r of m.results){assert.ok(r.autoNotes>=10,'AUTO scored '+r.autoNotes);assert.equal(r.leave,6)}
 }
 const p=project();for(const r of p.robots)r.autoPath=[{action:'wait',seconds:15}]
 assert.deepEqual(simulateCrescendo(p,false,true).score,[0,0])
 p.robots[0].autoPath=[{action:'shoot'},{action:'spike',slot:1},{action:'shoot'}]
 assert.ok(simulateCrescendo(p,false,true).score[0]>=5)
 p.robots[0].autoPath=[{action:'move',x:12,y:4}]
 assert.throws(()=>checkCrescendo(p),/half/)
})
test('starting spots and routes keep clear of obstacles',()=>{
 for(const r of crescendoRobots)for(let i=0;i<6;i++){
  let from=crescendoStart(i)
  for(const o of crescendoSolids(r.height))assert.ok(Math.hypot(from.x-o.x,from.y-o.y)>=o.r+r.size/2-.02)
  for(const p of crescendoRoute(from,{x:8.27,y:4.1},r.size,r.height)){
   for(let k=0;k<=20;k++)for(const o of crescendoSolids(r.height))
    assert.ok(Math.hypot(from.x+(p.x-from.x)*k/20-o.x,from.y+(p.y-from.y)*k/20-o.y)>o.r+r.size/2-.06)
   from=p
  }
 }
})
test('invalid robots and policies are rejected',()=>{
 for(const change of [{interval:.5},{adviser:'default'},{interval:.5,adviser:[0,1,2]},{interval:.5,adviser:[.5,.5]},{version:1}]){
  assert.ok(!validCrescendoPolicy({...newCrescendoPolicy(),...change}))
 }
 for(const change of [{capacity:2},{preload:2},{speed:9},{role:'Relay'},{endgame:'Deep'},{crescendoTuning:[0,2,0]},{learnedCrescendoPolicy:{version:1,episodes:0,weights:[1]}},{autoPath:[{action:'spike',slot:4}]}]){
  const p=project();Object.assign(p.robots[2],change)
  assert.throws(()=>validate(p),undefined,JSON.stringify(change))
 }
 assert.throws(()=>validate(project({robots:crescendo.robots.slice(0,5)})))
})
test('policies obey action masks',()=>{
 const policy=newCrescendoPolicy(),features=Array(crescendoFeatures.length-1).fill(.5)
 assert.ok(validCrescendoPolicy(policy));assert.equal(policy.weights.length,crescendoPolicySize)
 assert.equal(crescendoChoice(policy,features,Array(12).fill(false)).action,-1)
 for(let a=0;a<12;a++){
  const mask=Array(12).fill(false);mask[a]=true
  assert.equal(crescendoChoice(policy,features,mask).action,a)
  assert.equal(crescendoChoice(policy,features,mask,-1,()=>.999).action,a)
 }
 // Decisions made in a match respect possession: a robot asked only to collect must still act legally when loaded.
 const p=project();p.robots.forEach(r=>r.learnedCrescendoPolicy=only('Collect source'))
 const m=simulateCrescendo(p)
 // The recorded frame may show the instant a NOTE is loaded, but never a second loading frame.
 m.frames.slice(1).forEach((f,k)=>f.bots.forEach((b,i)=>{if(b.action==='Loading')assert.ok(!m.frames[k].bots[i].load)}))
 assert.ok(m.results.every(r=>r.teleopNotes>0))
})
test('every activity can be chosen and has its own effect',()=>{
 const seen=new Set()
 for(const action of crescendoActions){
  const p=project({seed:5});p.robots.forEach(r=>{r.learnedCrescendoPolicy=only(action);r.trapChance=.9;r.trapTime=1.5})
  simulateCrescendo(p,false,false,{onDecision(i,{action}){seen.add(action)}})
 }
 assert.deepEqual([...seen].sort((a,b)=>a-b),crescendoActions.map((_,i)=>i))
 const run=(action,extra)=>{
  let passes=0,stolen=0,opponent=0
  for(let seed=1;seed<=6;seed++){
   const p=project({seed});p.robots.forEach(r=>r.learnedCrescendoPolicy=newCrescendoPolicy());p.robots[2].learnedCrescendoPolicy=only(action,extra)
   const [red,blue]=simulateCrescendo(p,false).results;passes+=red.passes;stolen+=red.stolen;opponent+=blue.teleopNotes
  }
  return {passes,stolen,opponent}
 }
 const shoot=run('Speaker'),guard=run('Defend source')
 assert.ok(run('Ferry').passes>shoot.passes+10)
 assert.ok(run('Steal notes').stolen>shoot.stolen)
 assert.ok(guard.opponent<shoot.opponent)
})
test('presets are valid, play every role, and survive the robot library',()=>{
 assert.ok(crescendoRobots.length>=6&&crescendoRobots.length<=10)
 assert.equal(new Set(crescendoRobots.map(r=>r.name)).size,crescendoRobots.length)
 for(const r of crescendoRobots){
  assert.ok(r.name.length<=36);assert.deepEqual(crescendoTraining.prepareRobot(r),r)
  const design=saveDesign([],{...r,learnedCrescendoPolicy:newCrescendoPolicy(),crescendoTuning:[1,0,0]},2024)[0]
  for(const key of crescendoHardware)assert.equal(design[key],r[key])
  assert.ok(validCrescendoPolicy(design.learnedCrescendoPolicy))
  const trained=assignDesign(crescendo.robots[0],design,2024).robot
  assert.deepEqual(trained.crescendoTuning,[1,0,0])
  // A plain preset must not inherit the previous robot's strategy.
  const plain=assignDesign(trained,presetOf(r,2024),2024).robot
  assert.deepEqual(plain,r)
 }
})
test('replay helpers follow the match clock and interpolate',()=>{
 assert.deepEqual([0,149,150,180,1330,1530].map(crescendoPhase),['Autonomous','Autonomous','Transition','Teleop','Endgame','Final'])
 assert.deepEqual([0,150,180,1530,1580].map(crescendoClock),[15,3,135,5,0])
 const {frames}=simulateCrescendo(project(),true,true),mid=crescendoReplay(frames,20,.5)
 assert.ok(Math.abs(mid.bots[0].x-(frames[20].bots[0].x+frames[21].bots[0].x)/2)<1e-9)
 assert.equal(crescendoReplay(frames,frames.length-1,.5),frames.at(-1))
})
test('a self-play generation trains learned and built-in strategies through the shared trainer',async()=>{
 const game=trainingGame(2024),state=createEvolution(game.presets().slice(0,2),game)
 enableHall(state)
 assert.equal(matchesPerGeneration(state),4*game.trials)
 const field=game.project.game,used=new Set()
 const play=job=>{
  for(const r of job.robots)used.add(r.learnedCrescendoPolicy?'learned':r.crescendoTuning?'tuned':'default')
  const result=playTrial(job,field)
  assert.ok(Number.isFinite(result.red)&&Number.isFinite(result.blue)&&result.actions.length===crescendoActions.length)
  return result
 }
 while(state.generation===0)await evaluateChallenger(state,play)
 assert.equal(state.matches,4*game.trials);assert.equal(generationProgress(state),0)
 assert.ok(used.has('learned')||used.has('default'))
 for(const {robot,policy,result} of state.entries){assert.ok(validCrescendoPolicy(policy));assert.equal(result.trials,game.trials);assert.deepEqual(game.prepareRobot(robot),robot)}
})
test('imitation keeps an early climb by a slow robot, and six learned robots fit in a request',async t=>{
 const slow=lineup([0,1,2,3,4,5]).map(r=>({...r,speed:1.2,acceleration:1,dockTime:30,trapTime:15,endgame:'Trap',trapChance:.5}))
 const copies=slow.map(r=>({...r,learnedCrescendoPolicy:crescendoTraining.imitate(r,'default',seededRandom(5))}))
 for(const seed of [1,2,3])assert.deepEqual(simulateCrescendo(project({robots:copies,seed}),false),simulateCrescendo(project({robots:slow,seed}),false))
 const autoPath=Array.from({length:24},()=>({action:'shoot',x:1.2345678901234567,y:5.2345678901234567}))
 const full=copies.map(r=>({...r,autoPath,learnedCrescendoPolicy:{...r.learnedCrescendoPolicy,weights:r.learnedCrescendoPolicy.weights.map(()=>-.12345678901234567)}}))
 const server=await startServer()
 t.after(server.close)
 const large=project({robots:full}),body=JSON.stringify({project:large})
 assert.ok(body.length>50000)
 const accepted=await server.post('/match',body)
 assert.equal(accepted.status,200,accepted.bytes.toString())
 assert.deepEqual(accepted.json(),JSON.parse(JSON.stringify(simulate(large))))
 // The server's limit is 256000 characters: exactly that is read, one more is refused.
 assert.equal((await server.post('/match',body.padEnd(256000))).status,200)
 const refused=await server.post('/match',body.padEnd(256001))
 assert.equal(refused.status,400)
 assert.equal(refused.json().error,'Project too large')
})
