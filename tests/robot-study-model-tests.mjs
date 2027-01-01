import test from 'node:test'
import assert from 'node:assert/strict'
import {season,checkSeason,fuelCapacity,hub,mid,wallX,zone} from '../season.js'
import {assignDesign,saveDesign,designOf} from '../robots.js'
import {studyProfiles,makeStudyRobot,studyRobotValues} from '../robot-study-model.js'
import {simulateSeason} from '../match2026.js'

const validate=robot=>checkSeason({...season,robots:[robot,...season.robots.slice(1)]}).robots[0]
test('study profiles and isolated variants use the same strategy and geometry',()=>{
 const {average,low,good}=studyProfiles()
 assert.equal(average.capacity,15)
 assert.equal(average.throughput,5)
 for(const robot of [low,average,good]){
  assert.deepEqual(validate(robot),robot)
  assert.deepEqual(makeStudyRobot(studyRobotValues(robot),robot),robot)
  assert.deepEqual(makeStudyRobot(studyRobotValues(robot)),{...robot,name:'Average'})
 }
 assert.deepEqual(validate(makeStudyRobot({capacity:25})),{...average,capacity:25,storageLimit:25})
 assert.deepEqual(validate(makeStudyRobot({throughput:8})),{...average,throughput:8})
 assert.deepEqual(validate(makeStudyRobot({speed:4.8})),{...average,speed:4.8})
})
test('storage limits are validated on an isolated copy and optional for legacy designs',()=>{
 const legacy={...season.robots[0],capacity:1}
 assert.equal(validate(legacy).capacity,fuelCapacity(legacy))
 assert.equal(legacy.capacity,1)
 for(const storageLimit of [0,-1,1.5,null,'15',fuelCapacity(legacy)+1])
  assert.throws(()=>validate({...legacy,storageLimit}),/storageLimit/)
 assert.throws(()=>validate({...legacy,storageLimit:4}),/Preload/)
 const small=makeStudyRobot({capacity:4})
 assert.equal(validate(small).preload,4)
 assert.equal(makeStudyRobot({throughput:20},{...small,turret:true}).throughput,12)
})
test('library assignments retain limits only for designs that specify them',()=>{
 const legacy=season.robots[0]
 const [saved]=saveDesign([],makeStudyRobot(),2026)
 const station=assignDesign(legacy,saved,2026).robot
 assert.equal(station.capacity,15)
 assert.equal(assignDesign(station,{speed:4},2026).robot.storageLimit,15)
 for(const replacement of [legacy,designOf(legacy,2026)]){
  const {robot}=assignDesign(station,replacement,2026)
  assert.equal(robot.capacity,fuelCapacity(legacy))
  assert.ok(!Object.hasOwn(robot,'storageLimit'))
 }
})

test('shooting ranges round-trip in feet and preserve the legacy setting',()=>{
 const {dumper,turret,average}=studyProfiles()
 assert.equal(dumper.shotRange,3.048)
 assert.equal(studyRobotValues(dumper).shotRange,10)
 assert.equal(studyRobotValues(turret).shotRange,0)
 assert.equal(studyRobotValues(average).shotRange,null)
 assert.deepEqual(validate(makeStudyRobot(studyRobotValues(dumper),dumper)),dumper)
 assert.deepEqual(validate(makeStudyRobot(studyRobotValues(turret),turret)),turret)
 assert.equal(studyRobotValues(makeStudyRobot({shotRange:65})).shotRange,65)
 assert.equal(studyRobotValues(makeStudyRobot({shotRange:null},dumper)).shotRange,null)
 assert.equal(studyRobotValues(assignDesign(average,saveDesign([],dumper,2026)[0],2026).robot).shotRange,10)
 assert.equal(studyRobotValues(assignDesign(dumper,average,2026).robot).shotRange,null)
 for(const shotRange of [-1,65.1,null,Infinity,'10'])assert.throws(()=>validate({...dumper,shotRange}),/shooting range/i)
})

