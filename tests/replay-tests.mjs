import test from 'node:test'
import assert from 'node:assert/strict'
import {replayFrame} from '../motion.js'

test('turret interpolation takes the short arc across the angle boundary',()=>{
 const frames=[3.05,3.1,-3.1,-3.05].map(turretAngle=>({bots:[{x:0,y:0,z:0,angle:0,turretAngle}]}))
 const mid=replayFrame(frames,1,.5).bots[0].turretAngle
 assert.ok(Math.abs(mid-Math.PI)<1e-8)
 assert.equal(frames[2].bots[0].turretAngle,-3.1)
})
