import {simulateReef} from './reefscape.js'
import {simulateSeason} from './match2026.js'
import {season} from './season.js'
import {games} from './games.js'
import {createServer} from 'node:http'
import {Worker} from 'node:worker_threads'
import {cpus} from 'node:os'
import {readFileSync} from 'node:fs'
import {simulate,defaults,limits,roles} from './engine.ts'
import {summarize} from './lab.ts'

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
  slot.worker.on('error',error=>{
   const task=slot.task;slot.task=null;slot.busy=false;task?.reject(error)
   spawn();pumpBatchPool()
  })
 }
 spawn();return slot
}
const batchPoolSize=Math.max(1,Math.min(4,cpus().length-1))
for(let i=0;i<batchPoolSize;i++)batchPool.push(startBatchWorker())
function parallelBatch(project,count){
 if(!Number.isInteger(count)||count<1||count>100)return Promise.reject(Error('Request 1–100 matches per chunk'))
 return Promise.all(Array.from({length:count},(_,index)=>new Promise((resolve,reject)=>{
  const seed=(project.seed+index)%2147483648
  batchQueue.push({input:{project,seed},resolve,reject})
  pumpBatchPool()
 })))
}

const files=new Map(['motion.js','auto.js','planner.js','auto-worker.js','search.js','evolve.js','match-worker.js','match2026.js','referee.js','fuel.js'].map(name=>['/'+name,name]).concat([['/miss-daisy.png','miss-daisy.png'],['/robots.js','robots.js'],['/units.js','units.js'],['/training.js','training.js'],['/selfplay.json','selfplay.json'],['/season.js','season.js'],['/arena.js','arena.js'],['/compare.js','compare.js'],['/rebuilt.js','rebuilt.js'],['/','index.html'],['/app.js','app.js'],['/style.css','style.css'],['/field.js','field.js']]))
createServer(async(req,res)=>{
  res.setHeader('Cache-Control','no-store')
  res.setHeader('X-Content-Type-Options','nosniff')
  try{
    const file=files.get(req.url)
    if(file){
      if(file==='miss-daisy.png'){
        res.setHeader('Content-Type','image/png')
        return res.end(readFileSync(new URL(file,import.meta.url)))
      }
      res.setHeader('Content-Type',({'json':'application/json','js':'text/javascript','css':'text/css','html':'text/html'})[file.split('.')[1]]+'; charset=utf-8')
      return res.end(readFileSync(new URL(file,import.meta.url)))
    }
    res.setHeader('Content-Type','application/json')
    if(req.url==='/config')return res.end(JSON.stringify({defaults,limits,roles,season,games}))
    if(req.method!=='POST'||req.headers['content-type']!=='application/json'||!['/match','/batch','/auto'].includes(req.url)){
      res.writeHead(404);return res.end('{}')
    }
    let body=''
    req.setEncoding('utf8')
    for await(const part of req){body+=part;if(body.length>64000)throw Error('Project too large')}
    const {project,count}=JSON.parse(body)
    if(req.url==='/auto'){
      const {frames,events,score}=(project.game.version===2025?simulateReef(project,true,true):simulateSeason(project,true,true))
      return res.end(JSON.stringify({frames,events,score}))
    }
    if(req.url==='/match')return res.end(JSON.stringify(simulate(project)))
    const rows=await parallelBatch(project,count)
    res.end(JSON.stringify({rows,summary:summarize(rows)}))
  }catch(error){res.writeHead(400);res.end(JSON.stringify({error:error.message}))}
}).listen(Number(process.env.DRIVEBASE_PORT||4173),'127.0.0.1',()=>console.log('2D match Sim running at http://127.0.0.1:'+(process.env.DRIVEBASE_PORT||4173)))
for(const name of ['policy.js','learn.js','learn-worker.js'])files.set('/'+name,name)

files.set('/charged-lab.js','charged-lab.js')
files.set('/charged-planner.js','charged-planner.js')

for(const name of ['reefscape.js','reef-policy.js','reef-view.js','reef-planner.js','reef-lab.js'])files.set('/'+name,name)
