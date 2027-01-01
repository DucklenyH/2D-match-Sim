import test from 'node:test'
import assert from 'node:assert/strict'
import {challengeHall,createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial,stepEvolution,strategyRobot} from '../evolution.js'
import {trainingGame} from '../training-games.js'
import {season} from '../season.js'
import {simulateSeason} from '../match2026.js'
import {newPolicy,validPolicy} from '../policy.js'
import {createTraining} from '../strategy-training.mjs'
import {Readable} from 'node:stream'
import {mkdtemp,rm} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {setTimeout as delay} from 'node:timers/promises'
import {studyProfiles} from '../robot-study-model.js'
import {saveDesign,assignDesign} from '../robots.js'

const restore=state=>JSON.parse(JSON.stringify(state))

test('Hall of Fame checks both colors, rejects narrow results and freezes champions',async()=>{
 const state=createEvolution(season.robots)
 enableHall(state)
 state.entries[0].tuning=[.4,.5,.6]
 async function contest(generation,wins,lossMargin=1){
  state.generation=generation
  let calls=0,previous
  await challengeHall(state,job=>{
   const {robots,slot,seed}=job
   assert.deepEqual(robots.slice(0,3).map(r=>r.name),robots.slice(3).map(r=>r.name))
   if(calls%2){
    assert.equal(previous.seed,seed)
    assert.deepEqual(previous.robots,[...robots.slice(3),...robots.slice(0,3)])
   }
   previous=job
   const delta=calls++<wins?1:-lossMargin
   return {red:slot===0?delta:0,blue:slot===3?delta:0}
  })
  assert.equal(calls,24)
 }
 await contest(10,14)
 assert.equal(state.hall.last.promoted,false)
 await contest(20,15,2)
 assert.equal(state.hall.last.promoted,false)
 await contest(30,15)
 assert.deepEqual(state.hall.promotions,[30])
 state.entries[0].tuning[0]=.8
 assert.equal(state.hall.members[1].robots[0].teleopTuning[0],.4)
 assert.equal(state.hall.members[0].robots[0].teleopTuning,undefined)
 const resumed=restore(state)
 await challengeHall(resumed,()=>assert.fail('Repeated a completed challenge'))
 assert.equal(resumed.hall.matches,72)
})

test('training draws archived opponents in both halves of a matched pair',async()=>{
 const state=createEvolution(season.robots)
 const founders=season.robots.map(robot=>({...robot,teleopTuning:[.1,.2,.3]}))
 enableHall(state,founders)
 let matches=0
 await evaluateChallenger(state,({robots,slot})=>{
  const rivals=slot<3?robots.slice(3):robots.slice(0,3)
  if(matches++>=6)assert.ok(rivals.every(r=>r.teleopTuning?.[0]===.1))
  return {red:0,blue:0,actions:[]}
 })
 assert.equal(matches,12)
})

test('parallel trials preserve sequential results when resuming halfway through a pair',async()=>{
 const state=createEvolution(season.robots)
 stepEvolution(state,season.game)
 const sequential=restore(state)
 for(let i=1;i<12;i++)stepEvolution(sequential,season.game)
 await evaluateChallenger(state,job=>playTrial(job,season.game))
 assert.deepEqual(state,sequential)
})

