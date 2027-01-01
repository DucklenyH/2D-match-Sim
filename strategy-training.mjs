import {Worker,workerData,parentPort,isMainThread} from 'node:worker_threads'
import {constants,copyFileSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {randomUUID} from 'node:crypto'
import {trainingGame} from './training-games.js'
import {challengeHall,createEvolution,enableHall,evaluateChallenger,generationProgress,matchesPerGeneration,playTrial,rosterRobots,stepEvolution} from './evolution.js'
import {planSummary} from './alliance-plans.js'
import {availableParallelism} from 'node:os'
import {setTimeout as delay} from 'node:timers/promises'

// Keep each promise paired with its job even when workers finish out of order.
export function trialDispatcher(pool,onFailure=()=>{}){
 if(!pool.length)throw Error('Training needs at least one worker')
 const idle=[...pool],pending=[],busy=new Map()
 let closed=false
 const exits=pool.map((worker,index)=>new Promise(resolve=>{
  worker.on('message',result=>{
   const task=busy.get(worker)
   if(!task)return
   busy.delete(worker)
   task.resolve(result)
   if(pending.length)dispatch(worker,pending.shift())
   else idle.push(worker)
  })
  worker.on('error',error=>fail(error))
  worker.once('exit',code=>{
   resolve()
   if(!closed)fail(Error('Trial worker '+index+' exited unexpectedly (code '+code+')'))
  })
 }))
 function dispatch(worker,task){
  busy.set(worker,task)
  try{worker.postMessage(task.job)}catch(error){fail(error)}
 }
 function play(job){
  return new Promise((resolve,reject)=>{
   if(closed)return reject(Error('Training stopped'))
   const task={job,resolve,reject}
   if(idle.length)dispatch(idle.pop(),task)
   else pending.push(task)
  })
 }
 function close(reason=Error('Training stopped')){
  if(!closed){
   closed=true
   for(const task of [...pending,...busy.values()])task.reject(reason)
   pending.length=0
   busy.clear()
   // A synchronous match finishes before its worker receives this message.
   for(const worker of pool)worker.postMessage('stop')
  }
  return Promise.all(exits)
 }
 function fail(error){
  if(closed)return
  close(error)
  onFailure(error)
 }
 play.close=close
 return play
}

if(!isMainThread&&workerData.trial){
 parentPort.on('message',job=>{
  if(job==='stop')return parentPort.close()
  parentPort.postMessage(playTrial(job,trainingGame(workerData.version).project.game))
 })
}else if(!isMainThread){
 const {state,parallel}=workerData,field=trainingGame(state.version).project.game
 let stopping=false
 const pool=parallel?Array.from({length:Number(process.env.DRIVEBASE_TRAINING_WORKERS)||Math.min(12,availableParallelism())},()=>
  new Worker(new URL(import.meta.url),{workerData:{trial:true,version:state.version}})):[]
 const play=parallel?trialDispatcher(pool,stop):job=>playTrial(job,field)
 async function stop(error){
  if(stopping)return
  stopping=true
  if(error)parentPort.postMessage({trainingError:error.stack||String(error)})
  if(parallel)await play.close()
  parentPort.close()
 }
 // Wait for acknowledgement so a busy server never queues snapshots indefinitely.
 parentPort.on('message',async command=>{
  if(command==='stop')return stop()
  if(stopping)return
  try{
   if(parallel)await evaluateChallenger(state,play)
   else stepEvolution(state,field)
   if(!generationProgress(state))await challengeHall(state,play)
   if(!stopping)parentPort.postMessage(state)
  }catch(error){await stop(error)}
 })
}

function roster(robots,game){
 if(!Array.isArray(robots)||!robots.length||robots.length>32)throw Error('Select 1 to 32 robot concepts.')
 return robots.map(robot=>game.prepareRobot(robot))
}

// Windows refuses to replace a file that backup or antivirus software has open, usually only briefly.
async function replaceFile(from,to){
 for(let wait=25;;wait*=2){
  try{return renameSync(from,to)}catch(e){
   if(wait>800||!['EPERM','EACCES','EBUSY'].includes(e.code))throw e
  }
  await delay(wait)
 }
}

export function createTraining(root=process.env.DRIVEBASE_SIMULATION_RESULTS_DIR||fileURLToPath(new URL('./simulation-results/',import.meta.url)),game=trainingGame()){
 // REBUILT keeps its original filename so earlier runs still open.
 const file=join(root,game.version===2026?'strategy-training.json':'strategy-training-'+game.version+'.json')
 let run=null,worker=null,error='',savedAt=0,draining=null,unreadable=false
 // Commands and worker updates take turns, because a save can pause to retry.
 let queue=Promise.resolve()
 function inTurn(task){
  const result=queue.then(task)
  queue=result.catch(()=>{})
  return result
 }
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
 async function capture(state){
  const {generation}=state
  run.latest={generation,robots:rosterRobots(state,game)}
  // Keep recent progress in the checkpoint, thinning long runs to milestones.
  if(generation>100&&generation%10!==0)return
  mkdirSync(folder(),{recursive:true})
  const path=join(folder(),generation+'.json')
  writeFileSync(path+'.tmp',JSON.stringify(run.latest))
  await replaceFile(path+'.tmp',path)
 }
 try{
  run=JSON.parse(readFileSync(file,'utf8'))
  savedAt=run.savedAt
 }catch(e){
  if(e.code!=='ENOENT'){
   unreadable=true
   error='Could not read training checkpoint: '+e.message+' Starting a new run keeps a copy beside it with "unreadable" in its name.'
  }
 }
 // Copy rather than move, so the original stays in place until the new run is safely saved.
 function keepUnreadable(){
  if(!unreadable)return
  try{
   copyFileSync(file,file.replace(/\.json$/,'.unreadable-'+randomUUID()+'.json'),constants.COPYFILE_EXCL)
  }catch(e){
   if(e.code!=='ENOENT')throw Error('Could not keep the unreadable training checkpoint, so no new run was started: '+e.message,{cause:e})
  }
  unreadable=false
 }
 async function save(next){
  const now=Date.now()
  mkdirSync(root,{recursive:true})
  writeFileSync(file+'.tmp',JSON.stringify({...next,savedAt:now}))
  await replaceFile(file+'.tmp',file)
  savedAt=now
 }
 function stopWorker(){
  const active=worker
  if(!active)return
  worker=null
  draining=new Promise(resolve=>active.once('exit',code=>{
   if(code&&!error)error='Training worker failed during shutdown (code '+code+').'
   draining=null
   resolve()
  }))
  active.postMessage('stop')
 }
 async function pause(){
  stopWorker()
  try{await save(run)}catch(e){
   error||=e.message
   throw e
  }finally{await draining}
 }
 function start(until){
  if(until!==undefined&&(!Number.isSafeInteger(until)||until<=run.state.generation))throw Error('Choose a later generation.')
  const active=new Worker(new URL(import.meta.url),{workerData:{state:run.state,parallel:until!==undefined}})
  worker=active
  error=''
  active.on('message',state=>{
   if(worker!==active)return
   if(state.trainingError){
    error=state.trainingError
    stopWorker()
    return
   }
   inTurn(()=>update(state))
  })
  async function update(state){
   if(worker!==active)return
   const completed=state.generation!==run.state.generation
   run.state=state
   try{
    if(completed)await capture(state)
    if(state.generation===until&&worker===active)return await pause()
    if(completed||Date.now()-savedAt>=15000||state.matches===1)await save(run)
    if(worker===active)active.postMessage('next')
   }catch(e){
    error||=e.message
    if(worker===active)stopWorker()
   }
  }
  active.on('error',e=>{
   if(worker!==active){
    if(draining&&!error)error=e.stack||e.message
    return
   }
   error=e.stack||e.message
   stopWorker()
  })
  active.on('exit',code=>{
   if(worker!==active)return
   worker=null
   error='Training worker stopped unexpectedly (code '+code+').'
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
   const replay=await inTurn(async()=>{
    // A generation target can be reached while another request is arriving.
    if(draining)await draining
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
     keepUnreadable()
     await save(next)
     run=next
     start(until)
    }else if(action==='pause'&&worker)await pause()
    else if(action==='resume'&&run&&!worker)start(until)
    else throw Error('Training status changed. Refresh and try again.')
   })
   if(replay)return replay
  }else if(req.method!=='GET')throw Error('Unsupported training request')
  // A stopped run may still be saving. A running one answers straight away.
  if(!worker)await queue
  if(draining)await draining
  if(!run)return {id:null,error}
  const {matches,generation,last,entries,hall,groups,plans}=run.state,robots=rosterRobots(run.state,game)
  return {
   hall:hall?{source:hall.source,checks:hall.checks,matches:hall.matches,promotions:hall.promotions,
    last:hall.last,champion:hall.members.at(-1).generation}:null,
   id:run.id,running:!!worker,error,savedAt,matches,generation,last,generations:generations(),
   perGeneration:matchesPerGeneration(run.state),progress:generationProgress(run.state),
   ...(groups?{perGenerationIsMinimum:true,groups:{...groups,recent:groups.recent.slice(-20)}}:{}),
   ...(plans?{perGenerationIsMinimum:true,plans:planSummary(plans,game.alliancePlans)}:{}),
   trials:run.state.trials??6,
   entries:entries.map((entry,i)=>({robot:robots[i],wins:entry.wins,result:entry.result,
    ...(entry.groupActions?{groupActions:entry.groupActions}:{})}))
  }
 }
}
