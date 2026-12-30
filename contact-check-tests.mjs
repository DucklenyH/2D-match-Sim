import test from 'node:test'
import assert from 'node:assert/strict'
import {measureContacts,defending} from './contact-check.mjs'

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