test('training survives a restart and exports a playable robot',async t=>{
 const root=await mkdtemp(join(tmpdir(),'strategy-test-'))
 let handle=createTraining(root)
 const read=()=>handle({method:'GET'})
 const post=body=>handle(Object.assign(Readable.from([JSON.stringify(body)]),
  {method:'POST',headers:{'content-type':'application/json'}}))
 t.after(async()=>{
  const {running,id}=await read()
  if(running)await post({action:'pause',id})
  await rm(root,{recursive:true,force:true})
 })
 const waitFor=async target=>{
  for(let attempt=0;attempt<600;attempt++){
   const status=await read()
   assert.equal(status.error,'')
   if(status.matches>=target)return
   await delay(50)
  }
  assert.fail('Training failed to advance')
 }
 const robots=Object.values(studyProfiles())
 robots.push({...robots[0],name:'Custom',storageLimit:4,preload:4})
 const {id}=await post({action:'start',id:null,robots})
 await assert.rejects(post({action:'start',id,robots}))
 await waitFor(1)
 const paused=await post({action:'pause',id})
 handle=createTraining(root)
 assert.deepEqual(await read(),paused)
 await post({action:'resume',id,until:1})
 await waitFor(72)
 const {entries,running,matches}=await read()
 assert.equal(running,false)
 assert.equal(matches,72)
 assert.equal(entries[0].result.trials,6)
 const [saved]=saveDesign([],entries[0].robot,2026)
 const {robot}=assignDesign(season.robots[0],saved,2026)
 assert.deepEqual(robot.teleopTuning,entries[0].robot.teleopTuning)
 assert.equal(entries[5].robot.capacity,4)
 assert.ok(simulateSeason({...season,robots:[robot,...season.robots.slice(1)]},false).score.every(Number.isFinite))
 const next=await post({action:'start',id,robots:[robots[0]]})
 await waitFor(12)
 await post({action:'pause',id:next.id})
 handle=createTraining(root)
 assert.ok((await read()).generations.includes(1))
 const snapshot=await post({action:'replay',id:next.id,generation:1})
 assert.equal(snapshot.robots[0].name,robots[0].name)
 await assert.rejects(post({action:'replay',id:next.id,generation:999}))
 await assert.rejects(post({action:'replay',id,generation:1}))
})

test('legacy paired trials replay with identical context after a JSON checkpoint',()=>{
 const state=createEvolution(season.robots)
 delete state.generationStart
 for(const entry of state.entries)delete entry.tuning
 assert.equal(matchesPerGeneration(state),36)
 assert.equal(state.last,null)
 const incumbent=structuredClone(state.entries[0].policy)
 const slots=[]
 let points=0,margin=0
 for(let trial=0;trial<3;trial++){
  stepEvolution(state,season.game)
  const {candidate,lineup,slot,seed}=state.challenge
  slots.push(slot)
  assert.equal(new Set(lineup).size,6)
  assert.equal(lineup[slot],0)
  assert.ok(validPolicy(candidate))
  assert.notDeepEqual(candidate.weights,incumbent.weights)
  const replay=policy=>{
   const robots=lineup.map((id,i)=>({...state.entries[id].robot,learnedPolicy:i===slot?policy:state.entries[id].policy}))
   const [red,blue]=simulateSeason({robots,game:season.game,seed},false).score
   return {name:season.robots[0].name,red,blue}
  }
  const before=replay(incumbent),after=replay(candidate)
  assert.deepEqual(state.last,before)
  const diff=({red,blue})=>slot<3?red-blue:blue-red
  points+=Math.sign(diff(after))-Math.sign(diff(before))
  margin+=diff(after)-diff(before)
  const resumed=restore(state)
  if(trial===2){
   // A two-win lead from the first two trials cannot be overturned in the last match.
   const leading=restore(state)
   leading.challenge.points=4
   stepEvolution(leading,season.game)
   assert.equal(leading.entries[0].wins,1)
   assert.deepEqual(leading.entries[0].policy.weights,candidate.weights)
  }
  stepEvolution(resumed,season.game)
  stepEvolution(state,season.game)
  assert.deepEqual(resumed,state)
  assert.deepEqual(state.last,after)
  assert.equal(state.matches,2*(trial+1))
  assert.equal(state.generation,0)
  const promoted=trial===2&&(points||margin)>0
  assert.equal(state.entries[0].wins,Number(promoted))
  assert.deepEqual(state.entries[0].policy.weights,promoted?candidate.weights:incumbent.weights)
 }
 assert.deepEqual(slots,[0,4,2])
 assert.equal(state.challenge,null)
})

