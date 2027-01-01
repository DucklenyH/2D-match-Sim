import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {syncBuiltinESMExports} from 'node:module'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {Readable} from 'node:stream'
import {createTraining} from '../strategy-training.mjs'
import {trainingGame} from '../training-games.js'

const game=trainingGame(2026)
const robots=game.presets().slice(0,1)
const broken=Buffer.concat([Buffer.from('{"id":"OLD-RUN","state":{'),Buffer.from([0xff,0x00,0xfe])])

// Replaces one node:fs function for this test, including for modules that already imported it.
function patch(t,name,replacement){
 const original=fs[name]
 const restore=()=>{fs[name]=original;syncBuiltinESMExports()}
 fs[name]=(...args)=>replacement(original,...args)
 syncBuiltinESMExports()
 t.after(restore)
 return restore
}

function setup(t,contents){
 const root=fs.mkdtempSync(join(tmpdir(),'checkpoint-test-'))
 const file=join(root,'strategy-training.json')
 if(contents)fs.writeFileSync(file,contents)
 const handle=createTraining(root,game)
 const read=()=>handle({method:'GET'})
 const post=body=>handle(Object.assign(Readable.from([Buffer.from(JSON.stringify(body))]),
  {method:'POST',headers:{'content-type':'application/json'}}))
 t.after(async()=>{
  const {running,id}=await read()
  if(running)await post({action:'pause',id})
  fs.rmSync(root,{recursive:true,force:true})
 })
 const kept=()=>fs.readdirSync(root).filter(name=>name.includes('.unreadable-'))
 return {root,file,read,post,kept,saved:()=>JSON.parse(fs.readFileSync(file,'utf8'))}
}

test('starting over an unreadable checkpoint keeps its exact bytes',async t=>{
 const {root,file,read,post,kept,saved}=setup(t,broken)
 assert.match((await read()).error,/Could not read training checkpoint/)
 assert.deepEqual(fs.readFileSync(file),broken)
 const {id}=await post({action:'start',id:null,robots})
 await post({action:'pause',id})
 assert.equal(saved().id,id)
 assert.equal(kept().length,1)
 assert.deepEqual(fs.readFileSync(join(root,kept()[0])),broken)
 // Later runs have a readable checkpoint, so nothing more is set aside.
 const next=await post({action:'start',id,robots})
 await post({action:'pause',id:next.id})
 assert.equal(kept().length,1)
})

test('a new run is refused while the unreadable checkpoint cannot be kept',async t=>{
 const {file,read,post,kept,saved}=setup(t,broken)
 const restore=patch(t,'copyFileSync',()=>{throw Object.assign(Error('disk full'),{code:'ENOSPC'})})
 await assert.rejects(post({action:'start',id:null,robots}),/no new run was started: disk full/)
 assert.deepEqual(fs.readFileSync(file),broken)
 assert.equal((await read()).id,null)
 restore()
 const {id}=await post({action:'start',id:null,robots})
 await post({action:'pause',id})
 assert.equal(saved().id,id)
 assert.equal(kept().length,1)
})

test('an ordinary first run sets nothing aside',async t=>{
 const {read,post,kept}=setup(t)
 assert.equal((await read()).error,'')
 const {id}=await post({action:'start',id:null,robots})
 await post({action:'pause',id})
 assert.deepEqual(kept(),[])
})