function simulateShots(profile,slot,setup,autoOnly){
 const project=structuredClone(season)
 for(const robot of project.robots)Object.assign(robot,{auto:false,preload:0,level:0})
 project.robots[slot]={...profile,role:'Rapid',source:'Neutral',level:0,failure:0,auto:autoOnly,...setup}
 const {frames,events}=simulateSeason(project,true,autoOnly)
 const side=Number(slot>=3),goalX=wallX(side,hub)
 // Decisions use the position captured before the tick, so measure launches there.
 const drops=field=>frames.slice(1).flatMap((frame,index)=>{
  const before=frames[index].bots[slot],after=frame.bots[slot]
  const fired=field==='transferred'?after.transferred>before.transferred:after.action==='Scoring'&&before.load>after.load
  return fired?[{distance:Math.hypot(before.x-goalX,before.y-mid),localX:wallX(side,before.x),speed:before.v}]:[]
 })
 return {frames,shots:drops('load'),relays:drops('transferred'),fouls:events.filter(e=>e.i===slot&&e.msg.startsWith('G407'))}
}
function assertLegal({shots,fouls},range=0){
 assert.deepEqual(fouls,[])
 for(const shot of shots){
  assert.ok(shot.localX<=zone,'shot from '+shot.localX+' m is outside the alliance zone')
  if(range)assert.ok(shot.distance<=range,'shot from '+shot.distance+' m exceeds the range')
 }
}

test('AUTO only shoots inside the alliance zone and within the physical range',()=>{
 const {dumper,turret}=studyProfiles()
 for(const slot of [0,3])for(const profile of [dumper,turret]){
  const outside=simulateShots(profile,slot,{movingShotSpeed:0,autoPath:[{x:5.94,y:2.4,seconds:14,action:'Shoot'}]},true)
  assert.deepEqual(outside.shots,[])
  assert.deepEqual(outside.fouls,[])
  assert.ok(wallX(Number(slot>=3),outside.frames[140].bots[slot].x)>zone+.4,'robot must reach the illegal waypoint')
  assert.match(outside.frames[140].bots[slot].reason,/outside the alliance zone/)

  const far=simulateShots(profile,slot,{movingShotSpeed:0,autoPath:[{x:3.5,y:.65,seconds:14,action:'Shoot'}]},true)
  assertLegal(far,profile.shotRange)
  if(profile===dumper)assert.deepEqual(far.shots,[])
  else assert.ok(far.shots.some(shot=>shot.distance>dumper.shotRange))
 }
})

test('a moving turret holds fire once an AUTO waypoint takes it out of the alliance zone',()=>{
 const {turret}=studyProfiles()
 for(const slot of [0,3]){
  const path=[{x:1.5,y:2.4,seconds:3,action:'Drive'},{x:5.94,y:2.4,seconds:12,action:'Shoot'}]
  const run=simulateShots(turret,slot,{throughput:2,autoPath:path},true)
  assertLegal(run)
  assert.ok(run.shots.some(shot=>shot.speed>.5))
  assert.ok(run.frames[199].bots[slot].load>0,'the unfired preload stays on board')
  assert.ok(wallX(Number(slot>=3),run.frames[149].bots[slot].x)>zone)
 }
})

test('TELEOP finds legal shots for every range on both alliances',()=>{
 const {dumper,turret}=studyProfiles()
 for(const slot of [0,3]){
  for(const shotRange of [1.1,1.4,2,dumper.shotRange])for(const profile of [dumper,turret]){
   const run=simulateShots({...profile,shotRange},slot,{},false)
   assert.ok(run.shots.length>10,'range '+shotRange+' produced '+run.shots.length+' shots')
   assertLegal(run,shotRange)
  }
  const run=simulateShots(turret,slot,{},false)
  assert.ok(run.shots.length>10)
  assertLegal(run)
 }
})

test('zero range matches the legacy unlimited range',()=>{
 const {turret}=studyProfiles(),{shotRange,...legacy}=turret
 const a=simulateShots(turret,0,{},false),b=simulateShots(legacy,0,{},false)
 assert.equal(shotRange,0)
 // Compare per tick: diffing two full replays on failure exhausts memory.
 assert.equal(a.frames.length,b.frames.length)
 assert.equal(a.frames.findIndex((frame,tick)=>JSON.stringify(frame)!==JSON.stringify(b.frames[tick])),-1,'first differing tick')
})

test('Relay still ferries from outside the alliance zone with a short shooting range',()=>{
 const {dumper,turret}=studyProfiles()
 for(const slot of [0,3])for(const profile of [dumper,turret]){
  const run=simulateShots({...profile,shotRange:2},slot,{role:'Relay'},false)
  assert.ok(run.relays.some(relay=>relay.localX>zone))
  assertLegal(run,2)
 }
})
