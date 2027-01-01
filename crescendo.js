import {crescendoLineup} from './crescendo-robots.js'
import {crescendoActions,crescendoChoice,validCrescendoPolicy} from './crescendo-policy.js'
// Rules: 2024 Game Manual, sections 5 to 7. Sources and assumptions are in CRESCENDO.md.
// SI internally. Positions are "local": x is the distance from an alliance's own wall and
// y runs from the SOURCE guardrail to the AMP guardrail. Blue mirrors red across the centre line.
const W=16.54,H=8.21,wing=5.82
export const crescendoField={width:W,height:H,wing,start:1.93,
 speaker:{x:0,y:5.548},amp:{x:1.84,y:H},podium:{x:3.36,y:4.105},stage:{x:4.867,y:4.105},
 spikes:[4.106,5.553,7.001].map(y=>({x:2.896,y})),centres:[.753,2.429,4.106,5.782,7.458].map(y=>({x:W/2,y}))}
const {speaker,amp,podium,stage,spikes,centres}=crescendoField
export const crescendoTiming={auto:15,teleopStart:18,teleopEnd:153,end:158}
export const crescendoPoints={leave:2,autoAmp:2,autoSpeaker:5,amp:1,speaker:2,amplified:5,park:1,onstage:3,spotlit:4,harmony:2,trap:5,foul:2,techFoul:5}
export const crescendoNotes={total:107,source:45}
export const crescendoChoices={role:['Balanced','Shooter','Amp cycler','Feeder','Thief','Defense','Ferry shooter'],
 autoPlan:['Adaptive','Near notes','Centre race','Preload only'],endgame:['None','Climb','Trap']}
export const crescendoRanges={size:[.6,1],height:[.4,1.22],speed:[.5,6],acceleration:[.5,10],skill:[.1,1],intake:[.05,3],sourceTime:[.2,5],
 throughput:[.2,10],accuracy:[0,1],alignment:[.05,4],shotRange:[1.4,7.5],movingShot:[0,4],ampTime:[0,5],ampAccuracy:[0,1],passAccuracy:[0,1],
 dockTime:[1,30],dockChance:[0,1],trapTime:[.5,15],trapChance:[0,1],harmony:[0,1],failure:[0,1],recovery:[1,30],returnAt:[3,35]}
export const crescendoHardware=['ampTime','ampAccuracy','passAccuracy','shotRange','movingShot','sourceTime','trapTime','trapChance','harmony','height']
export const crescendoStrategy=['role','auto','autoPlan','autoPath','preload','endgame','returnAt','crescendoTuning','learnedCrescendoPolicy']
export const crescendo={game:{version:2024,name:'CRESCENDO',width:W,height:H,auto:15,teleop:135,endgame:20},seed:42,robots:crescendoLineup}
// Model assumptions calibrated against 270 championship playoff alliance scores.
export const crescendoAssumptions={contactCalls:.3,bumperGrip:.6,autoPickup:.86}
const autoActions=['shoot','spike','centre','move','wait']

export function checkCrescendo(p){
 if(p?.game?.version!==2024||!Array.isArray(p.robots)||p.robots.length!==6)throw Error('CRESCENDO requires six robots.')
 for(const key of ['width','height','auto','teleop','endgame'])if(p.game[key]!==crescendo.game[key])throw Error('Use the manual-backed CRESCENDO field and match timing.')
 if(!Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647)throw Error('Invalid match seed.')
 for(const r of p.robots){
  if(typeof r?.name!=='string'||!r.name.trim()||r.name.length>36)throw Error('Use a robot name of 1–36 characters.')
  for(const [key,[min,max]] of Object.entries(crescendoRanges))if(!Number.isFinite(r[key])||r[key]<min||r[key]>max)throw Error('Invalid CRESCENDO robot '+key)
  for(const [key,options] of Object.entries(crescendoChoices))if(!options.includes(r[key]))throw Error('Invalid CRESCENDO '+key)
  if(r.capacity!==1||![0,1].includes(r.preload)||typeof r.auto!=='boolean')throw Error('Start with zero or one NOTE. Robots may hold one NOTE.')
  const tuning=r.crescendoTuning
  if(tuning!==undefined&&(!Array.isArray(tuning)||tuning.length!==3||!tuning.every(v=>Number.isFinite(v)&&v>=0&&v<=1)))throw Error('Invalid CRESCENDO controller settings.')
  if(r.learnedCrescendoPolicy!==undefined&&!validCrescendoPolicy(r.learnedCrescendoPolicy))throw Error('Invalid learned CRESCENDO policy.')
  if(r.autoPath===undefined)continue
  if(!Array.isArray(r.autoPath)||r.autoPath.length>24)throw Error('AUTO supports up to 24 commands.')
  for(const c of r.autoPath){
   if(!autoActions.includes(c?.action))throw Error('Unknown AUTO command.')
   const inside=Number.isFinite(c.x)&&Number.isFinite(c.y)&&c.x>=.5&&c.x<=W/2-.5&&c.y>=.5&&c.y<=H-.5
   if(c.action==='move'&&!inside||c.action==='shoot'&&c.x!==undefined&&!inside)throw Error('Keep AUTO waypoints on your half of the field.')
   if(c.action==='spike'&&![0,1,2].includes(c.slot)||c.action==='centre'&&![0,1,2,3,4].includes(c.slot))throw Error('Choose a staged NOTE.')
   if(c.action==='wait'&&!(c.seconds>=0&&c.seconds<=15))throw Error('Wait must be 0–15 seconds.')
  }
 }
}

const clamp=(v,min,max)=>Math.max(min,Math.min(max,v))
const span=(x,y)=>Math.sqrt(x*x+y*y)
const gap=(a,b)=>span(a.x-b.x,a.y-b.y)
export const toWorld=(p,side)=>({x:side?W-p.x:p.x,y:p.y})
const spots=[{x:1.45,y:6.85},{x:1.42,y:5.548},{x:1.45,y:2.7}]
export const crescendoStart=i=>toWorld(spots[i%3],+(i>=3))
// Each SOURCE wall cuts a corner at the far end of the field.
const sourceWall={x:15.63,y:.565},wallIn={x:-.5,y:.866}
const sourceDepth=(p,side)=>((side?W-p.x:p.x)-sourceWall.x)*wallIn.x+(p.y-sourceWall.y)*wallIn.y
const inSourceZone=(p,r,side)=>sourceDepth(p,side)<.48+r&&(side?W-p.x:p.x)>14
const inAmpZone=(p,r,side)=>(side?W-p.x:p.x)-r<3.3&&p.y+r>H-.45
const inStageZone=(p,r,side)=>span((side?W-p.x:p.x)-stage.x,p.y-stage.y)<1.85+r
const atPodium=(p,r,side)=>span((side?W-p.x:p.x)-podium.x,p.y-podium.y)<r+.26
const chains=[0,2,4].map(k=>{
 const a=k*Math.PI/3,at=d=>({x:stage.x+Math.cos(a)*d,y:stage.y+Math.sin(a)*d})
 return {hang:at(.95),approach:at(1.72)}
})

