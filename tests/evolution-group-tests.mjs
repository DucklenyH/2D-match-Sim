import test from 'node:test'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {mkdtemp,rm,writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {createTraining} from '../strategy-training.mjs'
import {createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial,stepEvolution} from '../evolution.js'
import {trainingGame} from '../training-games.js'

const robots=Array.from({length:6},(_,i)=>({name:'Robot '+i}))
async function fingerprint(version,legacy=false){
 const game=trainingGame(version)
 const state=createEvolution(robots,game)
 if(legacy){
  delete state.version
  delete state.trials
  delete state.generationStart
 }
 while(state.generation<2)await evaluateChallenger(state,({seed,slot,robots})=>({
  red:seed%19+Number(!!robots[slot][game.tuningKey]),
  blue:seed%13+Number(!!robots[slot][game.policyKey]),
  actions:game.actions.map((_,i)=>(seed+i)%7)
 }))
 return createHash('sha256').update(JSON.stringify(state)).digest('hex')
}

// Captured from the original single-robot trainer, before group challenges.
test('two generations preserve 2026, 2025 and legacy checkpoint bytes',async()=>{
 assert.equal(await fingerprint(2026),'19776cefdfab2bfa87a8bb8fc0c0a71dfb15b12a5b6d185d568a6b0db8d80a99')
 assert.equal(await fingerprint(2025),'7be04c47aa28b89dd608ac67a1deef31f0a18cc0fe8828b64d5043b7c07ac1f5')
 assert.equal(await fingerprint(2026,true),'ce8e290060aea48326b37bf3c27604cd142e4cfb8c8df1f8c4c0ff4f05c33343')
})

test('a saved 2024 run without groups keeps its v1 policies and original random stream',async()=>{
 const game=trainingGame(2024)
 const state=createEvolution(robots,{...game,groups:undefined,initialPolicy:random=>game.initialPolicy(random,1)})
 while(state.generation<5)await evaluateChallenger(state,({seed,slot,robots})=>({
  red:seed%19+Number(!!robots[slot][game.tuningKey]),
  blue:seed%13+Number(!!robots[slot][game.policyKey]),
  actions:game.actions.map((_,i)=>(seed+i)%7)
 }))
 assert.ok(state.entries.every(entry=>entry.policy.version===1))
 assert.equal(createHash('sha256').update(JSON.stringify(state)).digest('hex'),'ea65d39df49298da8d47550931b3a8ef0778bc652a61374f4d3b8e79d83b0989')
})

const restore=value=>JSON.parse(JSON.stringify(value))
const game=trainingGame(),field=game.project.game
const play=job=>playTrial(job,field)
const groups={perGeneration:1,trioShare:0,complementary:1}
const learned=robots.map(robot=>({...robot,learnedPolicy:game.initialPolicy(()=>.5)}))
const solo=6*36*2

// Learned robots start at zero. Both proposal paths offer the same default
// controller in generation one. A lone switch costs four points.
function toy(t,options={}){
 const original={...game}
 t.after(()=>{
  for(const key of Object.keys(game))if(!(key in original))delete game[key]
  Object.assign(game,original)
 })
 Object.assign(game,{
  groups:{...groups,...options},trials:36,confidence:1,
  groupProposal:members=>members.map(()=>({tuning:'default'})),
  simulate({robots,seed},record,auto,learning){
   robots.forEach((robot,i)=>learning.onDecision(i,{action:i}))
   const score=team=>{
    const changes=team.filter(robot=>!robot.learnedPolicy).length
    if(!changes)return 0
    return (changes===1?-4:12)+seed%3-1
   }
   return {score:[score(robots.slice(0,3)),score(robots.slice(3))]}
  }
 })
 return createEvolution(learned,game)
}

async function singles(state){
 for(const entry of state.entries)await evaluateChallenger(state,play)
}

test('only simultaneous changes can win, and audit separates their interaction',async t=>{
 const state=toy(t)
 const control=createEvolution(learned,{...game,groups:null})
 for(let i=0;i<4;i++)await singles(control)
 assert.equal(control.generation,4)
 assert.ok(control.entries.every(entry=>!entry.wins&&!entry.tuning))
 await singles(state)
 assert.ok(state.entries.every(entry=>!entry.wins&&!entry.tuning))
 const results=restore(state.entries.map(entry=>entry.result))
 assert.equal(state.matches,solo)
 assert.equal(matchesPerGeneration(state),solo+72)
 await evaluateChallenger(state,play)
 assert.equal(state.challenge.stage,'confirm')
 assert.ok(state.entries.every(entry=>!entry.wins))
 assert.equal(matchesPerGeneration(state),solo+144)
 await evaluateChallenger(state,play)
 assert.equal(state.challenge.stage,'audit')
 assert.equal(matchesPerGeneration(state),solo+288)
 const winners=state.entries.filter(entry=>entry.wins)
 assert.equal(winners.length,2)
 assert.ok(winners.every(entry=>entry.tuning==='default'&&entry.groupActions.reduce((a,b)=>a+b)===36))
 assert.deepEqual(state.entries.map(entry=>entry.result),results)
 await evaluateChallenger(state,play)
 assert.equal(state.generation,1)
 assert.equal(state.generationStart,solo+288)
 assert.equal(generationProgress(state),0)
 assert.equal(matchesPerGeneration(state),solo+72)
 const {audit,accepted}=state.groups.recent[0]
 assert.ok(accepted&&audit.group.mean>=11&&audit.parts.every(part=>part.mean<=-3))
 assert.ok(audit.interaction.mean>=19)
 // The two solo gains and group gain share the same noise.
 assert.ok(audit.group.se>0&&Math.abs(audit.group.se-audit.interaction.se)<1e-12)
 assert.deepEqual(state.groups.stats,{tested:1,screened:1,accepted:1,matches:288,
  byKind:{complementary:{tested:1,screened:1,accepted:1}},bySize:{2:{tested:1,screened:1,accepted:1}}})
})

function margin({slot},delta){
 return {red:slot<3?delta:-delta,blue:0,actions:[]}
}

test('failed screen or confirmation leaves both entries intact',async t=>{
 const state=toy(t)
 await singles(state)
 for(const screen of [false,true]){
  const run=restore(state)
  if(screen)await evaluateChallenger(run,play)
  let i=0
  await evaluateChallenger(run,job=>margin(job,i++%2===0?0:i%4?41:-39))
  assert.equal(run.generation,1)
  assert.deepEqual(run.entries,restore(state.entries))
  const [record]=run.groups.recent
  assert.equal(!!record.confirm,screen)
  assert.equal(record.accepted,false)
  assert.equal(record.audit,null)
  assert.equal(run.groups.stats.matches,screen?144:72)
 }
})

test('audit reports a passenger without changing acceptance',async t=>{
 const state=toy(t)
 await singles(state)
 await evaluateChallenger(state,play)
 await evaluateChallenger(state,play)
 const before=restore(state.entries)
 await evaluateChallenger(state,job=>{
  const [a,b]=job.slots.map(i=>!job.robots[i].learnedPolicy)
  return margin(job,15*a-3*b)
 })
 const {audit}=state.groups.lastAccepted
 assert.deepEqual(audit,{group:{mean:12,se:0},parts:[{mean:15,se:0},{mean:-3,se:0}],interaction:{mean:0,se:0}})
 assert.deepEqual(restore(state.entries),before)
})

test('paired contexts rotate every station, exclude members and use fresh stage seeds',async t=>{
 const state=toy(t)
 // Distinguish current robots, default controllers and archived opponents.
 enableHall(state,learned.map(robot=>({...robot,archived:true})))
 await singles(state)
 const seeds=new Set()
 let names
 for(const arms of [2,2,4]){
  const jobs=[]
  await evaluateChallenger(state,job=>{
   jobs.push(job)
   return play(job)
  })
  assert.equal(jobs.length,36*arms)
  const frequencies=[Array(6).fill(0),Array(6).fill(0)]
  for(let trial=0;trial<36;trial++){
   const batch=jobs.slice(trial*arms,(trial+1)*arms)
   const {seed,slot,slots,robots}=batch[0]
   assert.ok(seed>=0&&seed<=2147483647&&!seeds.has(seed))
   seeds.add(seed)
   assert.equal(new Set(robots.map(r=>r.name)).size,6)
   names??=slots.map(i=>robots[i].name)
   assert.deepEqual(slots.map(i=>robots[i].name),names)
   slots.forEach((s,i)=>{
    assert.equal(s<3,slot<3)
    frequencies[i][s]++
   })
   const rivals=slot<3?robots.slice(3):robots.slice(0,3)
   assert.ok(rivals.every(r=>trial%6<2?r.learnedPolicy&&!r.archived:trial%6===2?!r.learnedPolicy:r.archived))
   batch.forEach((job,arm)=>{
    assert.equal(job.seed,seed)
    assert.deepEqual(job.slots,slots)
    job.robots.forEach((robot,i)=>{
     const member=slots.indexOf(i)
     if(member<0)return assert.deepEqual(robot,robots[i])
     assert.equal(robot.name,names[member])
     assert.equal(!robot.learnedPolicy,arm===1||arm===2+member)
    })
   })
  }
  assert.ok(frequencies.every(counts=>counts.every(n=>n===6)))
 }
 assert.equal(seeds.size,108)
})

test('sequential, parallel and JSON resumes agree inside every trio stage',async t=>{
 const sequential=toy(t,{trioShare:1,complementary:0})
 const parallel=restore(sequential)
 await singles(parallel)
 for(let i=0;i<solo;i++)stepEvolution(sequential,field)
 assert.deepEqual(restore(sequential),restore(parallel))
 for(const length of [72,72,180]){
  await evaluateChallenger(parallel,play)
  for(let i=1;i<=length;i++){
   stepEvolution(sequential,field)
   assert.ok(generationProgress(sequential)<=matchesPerGeneration(sequential))
   if([1,7,35,length-1].includes(i)){
    const resumed=restore(sequential)
    await evaluateChallenger(resumed,play)
    assert.deepEqual(restore(resumed),restore(parallel))
   }
  }
  assert.deepEqual(restore(sequential),restore(parallel))
 }
 assert.equal(parallel.generation,1)
 assert.equal(parallel.groups.stats.bySize[3].accepted,1)
 assert.equal(parallel.groups.lastAccepted.kind,'random')
})

test('no-op and missing coordinated proposals fall back to independent changes',async t=>{
 const state=toy(t,{perGeneration:2})
 await singles(state)
 let calls=0
 game.groupProposal=members=>{
  calls++
  return members.map(({strategy})=>strategy)
 }
 for(let i=0;i<2;i++){
  await evaluateChallenger(state,job=>{
   const baseline=job.slots.every(slot=>job.robots[slot].learnedPolicy)
   assert.ok(baseline||job.slots.every(slot=>!job.robots[slot].learnedPolicy))
   return margin(job,0)
  })
  assert.equal(state.generation,i)
  assert.equal(state.groups.recent[i].kind,'random')
  game.groupProposal=()=>null
 }
 assert.ok(calls>0&&calls<20)
 assert.equal(state.matches,solo+144)
})

test('no groups for unsupported adapters, short rosters or saved runs without opt-in',async t=>{
 const old=createEvolution(robots)
 assert.ok(!('groups' in old))
 toy(t)
 assert.ok(!('groups' in createEvolution(robots.slice(0,5))))
 const resumed=restore(old)
 game.imitate=()=>assert.fail('Old runs must keep the original random stream')
 await singles(resumed)
 await singles(resumed)
 assert.equal(resumed.generation,2)
 assert.ok(!('groups' in resumed))
})

test('confirmation uses half a standard error and a negative audit is diagnostic',async t=>{
 const state=toy(t)
 await singles(state)
 function noisy(run){
  let i=0
  return evaluateChallenger(run,job=>margin(job,[0,17,0,-13][i++%4]))
 }
 const rejected=restore(state)
 await noisy(rejected)
 assert.equal(rejected.groups.stats.screened,0)
 await evaluateChallenger(state,play)
 await noisy(state)
 assert.equal(state.challenge.stage,'audit')
 await evaluateChallenger(state,job=>margin(job,job.slots.every(i=>!job.robots[i].learnedPolicy)?-8:0))
 assert.equal(state.groups.lastAccepted.audit.group.mean,-8)
 assert.equal(state.entries.filter(entry=>entry.wins).length,2)
})

test('learned proposals imitate current settings and upgrade only mismatched parents and donors',t=>{
 toy(t,{complementary:0})
 const state=createEvolution(robots)
 state.generation=1
 state.entries[0].tuning=[.3,.4,.5]
 const imitations=[]
 game.imitate=(robot,tuning,random)=>{
  imitations.push([robot.name,tuning])
  return {...game.initialPolicy(random),episodes:123}
 }
 let upgrades=0
 const upgrade=game.upgradePolicy
 game.upgradePolicy=policy=>{
  upgrades++
  return upgrade(policy)
 }
 stepEvolution(state,field)
 assert.deepEqual(imitations,[[robots[0].name,[.3,.4,.5]]])
 assert.equal(state.challenge.candidate.policy.episodes,123)
 assert.equal(upgrades,0)
 const old=createEvolution(learned)
 old.generation=1
 for(const entry of old.entries){
  entry.result={trials:36}
  entry.policy={version:1,weights:[0],episodes:0}
 }
 upgrades=0
 stepEvolution(old,field)
 assert.equal(upgrades,2)
 assert.ok(game.validPolicy(old.challenge.candidate.policy))
 state.matches=solo
 state.challenge=null
 stepEvolution(state,field)
 assert.equal(imitations.length,3)
 assert.ok(state.challenge.candidates.every(({policy})=>policy.episodes===123))
})

test('later groups see the same seeds and stations regardless of earlier stage lengths',async t=>{
 const short=toy(t,{perGeneration:2})
 await singles(short)
 const long=restore(short)
 await evaluateChallenger(short,job=>margin(job,0))
 await evaluateChallenger(long,play)
 await evaluateChallenger(long,job=>margin(job,0))
 assert.equal(long.matches-short.matches,72)
 const contexts=async state=>{
  const jobs=[]
  await evaluateChallenger(state,job=>{
   jobs.push(job)
   return margin(job,0)
  })
  return jobs
 }
 assert.deepEqual(await contexts(short),await contexts(long))
})

test('GET reports a variable schedule and retains the last success beyond the recent window',async t=>{
 const state=toy(t,{perGeneration:22})
 await singles(state)
 for(let i=0;i<3;i++)await evaluateChallenger(state,play)
 for(let i=0;i<20;i++)await evaluateChallenger(state,job=>margin(job,0))
 const root=await mkdtemp(join(tmpdir(),'group-test-'))
 t.after(()=>rm(root,{recursive:true,force:true}))
 await writeFile(join(root,'strategy-training.json'),JSON.stringify({id:'test',state}))
 const status=await createTraining(root)({method:'GET'})
 assert.ok(status.perGenerationIsMinimum)
 assert.equal(status.perGeneration,solo+22*72+216)
 assert.equal(status.progress,state.matches)
 assert.equal(status.groups.stats.tested,21)
 assert.equal(status.groups.recent.length,20)
 assert.ok(status.groups.recent.every(record=>!record.accepted))
 assert.deepEqual(status.groups.lastAccepted,state.groups.recent[0])
 assert.ok(!JSON.stringify(status.groups).includes('weights'))
})

test('group challenges follow the draft rule in new runs and old checkpoints replay unchanged',async t=>{
 toy(t)
 const legal=team=>team.filter(robot=>robot.third).length===1
 Object.assign(game,{simulate:undefined,groupProposal:undefined,trials:12,confidence:1,groups:{perGeneration:4,trioShare:.5,complementary:0},allianceAllowed:legal})
 const robots=Array.from({length:10},(_,i)=>({name:'Robot '+i,third:i>6}))
 const fake=({seed,slot,slots,robots})=>{
  const actions=game.actions.map((_,i)=>(seed+i)%7)
  return {red:seed%19+Number(!!robots[slot][game.tuningKey]),blue:seed%13+Number(!!robots[slot][game.policyKey]),
   actions:slots?slots.map(()=>actions):actions}
 }
 let illegal=0
 const watch=job=>{
  illegal+=Number(![0,3].every(start=>legal(job.robots.slice(start,start+3))))
  return fake(job)
 }
 const old=createEvolution(robots,game)
 delete old.groups.drafted
 while(old.generation<3)await evaluateChallenger(old,watch)
 // Captured before the rule applied to groups.
 assert.equal(createHash('sha256').update(JSON.stringify(old)).digest('hex'),'eaf8c34951477d285be596848d09cbe30a506675099839ebdfbf2779968a8289')
 assert.ok(illegal>0)
 illegal=0
 const state=createEvolution(robots,game)
 while(state.generation<10)await evaluateChallenger(state,watch)
 assert.equal(state.groups.stats.tested,40)
 assert.ok(state.groups.stats.bySize[2]&&state.groups.stats.bySize[3])
 assert.equal(illegal,0)
})
