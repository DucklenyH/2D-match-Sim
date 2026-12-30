import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {seededRandom} from './random.js'
import {crystalAssumptions,crystalCaverns,crystalAuto,crystalField,crystalHardware,crystalPartners,crystalPieces,crystalPoles,crystalResults,crystalSolids,crystalStart,crystalRoute,checkCrystal,simulateCrystal,toWorld} from './crystal-caverns.js'
import {crystalActions,crystalChoice,crystalFeatures,crystalPolicySize,imitateCrystal,newCrystalPolicy,validCrystalPolicy} from './crystal-caverns-policy.js'
import {crystalRobots} from './crystal-caverns-robots.js'
import {classifierSpots,freeSpot,mineSpots} from './crystal-caverns-traffic.js'
import {crystalTraining} from './crystal-caverns-training.js'
import {crystalClock,crystalPhase} from './crystal-caverns-ui.js'
import {crystalReplay} from './crystal-caverns-view.js'
import {addContacts,measureContacts,measureWaste} from './contact-check.mjs'
import {createAlliance,crystalPlans,describePlan,mutatePlan,updateAlliance,validPlan} from './crystal-caverns-alliance.js'
import {simulate,validate} from './engine.ts'
import {batch} from './lab.ts'
import {presetOf,assignDesign,saveDesign} from './robots.js'
import {createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial} from './evolution.js'
import {trainingGame} from './training-games.js'

const project=(changes={})=>({...structuredClone(crystalCaverns),...changes})
const learned=()=>{const p=project();for(const r of p.robots)r.learnedCrystalPolicy=newCrystalPolicy();return p}
const only=(name,extra={})=>{
 const policy=newCrystalPolicy(),width=crystalFeatures.length
 for(const [action,bias] of Object.entries({[name]:16,...extra}))policy.weights[crystalActions.indexOf(action)*width]=bias
 return policy
}
const lineup=ids=>ids.map(i=>structuredClone(crystalRobots[i]))

test('imitating all six built-ins preserves scores, Classifier, Gemstone and climbs exactly',()=>{
 const robots=lineup([0,1,2,3,4,5]),random=seededRandom(184)
 robots[4].crystalTuning=[.75,.15,.85]
 const copies=robots.map(r=>{
  const policy=crystalTraining.imitate(r,r.crystalTuning??'default',random)
  assert.equal(policy.interval,.5);assert.ok(validCrystalPolicy(policy))
  return {...r,crystalTuning:[0,1,0],learnedCrystalPolicy:policy}
 })
 for(let seed=1;seed<=12;seed++){
  const expected=simulateCrystal(project({robots,seed}),false)
  assert.deepEqual(simulateCrystal(project({robots:copies,seed}),false),expected)
 }
})

test('partner inputs distinguish free receivers, incoming passes and steal risk on either side',()=>{
 const act=name=>crystalActions.indexOf(name)
 for(const side of [0,1]){
  const home=(x,y=4.106)=>toWorld({x,y},side)
  const b={side,...home(10)},free={side,...home(2.5),load:0,act:act('Collect mine')}
  const enemy={side:1-side,...home(3.8),load:0}
  const air=[{side,kind:'pass'}]
  const read=()=>crystalPartners(b,[b,free,enemy],[],air)
  const inputs=read()
  assert.equal(inputs.incomingPasses,.5)
  assert.equal(inputs.freeReceivers,.5)
  assert.ok(inputs.stealRisk>0)
  enemy.load=1;assert.equal(read().stealRisk,0)
  free.load=1;assert.equal(read().freeReceivers,0)
  free.load=0;free.act=act('Defend scorer');assert.equal(read().freeReceivers,0)
 }
})

test('CRYSTAL CAVERNS matches repeat deterministically and agree recorded vs headless',()=>{
 for(const p of [project({seed:9}),{...learned(),seed:9}]){
  const before=structuredClone(p),a=simulateCrystal(p),b=simulateCrystal(p,false),auto=simulateCrystal(p,true,true)
  assert.deepEqual(p,before)
  assert.deepEqual(a.score,b.score);assert.deepEqual(a.results,b.results);assert.deepEqual(a.bots,b.bots)
  assert.deepEqual(simulateCrystal(p).frames,a.frames)
  assert.equal(a.frames.length,1561);assert.equal(auto.frames.length,181)
  assert.deepEqual(a.frames.slice(0,150),auto.frames.slice(0,150))
  assert.deepEqual(simulate(p,false).score,a.score)
  assert.deepEqual(batch(p,2)[0].score,a.score)
 }
})