// Obstacles are circles: SUBWOOFERS, truss legs, and the STAGE core for robots over 28 in.
export function crescendoSolids(height=0){
 const near=[{...speaker,x:.05,r:.87},{...podium,r:.16},{x:5.62,y:5.41,r:.16},{x:5.62,y:2.8,r:.16},...(height>.71?[{...stage,r:.95}]:[])]
 return [...near,...near.map(o=>({...o,x:W-o.x}))]
}
const inside=(p,r)=>p.x>=r&&p.x<=W-r&&p.y>=r&&p.y<=H-r&&sourceDepth(p,0)>=r&&sourceDepth(p,1)>=r
const graphs=new Map()
function graph(size,height){
 const r=Math.ceil(size/2*20)/20+.02,key=r+(height>.71?'t':'')
 if(graphs.has(key))return graphs.get(key)
 const solids=crescendoSolids(height).map(o=>({...o,r:o.r+r})),nodes=[]
 const clear=p=>solids.every(o=>gap(p,o)>=o.r)
 for(const o of solids)for(let k=0;k<10;k++){
  const p={x:o.x+Math.cos(k*Math.PI/5)*(o.r+.12),y:o.y+Math.sin(k*Math.PI/5)*(o.r+.12)}
  if(inside(p,r)&&clear(p))nodes.push(p)
 }
 const n=nodes.length,cost=new Float64Array(n*n).fill(Infinity),next=new Int16Array(n*n).fill(-1)
 for(let i=0;i<n;i++)for(let j=0;j<n;j++)if(i===j||visible(nodes[i],nodes[j],solids)){cost[i*n+j]=gap(nodes[i],nodes[j]);next[i*n+j]=j}
 for(let k=0;k<n;k++)for(let i=0;i<n;i++)for(let j=0;j<n;j++){
  const d=cost[i*n+k]+cost[k*n+j]
  if(d<cost[i*n+j]-1e-9){cost[i*n+j]=d;next[i*n+j]=next[i*n+k]}
 }
 // Scratch space belongs to this synchronous graph search. Paths only retain nodes.
 const value={solids,nodes,cost,next,targets:new Int16Array(n),distances:new Float64Array(n)}
 graphs.set(key,value)
 return value
}
function visible(a,b,solids){
 const dx=b.x-a.x,dy=b.y-a.y,length=dx*dx+dy*dy
 for(const o of solids){
  const ox=o.x-a.x,oy=o.y-a.y,along=ox*dx+oy*dy,u=along<=0?0:along>=length?1:along/length
  const px=ox-u*dx,py=oy-u*dy,near=px*px+py*py,from=ox*ox+oy*oy,r2=o.r*o.r
  // A robot already touching an obstacle may still leave it.
  if(near<r2-.012&&near<from-.012)return false
 }
 return true
}
export function crescendoRoute(start,end,size,height=0){
 const {solids,nodes,cost,next,targets,distances}=graph(size,height)
 if(visible(start,end,solids))return [end]
 const n=nodes.length
 let count=0
 for(let j=0;j<n;j++){
  const p=nodes[j]
  if(visible(p,end,solids)||visible(end,p,solids)){
   targets[count]=j;distances[count++]=gap(p,end)
  }
 }
 let best=Infinity,a=-1,b=-1
 for(let i=0;i<n;i++){
  if(!visible(start,nodes[i],solids))continue
  const di=gap(start,nodes[i])
  for(let k=0;k<count;k++){
   const j=targets[k],d=di+cost[i*n+j]+distances[k]
   if(d<best){best=d;a=i;b=j}
  }
 }
 if(a<0)return [end]
 const path=[nodes[a]]
 while(a!==b){a=next[a*n+b];path.push(nodes[a])}
 path.push(end)
 return path
}

// Split the staged NOTES so partners never plan for the same one.
export function crescendoAuto(robots,side){
 const taken=new Set(),plans=[]
 const mates=robots.slice(side*3,side*3+3)
 const near=mates.findIndex(r=>r.autoPlan==='Near notes'&&!r.autoPath)
 const automatic=[1,0,2].find(i=>mates[i].autoPlan==='Adaptive'&&!mates[i].autoPath&&mates[i].auto)
 const plan=mates.map((r,i)=>r.autoPlan!=='Adaptive'?r.autoPlan:near<0&&i===automatic?'Near notes':r.shotRange>=3.4?'Centre race':'Preload only')
 const claim=(action,slots)=>slots.filter(slot=>!taken.has(action+slot)&&taken.add(action+slot)).map(slot=>({action,slot}))
 for(const r of mates)for(const c of r.autoPath??[])if(c.slot!==undefined)taken.add(c.action+c.slot)
 for(const i of [1,0,2]){
  const r=mates[i]
  if(r.autoPath){plans[i]=structuredClone(r.autoPath);continue}
  const steps=[{action:'shoot'}]
  if(plan[i]==='Near notes')for(const c of claim('spike',[[2,1,0],[1,2,0],[0,1,2]][i]))steps.push(c,{action:'shoot'})
  if(plan[i]==='Centre race'){
   const order=[[4,3,2],[2,3,1],[0,1,2]][i].filter(slot=>!taken.has('centre'+slot)).slice(0,2)
   for(const c of claim('centre',order))steps.push(c,{action:'shoot'})
  }
  if(plan[i]==='Preload only')steps.push({action:'move',x:3.4,y:[7.1,6.4,1.6][i]})
  plans[i]=steps
 }
 return plans
}

function stream(seed){
 return ()=>{
  seed=(seed+0x6d2b79f5)>>>0
  let x=Math.imul(seed^(seed>>>15),seed|1)
  x^=x+Math.imul(x^(x>>>7),x|61)
  return ((x^(x>>>14))>>>0)/4294967296
 }
}
const [SOURCE,TIDY,CENTRE,STEAL,SPEAK,AMPED,AMP,FERRY,MARK,CHOKE,CLIMB,TRAP]=crescendoActions.map((_,i)=>i)
const regionAction=[TIDY,CENTRE,STEAL]
const regionOf=x=>x<wing?0:x<=W-wing?1:2
const passAim={x:1.7,y:6.55}
const local=b=>b.side?W-b.x:b.x
const defending=o=>o.act===MARK||o.act===CHOKE

// Partner counts are halves, loose NOTES quarters. Empty opponents within 6 m
// of the usual landing spot raise risk linearly, regardless of their current plan.
export function crescendoPartners(b,bots,floor,air){
 const s=b.side,aim=toWorld(passAim,s)
 const present=o=>!o.docked&&o.action!=='Recovering'
 const active=o=>present(o)&&o.act!==CLIMB&&o.act!==TRAP
 const allies=bots.filter(o=>o.side===s&&o!==b&&active(o))
 const free=allies.filter(o=>!o.load&&!defending(o))
 const claimed=p=>free.some(o=>o.act===TIDY&&o.target===p)
 const loose=floor.filter(p=>(s?W-p.x:p.x)<wing&&!claimed(p))
 let stealRisk=0
 for(const o of bots)if(o.side!==s&&present(o)&&!o.load)stealRisk=Math.max(stealRisk,1-gap(o,aim)/6)
 return {
  incomingPasses:Math.min(1,air.filter(f=>f.side===s&&f.kind==='pass').length/2),
  freeReceivers:free.filter(o=>local(o)<wing+1.5&&o.act!==TIDY).length/2,
  alliesCollectingWing:free.filter(o=>o.act===TIDY&&floor.includes(o.target)).length/2,
  unclaimedWing:Math.min(1,loose.length/4),stealRisk,
  alliesShooting:allies.filter(o=>o.load&&(o.act===SPEAK||o.act===AMPED)).length/2,
  alliesStealing:free.filter(o=>o.act===STEAL).length/2
 }
}

