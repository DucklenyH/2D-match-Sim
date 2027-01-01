import {Worker,isMainThread,parentPort} from 'node:worker_threads'
import {availableParallelism} from 'node:os'
import {writeFileSync,readFileSync} from 'node:fs'
import {season} from '../season.js'
import {simulateSeason} from '../match2026.js'

// These are hypothetical design alternatives, not official specs or inferred costs.
const designs={
 Standard:{},
 Hopper:{capacity:36,throughput:4,height:.66,level:1},
 Sprinter:{capacity:14,speed:4.7,acceleration:5,intake:.12,level:1},
 Shooter:{capacity:22,throughput:8,accuracy:.88,speed:3.4,level:1},
 Collector:{capacity:26,intake:.095,throughput:5,accuracy:.76,level:1},
 Climber:{capacity:16,level:3,dockTime:4,throughput:4},
}
const baseline=season.robots.slice(0,3)
const clone=structuredClone
const popSize=12,generations=8
let state=341
function pick(list){
 state=(Math.imul(state,1664525)+1013904223)>>>0
 return list[Math.floor(list.length*state/4294967296)]
}
const actions=['Cycle','Stockpile','Rapid','Raid']
function mutate(team,mixed,fresh=false){
 return team.map((r,i)=>{
  const gene=(v,options)=>fresh||pick([0,1,2,3])===0?pick(options):v
  const design=mixed?gene(r.name.split(' ')[0],Object.keys(designs)):'Standard'
  const bot={...baseline[i],...designs[design],name:design+' '+(i+1)}
  bot.route=bot.height>.5652?'Bump':gene(r.route,['Trench','Bump'])
  bot.source=gene(r.source,['Home first','Neutral'])
  bot.autoClimb=gene(r.autoClimb,[true,false,false])
  bot.autoReturn=gene(r.autoReturn,[7,9,11])
  bot.returnAt=gene(r.returnAt,[8,11,14,17])
  bot.role=gene(r.role,actions)
  bot.policy=Array.from({length:4},(_,j)=>gene(r.policy?.[j]||r.role,j<2?actions:[...actions,'Defense','Hybrid']))
  return bot
 })
}
function play({a,b,seed}){
 const m=simulateSeason({...season,seed,robots:[...a,...b]},false)
 if(m.remaining+m.bots.reduce((s,b)=>s+b.load,0)!==504)throw Error('FUEL imbalance')
 return [m.score[0],m.score[1],...m.results.map(r=>r.rp),...m.results.map(r=>r.credit)]
}
if(!isMainThread)parentPort.on('message',job=>parentPort.postMessage(play(job)))
else await run()