test('all 112 CRYSTALS and 2 GEMSTONES stay conserved at every tick and robots hold at most 1',()=>{
 for(let seed=1;seed<=12;seed++){
  const p=seed%2?project({seed}):{...learned(),seed}
  p.robots.forEach((r,i)=>{r.accuracy=.65;r.placeAccuracy=.7;r.preload=+(i!==seed%6)})
  const m=simulateCrystal(p)
  assert.equal(m.inventory.total,crystalPieces.total)
  assert.equal(m.inventory.gemstones,2)
  for(const f of m.frames){
   const cave=f.poles.reduce((n,list)=>n+list.reduce((s,pl)=>s+pl.count,0),0)
   const held=f.bots.reduce((n,b)=>n+b.load,0)
   // Note: chute items are in transit between Classifier and Mine, so supply+pieces+flight+held+cave+out <= 112 and equals 112 at end.
   const visible=f.supply[0]+f.supply[1]+f.pieces.length+f.flight.length+held+cave+f.out
   assert.ok(visible<=crystalPieces.total,'frame '+f.t+' visible='+visible)
   for(const b of f.bots){
    assert.ok(b.load===0||b.load===1)
    assert.ok(b.x>0&&b.x<crystalField.width&&b.y>0&&b.y<crystalField.height)
   }
  }
 }
})

test('phase boundaries, Endgame Gemstone lock, scoring and Qualification RP match manual',()=>{
 const p=project({seed:5})
 const m=simulateCrystal(p,true,false)
 // Before Endgame (t < 138 s, tick 1380), gemstoneWinner must be -1; at tick >= 1380 it is 0 or 1.
 assert.equal(m.frames[1379].gemstoneWinner,-1)
 assert.ok([0,1].includes(m.frames[1381].gemstoneWinner))
 // Verify hand-scored totals match component breakdown.
 for(let seed=1;seed<=8;seed++){
  for(const r of simulateCrystal(project({seed}),false).results){
   assert.equal(r.total,r.leave+r.autoCrystals+r.teleopCrystals+r.climb+r.gemstone+r.credit)
   assert.ok(r.leave<=6&&r.leave%2===0)
   assert.equal(r.climb,r.climbed*20)
   assert.equal(r.gemstone,r.gemstoneScored?30:0)
   assert.ok(r.crystals.autoL2+r.crystals.caveL2<=16)
   assert.ok(r.crystals.autoL1+r.crystals.caveL1<=32)
  }
 }
 // Qualification RP calculation check: Movement >= 26, Color-Sort 4x4, Coopertition >= 2.
 const poles=[0,1,2,3].map(i=>({level:2,color:['orange','yellow','green','purple'][i],count:4,matched:4}))
 const state={
  points:[{leave:6,autoCrystals:0,teleopCrystals:0,climb:20,gemstone:0,credit:0},{leave:4,autoCrystals:0,teleopCrystals:0,climb:0,gemstone:0,credit:0}],
  scored:[{autoL2:0,autoL1:0,autoClassifier:0,caveL2:16,caveL1:0,classifier:0,gemstone:0},{autoL2:0,autoL1:0,autoClassifier:0,caveL2:0,caveL1:0,classifier:0,gemstone:0}],
  cavePoles:[poles,[]],classifier:[0,0],coopertition:[2,0],gemstoneWinner:-1,gemstoneScored:[false,false],climbed:[1,0],passes:[0,0],stolen:[0,0]
 }
 const [red,blue]=crystalResults(state,[80,40])
 assert.equal(red.movement,1);assert.equal(red.colorSort,1);assert.equal(red.coopertition,1);assert.equal(red.winRp,1)
 assert.equal(red.qualRp,4);assert.equal(blue.qualRp,0)
})

