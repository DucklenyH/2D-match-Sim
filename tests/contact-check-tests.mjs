import test from 'node:test'
import assert from 'node:assert/strict'
import {measureContacts,measureWaste,defending} from '../contact-check.mjs'

const robots=Array.from({length:6},()=>({size:.8}))
const far=[[1,1],[1,4],[1,7],[15,1],[15,4],[15,7]]
const frame=(moves={},action='Drive')=>({bots:far.map(([x,y],i)=>({x:moves[i]?.[0]??x,y:moves[i]?.[1]??y,action:moves[i]?.[2]??action}))})

test('counts touching partners once per bump and for every tick',()=>{
 const touching=frame({1:[1.81,1]}),apart=frame()
 const frames=[apart,...Array(10).fill(touching),...Array(8).fill(apart),...Array(5).fill(touching)]
 const r=measureContacts(frames,robots,0)
 assert.equal(r.partnerHits,2)
 assert.equal(r.partner,30)
 assert.equal(r.opponent,0)
 assert.equal(r.robotTicks,frames.length*6)
})
test('a brief gap does not start a second bump',()=>{
 const touching=frame({1:[1.81,1]}),apart=frame()
 assert.equal(measureContacts([touching,apart,apart,touching],robots,0).partnerHits,1)
})
test('separates contact by a defender from open contact',()=>{
 const open=measureContacts([frame({3:[1.8,1]})],robots,0)
 const defended=measureContacts([frame({3:[1.8,1,'Defend scorer']})],robots,0)
 assert.deepEqual([open.opponent,open.openOpponent,open.opponentHits],[2,2,1])
 assert.deepEqual([defended.opponent,defended.openOpponent],[2,0])
 assert(defending('Guarding the STATION')&&!defending('Source catch'))
})
test('counts a close pass without contact as a near miss, not a bump',()=>{
 const r=measureContacts([frame(),frame({1:[1.95,1]}),frame()],robots,0)
 assert.equal(r.nearMisses,1);assert.equal(r.partnerHits,0)
 const hit=measureContacts([frame({1:[1.8,1]}),frame({1:[1.95,1]}),frame()],robots,0)
 assert.equal(hit.nearMisses,0)
})
const track=(length,place)=>Array.from({length},(_,t)=>({bots:far.map(([x,y],i)=>({x,y,load:0,action:i?'Defend':'Drive',...(i?{}:place(t))}))}))
test('standing counts as waste unless it ends in a result',()=>{
 assert.equal(measureWaste(track(40,()=>({x:1,y:1})),0).standing,40)
 assert.equal(measureWaste(track(40,t=>({x:1,y:1,load:+(t>=39)})),0).standing,0)
 assert.equal(measureWaste(track(40,()=>({x:1,y:1,docked:true})),0).standing,0)
 assert.equal(measureWaste(track(40,()=>({x:1,y:1,action:'Defend scorer'})),0).activeTicks,0)
})
test('driving back and forth is waste, driving somewhere is not',()=>{
 const back=measureWaste(track(61,t=>({x:3+Math.abs(t%10-5)*.3,y:1})),0)
 const there=measureWaste(track(61,t=>({x:1+t*.2,y:1})),0)
 assert(back.wandering>=40);assert.equal(there.wandering,0);assert.equal(there.standing,0)
})
test('long gaps without a result count beyond fifteen seconds',()=>{
 const r=measureWaste(track(400,t=>({x:1+t*.03,y:1,load:+(t>=100)})),0)
 assert.equal(r.slack,150);assert.equal(r.longest,30)
})

import {execFileSync} from 'node:child_process'
import {drawLineup} from '../contact-check.mjs'

test('a small roster can face itself without repeating a design within a trio',()=>{
 const pool=[0,1,2,3,4]
 const lineup=drawLineup(pool,{},()=>0)
 assert.equal(lineup.length,6)
 assert.ok(lineup.every(x=>pool.includes(x)))
 for(const start of [0,3])assert.equal(new Set(lineup.slice(start,start+3)).size,3)
 assert.throws(()=>drawLineup([],{},Math.random),/empty/i)
})

test('the REBUILT contact command measures a real match with default presets',()=>{
 const output=execFileSync(process.execPath,['contact-check.mjs','2026','--matches','1','--json'],{encoding:'utf8'})
 const result=JSON.parse(output)
 assert.equal(result.matches,1)
 for(const key of ['score','partner','opponent','standing'])assert.ok(Number.isFinite(result[key]),key)
})
