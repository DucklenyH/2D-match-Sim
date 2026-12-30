import test from 'node:test'
import assert from 'node:assert/strict'
import {challengeHall,createEvolution,enableHall,evaluateChallenger,playTrial,stepEvolution} from './evolution.js'
import {trainingGame} from './training-games.js'

const game=trainingGame(),project=game.project
const restore=state=>JSON.parse(JSON.stringify(state))

test('Hall of Fame checks both colors, rejects narrow results and freezes champions',async t=>{
 const {hallRounds,hallWinRate}=game
 game.hallRounds=12
 game.hallWinRate=.625
 t.after(()=>Object.assign(game,{hallRounds,hallWinRate}))
 const state=createEvolution(project.robots)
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
 assert.equal(state.hall.members[1].robots[0].crystalTuning[0],.4)
 assert.deepEqual(state.hall.members[0].robots[0].crystalTuning,project.robots[0].crystalTuning)
 const resumed=restore(state)
 await challengeHall(resumed,()=>assert.fail('Repeated a completed challenge'))
 assert.equal(resumed.hall.matches,72)
})

test('training draws archived opponents in both halves of a matched pair',async()=>{
 const state=createEvolution(project.robots)
 const founders=project.robots.map(robot=>({...robot,crystalTuning:[.1,.2,.3]}))
 enableHall(state,founders)
 let matches=0
 await evaluateChallenger(state,({robots,slot})=>{
  const rivals=slot<3?robots.slice(3):robots.slice(0,3)
  if(Math.floor(matches++/2)%6>=3)assert.ok(rivals.every(r=>r.crystalTuning?.[0]===.1))
  return {red:0,blue:0,actions:[]}
 })
 assert.equal(matches,2*game.trials)
})

test('parallel trials preserve sequential results when resuming halfway through a pair',async()=>{
 const state=createEvolution(project.robots)
 stepEvolution(state,project.game)
 const sequential=restore(state)
 for(let i=1;i<2*game.trials;i++)stepEvolution(sequential,project.game)
 await evaluateChallenger(state,job=>playTrial(job,project.game))
 assert.deepEqual(state,sequential)
})

test('confidence promotion accepts steady gains and rejects gains within match noise',async()=>{
 const adapter={...game,trials:12,confidence:1,allianceAllowed:undefined,alliancePlans:undefined}
 async function result(gain){
  const state=createEvolution(project.robots,adapter)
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

test('an alliance rule limits every trial and championship to drafted alliances',async t=>{
 const base=trainingGame(),rule=team=>team.filter(robot=>/^Third/.test(robot.name)).length===1
 const names=['Top 1','Top 2','Third 1','Top 3','Top 4','Third 2','Top 5','Top 6','Third 3','Third 4']
 const original={...base}
 t.after(()=>Object.assign(base,original))
 Object.assign(base,{allianceAllowed:rule,alliancePlans:undefined,groups:undefined,trials:6,hallRounds:12})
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

})