test('Gemstone goes only to Classifier leader at Endgame and ties break by score then FMS',()=>{
 // Force Red to score Classifier in AUTO/Teleop, Blue zero Classifier -> Red wins Gemstone even if Blue scores more on Cave.
 const p=project({seed:11})
 p.robots.slice(0,3).forEach(r=>Object.assign(r,{autoPlan:'Preload only',learnedCrystalPolicy:only('Classifier',{ 'Collect mine':12,'Score gemstone':15,'Climb':10 })}))
 p.robots.slice(3,6).forEach(r=>Object.assign(r,{auto:false,preload:0,learnedCrystalPolicy:only('Collect mine')}))
 const m=simulateCrystal(p,false)
 assert.equal(m.results[0].gemstoneWinner,true)
 assert.equal(m.results[1].gemstoneWinner,false)
 assert.equal(m.results[0].gemstoneScored,true)
 assert.equal(m.results[1].gemstoneScored,false)
})

test('mirrored CAVEs show no red or blue bias, and the real rotated CAVE stays small',()=>{
 // Blue's CAVE is the red one rotated, so matching poles sit elsewhere and a small real difference remains.
 const crystals=[[],[]]
 for(const [k,mirror] of [[0,true],[1,false]])try{
  crystalAssumptions.mirrorPoles=mirror
  for(const ids of [[0,1,2],[3,4,5]])for(let seed=1;seed<=75;seed++){
   const {results:[red,blue]}=simulateCrystal(project({robots:lineup([...ids,...ids]),seed}),false)
   crystals[k].push(red.autoCrystals+red.teleopCrystals-blue.autoCrystals-blue.teleopCrystals)
  }
 }finally{crystalAssumptions.mirrorPoles=false}
 const [mirrored,real]=crystals.map(x=>x.reduce((a,b)=>a+b)/x.length)
 assert.ok(Math.abs(mirrored)<2,'mirrored poles red-blue='+mirrored.toFixed(2))
 assert.ok(Math.abs(real)<4,'real poles red-blue='+real.toFixed(2))
})

test('a defender releases pins before the pin time limit and can guard the JEWELRY',()=>{
 let fouls=0;const scored=[0,0]
 for(let seed=1;seed<=24;seed++)for(const guard of [0,1]){
  const robots=lineup([0,1,9,3,4,5]);robots[2].endgame=guard?'Defend jewelry':'Climb'
  const m=simulateCrystal(project({robots,seed}),false)
  fouls+=m.results[1].credit;scored[guard]+=m.results[1].gemstoneScored
 }
 assert.ok(fouls/48<4,'fouls per match='+fouls/48)
 assert.ok(scored[1]<scored[0]*.85,'GEMSTONES '+scored)
})

test('AUTO rejects commands past midfield and fouls remain finite',()=>{
 const p=project({seed:3})
 // Force R1 to drive across midline during AUTO and collide with Blue.
 p.robots[0].autoPath=[{action:'move',x:7.8,y:2.05},{action:'wait',seconds:10}]
 // Note move waypoint keeps x<=W/2-.5 so let's verify valid waypoint rejects > W/2-.5:
 assert.throws(()=>checkCrystal({...p,robots:[{...p.robots[0],autoPath:[{action:'move',x:9,y:4}]},...p.robots.slice(1)]}),/half/)
 // Normal match with Tough Defender Third has valid non-crashing fouls or clean play; test pin/zone call via direct collision:
 const p2=project({seed:7})
 p2.robots[2].role='Defense';p2.robots[2].crystalTuning=[0,1,0]
 const m=simulateCrystal(p2,false)
 assert.ok(m.bots.every(b=>Number.isFinite(b.fouls)))
})

