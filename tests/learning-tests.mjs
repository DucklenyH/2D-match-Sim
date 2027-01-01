import test from 'node:test'
import assert from 'node:assert/strict'
import {newPolicy,policyChoice,reinforce,policyFeatures,validPolicy} from '../policy.js'
import {season,checkSeason} from '../season.js'
import {simulateSeason} from '../match2026.js'
import {saveDesign,assignDesign} from '../robots.js'
import {trainPolicies,seededRandom} from '../learn.js'

test('terminal wins increase chosen action probability and losses reduce it',()=>{
 const policy=newPolicy(),features=policyFeatures.map((_,i)=>i===0?1:0),allowed=[true,true,true,true]
 const choice=policyChoice(policy,features,allowed,()=>.3),before=choice.probs[choice.action]
 reinforce(policy,[{features,...choice}],1)
 assert.ok(policyChoice(policy,features,allowed).probs[choice.action]>before)
 const loser=newPolicy()
 reinforce(loser,[{features,...choice}],-1)
 assert.ok(policyChoice(loser,features,allowed).probs[choice.action]<before)
 assert.ok(validPolicy(policy))
})
test('policy feasibility masks and seeded exploration are reproducible',()=>{
 const p=newPolicy(),features=policyFeatures.map(()=>1)
 const a=seededRandom(42),b=seededRandom(42)
 for(let i=0;i<100;i++){
  const first=policyChoice(p,features,[true,false,true,false],a)
  assert.ok([0,2].includes(first.action))
  assert.deepEqual(first,policyChoice(p,features,[true,false,true,false],b))
 }
})
test('learned policies survive robot saves and cannot leak into a hardware replacement',()=>{
 const r={...season.robots[0],learnedPolicy:newPolicy()}
 const saved=saveDesign([],r,2026)[0],assigned=assignDesign(season.robots[1],saved,2026).robot
 assert.deepEqual(assigned.learnedPolicy,r.learnedPolicy)
 assigned.learnedPolicy.weights[0]=2
 assert.equal(r.learnedPolicy.weights[0],0)
 assert.equal(assignDesign(assigned,season.robots[0],2026).robot.learnedPolicy,undefined)
 const p=structuredClone(season);p.robots[0]=r;checkSeason(p)
 r.learnedPolicy.weights[0]=NaN
 assert.throws(()=>checkSeason(p),/learned policy/)
})
test('learned TELEOP actions override the legacy role while AUTO stays programmed',()=>{
 const p=structuredClone(season),model=newPolicy()
 model.weights[policyFeatures.length]=5 // Shoot preference, supplied as a test fixture only.
 p.robots[0]={...p.robots[0],role:'Defense',failure:0,learnedPolicy:model}
 const original=simulateSeason(season,true,true),m=simulateSeason(p)
 assert.equal(m.frames[100].bots[0].x,original.frames[100].bots[0].x)
 assert.ok(m.frames.slice(231,330).some(f=>f.bots[0].intent==='Learned · Shoot'&&f.bots[0].action==='Scoring'))
 assert.equal(m.remaining+m.bots.reduce((sum,b)=>sum+b.load,0),504)
 assert.deepEqual(m.score,simulateSeason(p,false).score)
})
test('training uses outcome updates, frozen checkpoints, paired colors and disjoint test seeds',async()=>{
 const calls=[],p=structuredClone(season)
 function play(project,record,auto,learning){
  calls.push({seed:project.seed,learning:!!learning,policies:project.robots.map(r=>r.learnedPolicy)})
  if(learning)for(let i=0;i<6;i++)if(project.robots[i].learnedPolicy){
   const features=policyFeatures.map((_,j)=>j===0?1:0)
   learning.onDecision(i,{features,...policyChoice(project.robots[i].learnedPolicy,features,[true,true,true,true],learning.random)})
  }
  return {score:[10,5]}
 }
 const r=await trainPolicies(p,{matches:4,validation:2},()=>{},()=>false,play)
 // 4 training matches, then 4 checkpoints and 2 reports against each opponent team
 // with and without the learner's policies: 2 seeds x 2 teams x 2 colors = 8 each.
 assert.equal(r.matches,4+(4+2)*8)
 assert.ok(r.team.every(bot=>validPolicy(bot.learnedPolicy)))
 assert.ok(r.team.some(bot=>bot.learnedPolicy.weights.some(w=>Math.abs(w)>.02)))
 assert.deepEqual(p,season)
 assert.ok(calls.slice(0,4).every(c=>c.learning))
 assert.ok(calls.slice(4).every(c=>!c.learning&&c.seed>=1000000))
 const report=calls.filter(c=>c.seed>=2000000)
 assert.equal(report.length,16)
 assert.deepEqual(report.slice(0,8).map(c=>c.seed),report.slice(8).map(c=>c.seed))
 await assert.rejects(trainPolicies(p,{matches:4,validation:1},()=>{},()=>true,play),/stopped/)
})
