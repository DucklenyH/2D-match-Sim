// Run offline with Node 24. No server, training state or filesystem output.
import assert from 'node:assert/strict'
import {availableParallelism} from 'node:os'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
import {Worker, isMainThread, parentPort, workerData} from 'node:worker_threads'
import {once} from 'node:events'

const [yearText,mode='speed',countText='100',threads='1',reference]=process.argv.slice(2)
const year=Number(workerData?.yearText??yearText), count=Number(countText)
const workers=threads==='all'?availableParallelism():Number(threads)
const root=process.env.MATCH_SOURCE||new URL('../',import.meta.url)
const source=(dir,file)=>dir instanceof URL?new URL(file,dir):pathToFileURL(resolve(dir,file))

async function engine(dir){
 const load=file=>import(source(dir,file))
 const {gameProject}=await load('games.js')
 const {trainingGame,hasTraining}=await load('training-games.js')
 const game=hasTraining(year)?trainingGame(year):null
 const simulate=game?.simulate??(year===2023?(await load('chargedup.js')).simulateCharged:null)
 assert.ok(simulate,'Missing benchmark adapter')
 const projects=[gameProject(year),gameProject(year)]
 if(game){
  let seed=42
  const random=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  projects[1].robots=projects[1].robots.map(r=>({...game.prepareRobot(r),[game.policyKey]:game.initialPolicy(random)}))
 }else projects[1].robots[0].role='Defense'
 // Play the same seed twice, swapping complete alliances and human plans.
 const fixtures=projects.flatMap(p=>{
  const swapped={...p,robots:[...p.robots.slice(3),...p.robots.slice(0,3)]}
  if(Array.isArray(p.outpost))swapped.outpost=[...p.outpost].reverse()
  return [p,swapped]
 })
 return {fixtures,simulate}
}

function match(simulate,fixtures,i,record=false,trace=false){
 const p={...fixtures[i%4],seed:(42+7919*Math.floor(i/2))%2147483648}
 const actions=[]
 const result=simulate(p,record,false,{actionOnly:!record,onDecision(id,{action}){
  if(trace)actions.push([id,action])
  else if(id===0)actions[action]=(actions[action]??0)+1
 }})
 return {result,actions}
}

async function verify(){
 assert.ok(reference,'Pass the unchanged source directory as the last argument')
 const before=await engine(reference), after=await engine(root)
 assert.deepStrictEqual(after.fixtures,before.fixtures)
 for(let i=0;i<count;i++){
  for(const record of [false,true]){
   if(record&&i>=4)continue
   const run=e=>{
    const output=match(e.simulate,structuredClone(e.fixtures),i,record,true)
    // Separate runs have distinct closures. Compare their next draws after play ends.
    if(year===2026)for(const bot of output.result.bots){
     for(const key of ['aim','climb','eject'])bot[key]=Array.from({length:4},()=>bot[key]())
    }
    return output
   }
   assert.deepStrictEqual(run(after),run(before),'Mismatch in match '+i+', record='+record)
  }
 }
 console.log({year,headless:count,replays:Math.min(count,4),exact:true})
}

async function speed(){
 const started=performance.now(),pool=[]
 try{
  const {fixtures,simulate}=await engine(root)
  if(workers>1)for(let i=0;i<workers;i++){
   const worker=new Worker(new URL(import.meta.url),{workerData:{yearText}})
   pool.push({worker,ready:once(worker,'message')})
  }
  await Promise.all(pool.map(slot=>slot.ready))
  if(!pool.length)for(let i=0;i<4;i++)match(simulate,fixtures,i)
  const warm=performance.now()
  let next=0,points=0,busyMs=0
  if(pool.length)await Promise.all(pool.map(async({worker})=>{
   while(next<count){
    const i=next++
    const response=once(worker,'message')
    worker.postMessage(i)
    const [{score,elapsed}]=await response
    busyMs+=elapsed
    points+=score[0]+score[1]
   }
  }))
  else for(let i=0;i<count;i++){
   const {score}=match(simulate,fixtures,i).result
   points+=score[0]+score[1]
  }
  const ms=performance.now()-warm
  console.log({year,workers,count,points,startAndWarmMs:warm-started,ms,matchesPerSecond:1000*count/ms,
   workerMatchFraction:pool.length?busyMs/(ms*workers):undefined})
 }finally{await Promise.all(pool.map(({worker})=>worker.terminate()))}
}

if(!isMainThread){
 const {fixtures,simulate}=await engine(root)
 for(let i=0;i<4;i++)match(simulate,fixtures,i)
 parentPort.on('message',i=>{
  const start=performance.now()
  const {score}=match(simulate,fixtures,i).result
  parentPort.postMessage({score,elapsed:performance.now()-start})
 })
 parentPort.postMessage('ready')
}else{
 assert.ok(Number.isSafeInteger(count)&&count>0&&Number.isSafeInteger(workers)&&workers>0&&workers<=availableParallelism())
 if(mode==='verify')await verify()
 else if(mode==='speed')await speed()
 else throw Error('Use speed or verify')
}