test('small pools complete generations, retain tied champions and rotate colors',()=>{
 const source={...season.robots[0],learnedPolicy:newPolicy(),orders:[]}
 const state=createEvolution([source])
 assert.equal(matchesPerGeneration(state),12)
 for(let i=0;i<12;i++){
  stepEvolution(state,season.game)
  if(i%2===0)state.challenge.candidate={policy:structuredClone(state.entries[0].policy)}
  assert.equal(state.matches,i+1)
  assert.equal(state.generation,Number(i===11))
 }
 assert.equal(state.entries[0].wins,0)
 assert.equal(state.entries[0].policy.episodes,6)
 assert.equal(source.learnedPolicy.episodes,0)
 assert.deepEqual(source.orders,[])
 stepEvolution(state,season.game)
 assert.equal(state.challenge.slot,3)
 assert.equal(state.matches,13)
})

test('legacy generations switch schedules without skipping stations or promoting a single outlier',()=>{
 const state=createEvolution([season.robots[0]])
 delete state.generationStart
 delete state.entries[0].tuning
 state.matches=6
 state.generation=1
 for(let i=0;i<6;i++)stepEvolution(state,season.game)
 assert.equal(generationProgress(state),0)
 assert.equal(matchesPerGeneration(state),12)
 const slots=[]
 for(let i=0;i<11;i++){
  stepEvolution(state,season.game)
  if(i%2===0)slots.push(state.challenge.slot)
 }
 assert.deepEqual(slots.sort(),[0,1,2,3,4,5])
 assert.equal(state.challenge.candidate.tuning,'default')
 state.challenge.points=4
 state.challenge.margin=5000
 state.challenge.improved=1
 const consistent=restore(state)
 consistent.challenge.improved=4
 stepEvolution(state,season.game)
 stepEvolution(consistent,season.game)
 assert.equal(state.entries[0].result.promoted,false)
 assert.ok(validPolicy(strategyRobot(state.entries[0]).learnedPolicy))
 assert.equal(consistent.entries[0].result.promoted,true)
 assert.equal(strategyRobot(consistent.entries[0]).learnedPolicy,undefined)
})

test('confidence promotion accepts steady gains and rejects gains within match noise',async()=>{
 const game={...trainingGame(),trials:12,confidence:1}
 async function result(gain){
  const state=createEvolution([season.robots[0]],game)
  let trial=0
  await evaluateChallenger(state,({slot})=>{
   // evaluateChallenger asks for the current strategy, then its challenger.
   const margin=trial%2?gain((trial-1)/2):0
   trial++
   return {red:slot<3?margin:-margin,blue:0,actions:[]}
  })
  assert.equal(trial,24)
  return state.entries[0].result
 }
 // Improves in only half of its trials, but by far more than it loses.
 assert.equal((await result(i=>i%2?12:-2)).promoted,true)
 // Improves in most trials, but one bad match outweighs them.
 assert.equal((await result(i=>i?2:-60)).promoted,false)
 // A small average gain that is well inside the noise.
 assert.equal((await result(i=>i%2?41:-39)).promoted,false)
})

test('an alliance rule limits every trial and championship to drafted alliances',async()=>{
 const base=trainingGame(),rule=team=>team.filter(robot=>/^Third/.test(robot.name)).length===1
 const names=['Top 1','Top 2','Third 1','Top 3','Top 4','Third 2','Top 5','Top 6','Third 3','Third 4']
 base.allianceAllowed=rule
 try{
  const state=createEvolution(names.map(name=>({name})),base)
  enableHall(state)
  const seen=new Set()
  const play=({robots})=>{
   assert.ok(rule(robots.slice(0,3))&&rule(robots.slice(3)))
   robots.forEach(robot=>seen.add(robot.name))
   return {red:1,blue:0,actions:base.actions.map(()=>1)}
  }
  while(state.generation<10)await evaluateChallenger(state,play)
  await challengeHall(state,play)
  assert.equal(seen.size,10)
  assert.ok(state.hall.matches>0)
  base.allianceAllowed=()=>false
  await assert.rejects(async()=>evaluateChallenger(state,play),/cannot form alliances/)
 }finally{delete base.allianceAllowed}
})
