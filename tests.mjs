import test from 'node:test'
import assert from 'node:assert/strict'
import {defaults,simulate,validate} from './engine.ts'
import {batch,summarize} from './lab.ts'
import {defaultGame,games,installedGame} from './games.js'
import {trainingGame} from './training-games.js'
import {buildSnapshotProject} from './sim-run-ui.js'
import {display,imperialCopy,readInput,readProject} from './units.js'

test('the default has a matching project, simulation and training adapter',()=>{
 assert.deepEqual(games,[defaultGame])
 assert.equal(trainingGame().version,defaultGame.version)
 assert.equal(defaults,installedGame(defaultGame.version).project)
 assert.doesNotThrow(()=>validate(defaults))
 assert.throws(()=>validate({...defaults,game:{...defaults.game,version:0}}),/not been installed/)
})

test('batch simulation preserves seed order through wraparound and agrees with single matches',()=>{
 const project={...defaults,seed:2147483647}
 const rows=batch(project,2)
 assert.deepEqual(rows.map(row=>row.seed),[2147483647,0])
 for(const row of rows){
  const match=simulate({...project,seed:row.seed},false)
  assert.deepEqual(row.score,match.score)
  assert.deepEqual(row.results,match.results)
 }
 assert.equal(summarize(rows).n,2)
 assert.throws(()=>batch(project,0),/per chunk/)
 assert.throws(()=>batch(project,101),/per chunk/)
})

test('a snapshot applies alliance and station designs without editing the inputs',()=>{
 const redAlliance={robots:defaults.robots.slice(3)}
 const stationOverrides=[null,{...defaults.robots[0],name:'Alternate'}]
 const project=buildSnapshotProject(defaults,{redAlliance,stationOverrides})
 assert.equal(project.robots[0].name,redAlliance.robots[0].name)
 assert.equal(project.robots[1].name,'Alternate')
 assert.deepEqual(project.robots.slice(3),defaults.robots.slice(3))
 assert.notEqual(project.robots[3],defaults.robots[3])
 assert.doesNotThrow(()=>validate(project))
})

test('project units round-trip and numeric fields preserve rounded boundaries',()=>{
 const project=readProject(imperialCopy(defaults))
 assert.doesNotThrow(()=>validate(project))
 assert.equal(project.game.width,defaults.game.width)
 assert.equal(project.game.height,defaults.game.height)
 const speed=defaults.robots[0].speed
 assert.equal(readInput('speed',display('speed',speed),speed,[0,speed]),speed)
 assert.throws(()=>readProject({unitSystem:'unknown'}),/Unknown project units/)
})