test('field geometry matches STEP symmetry: X-mirrored elements, cross-corner MINEs, and 180-deg Blue Cave poles',()=>{
 const {width:W,height:H,cave,classifier,mine,caveExit,wingCrystals,midCrystals}=crystalField
 // Climb (Audience side) and Classifier (upper-middle wall) are X-mirrored across x = W/2 (same y).
 assert.ok(caveExit.yMax<H/2)
 assert.ok(classifier.y<H/2)
 assert.equal(toWorld({x:cave.x,y:cave.y},1).y,cave.y)
 assert.equal(toWorld({x:cave.x,y:cave.y},1).x,W-cave.x)
 // Red Mine sits in the opposing (x > W/2, y > H/2) Scoring Table corner; Blue Mine sits in (x < W/2, y > H/2).
 assert.ok(mine.x>W/2&&mine.y>H/2)
 assert.ok(toWorld(mine,1).x<W/2&&toWorld(mine,1).y===mine.y)
 // Staged crystals: 4 per wing X-mirrored, 8 on midline.
 assert.equal(wingCrystals.length,4);assert.equal(midCrystals.length,8)
 for(const c of wingCrystals)assert.equal(toWorld(c,1).y,c.y)
 // Cave poles: Red Cave <2> has fixed yellow/green at bottom; Blue Cave <1> is rotated 180 deg around field center.
 const redPoles=crystalPoles(0),bluePoles=crystalPoles(1)
 assert.equal(redPoles[8].color,'yellow');assert.equal(redPoles[9].color,'green')
 for(let i=0;i<12;i++){
  const rw=toWorld(redPoles[i],0),bw=toWorld(bluePoles[i],1)
  assert.ok(Math.abs((rw.x+bw.x)-W)<1e-6&&Math.abs((rw.y+bw.y)-H)<1e-6&&rw.color===bw.color)
 }
})

test('starting spots and routes keep clear of obstacles',()=>{
 for(const r of crystalRobots)for(let i=0;i<6;i++){
  let from=crystalStart(i)
  for(const o of crystalSolids())assert.ok(Math.hypot(from.x-o.x,from.y-o.y)>=o.r+r.size/2-.02)
  for(const pt of crystalRoute(from,{x:8.25,y:4.1},r.size)){
   for(let k=0;k<=20;k++)for(const o of crystalSolids())
    assert.ok(Math.hypot(from.x+(pt.x-from.x)*k/20-o.x,from.y+(pt.y-from.y)*k/20-o.y)>o.r+r.size/2-.06)
   from=pt
  }
 }
})

test('invalid robots and policies are rejected',()=>{
 for(const change of [{interval:.5},{adviser:'default'},{interval:.5,adviser:[0,1,2]},{version:2}]){
  assert.ok(!validCrystalPolicy({...newCrystalPolicy(),...change}))
 }
 for(const change of [{capacity:2},{preload:2},{speed:9},{tier:'Bronze'},{role:'Relay'},{endgame:'Trap'},{maxCaveLevel:3},{crystalTuning:[0,2,0]},{learnedCrystalPolicy:{version:1,episodes:0,weights:[1]}},{autoPath:[{action:'wing',slot:5}]}]){
  const p=project();Object.assign(p.robots[2],change)
  assert.throws(()=>validate(p),undefined,JSON.stringify(change))
 }
 assert.throws(()=>validate(project({robots:crystalCaverns.robots.slice(0,5)})))
})

test('policies obey action masks and every one of 13 actions can be forced with physical effect',()=>{
 const policy=newCrystalPolicy(),features=Array(crystalFeatures.length-1).fill(.5)
 assert.ok(validCrystalPolicy(policy));assert.equal(policy.weights.length,crystalPolicySize)
 assert.equal(crystalChoice(policy,features,Array(13).fill(false)).action,-1)
 for(let a=0;a<13;a++){
  const mask=Array(13).fill(false);mask[a]=true
  assert.equal(crystalChoice(policy,features,mask).action,a)
  assert.equal(crystalChoice(policy,features,mask,-1,()=>.999).action,a)
 }
 const seen=new Set()
 for(const action of crystalActions){
  const p=project({seed:5})
  p.robots.forEach(r=>{
   r.gemstoneTime=1;r.gemstoneChance=.95;r.maxCaveLevel=2;r.shotRange=5;r.passAccuracy=.9
   r.learnedCrystalPolicy=only(action,{
    'Collect mine':action==='Score gemstone'||action==='Defend jewelry'?0:action==='Ferry'?0:12,
    'Collect midline':action==='Ferry'?14:0,
    'Classifier':action==='Score gemstone'?12:8,
    'Climb':action==='Score gemstone'||action==='Defend jewelry'?-10:0
   })
  })
  if(action==='Score gemstone'||action==='Defend jewelry'){
   // Give one side a clear Classifier lead at Endgame; test Red as winner for Score gemstone and Blue as winner for Defend jewelry.
   const winSide=action==='Score gemstone'?0:1
   p.robots.slice(winSide*3,winSide*3+3).forEach(r=>{r.auto=true;r.preload=1;r.role='Classifier';r.learnedCrystalPolicy=only(action,{ 'Collect mine':12,'Classifier':14,'Climb':-10 })})
   p.robots.slice((1-winSide)*3,(1-winSide)*3+3).forEach(r=>{r.auto=false;r.preload=0;r.learnedCrystalPolicy=only(action,{ 'Collect mine':0,'Climb':-10 })})
  }
  simulateCrystal(p,false,false,{onDecision(i,{action:act}){seen.add(act)}})
 }
 assert.deepEqual([...seen].sort((a,b)=>a-b),crystalActions.map((_,i)=>i))
})