async function run(){
 const workers=Array.from({length:Math.min(5,Math.max(1,availableParallelism()-2))},()=>new Worker(new URL(import.meta.url)))
 let total=0
 const history=[]
 async function evaluate(teams,rivals,seed){
  const jobs=[]
  for(const a of teams)for(const [i,b] of rivals.entries()){
   jobs.push({a,b,seed:seed+i},{a:b,b:a,seed:seed+i})
  }
  let next=0
  const scores=[]
  await Promise.all(workers.map(async w=>{
   while(next<jobs.length){
    const j=next++
    scores[j]=await new Promise((resolve,reject)=>{
     const done=x=>{w.off('error',reject);resolve(x)}
     w.once('error',reject);w.once('message',done);w.postMessage(jobs[j])
    })
   }
  }))
  total+=jobs.length
  const n=2*rivals.length
  return teams.map((team,k)=>{
   let wins=0,points=0,against=0,rp=0,cost=0,ties=0
   const raw=scores.slice(n*k,n*(k+1))
   raw.forEach((v,j)=>{
    const side=j%2
    points+=v[side];against+=v[1-side];rp+=v[2+side];cost+=v[5-side]
    wins+=Number(v[side]>v[1-side]);ties+=Number(v[side]===v[1-side])
   })
   const fitness=(wins+.5*ties+.003*(points-against)+.025*rp)/n
   return {team,n,wins,ties,points:points/n,against:against/n,rp:rp/n,cost:cost/n,fitness,raw}
  })
 }
 function progress(stage){
  console.log(stage,total)
  writeFileSync('training-progress.json',JSON.stringify({stage,total,history}))
 }
 try{
  if(process.argv.includes('--final')){
   const data=JSON.parse(readFileSync(new URL('./selfplay.json',import.meta.url)))
   await finals(data,evaluate)
   return
  }
  if(process.argv.includes('--benchmark')){
   const existing=JSON.parse(readFileSync(new URL('./selfplay.json',import.meta.url)))
   total=3088
   await benchmark(existing,evaluate)
   return
  }
  const finalists=[baseline]
  for(const mixed of [false,true]){
   const track=mixed?'Design + strategy':'Strategy only'
   let pop=Array.from({length:popSize},()=>mutate(baseline,mixed,true))
   let archive=[baseline]
   for(let g=0;g<generations;g++){
    const rivals=[baseline,archive.at(-1),pick(archive),pick(pop),pick(pop),pick(pop)]
    const ranked=(await evaluate(pop,rivals,12000+g*100+(mixed?1000:0))).sort((a,b)=>b.fitness-a.fitness)
    const top=ranked[0]
    archive.push(top.team)
    history.push({track,generation:g+1,wins:top.wins,n:top.n,margin:top.points-top.against,team:top.team})
    progress(track+' · generation '+(g+1))
    const parents=ranked.slice(0,4).map(r=>r.team)
    pop=parents.slice(0,2)
    while(pop.length<popSize)pop.push(mutate([0,1,2].map(i=>pick(parents)[i]),mixed))
   }
   finalists.push(...archive.slice(-3))
  }
  const validationOpponents=Array.from({length:16},()=>mutate(baseline,true,true))
  const validation=await evaluate(finalists,validationOpponents,80000)
  const best=start=>validation.slice(start,start+3).sort((a,b)=>b.fitness-a.fitness)[0].team
  progress('Validation')
  const fixed=best(1),mixed=best(4)
  const held=Array.from({length:80},(_,i)=>i%5===0?baseline:mutate(baseline,true,true))
  const results=await evaluate([baseline,fixed,mixed],held,94000)
  const duel=await evaluate([mixed],Array(40).fill(fixed),97000)
  const output={version:1,source:'TU22',seed:341,total,designs,history,validation,results,duel:duel[0],held}
  await benchmark(output,evaluate)
  progress('Complete')
 }finally{await Promise.all(workers.map(w=>w.terminate()))}
}

async function benchmark(data,evaluate){
 // Unchanged learned roles, replacing hardware only. Same stress panel for every row.
 const fixed=data.results[1].team,mixed=data.results[2].team
 const opponents=[baseline,fixed,mixed,...data.validation.slice(1).map(x=>x.team),...data.history.slice(0,5).map(x=>x.team)]
 const stress=Array.from({length:70},(_,j)=>opponents[j%opponents.length])
 const variants=[baseline,fixed,mixed]
 const names=['Original','Learned standard','Learned mixed']
 for(const [name,d] of Object.entries(designs)){
  names.push(name+' × 3')
  variants.push(mixed.map((r,i)=>({...r,...Object.fromEntries(['height','capacity','speed','acceleration','intake','throughput','accuracy','level','dockTime'].map(k=>[k,d[k]??baseline[i][k]])),name:name+' '+(i+1),route:d.height>.5652?'Bump':r.route})))
 }
 data.stress={names,opponents,rows:await evaluate(variants,stress,110000)}
 data.total=4348
 await finals(data,evaluate)
 console.log('Stress panel',data.stress.rows.map(r=>r.wins))
}

async function finals(data,evaluate){
 const top=data.stress.rows.slice(3).sort((a,b)=>b.fitness-a.fitness)[0].team
 const teams=[data.results[1].team,data.results[2].team,top]
 const foes=Array.from({length:80},(_,j)=>teams[j%2])
 data.finals={rows:await evaluate([top],foes,120000),opponents:teams.slice(0,2)}
 data.total=4508
 data.seeds={held:94000,duel:97000,stress:110000,finals:120000}
 writeFileSync(new URL('./selfplay.json',import.meta.url),JSON.stringify(data))
 console.log('Final test',data.finals.rows[0].wins)
}
