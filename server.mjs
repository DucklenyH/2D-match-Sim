import {createTraining} from './strategy-training.mjs'
import {trainingGame} from './training-games.js'
import {defaultGame,games} from './games.js'
import {createServer} from 'node:http'
import {Worker} from 'node:worker_threads'
import {availableParallelism} from 'node:os'
import {readFileSync} from 'node:fs'
import {extname} from 'node:path'
import {simulate,defaults} from './engine.ts'
import {summarize} from './lab.ts'
import {fileRunStore,simulationRuns,simulationRunHandler} from './sim-runs.mjs'

const batchQueue=[]
const batchPool=[]
function pumpBatchPool(){
 for(const slot of batchPool){
  if(slot.busy||!batchQueue.length)continue
  const task=batchQueue.shift();slot.busy=true;slot.task=task
  slot.worker.postMessage(task.input)
 }
}
function startBatchWorker(){
 const slot={busy:false,task:null,worker:null}
 const spawn=()=>{
  slot.worker=new Worker(new URL('./batch-worker.mjs',import.meta.url))
  slot.worker.on('message',data=>{
   const task=slot.task;slot.task=null;slot.busy=false
   if(data.error)task?.reject(Error(data.error));else task?.resolve(data.row)
   pumpBatchPool()
  })
  let workerError
  slot.worker.on('error',error=>{workerError=error})
  slot.worker.on('exit',code=>{
   const task=slot.task;slot.task=null;slot.busy=false
   task?.reject(workerError??Error('Batch worker exited with code '+code))
   spawn();pumpBatchPool()
  })
 }
 spawn();return slot
}
const requestedBatchWorkers=Number(process.env.DRIVEBASE_BATCH_WORKERS)
const batchPoolSize=Number.isSafeInteger(requestedBatchWorkers)&&requestedBatchWorkers>0
 ?Math.min(requestedBatchWorkers,availableParallelism()):Math.max(1,Math.min(4,availableParallelism()-1))
for(let i=0;i<batchPoolSize;i++)batchPool.push(startBatchWorker())
function simulateMatch(project,seed){
 return new Promise((resolve,reject)=>{
  batchQueue.push({input:{project,seed},resolve,reject})
  pumpBatchPool()
 })
}
function parallelBatch(project,count){
 if(!Number.isInteger(count)||count<1||count>100)return Promise.reject(Error('Request 1–100 matches per chunk'))
 return Promise.all(Array.from({length:count},(_,index)=>{
  const seed=(project.seed+index)%2147483648
  return simulateMatch(project,seed)
 }))
}
const runs=simulationRuns({
 store:fileRunStore(process.env.DRIVEBASE_SIMULATION_RESULTS_DIR),
 simulateMatch,
 parallelism:batchPoolSize
})
const handleSimulationRuns=simulationRunHandler(runs)
const trainings=new Map()
function training(req){
 const version=Number(new URL(req.url,'http://localhost').searchParams.get('game')??defaultGame.version)
 if(!trainings.has(version))trainings.set(version,createTraining(undefined,trainingGame(version)))
 return trainings.get(version)(req)
}
const host=process.env.DRIVEBASE_HOST||'127.0.0.1'
const port=Number(process.env.DRIVEBASE_PORT||4490)
// Keep CPU- and disk-intensive endpoints available only to local clients.
function fromThisComputer(req){
 return /^(127\.|::1$|::ffff:127\.)/.test(req.socket.remoteAddress??'')&&
  /^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/i.test(req.headers.host??'')&&
  !req.headers['x-forwarded-for']&&!req.headers.forwarded
}

const files=new Map([
 'app.js','style.css','field.js','games.js','robots.js','units.js','traffic.js',
 'sim-run-ui.js','strategy-ui.js','training-games.js','comparison-video.js',
 ...games.flatMap(game=>game.assets)
].map(name=>['/'+name,name]))
files.set('/','index.html')
files.set('/mp4-muxer.js','node_modules/mp4-muxer/build/mp4-muxer.mjs')
const mediaTypes={
 '.mjs':'text/javascript; charset=utf-8',
 '.json':'application/json; charset=utf-8',
 '.js':'text/javascript; charset=utf-8',
 '.css':'text/css; charset=utf-8',
 '.html':'text/html; charset=utf-8',
 '.png':'image/png'
}
createServer(async(req,res)=>{
  res.setHeader('Cache-Control','no-store')
  res.setHeader('X-Content-Type-Options','nosniff')
  try{
    const local=fromThisComputer(req)
    if(local&&req.url.split('?')[0]==='/training'){
      res.setHeader('Content-Type','application/json')
      return res.end(JSON.stringify(await training(req)))
    }
    if(local&&await handleSimulationRuns(req,res))return
    const file=files.get(req.url.split('?')[0])
    if(file){
      let content
      try{
        content=readFileSync(new URL(file,import.meta.url))
      }catch(error){
        if(error.code!=='ENOENT')throw error
        res.writeHead(404)
        return res.end()
      }
      res.setHeader('Content-Type',mediaTypes[extname(file)])
      return res.end(content)
    }
    res.setHeader('Content-Type','application/json')
    if(req.url==='/config')return res.end(JSON.stringify({defaults,games:games.map(({year,name,version,project})=>({year,name,version,project})),local}))
    if(!local){res.writeHead(403);return res.end(JSON.stringify({error:'This feature is only available on the server computer'}))}
    if(req.method!=='POST'||req.headers['content-type']!=='application/json'||!['/match','/batch','/auto'].includes(req.url)){
      res.writeHead(404);return res.end('{}')
    }
    let body=''
    req.setEncoding('utf8')
    // Six learned policies with AUTO paths take about 70 KB.
    for await(const part of req){body+=part;if(body.length>256000)throw Error('Project too large')}
    const {project,count}=JSON.parse(body)
    if(req.url==='/auto'){
      const {frames,events,score}=simulate(project,true,true)
      return res.end(JSON.stringify({frames,events,score}))
    }
    if(req.url==='/match')return res.end(JSON.stringify(simulate(project)))
    const rows=await parallelBatch(project,count)
    res.end(JSON.stringify({rows,summary:summarize(rows)}))
  }catch(error){res.writeHead(400);res.end(JSON.stringify({error:error.message}))}
}).listen(port,host,()=>console.log('2D match Sim running at http://'+(host.includes(':')?'['+host+']':host)+':'+port))