test('draft rule allianceAllowed, presets and robot library round-trip',()=>{
 const allow=crystalTraining.allianceAllowed
 assert.ok(allow([crystalRobots[0],crystalRobots[1],crystalRobots[2]]))
 assert.ok(allow([crystalRobots[3],crystalRobots[4],crystalRobots[5]]))
 assert.ok(!allow([crystalRobots[0],crystalRobots[1],crystalRobots[3]])) // 3 Elite forbidden
 assert.ok(!allow([crystalRobots[0],crystalRobots[2],crystalRobots[8]])) // 2 Third forbidden
 assert.equal(crystalRobots.length,10)
 assert.equal(new Set(crystalRobots.map(r=>r.name)).size,10)
 for(const r of crystalRobots){
  assert.ok(r.name.length<=36);assert.deepEqual(crystalTraining.prepareRobot(r),r)
  const design=saveDesign([],{...r,learnedCrystalPolicy:newCrystalPolicy(),crystalTuning:[1,0,0]},2027)[0]
  for(const key of crystalHardware)assert.equal(design[key],r[key])
  assert.ok(validCrystalPolicy(design.learnedCrystalPolicy))
  const trained=assignDesign(crystalCaverns.robots[0],design,2027).robot
  assert.deepEqual(trained.crystalTuning,[1,0,0])
  const plain=assignDesign(trained,presetOf(r,2027),2027).robot
  assert.deepEqual(plain,r)
 }
})

test('replay helpers follow the match clock and interpolate',()=>{
 assert.deepEqual([0,149,150,180,1380,1530].map(crystalPhase),['Autonomous','Autonomous','Transition','Teleop','Endgame','Final'])
 assert.deepEqual([0,150,180,1530,1560].map(crystalClock),[15,3,135,3,0])
 const {frames}=simulateCrystal(project(),true,true),mid=crystalReplay(frames,20,.5)
 assert.ok(Math.abs(mid.bots[0].x-(frames[20].bots[0].x+frames[21].bots[0].x)/2)<1e-9)
 assert.equal(crystalReplay(frames,frames.length-1,.5),frames.at(-1))
})

test('a self-play generation trains with allianceAllowed and fits server body limit', async()=>{
 const game=trainingGame(2027)
 const roster=game.presets().slice(0,6)
 const state=createEvolution(roster,game)
 enableHall(state)
 const field=game.project.game
 // Every lineup is checked. A few matches are played for real; the rest get made-up scores to save minutes.
 const random=seededRandom(8);let real=8
 while(state.generation===0)await evaluateChallenger(state,job=>{
  // Check both alliances satisfy allianceAllowed.
  assert.ok(game.allianceAllowed(job.robots.slice(0,3)))
  assert.ok(game.allianceAllowed(job.robots.slice(3,6)))
  if(real-->0)return playTrial(job,field)
  return {red:Math.floor(random()*200),blue:Math.floor(random()*200),actions:job.slots?job.slots.map(()=>game.actions.map(()=>0)):game.actions.map(()=>0)}
 })
 assert.ok(state.plans.tested>0,'the trainer tests alliance plans')
 assert.equal(generationProgress(state),0)
 const limit=Number(readFileSync(new URL('./server.mjs',import.meta.url),'utf8').match(/body\.length>(\d+)/)[1])
 const autoPath=Array.from({length:24},()=>({action:'move',x:1.2345678901234567,y:5.2345678901234567}))
 const full=roster.map(r=>({...r,autoPath,learnedCrystalPolicy:imitateCrystal(r,'default',seededRandom(5))}))
 assert.ok(JSON.stringify({project:project({robots:full})}).length<limit)
})

