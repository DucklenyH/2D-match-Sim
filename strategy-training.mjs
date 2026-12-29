import {Worker,workerData,parentPort,isMainThread} from 'node:worker_threads'
import {mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {randomUUID} from 'node:crypto'
import {trainingGame} from './training-games.js'
import {challengeHall,createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial,stepEvolution,strategyRobot} from './evolution.js'
import {availableParallelism} from 'node:os'
import {once} from 'node:events'

if(!isMainThread&&workerData.trial){
 parentPort.on('message',job=>parentPort.postMessage(playTrial(job,trainingGame(workerData.version).project.game)))
}else if(!isMainThread){
 const {state,parallel}=workerData,field=trainingGame(state.version).project.game
 const pool=parallel?Array.from({length:Number(process.env.DRIVEBASE_TRAINING_WORKERS)||Math.min(12,availableParallelism())},()=>
  new Worker(new URL(import.meta.url),{workerData:{trial:true,version:state.version}})):[]
 // Wait for acknowledgement so a busy server never queues snapshots indefinitely.
 parentPort.on('message',async()=>{
  if(parallel){
   const queues=pool.map(()=>Promise.resolve())
   let next=0
   const play=job=>{
    const index=next++%pool.length
    queues[index]=queues[index].then(async()=>{
     const worker=pool[index]
     worker.postMessage(job)
     const [result]=await once(worker,'message')
     return result
    })
    return queues[index]
   }
   await evaluateChallenger(state,play)
   if(!generationProgress(state))await challengeHall(state,play)
  }else{
   stepEvolution(state,field)
   if(!generationProgress(state))await challengeHall(state,job=>playTrial(job,field))
  }
  parentPort.postMessage(state)
 })
}

function roster(robots,game){
 if(!Array.isArray(robots)||!robots.length||robots.length>32)throw Error('Select 1 to 32 robot concepts.')
 return robots.map(robot=>game.prepareRobot(robot))
}

export function createTraining(root=process.env.DRIVEBASE_SIMULATION_RESULTS_DIR||fileURLToPath(new URL('./simulation-results/',import.meta.url)),game=trainingGame()){
 // REBUILT keeps its original filename so earlier runs still open.
 const file=join(root,game.version===2026?'strategy-training.json':'strategy-training-'+game.version+'.json')
 let run=null,worker=null,error='',savedAt=0
 const folder=()=>join(root,'strategy-replays',run.id)
 function generations(){
  if(!run)return []
  const available=new Set()
  if(run.state.hall)available.add(0)
  try{
   for(const name of readdirSync(folder())){
    if(/^\d+\.json$/.test(name))available.add(parseInt(name,10))
   }
  }catch(e){if(e.code!=='ENOENT')throw e}
  if(run.latest)available.add(run.latest.generation)
  return [...available].filter(n=>n<=run.state.generation).sort((a,b)=>a-b)
 }
 function capture(state){
  const {generation,entries}=state
  run.latest={generation,robots:entries.map(entry=>strategyRobot(entry,entry,game))}
  // Keep recent progress in the checkpoint, thinning long runs to milestones.
  if(generation>100&&generation%10!==0)return
  mkdirSync(folder(),{recursive:true})
  const path=join(folder(),generation+'.json')
  writeFileSync(path+'.tmp',JSON.stringify(run.latest))
  renameSync(path+'.tmp',path)
 }
 try{
  run=JSON.parse(readFileSync(file,'utf8'))
  savedAt=run.savedAt
 }catch(e){
  if(e.code!=='ENOENT')error='Could not read training checkpoint: '+e.message
 }
 function save(next){
  const now=Date.now()
  mkdirSync(root,{recursive:true})
  writeFileSync(file+'.tmp',JSON.stringify({...next,savedAt:now}))
  renameSync(file+'.tmp',file)
  savedAt=now
 }
 function pause(){
  const active=worker
  worker=null
  active?.terminate()
  save(run)
 }
 function start(until){
  if(until!==undefined&&(!Number.isSafeInteger(until)||until<=run.state.generation))throw Error('Choose a later generation.')
  const active=new Worker(new URL(import.meta.url),{workerData:{state:run.state,parallel:until!==undefined}})
  worker=active
  error=''
  active.on('message',state=>{
   if(worker!==active)return
   const completed=state.generation!==run.state.generation
   run.state=state
   try{
    if(completed)capture(state)
    if(state.generation===until){pause();return}
    if(completed||Date.now()-savedAt>=15000||state.matches===1)save(run)
    active.postMessage('next')
   }catch(e){
    error=e.message
    worker=null
    active.terminate()
   }
  })
  active.on('error',e=>{
   if(worker!==active)return
   worker=null
   error=e.message
  })
  active.on('exit',()=>{
   if(worker!==active)return
   worker=null
   error='Training worker stopped unexpectedly.'
  })
  active.postMessage('next')
 }
 return async req=>{
  if(req.method==='POST'){
   if(req.headers['content-type']!=='application/json')throw Error('Expected JSON')
   let body=''
   req.setEncoding('utf8')
   for await(const part of req){
    body+=part
    if(body.length>1024*1024)throw Error('Training roster too large')
   }
   const {action,id,robots,generation,until,hallOfFame,founderGeneration}=JSON.parse(body)
   if(id!==(run?.id??null))throw Error('Training changed in another tab. Refresh to see the current run.')
   if(action==='replay'){
    if(!generations().includes(generation))throw Error('Generation unavailable. Refresh the training list.')
    if(generation===0)return run.state.hall.members[0]
    return run.latest?.generation===generation?run.latest:
     JSON.parse(readFileSync(join(folder(),generation+'.json'),'utf8'))
   }
   if(action==='start'&&!worker){
    if(until!==undefined&&(!Number.isSafeInteger(until)||until<=0))throw Error('Choose a positive generation target.')
    let state
    if(hallOfFame&&founderGeneration!==undefined){
     if(!generations().includes(founderGeneration)||founderGeneration<1)throw Error('Missing founder generation')
     const source=run.latest?.generation===founderGeneration?run.latest:
      JSON.parse(readFileSync(join(folder(),founderGeneration+'.json'),'utf8'))
     state=createEvolution(run.state.entries.map(entry=>entry.robot),game)
     enableHall(state,source.robots,{id:run.id,generation:founderGeneration})
    }else{
     state=createEvolution(roster(robots,game),game)
     if(hallOfFame)enableHall(state)
    }
    const next={id:randomUUID(),state}
    if(run){
     mkdirSync(folder(),{recursive:true})
     writeFileSync(join(folder(),'checkpoint.json'),JSON.stringify(run))
    }
    save(next)
    run=next
    start(until)
   }else if(action==='pause'&&worker)pause()
   else if(action==='resume'&&run&&!worker)start(until)
   else throw Error('Training status changed. Refresh and try again.')
  }else if(req.method!=='GET')throw Error('Unsupported training request')
  if(!run)return {id:null,error}
  const {matches,generation,last,entries,hall,groups}=run.state
  return {
   hall:hall?{source:hall.source,checks:hall.checks,matches:hall.matches,promotions:hall.promotions,
    last:hall.last,champion:hall.members.at(-1).generation}:null,
   id:run.id,running:!!worker,error,savedAt,matches,generation,last,generations:generations(),
   perGeneration:matchesPerGeneration(run.state),progress:generationProgress(run.state),
   ...(groups?{perGenerationIsMinimum:true,groups:{...groups,recent:groups.recent.slice(-20)}}:{}),
   trials:run.state.trials??6,
   entries:entries.map(entry=>({robot:strategyRobot(entry,entry,game),wins:entry.wins,result:entry.result,
    ...(entry.groupActions?{groupActions:entry.groupActions}:{})}))
  }
 }
}
