import test from 'node:test'
import assert from 'node:assert/strict'
import {chargedUp,simulateCharged} from '../chargedup.js'

test('AUTO mobility includes move-only routes and counts each robot only once',()=>{
 const p=structuredClone(chargedUp)
 for(const r of p.robots)Object.assign(r,{failure:0,dock:false,autoPath:[]})
 for(const i of [0,3]){
  p.robots[i].preload=false
  p.robots[i].autoPath=[{action:'move',x:5.6,y:1.2},{action:'move',x:6.5,y:1.2}]
 }
 const match=simulateCharged(p)
 assert.deepEqual(match.results.map(r=>r.mobility),[3,3])
 assert.deepEqual(match.events.filter(e=>e.msg==='Mobility +3').map(e=>e.i).sort(),[0,3])
})

import {summarize} from '../lab.ts'

test('CHARGED UP batch bonuses count Sustainability or Activation, never a win alone',()=>{
 const scores=[[false,false,true],[true,false,false],[false,true,false],[false,false,false]]
 const rows=scores.map(bonus=>({score:[1,0],bonus:[bonus,bonus]}))
 assert.equal(summarize(rows).bonus,.5)
 assert.equal(summarize([{score:[1,0],bonus:[false,true]}]).bonus,0)
})

import {crescendoResults} from '../crescendo.js'

test('MELODY counts AUTO and TELEOP speaker and amp notes, excluding traps',()=>{
 const notes={autoSpeaker:4,autoAmp:1,speaker:10,amp:5,amplified:5,trap:0}
 const state={points:[{stage:0},{stage:0}],scored:[notes,{...notes,autoAmp:0,trap:1}],
  amplifications:[2,2],onstage:[0,0],harmony:[0,0],passes:[0,0],stolen:[0,0]}
 const results=crescendoResults(state,[90,90])
 assert.deepEqual(results.map(r=>r.melody),[true,false])
 assert.deepEqual(results.map(r=>r.rp),[2,1])
})

import {Referee} from '../referee.js'
import {towerY} from '../season.js'

test('G420 applies once when continuous contact reaches the tower during endgame',()=>{
 const bots=Array.from({length:6},(_,i)=>({side:+(i>=3),x:6,y:towerY,r:.4,v:1,fouls:0,mark:-1}))
 const score=[0,0],ref=new Referee(bots,[Array(13).fill(0),Array(13).fill(0)],score,()=>{})
 const touching=[8,0,0,1,0,0]
 function observe(x){
  bots[0].x=x;bots[3].x=x+.8
  ref.observe(7,touching)
 }
 observe(2.3)
 assert.deepEqual(score,[0,0])
 observe(1.4);observe(1.4);observe(2.3);observe(1.4)
 assert.deepEqual(score,[15,0])
 ref.observe(7,Array(6).fill(0))
 observe(1.4)
 assert.deepEqual(score,[30,0])
})

import {reefscape,simulateReef} from '../reefscape.js'

test('REEFSCAPE preserves coral, algae, leave and barge scores for a mixed match',()=>{
 const {score,results}=simulateReef({...reefscape,seed:73413},false)
 // Recorded fixture includes both scoring destinations and all four coral levels.
 assert.deepEqual(results.map(r=>r.levels),[[33,10,8,12],[30,10,8,12]])
 assert.deepEqual(results.map(r=>[r.processor,r.net]),[[2,0],[4,1]])
 assert.deepEqual(results.map(r=>[r.coral,r.leave,r.barge]),[[196,9,26],[190,9,26]])
 results.forEach((r,i)=>{
  assert.equal(r.algae,6*r.processor+4*r.net)
  assert.equal(score[i],r.coral+r.algae+r.leave+r.barge+r.credit)
 })
})

test('CHARGED UP counts links in the grid score and keeps station and park awards separate',()=>{
 const {score,results}=simulateCharged({...chargedUp,seed:73413},false)
 assert.deepEqual(results.map(r=>[r.links,r.grid,r.charge,r.park,r.mobility]),[[3,59,22,4,6],[0,25,22,4,6]])
 results.forEach((r,i)=>assert.equal(score[i],r.grid+r.charge+r.park+r.mobility))
})
