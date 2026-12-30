import {parentPort} from 'node:worker_threads'
import {batch} from './lab.ts'

parentPort.on('message',({project,seed})=>{
 try{parentPort.postMessage({row:batch({...project,seed},1)[0]})}
 catch(error){parentPort.postMessage({error:error.message||String(error)})}
})
