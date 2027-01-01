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
