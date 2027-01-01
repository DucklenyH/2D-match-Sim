import test from 'node:test'
import assert from 'node:assert/strict'
import {mkdtemp,rm,writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {Readable} from 'node:stream'
import {createTraining} from '../strategy-training.mjs'
import {challengeHall,createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial,rosterRobots,stepEvolution} from '../evolution.js'
import {trainingGame} from '../training-games.js'
import {currentPlan} from '../alliance-plans.js'
import {installToy} from './alliance-plan-toy.mjs'

const game=trainingGame(),field=game.project.game,key='alliancePlan'
const restore=value=>JSON.parse(JSON.stringify(value))
// Workers receive a structured copy of each job.
const play=job=>playTrial(structuredClone(job),field)
const roster=Array.from({length:10},(_,i)=>({name:'Robot '+i,...(i>6?{third:true}:{})}))
const legal=team=>team.filter(robot=>robot.third).length===1

const original={...game}
function restoreGame(){
 for(const name of Object.keys(game))delete game[name]
 Object.assign(game,original)
}
function toy(t,options,changes){
 restoreGame()
 t.after(restoreGame)
 return installToy(game,options,changes)
}
const cooperates=plan=>plan.jobs.includes('feed')&&plan.jobs.includes('finish')

// Average margin over fresh seeds on both colours.
function strength(robots,rivals,pairs=600){
 let total=0
 for(let i=0;i<pairs;i++){
  const pick=[0,1,2].map(j=>(i+j*3)%10),seed=1e9+i*7
  const a=pick.map(id=>robots[id]),b=pick.map(id=>rivals[id])
  const one=playTrial({robots:[...a,...b],seed,slot:0},field),two=playTrial({robots:[...b,...a],seed,slot:0},field)
  total+=one.red-one.blue+two.blue-two.red
 }
 return total/pairs/2
}

test('a plan that needs two robots is found by plan training and missed by single changes at equal budgets',async t=>{
 const found=[]
 for(let salt=0;salt<2;salt++){
  toy(t,{salt})
  const state=createEvolution(roster,game)
  const founders=rosterRobots(state)
  while(state.generation<12)await evaluateChallenger(state,play)
  const control=createEvolution(roster,{...game,alliancePlans:undefined})
  assert.ok(!('plans' in control))
  while(control.matches<state.matches)await evaluateChallenger(control,play)
  const planned=strength(rosterRobots(state),founders),single=strength(rosterRobots(control),founders)
  found.push({planned,single,cooperates:cooperates(currentPlan(state.plans)),first:state.plans.accepted.find(({plan})=>cooperates(plan))?.generation})
  t.diagnostic('Run '+salt+' · '+state.matches+' matches · plans '+planned.toFixed(1)+' points, single changes '+single.toFixed(1)+' · found in generation '+found.at(-1).first)
 }
 assert.ok(found.every(run=>run.cooperates&&run.planned>18&&Math.abs(run.single)<5))
})

test('when no plan is better, few are accepted',async t=>{
 let tried=0,screened=0,accepted=0
 for(let salt=0;salt<2;salt++){
  toy(t,{salt,value:()=>0,perGeneration:500,trials:36})
  const state=createEvolution([{name:'One'}],game)
  while(!state.generation)await evaluateChallenger(state,play)
  assert.equal(state.plans.stats.tried,500)
  tried+=state.plans.stats.tried
  screened+=state.plans.stats.screened
  accepted+=state.plans.stats.accepted
 }
 t.diagnostic('False acceptances · '+accepted+' of '+tried+' ('+(100*accepted/tried).toFixed(2)+'%) · '+screened+' passed the first look')
 assert.ok(screened/tried>.1&&screened/tried<.22)
 assert.ok(accepted/tried<.025)
})

test('pairs keep robots, opponents, seeds and colours, stay legal and use fresh seeds in every stage',async t=>{
 toy(t,{perGeneration:12},{allianceAllowed:legal})
 const state=createEvolution(roster,game)
 enableHall(state,rosterRobots(state).map(robot=>({...robot,archived:true})))
 for(let i=0;i<roster.length;i++)await evaluateChallenger(state,play)
 const seeds=new Set(),stages=new Set(),seen=new Set(),mix={}
 while(!state.generation){
  const jobs=[]
  if(state.challenge)stages.add(state.challenge.stage)
  await evaluateChallenger(state,job=>{
   jobs.push(job)
   return play(job)
  })
  assert.ok([72,144].includes(jobs.length))
  for(let i=0;i<jobs.length;i+=2){
   const [a,b]=[jobs[i],jobs[i+1]],own=a.slot/3
   assert.equal(a.seed,b.seed)
   assert.equal(a.slot,b.slot)
   assert.ok(!seeds.has(a.seed)&&a.seed>=0&&a.seed<=2147483647)
   seeds.add(a.seed)
   const side=(job,n)=>job.robots.slice(n*3,n*3+3)
   assert.ok([0,1].every(n=>legal(side(a,n))))
   assert.equal(new Set(a.robots.map(robot=>robot.name)).size,6)
   assert.deepEqual(side(a,1-own),side(b,1-own))
   const strip=robots=>robots.map(({[key]:plan,...robot})=>robot)
   assert.deepEqual(strip(side(a,own)),strip(side(b,own)))
   assert.notDeepEqual(side(a,own)[0][key],side(b,own)[0][key])
   for(const job of [a,b])for(const n of [0,1])assert.equal(new Set(side(job,n).map(robot=>JSON.stringify(robot[key]))).size,1)
   side(a,own).forEach(robot=>seen.add(robot.name))
   const phase=i/2%6
   mix[phase]??=[0,0]
   mix[phase][own]++
   assert.equal(!!side(a,1-own)[0].archived,phase>=4)
  }
 }
 assert.ok(stages.has('confirm')&&stages.has('audit'))
 assert.equal(seen.size,10)
 assert.ok(Object.values(mix).every(([red,blue])=>red===blue))
})

test('sequential, parallel and resumed runs agree with groups, Hall of Fame and the draft rule',async t=>{
 const settings={perGeneration:5,trials:12}
 toy(t,settings,{trials:12,allianceAllowed:legal,groups:{perGeneration:2,trioShare:.5,complementary:0}})
 const sequential=createEvolution(roster,game)
 enableHall(sequential)
 const parallel=restore(sequential),resumed=restore(sequential)
 // Finish out of order, as workers do.
 const late=job=>new Promise(resolve=>setTimeout(()=>resolve(play(job)),job.seed%3))
 let audits=0
 while(parallel.generation<11){
  await evaluateChallenger(parallel,late)
  audits+=Number(parallel.challenge?.stage==='audit')
  if(!generationProgress(parallel))await challengeHall(parallel,late)
  while(sequential.matches<parallel.matches){
   const previous=sequential.matches
   const total=matchesPerGeneration(sequential)
   stepEvolution(sequential,field)
   assert.equal(sequential.matches,previous+1)
   assert.ok(generationProgress(sequential)<matchesPerGeneration(sequential)&&total<=matchesPerGeneration(sequential)||!generationProgress(sequential))
  }
  if(!generationProgress(sequential))await challengeHall(sequential,play)
  assert.deepEqual(restore(sequential),restore(parallel))
 }
 assert.ok(audits>0&&parallel.plans.stats.tried===55&&parallel.groups.stats.tested===22)
 assert.equal(parallel.hall.checks,1)
 // Stop and restart from JSON every 37 matches.
 let run=resumed,i=0
 while(run.generation<11){
  stepEvolution(run,field)
  if(!generationProgress(run))await challengeHall(run,play)
  if(++i%37===0)run=restore(run)
 }
 assert.deepEqual(restore(run),restore(parallel))
})

test('GET and replay report plans, and a run saved without plans stays without them',async t=>{
 toy(t)
 const root=await mkdtemp(join(tmpdir(),'plan-test-'))
 t.after(()=>rm(root,{recursive:true,force:true}))
 const state=createEvolution(roster,game)
 enableHall(state)
 while(state.generation<3)await evaluateChallenger(state,play)
 const file=join(root,'strategy-training.json'),read=()=>createTraining(root,game)({method:'GET'})
 await writeFile(file,JSON.stringify({id:'test',state}))
 const {plans,entries,perGeneration,perGenerationIsMinimum}=await read()
 assert.equal(plans.stats.tried,12)
 assert.equal(plans.stats.accepted+plans.stats.rejected,12)
 assert.equal(plans.current.description,game.alliancePlans.describe(currentPlan(state.plans)))
 assert.ok(perGenerationIsMinimum&&perGeneration===720+4*72)
 assert.ok(entries.every(({robot})=>JSON.stringify(robot[key])===JSON.stringify(currentPlan(state.plans))))
 const request=Object.assign(Readable.from([JSON.stringify({action:'replay',id:'test',generation:0})]),
  {method:'POST',headers:{'content-type':'application/json'}})
 assert.ok((await createTraining(root,game)(request)).robots.every(robot=>robot[key].jobs.length===3))
 const old=createEvolution(roster,{...game,alliancePlans:undefined})
 await evaluateChallenger(old,job=>{
  assert.ok(job.robots.every(robot=>!(key in robot)))
  return play(job)
 })
 await writeFile(file,JSON.stringify({id:'old',state:old}))
 const status=await read()
 assert.ok(!('plans' in status)&&status.entries.every(({robot})=>!(key in robot)))
})
