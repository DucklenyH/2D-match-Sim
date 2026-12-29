import assert from 'node:assert/strict'
import {EventEmitter} from 'node:events'
import {trialDispatcher} from '../strategy-training.mjs'

// Hold the first job until the other worker has drained the queue.
class WorkerStub extends EventEmitter{
 postMessage(id){
  if(id==='stop'){
   setImmediate(()=>this.emit('exit',0))
   return
  }
  assert.equal(this.job,undefined)
  this.job=id
 }
 finish(id){
  assert.equal(this.job,id)
  this.job=undefined
  this.emit('message',id)
 }
}
const slow=new WorkerStub(),fast=new WorkerStub()
const play=trialDispatcher([fast,slow])
for(const count of [72,12,120,3]){
 const ids=Array.from({length:count},(_,i)=>i)
 const pending=Promise.all(ids.map(play))
 for(let id=1;id<count;id++){
  fast.finish(id)
  await new Promise(resolve=>setImmediate(resolve))
 }
 slow.finish(0)
 assert.deepStrictEqual(await pending,ids)
}
console.log('Dispatcher preserved all 207 results in input order')
await play.close()

// A pause cancels queued work and ignores a late reply from the active match.
const delayed=new WorkerStub()
const paused=trialDispatcher([delayed])
const jobs=Promise.allSettled([paused(1),paused(2)])
const closing=paused.close()
delayed.finish(1)
assert.ok((await jobs).every(job=>job.status==='rejected'))
await closing
await assert.rejects(paused(3),/stopped/)

const crashed=new WorkerStub()
let failure
const failing=trialDispatcher([crashed],error=>{failure=error})
const rejected=Promise.allSettled([failing(1),failing(2)])
crashed.emit('exit',139)
assert.match(failure.message,/code 139/)
assert.ok((await rejected).every(job=>job.reason===failure))
await failing.close()
const broken=new WorkerStub()
const dispatch=trialDispatcher([broken])
const result=dispatch(1)
broken.emit('error',Error('trial failed'))
await assert.rejects(result,/trial failed/)
await dispatch.close()
console.log('Pause and unexpected worker exit settled pending jobs')
