import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {syncBuiltinESMExports} from 'node:module'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {Readable} from 'node:stream'
import {setTimeout as delay} from 'node:timers/promises'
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

// Fails renames onto paths ending in `suffix` while `count` lasts, as Windows does for an open file.
function lock(t,suffix,count,code='EPERM'){
 const held={left:count,calls:0}
 patch(t,'renameSync',(rename,from,to)=>{
  if(!to.endsWith(suffix))return rename(from,to)
  held.calls++
  if(held.left-->0)throw Object.assign(Error(code+': file is open'),{code})
  return rename(from,to)
 })
 return held
}

async function until(check){
 for(let i=0;i<600;i++){
  if(await check())return
  await delay(20)
 }
 assert.fail('Timed out')
}

for(const suffix of ['strategy-training.json','1.json']){
 test('training outlasts a brief lock on '+suffix,async t=>{
  const {read,post,saved}=setup(t)
  const held=lock(t,suffix,0)
  const {id}=await post({action:'start',id:null,robots})
  held.left=3
  await until(()=>held.left<3)
  // The server still answers while the save waits to retry.
  assert.equal((await read()).running,true)
  assert.ok(held.left>=0,'status waited for the save')
  await until(async()=>{
   const {generation,running,error}=await read()
   assert.equal(error,'')
   assert.equal(running,true)
   return generation>=2
  })
  const paused=await post({action:'pause',id})
  assert.equal(saved().state.matches,paused.matches)
 })
}

test('a lasting lock stops training with an error, keeps the last checkpoint and can be resumed',async t=>{
 const {file,read,post,saved}=setup(t)
 const held=lock(t,'strategy-training.json',0)
 const {id}=await post({action:'start',id:null,robots})
 const before=fs.readFileSync(file)
 held.calls=0
 held.left=Infinity
 await until(async()=>!(await read()).running)
 assert.match((await read()).error,/EPERM/)
 assert.ok(held.calls>1&&held.calls<10,held.calls+' attempts')
 assert.deepEqual(fs.readFileSync(file),before)
 held.left=0
 assert.equal((await post({action:'resume',id})).error,'')
 const paused=await post({action:'pause',id})
 assert.equal(saved().state.matches,paused.matches)
})

test('a pause that cannot save is refused and stays reported',async t=>{
 const {read,post}=setup(t)
 const held=lock(t,'strategy-training.json',0)
 const {id}=await post({action:'start',id:null,robots})
 await until(async()=>(await read()).matches>1)
 held.left=Infinity
 await assert.rejects(post({action:'pause',id}),/EPERM/)
 const {running,error}=await read()
 assert.equal(running,false)
 assert.match(error,/EPERM/)
})

test('other rename errors are not retried',async t=>{
 const {read,post}=setup(t)
 const held=lock(t,'strategy-training.json',Infinity,'ENOSPC')
 await assert.rejects(post({action:'start',id:null,robots}),/ENOSPC/)
 assert.equal(held.calls,1)
 assert.equal((await read()).id,null)
})

test('commands arriving during a retry take turns',async t=>{
 const {read,post,saved}=setup(t)
 const held=lock(t,'strategy-training.json',2)
 const starts=await Promise.allSettled([1,2].map(()=>post({action:'start',id:null,robots})))
 assert.deepEqual(starts.map(result=>result.status).sort(),['fulfilled','rejected'])
 const {id}=await read()
 assert.equal(saved().id,id)
 held.left=3
 await until(()=>held.left<3)
 const [paused,resumed]=await Promise.all([post({action:'pause',id}),post({action:'resume',id})])
 assert.equal(resumed.error,'')
 assert.ok(resumed.running)
 assert.ok(resumed.matches>=paused.matches)
 const final=await post({action:'pause',id})
 assert.equal(final.error,'')
 assert.equal(saved().state.matches,final.matches)
})

test('reaching a generation target saves through a brief lock before reporting a stop',async t=>{
 const {read,post,saved}=setup(t)
 const held=lock(t,'strategy-training.json',0)
 const {id}=await post({action:'start',id:null,robots,until:1})
 held.left=2
 await until(async()=>!(await read()).running)
 const {generation,error}=await read()
 assert.equal(error,'')
 assert.equal(generation,1)
 assert.equal(saved().id,id)
 assert.equal(saved().state.generation,1)
})

test('Windows: a checkpoint held open by another reader is replaced once released',{skip:process.platform!=='win32'},async t=>{
 const {file,post,saved}=setup(t)
 const {id}=await post({action:'start',id:null,robots})
 const handle=fs.openSync(file,'r')
 const released=delay(200).then(()=>fs.closeSync(handle))
 try{
  const paused=await post({action:'pause',id})
  assert.equal(saved().state.matches,paused.matches)
 }finally{await released}
})
