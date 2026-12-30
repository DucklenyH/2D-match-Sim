// Exercise real worker startup and shutdown without issuing a match or training command.
import assert from 'node:assert/strict'
import {Worker} from 'node:worker_threads'
import {once} from 'node:events'

for(const version of [2025,2026]){
 for(const parallel of [false,true]){
  for(const waitForStartup of [false,true]){
   const worker=new Worker(new URL('../strategy-training.mjs',import.meta.url),{
    workerData:{state:{version},parallel},
    env:{...process.env,DRIVEBASE_TRAINING_WORKERS:'1'}
   })
   const exited=once(worker,'exit')
   const messages=[]
   worker.on('message',message=>messages.push(message))
   if(waitForStartup)await once(worker,'online')
   worker.postMessage('stop')
   assert.deepEqual(await exited,[0])
   assert.deepEqual(messages,[])
  }
 }
}
console.log('Eight coordinator shutdowns exited cleanly')