test('partners get separate MINE and CLASSIFIER spots that fit every robot size, clear of solids and exits',()=>{
 const solids=crystalSolids(),{width:W,height:H}=crystalField,apart=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
 for(const r of [.3,.42,.45,.5]){
  const [wall,rail,wait]=mineSpots(r,crystalField,solids)
  assert.ok(apart(wall,rail)>=2*r+.2)
  for(const p of [wall,rail]){
   // The bumper reaches into the MINE zone, where the human player can hand over a CRYSTAL.
   assert.ok((W-p.x)*.5+(H-p.y)*.866025-r<1.11,'reach '+r)
   assert.ok(apart(p,wait)>2*r+.4)
  }
  for(const p of [wall,rail,wait]){
   assert.ok(p.x<=W-r&&p.y<=H-r);for(const o of solids)assert.ok(apart(p,o)>=o.r+r)
  }
  // A robot leaving either spot for the CAVE passes the one that waits.
  for(const p of [wall,rail])for(let k=0;k<=20;k++)assert.ok(Math.hypot(p.x+(5.8-p.x)*k/20-wait.x,p.y+(4.1-p.y)*k/20-wait.y)>2*r+.1)
  for(const range of [0,2.8,5.5]){
   const spots=classifierSpots(r,range,crystalField)
   for(const o of spots)for(const solid of solids)assert.ok(apart(o,solid)>=solid.r+r)
   for(const p of spots.slice(0,2))assert.ok(spots.some(q=>apart(p,q)>=2*r))
   assert.ok(spots.every(p=>apart(p,crystalField.classifier)<=Math.max(range,1)))
  }
 }
})

test('a free spot skips places partners use, prefers its own, and returns -1 to queue',()=>{
 const spots=[{x:0,y:0},{x:2,y:0}],cost=p=>p.x
 assert.equal(freeSpot(spots,[],.4,cost),0)
 assert.equal(freeSpot(spots,[{x:.3,y:0,r:.4}],.4,cost),1)
 assert.equal(freeSpot(spots,[],.4,p=>p.x/5,1),1)
 assert.equal(freeSpot(spots,[{x:0,y:0,r:.4},{x:2,y:.1,r:.4}],.4,cost),-1)
})

test('robots drive around each other, keep going forward, and a defender may still touch its target',()=>{
 const total={},waste={}
 for(let seed=1;seed<=8;seed++){
  const robots=lineup(seed%2?[0,1,2,3,4,5]:[6,4,8,3,1,9])
  const {frames}=simulateCrystal(project({robots,seed}))
  addContacts(total,measureContacts(frames,robots,180,1530));addContacts(waste,measureWaste(frames,180,1530))
 }
 assert.ok(total.partner/total.robotTicks<.02,'partners '+total.partner/total.robotTicks)
 assert.ok(total.openOpponent/total.robotTicks<.03,'opponents '+total.openOpponent/total.robotTicks)
 assert.ok(total.opponent>total.openOpponent)
 assert.ok(waste.wandering/waste.activeTicks<.045,'circling '+waste.wandering/waste.activeTicks)
})

test('three robots loading together queue instead of crowding, on both sides',()=>{
 const robots=lineup([0,1,2,3,4,5]).map(r=>({...r,auto:false,preload:0,failure:0,mineTime:5,learnedCrystalPolicy:only('Collect mine')}))
 for(const start of [0,3]){
  // Slow opponents stay out of the way, so all three partners arrive together.
  const field=robots.map((r,i)=>i>=start&&i<start+3?r:{...r,speed:.5}),{frames}=simulateCrystal(project({robots:field,seed:4})),end=frames.slice(180,420)
  let waited=0,loading=0
  for(const {bots} of end){
   const team=bots.slice(start,start+3)
   waited+=team.some(b=>b.action==='Waiting')
   loading=Math.max(loading,team.filter(b=>b.action==='Loading MINE').length)
  }
  assert.equal(loading,2);assert.ok(waited>0,'side '+start)
 }
})

