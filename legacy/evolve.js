import {routine,varyPath} from '../auto.js'
import {choices,checkSeason} from '../season.js'

export function replayProject(game,team,opponents,seed,index){
 const pair=Math.floor(index/2),other=opponents[pair]
 return {game,seed:(seed+pair)%2147483648,robots:index%2?[...other,...team]:[...team,...other]}
}
export function summarizeTeam(team,scores,objective){
 let wins=0,ties=0,points=0,margin=0,rp=0,fouls=0
 scores.forEach((row,j)=>{
  const s=j%2,diff=row[s]-row[1-s]
  wins+=Number(diff>0);ties+=Number(diff===0)
  points+=row[s];margin+=diff;rp+=row[2+s];fouls+=row[4+s]
 })
 const n=scores.length
 return {team,wins,ties,points:points/n,margin:margin/n,rp:rp/n,fouls:fouls/n,n,
  fitness:objective==='rp'?rp:wins+.5*ties,scores}
}
const rank=(a,b)=>b.fitness-a.fitness||b.margin-a.margin||b.rp-a.rp
const pattern=team=>JSON.stringify(team.map(r=>r.name))
export async function evolve(options,run,update){
 const {game,robots,seed,repeat,population,generations,pairs,objective}=options
 if(robots.length<(repeat?1:3))throw Error('Select three robots or allow repeats.')
 if(new Set(robots.map(r=>r.name)).size!==robots.length)throw Error('Robot names must be distinct.')
 for(const r of robots)checkSeason({game,seed,robots:Array(6).fill(r)})
 let state=seed,completed=0
 function pick(items){
  state=(Math.imul(state,1664525)+1013904223)>>>0
  return items[Math.floor(state/4294967296*items.length)]
 }
 const randomRobot=used=>pick(robots.filter(r=>repeat||!used.some(x=>x.name===r.name)))
 function randomTeam(){
  const team=[]
  while(team.length<3)team.push(randomRobot(team))
  return team
 }
 function mutate(r,fresh=false,slot=0){
  const choose=(value,values)=>fresh||pick([0,1,2])===0?pick(values):value
  const active=['Cycle','Rapid','Stockpile','Raid','Overrun']
  const policy=Array.from({length:4},(_,j)=>choose(r.policy?.[j]||r.role,j<2?active:choices.role))
  return {...r,...(r.auto?{autoPath:varyPath(r.autoPath??routine(r,slot),()=>{pick([0]);return state/4294967296})}:{}),role:choose(r.role,active),policy,
   route:r.height>.5652?'Bump':choose(r.route,choices.route),
   source:choose(r.source,choices.source),autoReturn:choose(r.autoReturn,[7,9,11,13]),
   autoClimb:r.auto&&r.level>0?choose(r.autoClimb,[true,false,false]):false,
   returnAt:choose(r.returnAt,[7,10,13,16,20])}
 }
 function child(parents){
  const a=pick(parents),b=pick(parents)
  const team=[]
  for(let j=0;j<3;j++){
   const inherited=pick([a[j],b[j],pick(a)])
   const used=!repeat&&team.some(r=>r.name===inherited.name)
   team.push(mutate(used||pick([0,1,2,3])===0?randomRobot(team):inherited,false,j))
  }
  return team
 }
 const history=[],leaders=[],contenders=[]
 const width=Math.max(population,Math.ceil(robots.length/3))
 let pop=Array.from({length:width},(_,i)=>{
  if(3*i>=robots.length)return randomTeam().map((r,i)=>mutate(r,true,i))
  return [0,1,2].map(j=>robots[(3*i+j)%robots.length])
 })
 // Cover every distinct trio when it fits within the requested population.
 const n=robots.length
 const combinations=repeat?n*(n+1)*(n+2)/6:n*(n-1)*(n-2)/6
 if(combinations<=width){
  let slot=0
  for(let i=0;i<n;i++)for(let j=i+Number(!repeat);j<n;j++)for(let k=j+Number(!repeat);k<n;k++)
   pop[slot++]=[robots[i],robots[j],robots[k]]
 }
 const trainCount=width*generations*pairs*2
 async function evaluate(teams,opponents,start,stage,total){
  const n=2*opponents.length
  const jobs=teams.flatMap(team=>Array.from({length:n},(_,i)=>replayProject(game,team,opponents,start,i)))
  const rows=await run(jobs,()=>update({completed:++completed,stage,total,history}))
  return teams.map((team,i)=>summarizeTeam(team,rows.slice(i*n,i*n+n),objective))
 }
 for(let g=0;g<generations;g++){
  const opponents=Array.from({length:pairs},(_,j)=>j===0&&leaders.length?leaders.at(-1):pick(pop))
  const ranked=(await evaluate(pop,opponents,(seed+g*pairs)%2147483648,'Generation '+(g+1)+' / '+generations,trainCount)).sort(rank)
  history.push({generation:g+1,margin:ranked[0].margin,wins:ranked[0].wins,n:ranked[0].n})
  leaders.push(ranked[0].team)
  contenders.unshift(...ranked.map(r=>r.team))
  const elites=ranked.slice(0,Math.max(2,Math.ceil(width/3))).map(v=>v.team)
  pop=[...elites.slice(0,2)]
  while(pop.length<width)pop.push(child(elites))

 }
 // Validation uses new seeds and a shared pool, including unmodified saved policies.
 const candidates=[],seen=new Set()
 const groups=new Set()
 for(const diverse of [true,false]){
  for(const team of contenders){
   if(candidates.length===4)break
   const group=JSON.stringify(team.map(r=>r.name).sort())
   if(seen.has(pattern(team))||(diverse&&groups.has(group)))continue
   groups.add(group);seen.add(pattern(team));candidates.push(team)
  }
 }
 const opponents=Array.from({length:Math.max(4,pairs*2)},(_,j)=>j%2===0?randomTeam():randomTeam().map((r,i)=>mutate(r,true,i)))
 const start=(seed+1000000)%2147483648
 const originals=candidates.map(team=>team.map(r=>robots.find(o=>o.name===r.name)))
 const total=trainCount+candidates.length*4*opponents.length
 const rows=await evaluate([...candidates,...originals],opponents,start,'Final comparison',total)
 const results=rows.slice(0,candidates.length).map((r,i)=>{
  const base=rows[i+candidates.length]
  return {...(rank(r,base)<=0?r:base),baseline:base,changed:rank(r,base)<0}
 }).sort(rank)
 return {motionVersion:2,game,seed,start,history,opponents,results,objective,repeat,completed,trainCount,selected:robots.map(r=>r.name)}
}
