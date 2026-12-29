import {simulateReef} from './reefscape.js'
import {simulateCrescendo} from './crescendo.js'
import {createLiveSeason,simulateSeason} from './match2026.js'
import {createOnlineRooms} from './online-rooms.mjs'
import {createTraining} from './strategy-training.mjs'
import {trainingGame} from './training-games.js'
import {season} from './season.js'
import {games} from './games.js'
import {createServer} from 'node:http'
import {Worker} from 'node:worker_threads'
import {availableParallelism} from 'node:os'
import {readFileSync} from 'node:fs'
import {extname} from 'node:path'
import {simulate,defaults,limits,roles} from './engine.ts'
import {summarize} from './lab.ts'
import {fileRunStore,simulationRuns,simulationRunHandler} from './sim-runs.mjs'
import {robotStudyHandler,studyPlan} from './robot-study.mjs'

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
 parallelism:batchPoolSize,
 studyPlan
})
const handleSimulationRuns=simulationRunHandler(runs)
const handleRobotStudies=robotStudyHandler(runs)

const online=createOnlineRooms({createLiveSeason,season})
const trainings=new Map()
function training(req){
 const version=Number(new URL(req.url,'http://localhost').searchParams.get('game')??2026)
 if(!trainings.has(version))trainings.set(version,createTraining(undefined,trainingGame(version)))
 return trainings.get(version)(req)
}
const host=process.env.DRIVEBASE_HOST||'127.0.0.1'
const port=Number(process.env.DRIVEBASE_PORT||4173)
// Simulation and study endpoints are CPU and disk heavy. Only this computer may use
// them, even when DRIVEBASE_HOST or a proxy exposes the online rooms to others.
function fromThisComputer(req){
 return /^(127\.|::1$|::ffff:127\.)/.test(req.socket.remoteAddress??'')&&
  /^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/i.test(req.headers.host??'')&&
  !req.headers['x-forwarded-for']&&!req.headers.forwarded
}

const files=new Map([
 'motion.js','auto.js','planner.js','auto-worker.js','search.js','evolve.js','match-worker.js','match2026.js',
 'referee.js','fuel.js','miss-daisy.png','robots.js','units.js','training.js','selfplay.json','season.js',
 'arena.js','compare.js','rebuilt.js','app.js','style.css','field.js','policy.js','learn.js','learn-worker.js',
 'chargedup.js','charged-lab.js','charged-planner.js','reefscape.js','reef-policy.js','reef-view.js',
 'crescendo.js','crescendo-policy.js','crescendo-robots.js','crescendo-training.js','crescendo-view.js','crescendo-ui.js',
 'reef-planner.js','reef-lab.js','reef-field.js','reef-tactics.js','reef-robots.js','reef-training.js','sim-run-ui.js','rebuilt-physics-wasm.js','rebuilt_physics.wasm',
 'navigation-wasm.js','navigation.wasm','robot-study-ui.js','robot-study-model.js',
 'online-ui.js','strategy-ui.js','training-games.js','rebuilt-training.js','match-cues.js','match-start.wav','auto-end.ogg','endgame.ogg'
].map(name=>['/'+name,name]))
files.set('/','index.html')
files.set('/comparison-video.js','comparison-video.js')
files.set('/mp4-muxer.js','node_modules/mp4-muxer/build/mp4-muxer.mjs')
const mediaTypes={
 '.mjs':'text/javascript; charset=utf-8',
 '.json':'application/json; charset=utf-8',
 '.js':'text/javascript; charset=utf-8',
 '.css':'text/css; charset=utf-8',
 '.html':'text/html; charset=utf-8',
 '.png':'image/png',
 '.wasm':'application/wasm',
 '.wav':'audio/wav',
 '.ogg':'audio/ogg'
}
createServer(async(req,res)=>{
  res.setHeader('Cache-Control','no-store')
  res.setHeader('X-Content-Type-Options','nosniff')
  try{
    if(await online.handle(req,res))return
    const local=fromThisComputer(req)
    if(local&&req.url.split('?')[0]==='/training'){
      res.setHeader('Content-Type','application/json')
      return res.end(JSON.stringify(await training(req)))
    }
    if(local&&(await handleSimulationRuns(req,res)||await handleRobotStudies(req,res)))return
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
    if(req.url==='/config')return res.end(JSON.stringify({defaults,limits,roles,season,games,local}))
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
      const {frames,events,score}=(project.game.version===2025?simulateReef(project,true,true):project.game.version===2024?simulateCrescendo(project,true,true):simulateSeason(project,true,true))
      return res.end(JSON.stringify({frames,events,score}))
    }
    if(req.url==='/match')return res.end(JSON.stringify(simulate(project)))
    const rows=await parallelBatch(project,count)
    res.end(JSON.stringify({rows,summary:summarize(rows)}))
  }catch(error){res.writeHead(400);res.end(JSON.stringify({error:error.message}))}
}).listen(port,host,()=>console.log('2D match Sim running at http://'+(host.includes(':')?'['+host+']':host)+':'+port))