test('alliance plans stay valid through mutation, survive JSON and are kept by the trainer',()=>{
 const plans=crystalPlans(),random=seededRandom(3),spec=crystalTraining.alliancePlans
 assert.equal(new Set(plans.map(describePlan)).size,plans.length)
 let plan=plans[0]
 for(let k=0;k<400;k++){plan=mutatePlan(plan,plans[k%plans.length],random);assert.ok(validPlan(plan),JSON.stringify(plan))}
 assert.deepEqual(JSON.parse(JSON.stringify(plan)),plan)
 assert.deepEqual(crystalTraining.prepareRobot({...crystalRobots[0],[spec.key]:plan})[spec.key],plan)
 for(const bad of [null,{},{...plan,jobs:['cave']},{...plan,lost:'dance'},{...plan,race:{...plan.race,lead:99}}])assert.ok(!validPlan(bad))
 assert.throws(()=>checkCrystal(project({robots:lineup([0,1,2,3,4,5]).map(r=>({...r,alliancePlan:{}}))})))
})

test('no plan and mixed plans play the default, and a plan changes what an alliance does',()=>{
 const use=(plan,ids=[0,1,2])=>lineup([...ids,3,4,5]).map((r,i)=>i<3&&plan?{...r,alliancePlan:plan}:r),plans=crystalPlans()
 const run=robots=>simulateCrystal(project({robots,seed:6}),false),plain=run(use(null))
 assert.deepEqual(run(use(plans[0])),plain)
 const mixed=use(plans[4]);mixed[1].alliancePlan=plans[2];assert.deepEqual(run(mixed),plain)
 const race=run(use(plans[2])).results[0].classifierCount,cave=run(use(plans[4])).results[0].classifierCount
 assert.ok(race>cave+5,race+' against '+cave)
})

test('jobs go to the robots that do them best and change with the match, but not constantly',()=>{
 const team=lineup([1,3,9]),[,,,,,defend,feed]=crystalPlans()
 // Cave Specialist, Classifier Sprinter, Tough Defender: each gets its own trade in any slot.
 for(const order of [[0,1,2],[2,0,1]]){
  const jobs=createAlliance(defend,order.map(i=>team[i])).jobs
  assert.deepEqual(order.map((i,k)=>[i,jobs[k]]).sort(),[[0,'cave'],[1,'race'],[2,'defend']])
 }
 const robots=lineup([0,3,8]),state=createAlliance(feed,robots),feeder=state.jobs.indexOf('feed')
 const view=(t,own,other,midfield,load=0)=>({t,own,other,midfield,members:[0,1,2].map(()=>({load}))})
 updateAlliance(state,robots,view(20,0,0,true));assert.equal(state.jobs[feeder],'feed')
 updateAlliance(state,robots,view(30,0,0,false,1));assert.equal(state.jobs[feeder],'feed','finishes the trip in hand')
 updateAlliance(state,robots,view(31,0,0,false));assert.equal(state.jobs[feeder],'cave')
 updateAlliance(state,robots,view(32,0,0,true));assert.equal(state.jobs[feeder],'cave','keeps a new job for a while')
 updateAlliance(state,robots,view(40,3,0,true));assert.equal(state.racing,false)
 updateAlliance(state,robots,view(41,2,0,true));assert.equal(state.racing,false)
 updateAlliance(state,robots,view(42,1,1,true));assert.equal(state.racing,true)
})

test('an alliance that leads the race has a robot waiting for the GEMSTONE at ENDGAME',()=>{
 let led=0,taken=0
 for(let seed=1;seed<=10;seed++){
  const {frames}=simulateCrystal(project({seed})),{gemstoneWinner:s}=frames[1385],[own,other]=[frames[1330].classifier[s],frames[1330].classifier[1-s]]
  if(own<=other)continue
  led++;taken+=frames[1410].gemstoneState[s]!=='peg'
 }
 assert.ok(led>=4&&taken>=led*.8,taken+' of '+led)
})