export function crescendoResults(state,score){
 return [0,1].map(s=>({total:score[s],...state.points[s],notes:{...state.scored[s]},amplifications:state.amplifications[s],
  onstage:state.onstage[s],harmonyCount:state.harmony[s],passes:state.passes[s],stolen:state.stolen[s],
  melody:(state.scored[s].autoSpeaker??0)+(state.scored[s].autoAmp??0)+state.scored[s].amp+
   state.scored[s].speaker+state.scored[s].amplified>=25,
  ensemble:state.points[s].stage>=10&&state.onstage[s]>=2})).map((r,s)=>{
   const bonus=[r.melody,r.ensemble]
   return {...r,bonus,rp:bonus.filter(Boolean).length+(score[s]>score[1-s]?2:score[s]===score[1-s]?1:0)}
  })
}

export function simulateCrescendo(project,record=true,autoOnly=false,learning=null){
 checkCrescendo(project)
 const robots=project.robots,dt=.05,{auto:autoEnd,teleopStart,teleopEnd,end}=crescendoTiming,total=autoOnly?18:end
 const score=[0,0],events=[],frames=[],air=[]
 const both=make=>[make(),make()]
 const state={points:both(()=>({leave:0,autoNotes:0,teleopNotes:0,stage:0,credit:0})),scored:both(()=>({autoSpeaker:0,autoAmp:0,amp:0,speaker:0,amplified:0,trap:0})),
  bank:[0,0],bankedAt:[0,0],ampUntil:[-1,-1],ampCount:[0,0],amplifications:[0,0],onstage:[0,0],harmony:[0,0],passes:[0,0],stolen:[0,0],out:0}
 const supply=[0,1].map(s=>crescendoNotes.source+robots.slice(s*3,s*3+3).filter(r=>!r.preload).length)
 let ids=0,t=0
 const note=(p,extra)=>({id:ids++,x:p.x,y:p.y,...extra})
 const floor=[...[0,1].flatMap(s=>spikes.map((p,slot)=>note(toWorld(p,s),{staged:'spike'+s+slot}))),...centres.map((p,slot)=>note(p,{staged:'centre'+slot}))]
 const order=stream(project.seed^0x72b94a2d)
 const plans=[0,1].flatMap(side=>crescendoAuto(robots,side))
 const chainUse=[0,1].map(()=>[0,1,2].map(()=>({trapped:false})))
 const bots=robots.map((r,i)=>{
  const random=k=>stream(project.seed^Math.imul(i*7+k,0x9e3779b9)),repair=random(1)
  return {...crescendoStart(i),i,side:+(i>=3),r:r.size/2,angle:i<3?0:Math.PI,v:0,vx:0,vy:0,wantX:0,wantY:0,load:r.preload,
   action:'Ready',intent:'',reason:'',points:0,auto:0,scored:0,collected:0,missed:0,passed:0,stolen:0,fouls:0,docked:false,trapped:false,time:{},
   act:-1,next:0,elapsed:0,route:null,goal:null,step:0,cmd:0,left:false,chain:-1,lane:-1,target:null,mark:-1,backOff:0,staged:false,waiting:0,bumped:-9,blocked:null,
   shot:random(2),luck:random(3),fails:repair()<r.failure?teleopStart+repair()*120:Infinity}
 })
 const pair=[...Array(36)].map(()=>({touching:false,since:0,quiet:0,called:-99}))
 const cruise=r=>Math.max(.3,r.speed*r.skill)
 const emit=(i,msg)=>{if(record)events.push({i,msg,tick:Math.round(t*10)})}
 const amplified=s=>t<state.ampUntil[s]&&state.ampCount[s]<4
 const loose=p=>({x:clamp(p.x,.25,W-.25),y:clamp(p.y,.25,H-.25)})
 function drop(p){
  const q=loose(p)
  for(const s of [0,1]){const d=sourceDepth(q,s);if(d<.25){q.x+=(s?-1:1)*wallIn.x*(.25-d);q.y+=wallIn.y*(.25-d)}}
  floor.push(note(q))
 }
 function award(s,points,kind,i=-1){
  score[s]+=points;state.points[s][kind]+=points
  if(i>=0){bots[i].points+=points;if(t<teleopStart)bots[i].auto+=points}
 }
 const referee=stream(project.seed^0x1d872b41)
 function foul(i,points,rule){
  // Officials do not call every contact. See the calibration in CRESCENDO.md.
  if(points>2&&referee()>crescendoAssumptions.contactCalls)return
  bots[i].fouls++
  award(1-bots[i].side,points,'credit')
  emit(i,rule+' · '+points+' points to opponent')
 }
 function snap(){
  if(!record)return
  frames.push({t,score:[...score],phase:t<autoEnd?0:t<teleopStart?1:t<teleopEnd-20?2:t<teleopEnd?3:4,supply:[...supply],bank:[...state.bank],
   amplified:[0,1].map(s=>amplified(s)?state.ampUntil[s]-t:0),pieces:floor.map(p=>[p.x,p.y,'Note',p.id]),
   flight:air.map(f=>{const u=clamp((t-f.start)/(f.land-f.start),0,1);return [f.x+(f.tx-f.x)*u,f.y+(f.ty-f.y)*u,f.kind,f.id]}),
   traps:chainUse.map(c=>c.map(x=>x.trapped)),scored:state.scored.map(x=>({...x})),out:state.out,
   bots:bots.map(b=>({x:b.x,y:b.y,angle:b.angle,v:b.v,load:b.load,action:b.action,intent:b.intent,reason:b.reason,points:b.points,
    collected:b.collected,scored:b.scored,missed:b.missed,passed:b.passed,stolen:b.stolen,fouls:b.fouls,docked:b.docked,trapped:b.trapped}))})
 }

 function distanceTo(b,p){return gap(b,p)*1.08}
 const seconds=(b,p)=>distanceTo(b,p)/cruise(robots[b.i])
 // The nearest unclaimed NOTE in each region: own wing, neutral zone, opponent's wing.
 function survey(b){
  const best=[null,null,null],near=[Infinity,Infinity,Infinity],count=[0,0,0]
  for(const p of floor){
   const region=regionOf(b.side?W-p.x:p.x)
   count[region]++
   if(b.skip===p&&t<b.skipUntil)continue
   const d=gap(b,p)
   if(d>=near[region]||bots.some(o=>o!==b&&o.side===b.side&&o.target===p&&gap(o,p)<d+1))continue
   best[region]=p;near[region]=d
  }
  return {best,near,count}
 }
 function shotChance(r,distance){return distance>r.shotRange+.01?0:r.accuracy*(1-.2*(distance/r.shotRange)**2)}
 // Trade travel against accuracy, and use PODIUM protection when a defender is close.
 function shotSpot(b){
  const r=robots[b.i],s=b.side,x=local(b),here=span(x,b.y-speaker.y)
  const defended=bots.some(o=>o.side!==s&&gap(o,b)<2.2)
  let best=null,value=Infinity
  const consider=(px,py,bonus=0)=>{
   if(px<b.r+.05||px>wing-b.r||py>H-.5-b.r||py<b.r+.9||span(px,py-speaker.y)<b.r+1)return
   const distance=span(px,py-speaker.y)
   const cost=span(px-x,py-b.y)/cruise(r)+(1-shotChance(r,distance))*7-bonus
   if(cost>=value)return
   if(span(px-stage.x,py-stage.y)<1.35||[podium,{x:5.62,y:5.41},{x:5.62,y:2.8}].some(o=>span(px-o.x,py-o.y)<b.r+.18))return
   value=cost;best={x:px,y:py}
  }
  if(here<=r.shotRange*.96)consider(x,b.y,.15)
  const bearing=Math.atan2(b.y-speaker.y,x)
  for(const part of [.45,.65,.8,.95]){
   const d=Math.max(1.45,r.shotRange*part)
   for(const turn of [0,-.35,.35,-.8,.8])consider(Math.cos(bearing+turn)*d,speaker.y+Math.sin(bearing+turn)*d)
  }
  consider(podium.x-.2-b.r,podium.y,defended?1.4:0)
  consider(1.5,speaker.y)
  return toWorld(best??{x:1.5,y:speaker.y},s)
 }
 // Two robots fit side by side at the SOURCE. Others wait clear of them.
 const sourceSpot=b=>{
  const lane=b.lane>=0?[-.47,.47][b.lane]:0,out=b.lane===-2?b.r+1.5:b.r+.09
  return toWorld({x:sourceWall.x+wallIn.x*out+wallIn.y*lane,y:sourceWall.y+wallIn.y*out-wallIn.x*lane},b.side)
 }
 const ampSpot=b=>toWorld(b.lane===-2?{x:amp.x+1.5,y:H-b.r-1.2}:{x:amp.x,y:H-b.r-.03},b.side)
 // Reserve a loading or AMP position on approach, so partners queue instead of shoving.
 function reserve(b,places,center){
  if(b.lane>=0)return
  if(gap(b,toWorld(center,b.side))>2.8){b.lane=-1;return}
  const used=bots.filter(o=>o!==b&&o.side===b.side&&o.act===b.act&&o.lane>=0).map(o=>o.lane)
  const free=[0,1].slice(0,places).filter(k=>!used.includes(k))
  if(!free.length){b.lane=-2;return}
  b.lane=free.length===2&&gap(b,sourceSpot({...b,lane:1}))<gap(b,sourceSpot({...b,lane:0}))?1:free[0]
 }
 function ferrySpot(b){
  const limit=W-wing-b.r-.12
  return toWorld({x:Math.min(local(b),limit),y:clamp(b.y,.9,H-.7)},b.side)
 }
 function chooseChain(b,trap){
  // HARMONY needs a partner who already hangs. A chain in use by a climbing partner is taken.
  const r=robots[b.i],used=[0,0,0]
  for(const o of bots)if(o!==b&&o.side===b.side&&o.chain>=0)used[o.chain]+=o.docked?1:2
  let best=-1,value=Infinity
  chains.forEach((c,k)=>{
   if(trap&&chainUse[b.side][k].trapped)return
   const shared=used[k]>0
   if(shared&&(trap||r.harmony<.5||used[k]>1))return
   const cost=gap(b,toWorld(c.approach,b.side))-(shared?6:0)
   if(cost<value){value=cost;best=k}
  })
  return best
 }
 const canTrap=b=>robots[b.i].trapChance>0&&robots[b.i].dockChance>0&&chainUse[b.side].some((c,k)=>!c.trapped&&!bots.some(o=>o!==b&&o.side===b.side&&o.chain===k))
 function feasible(b,seen){
  const r=robots[b.i],left=teleopEnd-t,free=!b.load,allies=bots.filter(o=>o!==b&&o.side===b.side)
  return [free&&supply[b.side]>0,free&&!!seen.best[0],free&&!!seen.best[1],free&&!!seen.best[2],!free,!free,!free&&r.ampTime>0,
   !free&&r.passAccuracy>0&&local(b)>wing+.4,free,free&&!allies.some(o=>o.act===CHOKE),left<40,left<40&&!free&&canTrap(b)]
 }
 function features(b,seen,partners){
  const s=b.side,allies=bots.filter(o=>o.side===s&&o!==b),enemies=bots.filter(o=>o.side!==s),left=teleopEnd-t
  const near=d=>1-Math.min(1,d/10),share=list=>list.length/2
  return [1,local(b)/W,b.y/H,left/135,Math.max(0,1-left/25),clamp((score[s]-score[1-s])/50,-1,1),state.bank[s]/2,+amplified(s),+amplified(1-s),state.bank[1-s]/2,
   Math.min(1,seen.count[0]/4),Math.min(1,seen.count[1]/5),Math.min(1,seen.count[2]/4),...seen.near.map(near),near(gap(b,sourceSpot(b))),
   share(allies.filter(o=>o.load)),share(allies.filter(o=>o.staged)),share(allies.filter(o=>o.act===AMP)),share(allies.filter(defending)),
   share(allies.filter(o=>o.act===FERRY)),share(allies.filter(o=>!defending(o)&&!o.docked&&local(o)<wing)),
   enemies.filter(o=>o.load).length/3,enemies.filter(o=>o.staged).length/3,near(Math.min(...enemies.map(o=>gap(o,b)))),robots[b.i].shotRange/7.5,
   near(span(local(b),b.y-speaker.y)),share(allies.filter(o=>o.chain>=0)),
   // Reserve the original sameAction column. crescendoChoice fills both action-specific inputs.
   0,...(partners?[partners.incomingPasses,partners.freeReceivers,partners.alliesCollectingWing,partners.unclaimedWing,
    partners.stealRisk,partners.alliesShooting,partners.alliesStealing]:[])]
 }
 // Built-in controller: compare expected points per second for each legal activity.
 function adaptive(b,seen,allowed,tuning,partners){
  const r=robots[b.i],s=b.side,left=teleopEnd-t,[ampFocus,defence,ferry]=tuning??[.5,.35,.5]
  const allies=bots.filter(o=>o!==b&&o.side===s)
  const chain=chains[0].approach,toChain=seconds(b,toWorld(chain,s))
  const trapping=r.endgame==='Trap'&&r.trapChance>0
  const lead=Math.max(r.returnAt,toChain+r.alignment+r.dockTime+2.5+(trapping&&b.load?r.trapTime:0))
  if(left<=lead){
   if(b.load&&trapping&&allowed[TRAP])return [TRAP,'Climb and score the TRAP before time expires']
   const quick=b.load&&!trapping&&seconds(b,shotSpot(b))+1<left-toChain-r.dockTime-1
   if(!quick)return [CLIMB,r.endgame==='None'?'Park in the STAGE ZONE':'Reach a chain before time expires']
  }
  const bestOf=list=>list.reduce((a,c)=>c[1]>a[1]?c:a)
  if(b.load){
   if(trapping&&allowed[TRAP]&&left<lead+5)return [TRAP,'Keep this NOTE for the TRAP']
   const spot=shotSpot(b),toShoot=seconds(b,spot)+r.alignment+1/r.throughput
   const incoming=allies.filter(o=>o.act===AMP&&o.load).length,need=amplified(s)?0:2-state.bank[s]-incoming
   const soon=amplified(s)||state.bank[s]===2||need<=0
   const p=shotChance(r,span(b.side?W-spot.x:spot.x,spot.y-speaker.y))
   const back=gap(spot,sourceSpot(b))/cruise(r)
   const roles={Shooter:[1.35,.8,.8],'Amp cycler':[.9,1.6,.7],Feeder:[.8,.9,2.4]}[r.role]??[1,1,1]
   const speak=(soon?5:2)*p/(toShoot+back)*roles[0]
   const options=[[soon&&!amplified(s)?AMPED:SPEAK,speak,soon?'Score while the SPEAKER is AMPLIFIED':'Score before the next AMPLIFICATION']]
   if(allowed[AMP]){
    const at=ampSpot(b),time=seconds(b,at)+r.alignment+r.ampTime+gap(at,sourceSpot(b))/cruise(r)
    options.push([AMP,(need>0&&left>16?1+8*ampFocus:.6)*r.ampAccuracy/time*roles[1],need>0?'Fill the AMP for the next AMPLIFICATION':'Add one AMP point'])
   }
   if(allowed[FERRY]){
    const receivers=allies.filter(o=>!defending(o)&&!o.docked&&o.act!==FERRY&&local(o)<W-wing).length
    const at=ferrySpot(b),time=seconds(b,at)+r.alignment+.4+gap(at,sourceSpot(b))/cruise(r)
    const backlog=seen.count[0]<3?1:.3
    let preference=roles[2]
    if(r.role==='Ferry shooter'){
     // 1678's dedicated ferry shot maps make passing a primary option when a partner can use it.
     const {freeReceivers,incomingPasses,stealRisk}=partners??crescendoPartners(b,bots,floor,air)
     preference=freeReceivers&&seen.count[0]+2*incomingPasses<2?3*(1-stealRisk):0
    }
    if(left>14&&preference)options.push([FERRY,(receivers?4*ferry:.3)*r.passAccuracy*backlog/time*.5*preference,'Pass over the field so partners make shorter trips'])
   }
   const choice=bestOf(options)
   if(choice[0]===AMPED&&t-b.waiting>7&&b.staged)choice[0]=SPEAK
   return [choice[0],choice[2]]
  }
  const feeder=r.role==='Feeder'?.55:1
  const finish=p=>(Math.max(0,gap(p,toWorld(speaker,s))-r.shotRange))/cruise(r)
  const options=[]
  const worth=[1.1,1,r.role==='Thief'?2:1.05]
  seen.best.forEach((p,k)=>{
   if(p)options.push([regionAction[k],worth[k]*5/(seconds(b,p)+r.intake+finish(p)+2),['Collect a loose or passed NOTE near home','Collect a NOTE from the neutral zone','Take a NOTE the opponents passed or missed'][k]])
  })
  if(allowed[SOURCE]){
   const at=sourceSpot(b)
   options.push([SOURCE,5/(seconds(b,at)+r.sourceTime+finish(at)*feeder+2),'Collect a NOTE from the SOURCE'])
  }
  const enemies=bots.filter(o=>o.side!==s&&!o.docked)
  const alone=allies.some(defending)?.35:1
  const threat=enemies.some(o=>o.load&&gap(o,b)<3.2)
  let guard=(r.role==='Defense'?1.4:.12+(amplified(1-s)&&threat?.5:0))*(.25+1.5*defence)*alone
  if(left<16)guard*=.3
  const travellers=enemies.filter(o=>!o.load&&(o.side?W-o.x:o.x)>wing).length
  options.push([allowed[CHOKE]&&travellers>=2?CHOKE:MARK,guard,travellers>=2?'Slow trips to the opposing SOURCE':'Pressure an opponent carrying a NOTE'])
  const choice=bestOf(options)
  return [choice[0],choice[2]]
 }
 // Finished or impossible activities are replaced at once; others wait for the next decision.
 function interrupted(b){
  const a=b.act
  return a<0||(a<=STEAL||a===MARK||a===CHOKE?b.load>0:a!==CLIMB&&!b.load)||a===SOURCE&&!supply[b.side]||a>=TIDY&&a<=STEAL&&!floor.includes(b.target)
 }
 function decide(b){
  if(b.chain>=0&&b.elapsed>0&&b.staged)return
  if(t<b.next&&!interrupted(b))return
  const seen=survey(b),allowed=feasible(b,seen),r=robots[b.i]
  const learned=r.learnedCrescendoPolicy
  let action,why
  if(learned){
   const partners=learned.version===2?crescendoPartners(b,bots,floor,air):null
   const adviser=partners&&learned.adviser
   const advised=adviser?adaptive(b,seen,allowed,adviser==='default'?undefined:adviser,partners)[0]:-1
   // Slow climbers may leave before the learned policies' 40-second climb window.
   if(advised>=0)allowed[advised]=true
   const choice=crescendoChoice(learned,features(b,seen,partners),allowed,b.act,learning?.random,advised)
   learning?.onDecision?.(b.i,choice)
   action=choice.action;b.next=t+(learned.version===1?2:learned.interval)
  }else{[action,why]=adaptive(b,seen,allowed,r.crescendoTuning);b.next=t+.5}
  if(action!==b.act){
   b.elapsed=0;b.staged=false;b.waiting=t;b.route=null;b.spot=null;b.target=null;b.mark=-1;b.chain=-1;b.lane=-1
  }
  b.act=action
  b.intent=(learned?'Learned · ':'')+crescendoActions[action]
  if(record)b.reason=why??explain(b,action,seen)
  if(action<=STEAL)b.target=action===SOURCE?null:seen.best[action-TIDY]
 }
 function explain(b,action,seen){
  const bank=state.bank[b.side]+' of 2 AMP NOTES banked'
  return [supply[b.side]+' NOTES left at the SOURCE',seen.count[0]+' loose in our wing',seen.count[1]+' in the neutral zone',seen.count[2]+' in the opposing wing',
   amplified(b.side)?'SPEAKER is AMPLIFIED':bank,amplified(b.side)?'SPEAKER is AMPLIFIED':bank,bank,'Passing to shorten the next trip','Pressure the opponent most likely to score',
   'Guard the lane to the opposing SOURCE',Math.ceil(teleopEnd-t)+' s left','Holding a NOTE with '+Math.ceil(teleopEnd-t)+' s left'][action]
 }

 function show(b,label){b.action=label;b.time[label]=(b.time[label]||0)+dt}
 // Drive toward a goal. finalSpeed lets robots intake or shoot without a full stop.
 function drive(b,goal,label,{reach=.09,finalSpeed=0,direct=false,limit=Infinity}={}){
  const r=robots[b.i]
  if(!b.route||!b.goal||gap(goal,b.goal)>.2){b.route=direct?[goal]:crescendoRoute(b,goal,r.size,r.height);b.goal={x:goal.x,y:goal.y};b.step=0}
  let point=b.route[b.step]
  while(b.step<b.route.length-1&&gap(b,point)<.3)point=b.route[++b.step]
  let dx=point.x-b.x,dy=point.y-b.y,d=span(dx,dy)
  if(b.step===b.route.length-1&&d<=reach){b.wantX=b.wantY=0;return true}
  let remaining=d
  for(let k=b.step+1;k<b.route.length;k++)remaining+=gap(b.route[k-1],b.route[k])
  const speed=Math.min(limit,cruise(r),Math.sqrt(finalSpeed**2+2*r.acceleration*.8*Math.max(0,remaining-reach*.5)))
  d||=1;dx/=d;dy/=d
  for(const o of bots){
   if(direct||o===b||o.i===b.mark||remaining<.7)continue
   const ax=o.x-b.x,ay=o.y-b.y,m=span(ax,ay),safe=b.r+o.r+.75
   if(m>safe||ax*dx+ay*dy<=.05)continue
   const across=ax*dy-ay*dx
   if(Math.abs(across)>b.r+o.r+.1)continue
   const k=(across<-.04||across<.04&&b.i<o.i?-1:1)*(safe-m)*1.7/(m||1)
   dx-=ay*k;dy+=ax*k
  }
  const m=span(dx,dy)||1
  b.wantX=dx/m*speed;b.wantY=dy/m*speed
  show(b,label)
  return false
 }
 function pickUp(b,p){
  const k=floor.indexOf(p)
  if(k<0)return false
  floor.splice(k,1)
  b.load=1;b.collected++;b.act=-1;b.elapsed=0;b.route=null;b.target=null
  if(regionOf(local({side:b.side,x:p.x}))===2){b.stolen++;state.stolen[b.side]++;emit(b.i,'Took a NOTE from the opposing wing')}
  return true
 }
 function fetch(b,p,label){
  const d=gap(b,p)
  if(d>b.r+.12){drive(b,p,label,{reach:.05,finalSpeed:2});b.elapsed=0;return}
  drive(b,p,'Intaking',{reach:.05,limit:1.6})
  b.elapsed+=dt
  if(b.elapsed>=robots[b.i].intake)pickUp(b,p)
 }
 function launch(b,kind,x,y,speed,extra){
  b.load=0
  air.push({id:ids++,kind,x:b.x,y:b.y,tx:x,ty:y,start:t,land:t+gap(b,{x,y})/speed+.12,i:b.i,side:b.side,auto:t<autoEnd,...extra})
  b.act=-1;b.elapsed=0;b.staged=false;b.route=null;b.spot=null
 }
 function fire(b){
  const r=robots[b.i],distance=span(local(b),b.y-speaker.y)
  const pressured=t-b.bumped<.35
  const hit=b.shot()<shotChance(r,distance)*(pressured?.72:1)*(b.v>.6?.97:1)
  if(!hit)b.missed++
  launch(b,'speaker',toWorld(speaker,b.side).x,speaker.y,13,{hit})
 }
 function shoot(b,wait){
  const r=robots[b.i],s=b.side
  if(!b.spot||b.blocked!==null&&t-b.blocked>1){b.spot=shotSpot(b);b.blocked=null;b.route=null}
  const distance=span(local(b),b.y-speaker.y)
  const moving=r.movingShot>0&&distance<=r.shotRange*.93&&local(b)<wing-b.r&&distance>b.r+1
  const arrived=drive(b,b.spot,moving?'Aiming on the move':'Driving to shoot',moving?{limit:r.movingShot}:{})
  if(!arrived&&!moving){b.elapsed=0;b.staged=false;return}
  b.face=Math.atan2(speaker.y-b.y,toWorld(speaker,s).x-b.x)
  b.staged=true
  if(t-b.bumped<dt*1.5)b.elapsed=Math.max(0,b.elapsed-dt)
  else b.elapsed+=dt
  if(b.elapsed<r.alignment+1/r.throughput){show(b,'Aiming');return}
  if(t<autoEnd){fire(b);return}
  if(!amplified(s)){
   if(state.bank[s]===2&&(!wait||readyToAmplify(b)))pressAmp(s)
   else if(wait){show(b,'Waiting for AMPLIFICATION');return}
  }
  fire(b)
 }
 // The HUMAN PLAYER waits until enough NOTES are close to use the 10 seconds well.
 function readyToAmplify(b){
  const mates=bots.filter(o=>o.side===b.side&&o.load&&(o.staged||local(o)<wing+2)&&(o.act===SPEAK||o.act===AMPED)).length
  const nearby=floor.filter(p=>regionOf(b.side?W-p.x:p.x)===0).length
  return mates+Math.min(3,nearby)>=2||t-state.bankedAt[b.side]>4||teleopEnd-t<14
 }
 function pressAmp(s){
  state.bank[s]=0;state.ampUntil[s]=t+10;state.ampCount[s]=0;state.amplifications[s]++
  emit(s*3,'SPEAKER AMPLIFIED')
 }
 function climb(b,trap){
  const r=robots[b.i],s=b.side
  if(r.endgame==='None'&&!trap||r.dockChance===0){
   if(drive(b,toWorld({x:stage.x-1.95,y:stage.y+[1.1,-1.2,-2.1][b.i%3]},s),'Returning to park',{reach:.2}))show(b,'Parked')
   return
  }
  if(b.chain<0||trap&&chainUse[s][b.chain].trapped){b.chain=chooseChain(b,trap);b.elapsed=0;b.staged=false;b.route=null}
  if(b.chain<0){
   if(drive(b,toWorld({x:stage.x-1.95,y:stage.y},s),'Returning to park',{reach:.2}))show(b,'Parked')
   return
  }
  const c=chains[b.chain],shared=bots.some(o=>o!==b&&o.side===s&&o.docked&&o.chain===b.chain)
  if(!b.staged){
   if(!drive(b,toWorld(c.approach,s),'Returning to the STAGE',{reach:.14}))return
   b.staged=true;b.route=null
  }
  const offset=shared?{x:Math.sin(b.chain*2*Math.PI/3)*.8,y:-Math.cos(b.chain*2*Math.PI/3)*.8}:{x:0,y:0}
  if(!shared&&!drive(b,toWorld({x:c.hang.x+offset.x,y:c.hang.y+offset.y},s),'Lining up with the chain',{reach:.08,direct:true}))return
  b.face=Math.atan2(stage.y-b.y,toWorld(stage,s).x-b.x)
  b.elapsed+=dt
  show(b,'Climbing')
  if(b.elapsed<r.alignment+r.dockTime)return
  b.elapsed=0
  if(b.luck()<r.dockChance*(shared?r.harmony:1)){
   b.docked=true;b.trapAt=trap&&b.load?t+r.trapTime:Infinity;b.sharing=shared
   emit(b.i,shared?'ONSTAGE in HARMONY':'ONSTAGE')
  }else{b.staged=false;b.route=null;emit(b.i,'Climb attempt slipped')}
 }
 const zones=(p,r,s)=>inSourceZone(p,r,s)||inAmpZone(p,r,s)
 function defend(b,choke){
  const foe=1-b.side,late=teleopEnd-t<23
  const foeX=o=>foe?W-o.x:o.x
  if(b.mark<0||t>=b.nextMark){
   let best=-Infinity,mark=-1
   for(const o of bots){
    if(o.side!==foe||o.docked)continue
    const x=foeX(o),bound=choke?(x>8.6?2:-1.5)+(o.load?0:.6):o.load*2+o.staged*1.2+(x<9?.6:0)
    const value=bound-gap(o,b)*.32-(bots.some(a=>a!==b&&a.side===b.side&&a.mark===o.i)?2:0)+(o.i===b.mark?.7:0)
    if(value>best){best=value;mark=o.i}
   }
   b.mark=mark;b.nextMark=t+.6
  }
  const o=bots[b.mark]
  if(!o){show(b,'Watching');b.wantX=b.wantY=0;return}
  const goal=o.load?toWorld(speaker,foe):sourceSpot(o)
  let x=goal.x-o.x,y=goal.y-o.y,m=span(x,y)||1
  const danger=zones(o,o.r+.95,foe)||atPodium(o,o.r+.8,foe)&&!late||late&&inStageZone(o,o.r+b.r,foe)
  const spacing=danger?b.r+o.r+.75:t<b.backOff?b.r+o.r+1.4:b.r+o.r-.05
  // Lead the opponent so the block arrives where the opponent is going.
  const lead=danger?0:Math.min(.35,gap(b,o)*.2)
  let target={x:o.x+o.vx*lead+x/m*spacing,y:o.y+o.vy*lead+y/m*spacing}
  if(choke&&foeX(o)<8.6&&!o.load)target=toWorld({x:12.6,y:2.1},foe)
  // Stay out of the opponents' SOURCE, AMP and late-match STAGE zones.
  const out=sourceDepth(target,foe)-(o.r*2+.5+b.r)
  if(out<0&&foeX(target)>13.4){target.x+=(foe?-1:1)*wallIn.x*-out;target.y+=wallIn.y*-out}
  if(foeX(target)<3.5+b.r)target.y=Math.min(target.y,H-.5-o.r*2-b.r)
  if(late){
   const centre=toWorld(stage,foe),d=gap(target,centre)||1
   if(d<2.05+b.r){target.x=centre.x+(target.x-centre.x)/d*(2.1+b.r);target.y=centre.y+(target.y-centre.y)/d*(2.1+b.r)}
  }
  target={x:clamp(target.x,b.r+.05,W-b.r-.05),y:clamp(target.y,b.r+.05,H-b.r-.05)}
  if(t>=(b.replan??0)){b.route=null;b.replan=t+.25}
  if(drive(b,target,choke?'Guarding the SOURCE lane':'Defending',{reach:.06,finalSpeed:1.5}))show(b,'Defending')
 }
 function perform(b){
  const r=robots[b.i]
  switch(b.act){
   case SOURCE:{
    reserve(b,2,sourceWall)
    if(!drive(b,sourceSpot(b),'Driving to SOURCE',{reach:b.elapsed?.24:.12})){b.elapsed=0;return}
    if(b.lane<0){show(b,'Waiting');return}
    b.face=b.side?Math.atan2(-wallIn.y,wallIn.x):Math.atan2(-wallIn.y,-wallIn.x)
    b.elapsed+=dt;show(b,'Loading')
    if(b.elapsed>=r.sourceTime&&supply[b.side]>0){supply[b.side]--;b.load=1;b.collected++;b.act=-1;b.elapsed=0;b.route=null}
    return
   }
   case TIDY:case CENTRE:case STEAL:fetch(b,b.target,b.act===STEAL?'Stealing a NOTE':'Collecting');return
   case SPEAK:case AMPED:shoot(b,b.act===AMPED);return
   case AMP:{
    reserve(b,1,amp)
    if(!drive(b,ampSpot(b),'Driving to AMP',{reach:b.elapsed?.2:.1})){b.elapsed=0;return}
    if(b.lane<0){show(b,'Waiting');return}
    b.face=Math.PI/2;b.elapsed+=dt;show(b,'Scoring AMP')
    if(b.elapsed<r.alignment+r.ampTime)return
    const hit=b.shot()<r.ampAccuracy
    if(!hit)b.missed++
    launch(b,'amp',b.x,H,6,{hit});return
   }
   case FERRY:{
    const s=b.side
    if(!b.spot)b.spot=ferrySpot(b)
    const rolling=local(b)<=W-wing-b.r-.05
    if(!drive(b,b.spot,'Driving to pass',rolling?{limit:r.movingShot||1.2}:{finalSpeed:1})&&!rolling){b.elapsed=0;return}
    b.elapsed+=dt;show(b,'Passing')
    const aim=toWorld(passAim,s)
    b.face=Math.atan2(aim.y-b.y,aim.x-b.x)
    if(b.elapsed<r.alignment+.25||local(b)>W-wing-b.r)return
    const spread=.35+(1-r.passAccuracy)*3.2,angle=b.shot()*2*Math.PI,far=Math.sqrt(b.shot())*spread
    b.passed++;state.passes[s]++
    launch(b,'pass',clamp(aim.x+Math.cos(angle)*far*1.5,.3,W-.3),clamp(aim.y+Math.sin(angle)*far,.3,H-.3),10,{hit:true});return
   }
   case MARK:case CHOKE:defend(b,b.act===CHOKE);return
   case CLIMB:case TRAP:climb(b,b.act===TRAP)
  }
 }
 function runAuto(b){
  const s=b.side,c=plans[b.i][b.cmd],done=()=>{b.cmd++;b.checked=false;b.elapsed=0;b.route=null;b.spot=null;b.staged=false}
  b.intent=c?'AUTO · '+(c.action==='shoot'?'Score in the SPEAKER':c.action==='spike'?'Collect WING NOTE '+(c.slot+1):c.action==='centre'?'Race for centre NOTE '+(c.slot+1):c.action):'AUTO complete'
  b.reason='Programmed route'
  if(!c){show(b,'AUTO complete');return}
  if(c.action==='wait'){b.elapsed+=dt;show(b,'Waiting');if(b.elapsed>=c.seconds)done()}
  else if(c.action==='move'){if(drive(b,toWorld(c,s),'Driving',{reach:.2,finalSpeed:1}))done()}
  else if(c.action==='shoot'){
   if(!b.load){done();return}
   if(c.x!==undefined)b.spot??=toWorld(c,s)
   shoot(b,false)
   if(!b.load)done()
  }else{
   const p=floor.find(p=>p.staged===(c.action==='spike'?'spike'+s:'centre')+c.slot),at=toWorld((c.action==='spike'?spikes:centres)[c.slot],s)
   if(b.load||!p&&gap(b,at)<1.8){done();return}
   // Bumpers stay on our half, which avoids G405 contact calls.
   if(p){
    if(gap(b,p)<b.r+.13&&b.elapsed===0&&!b.checked){
     b.checked=true
     if(b.luck()>crescendoAssumptions.autoPickup){delete p.staged;emit(b.i,'AUTO pickup missed');done();return}
    }
    fetch(b,p,c.action==='spike'?'Collecting':'Racing to the centre line')
    if(b.load){done();b.cmd=Math.min(b.cmd,plans[b.i].length)}
   }else drive(b,at,'Racing to the centre line',{reach:1.7,finalSpeed:2})
  }
 }
 function move(b){
  const r=robots[b.i],dx=b.wantX-b.vx,dy=b.wantY-b.vy,change=span(dx,dy),k=change?Math.min(1,r.acceleration*dt/change):0
  b.vx+=dx*k;b.vy+=dy*k;b.x+=b.vx*dt;b.y+=b.vy*dt
  b.v=span(b.vx,b.vy)
  const face=b.face??(b.v>.3?Math.atan2(b.vy,b.vx):b.angle)
  b.angle+=clamp(Math.atan2(Math.sin(face-b.angle),Math.cos(face-b.angle)),-7*dt,7*dt)
 }
 const solidSets=robots.map(r=>crescendoSolids(r.height))
 function contain(b){
  if(b.docked)return
  const onChain=b.chain>=0&&b.staged
  for(const o of solidSets[b.i]){
   if(onChain&&o.r===.95)continue
   const dx=b.x-o.x,dy=b.y-o.y,min=o.r+b.r-(onChain?.12:0)
   if(dx*dx+dy*dy>=min*min)continue
   const d=span(dx,dy)||1,vn=(b.vx*dx+b.vy*dy)/d
   b.x=o.x+dx/d*min;b.y=o.y+dy/d*min
   if(vn<0){b.vx-=vn*dx/d;b.vy-=vn*dy/d}
  }
  for(const s of [0,1]){
   const depth=sourceDepth(b,s)
   if(depth<b.r){b.x+=(s?-1:1)*wallIn.x*(b.r-depth);b.y+=wallIn.y*(b.r-depth)}
  }
  b.x=clamp(b.x,b.r,W-b.r);b.y=clamp(b.y,b.r,H-b.r)
 }
 function collide(){
  for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
   const a=bots[i],b=bots[j],dx=b.x-a.x,dy=b.y-a.y,min=a.r+b.r,link=pair[i*6+j],square=dx*dx+dy*dy
   if(square>=(min+.12)**2){
    if(link.touching&&(link.quiet+=dt)>.6)link.touching=false
    continue
   }
   if(square>=min*min)continue
   const d=Math.sqrt(square)||.01,nx=dx/d,ny=dy/d,over=min-d
   if(a.docked&&b.docked)continue
   const share=a.docked?0:b.docked?1:.5
   a.x-=nx*over*share;a.y-=ny*over*share;b.x+=nx*over*(1-share);b.y+=ny*over*(1-share)
   const closing=(a.vx-b.vx)*nx+(a.vy-b.vy)*ny
   if(closing>0){a.vx-=closing*nx*share;a.vy-=closing*ny*share;b.vx+=closing*nx*(1-share);b.vy+=closing*ny*(1-share)}
   if(a.side!==b.side){
    // Bumpers grip, so an opponent cannot simply slide along a block.
    const slide=((a.vx-b.vx)*-ny+(a.vy-b.vy)*nx)*crescendoAssumptions.bumperGrip
    a.vx+=slide*ny*share;a.vy-=slide*nx*share;b.vx-=slide*ny*(1-share);b.vy+=slide*nx*(1-share)
   }
   contain(a);contain(b)
   if(a.side===b.side)continue
   a.bumped=b.bumped=t
   for(const o of [a,b])if(o.load)o.blocked??=t
   if(!link.touching){link.touching=true;link.since=t}
   link.quiet=0
   const held=t-link.since
   for(const [off,victim] of [[a,b],[b,a]]){
    // Defenders release before the G420 five-count.
    if(off.mark===victim.i&&held>3.2&&t>off.backOff)off.backOff=t+1.6
    if(held>5&&off.mark===victim.i){foul(off.i,2,'G420 pin');link.since=t}
    if(t-link.called<4)continue
    const zone=victim.side,late=teleopEnd-t<20
    if(t<autoEnd){
     if((off.side?W-off.x:off.x)-off.r>W/2){link.called=t;foul(off.i,5,'G405 AUTO contact')}
    }else if(victim.docked||late&&(inStageZone(off,off.r,zone)||inStageZone(victim,victim.r,zone))){link.called=t;foul(off.i,10,'G424 STAGE protection')}
    else if(zones(off,off.r,zone)||zones(victim,victim.r,zone)){link.called=t;foul(off.i,5,'G423 SOURCE or AMP protection')}
    else if(!late&&atPodium(victim,victim.r,zone)){link.called=t;foul(off.i,5,'G422 PODIUM protection')}
   }
  }
 }
 function landNotes(){
  for(let k=air.length-1;k>=0;k--){
   const f=air[k]
   if(t<f.land)continue
   air.splice(k,1)
   const s=f.side,b=bots[f.i],tally=state.scored[s]
   if(f.kind==='pass')drop({x:f.tx,y:f.ty})
   else if(!f.hit){
    if(f.kind==='speaker'&&b.shot()<.1){state.out++;continue}
    drop(toWorld(f.kind==='amp'?{x:amp.x+b.shot()-.5,y:H-.9}:{x:1.2+b.shot()*2.2,y:speaker.y+(b.shot()-.5)*3.4},s))
   }else if(f.kind==='amp'){
    if(f.auto){award(s,2,'autoNotes',f.i);tally.autoAmp++}else{award(s,1,'teleopNotes',f.i);tally.amp++}
    if(!amplified(s)&&state.bank[s]<2&&++state.bank[s]===2)state.bankedAt[s]=t
    b.scored++
   }else{
    if(f.auto){award(s,5,'autoNotes',f.i);tally.autoSpeaker++}
    else if(amplified(s)){award(s,5,'teleopNotes',f.i);tally.amplified++;state.ampCount[s]++}
    else{award(s,2,'teleopNotes',f.i);tally.speaker++}
    b.scored++
   }
  }
 }
 function assess(){
  const spot=stream(project.seed^0x5f356495)
  for(const s of [0,1]){
   const team=bots.filter(b=>b.side===s),used=[0,0,0]
   for(const b of team){
    const lit=spot()<.13
    if(b.docked){state.onstage[s]++;award(s,lit?4:3,'stage',b.i);if(used[b.chain]++){state.harmony[s]++;award(s,2,'stage',b.i)}}
    else if(inStageZone(b,b.r,s))award(s,1,'stage',b.i)
   }
  }
 }

 snap()
 const steps=Math.round(total/dt)
 for(let tick=0;tick<steps;tick++){
  t=tick*dt
  const auto=t<autoEnd-1e-9,teleop=t>=teleopStart-1e-9&&t<teleopEnd-1e-9
  if(tick===Math.round(autoEnd/dt))for(const b of bots){b.act=-1;b.elapsed=0;b.route=b.spot=b.target=null;b.staged=false}
  landNotes()
  const flip=order()<.5
  for(let k=0;k<6;k++){
   const b=bots[flip?5-k:k],r=robots[b.i]
   b.wantX=b.wantY=0;b.face=undefined
   if(b.docked){
    b.vx=b.vy=b.v=0
    if(t>=b.trapAt){
     b.trapAt=Infinity
     const slot=chainUse[b.side][b.chain]
     b.load=0
     if(!slot.trapped&&b.luck()<r.trapChance){slot.trapped=b.trapped=true;b.scored++;state.scored[b.side].trap++;award(b.side,5,'stage',b.i);emit(b.i,'NOTE in TRAP')}
     else{b.missed++;drop({x:b.x,y:b.y})}
    }
    show(b,b.trapAt<Infinity&&teleop?'Scoring TRAP':'ONSTAGE')
   }else if(t>=b.fails&&t<b.fails+r.recovery)show(b,'Recovering')
   else if(auto){if(r.auto)runAuto(b);else show(b,'AUTO disabled')}
   else if(teleop){decide(b);perform(b)}
   else show(b,t<teleopStart?'Transition':'Final')
   if(b.action==='Recovering'||!auto&&!teleop)b.staged=b.staged&&b.chain>=0
  }
  if(auto||teleop){
   for(const b of bots)if(!b.docked){move(b);contain(b)}
   collide()
  }else for(const b of bots)b.vx=b.vy=b.v=0
  if(auto)for(const b of bots)if(!b.left&&local(b)-b.r>crescendoField.start){b.left=true;award(b.side,2,'leave',b.i)}
  t=(tick+1)*dt
  if(tick===steps-1){landNotes();if(!autoOnly)assess()}
  if(tick%2===1)snap()
 }
 const results=crescendoResults(state,score)
 const inventory={supply:[...supply],floor:floor.length,air:air.length,held:bots.reduce((n,b)=>n+b.load,0),out:state.out,
  scored:state.scored.reduce((n,s)=>n+Object.values(s).reduce((a,v)=>a+v,0),0)}
 return {frames,events,score,results,inventory,bonus:results.map(r=>r.bonus.some(Boolean)),
  bots:bots.map(({x,y,angle,v,side,load,action,points,auto,scored,collected,missed,passed,stolen,fouls,docked,trapped,time})=>
   ({x,y,angle,v,side,load,action,points,auto,scored,collected,missed,passed,stolen,fouls,docked,trapped,time}))}
}
