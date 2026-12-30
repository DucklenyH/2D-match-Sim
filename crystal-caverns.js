import {crystalLineup} from './crystal-caverns-robots.js'
import {crystalActions,crystalChoice,validCrystalPolicy} from './crystal-caverns-policy.js'
import {classifierSpots,freeSpot,mineSpots} from './crystal-caverns-traffic.js'
import {steer} from './traffic.js'
import {createAlliance,crystalPlans,jobWeights,updateAlliance,validPlan} from './crystal-caverns-alliance.js'

// Geometry, match rules, and simulation for the fictional Crystal Caverns game.
// SI units internally. Local coords: x from own alliance wall (0) toward opposing wall (W),
// y from Audience/Cave-Exit guardrail (0) toward Scoring-Table/Mine guardrail (H).
const W=16.512,H=8.211,wing=4.126
const colors=['orange','yellow','green','purple']

export const crystalField={
 width:W,height:H,wing,start:wing,midline:W/2,
 cave:{x:4.128,y:4.106,r:1.171,upperR:.621,zoneHalf:1.443,gemstone:{x:4.165,y:4.106}},
 classifier:{x:0,y:2.664,width:1.575,zoneDepth:.22,zoneHalf:.82},
 mine:{x:W-1.22,y:7.28,solid:{x:W-.45,y:7.80,r:.55},zoneXMin:W-1.857,zoneY:6.993},
 jewelry:{x:W/2,y:H/2,r:.293},
 caveExit:{xMin:1.351,xMax:5.129,yMax:1.463,posts:[{x:1.568,y:1.260,r:.16},{x:4.930,y:1.260,r:.16}],
  rungs:[2.15,3.25,4.35].map(x=>({climb:{x,y:.78},approach:{x,y:1.90}}))},
 // 12 CAVE poles from STEP Cave <2> (Red local coords; Blue Cave <1> is rotated 180 deg around field center): 4 upper (level 2), 8 lower (level 1).
 poles:[
  {id:0,level:2,color:'orange',x:4.347,y:3.887},
  {id:1,level:2,color:'purple',x:3.909,y:3.887},
  {id:2,level:2,color:'yellow',x:4.347,y:4.324},
  {id:3,level:2,color:'green',x:3.909,y:4.324},
  {id:4,level:1,color:'orange',x:4.891,y:4.422},
  {id:5,level:1,color:'purple',x:4.891,y:3.790},
  {id:6,level:1,color:'yellow',x:4.444,y:3.343},
  {id:7,level:1,color:'green',x:3.812,y:3.343},
  {id:8,level:1,color:'yellow',x:3.812,y:4.868},
  {id:9,level:1,color:'green',x:4.444,y:4.868},
  {id:10,level:1,color:'purple',x:3.365,y:4.422},
  {id:11,level:1,color:'orange',x:3.365,y:3.790}
 ],
 wingCrystals:[
  {x:1.588,y:2.065,color:'purple'},
  {x:1.588,y:3.669,color:'green'},
  {x:1.588,y:5.273,color:'orange'},
  {x:1.588,y:6.877,color:'yellow'}
 ],
 midCrystals:[
  {x:W/2,y:.677,color:'yellow'},
  {x:W/2,y:1.566,color:'green'},
  {x:W/2,y:2.455,color:'orange'},
  {x:W/2,y:3.344,color:'purple'},
  {x:W/2,y:4.868,color:'purple'},
  {x:W/2,y:5.757,color:'orange'},
  {x:W/2,y:6.646,color:'green'},
  {x:W/2,y:7.535,color:'yellow'}
 ]
}
const {cave,classifier,mine,jewelry,caveExit,poles,wingCrystals,midCrystals}=crystalField

export const crystalTiming={auto:15,teleopStart:18,endgameStart:138,teleopEnd:153,end:156}
export const crystalPoints={
 leave:2,exitCave:20,gemstone:30,
 classifier:1,
 autoL1:3,autoL1Match:4,autoL2:4,autoL2Match:5,
 teleopL1:2,teleopL1Match:3,teleopL2:3,teleopL2Match:4,
 minorFoul:5,majorFoul:15
}
export const crystalPieces={total:112,minePerColor:12,mineTotal:48,poleCapacity:4}
export const crystalChoices={
 tier:['Elite','Strong','Third'],
 role:['Balanced','Cave cycler','Classifier','Feeder','Defense','Gemstone'],
 autoPlan:['Adaptive','Wing clear','Midline rush','Preload only'],
 preloadColor:['auto',...colors],
 endgame:['Climb','Gemstone','Defend jewelry','None']
}
export const crystalRanges={
 size:[.6,1],height:[.4,1.372],speed:[.5,6],acceleration:[.5,10],skill:[.1,1],
 intake:[.05,3],mineTime:[.2,5],placeTime:[.2,5],throughput:[.2,10],accuracy:[0,1],placeAccuracy:[0,1],
 alignment:[.05,4],shotRange:[0,8],passAccuracy:[0,1],maxCaveLevel:[1,2,1],
 gemstoneTime:[0,10],gemstoneChance:[0,1],dockTime:[1,30],dockChance:[0,1],
 failure:[0,1],recovery:[1,30],returnAt:[3,20]
}
export const crystalHardware=['tier','height','mineTime','placeTime','placeAccuracy','shotRange','passAccuracy','maxCaveLevel','gemstoneTime','gemstoneChance']
export const crystalStrategy=['role','auto','autoPlan','autoPath','preload','preloadColor','endgame','returnAt','crystalTuning','learnedCrystalPolicy','alliancePlan']
export const crystalCaverns={
 game:{version:2027,name:'CRYSTAL CAVERNS',width:W,height:H,auto:15,teleop:135,endgame:15},
 seed:42,robots:crystalLineup
}
// Physical and officiating assumptions for this model.
// mirrorPoles removes the colour asymmetry between the two CAVEs, to test the code for colour bias.
export const crystalAssumptions={bumperGrip:.6,autoPickup:.88,contactCalls:.5,mirrorPoles:false,driverMargin:.15,reaction:.2}
const autoActions=['cave','classifier','wing','midline','move','wait']

export function checkCrystal(p){
 if(p?.game?.version!==2027||!Array.isArray(p.robots)||p.robots.length!==6)throw Error('CRYSTAL CAVERNS requires six robots.')
 for(const key of ['width','height','auto','teleop','endgame'])if(p.game[key]!==crystalCaverns.game[key])throw Error('Use the fixed CRYSTAL CAVERNS field and match timing.')
 if(!Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647)throw Error('Invalid match seed.')
 for(const r of p.robots){
  if(typeof r?.name!=='string'||!r.name.trim()||r.name.length>36)throw Error('Use a robot name of 1–36 characters.')
  for(const [key,[min,max,isInt]] of Object.entries(crystalRanges)){
   if(!Number.isFinite(r[key])||r[key]<min||r[key]>max||(isInt&&!Number.isInteger(r[key])))throw Error('Invalid CRYSTAL CAVERNS robot '+key)
  }
  for(const [key,options] of Object.entries(crystalChoices))if(!options.includes(r[key]))throw Error('Invalid CRYSTAL CAVERNS '+key)
  if(r.capacity!==1||![0,1].includes(r.preload)||typeof r.auto!=='boolean')throw Error('Start with zero or one CRYSTAL. Robots may hold at most one CRYSTAL.')
  const tuning=r.crystalTuning
  if(tuning!==undefined&&(!Array.isArray(tuning)||tuning.length!==3||!tuning.every(v=>Number.isFinite(v)&&v>=0&&v<=1)))throw Error('Invalid CRYSTAL CAVERNS controller settings.')
  if(r.learnedCrystalPolicy!==undefined&&!validCrystalPolicy(r.learnedCrystalPolicy))throw Error('Invalid learned CRYSTAL CAVERNS policy.')
  if(r.alliancePlan!==undefined&&!validPlan(r.alliancePlan))throw Error('Invalid CRYSTAL CAVERNS alliance plan.')
  if(r.autoPath===undefined)continue
  if(!Array.isArray(r.autoPath)||r.autoPath.length>24)throw Error('AUTO supports up to 24 commands.')
  for(const c of r.autoPath){
   if(!autoActions.includes(c?.action))throw Error('Unknown AUTO command.')
   const inside=Number.isFinite(c.x)&&Number.isFinite(c.y)&&c.x>=.5&&c.x<=W/2-.5&&c.y>=.5&&c.y<=H-.5
   if(c.action==='move'&&!inside)throw Error('Keep AUTO waypoints on your half of the field.')
   if(c.action==='wing'&&![0,1,2,3].includes(c.slot)||c.action==='midline'&&![0,1,2,3,4,5,6,7].includes(c.slot))throw Error('Choose a staged CRYSTAL.')
   if(c.action==='wait'&&!(c.seconds>=0&&c.seconds<=15))throw Error('Wait must be 0–15 seconds.')
  }
 }
}

const clamp=(v,min,max)=>Math.max(min,Math.min(max,v))
const span=(x,y)=>Math.hypot(x,y)
const gap=(a,b)=>span(a.x-b.x,a.y-b.y)
export const toWorld=(p,side)=>({x:side?W-p.x:p.x,y:p.y})
const localX=(p,side)=>side?W-p.x:p.x

// Start lines at x = 4.126 (broken around Cave [2.67..5.54] and Climb [0..1.46]).
const spots=[{x:4.126,y:2.05},{x:4.126,y:5.95},{x:4.126,y:7.25}]
export const crystalStart=i=>toWorld(spots[i%3],+(i>=3))

export const crystalPoles=side=>side&&!crystalAssumptions.mirrorPoles?poles.map(p=>({...p,y:H-p.y})):poles.map(p=>({...p}))

const cos8=Math.cos(Math.PI/8),sin8=Math.sin(Math.PI/8)
const inCaveOct=(x,y,pad)=>{
 const dx=Math.abs(x-cave.x),dy=Math.abs(y-cave.y),ap=cave.zoneHalf*cos8+pad
 return dx*cos8+dy*sin8<ap&&dx*sin8+dy*cos8<ap
}
const inCaveZone=(p,r,side)=>inCaveOct(localX(p,side),p.y,r)
const inMineZone=(p,r,side)=>{
 const dx=W-localX(p,side),dy=H-p.y
 return dx>=-r&&dy>=-r&&dx*.5+dy*.866025<1.11+r
}
const inClimbZone=(p,r,side)=>{const x=localX(p,side);return x>caveExit.xMin-r&&x<caveExit.xMax+r&&p.y<caveExit.yMax+r}
const inClassifierZone=(p,r,side)=>localX(p,side)-r<classifier.zoneDepth&&Math.abs(p.y-classifier.y)<classifier.zoneHalf+r
const inAnyZone=(p,r,side)=>inCaveZone(p,r,side)||inMineZone(p,r,side)||inClimbZone(p,r,side)||inClassifierZone(p,r,side)
const fullyInZone=(p,r,side)=>{
 const x=localX(p,side)
 return inCaveOct(x,p.y,-r)||(x-r>caveExit.xMin&&x+r<caveExit.xMax&&p.y+r<caveExit.yMax)
}

export function crystalSolids(){
 const near=[{x:cave.x,y:cave.y,r:1.10},...caveExit.posts,{x:W-.55,y:7.72,r:.42},{x:W-1.15,y:8.02,r:.25}]
 return [...near,...near.map(o=>({...o,x:W-o.x}))]
}
const inside=(p,r)=>p.x>=r&&p.x<=W-r&&p.y>=r&&p.y<=H-r
const graphs=new Map()
function graph(size){
 const r=Math.ceil(size/2*20)/20+.02
 if(graphs.has(r))return graphs.get(r)
 const solids=crystalSolids().map(o=>({...o,r:o.r+r})),nodes=[]
 const clear=p=>solids.every(o=>gap(p,o)>=o.r)
 for(const o of solids)for(let k=0;k<10;k++){
  const p={x:o.x+Math.cos(k*Math.PI/5)*(o.r+.14),y:o.y+Math.sin(k*Math.PI/5)*(o.r+.14)}
  if(inside(p,r)&&clear(p))nodes.push(p)
 }
 const n=nodes.length,cost=new Float64Array(n*n).fill(Infinity),next=new Int16Array(n*n).fill(-1)
 for(let i=0;i<n;i++)for(let j=0;j<n;j++)if(i===j||visible(nodes[i],nodes[j],solids)){cost[i*n+j]=gap(nodes[i],nodes[j]);next[i*n+j]=j}
 for(let k=0;k<n;k++)for(let i=0;i<n;i++)for(let j=0;j<n;j++){
  const d=cost[i*n+k]+cost[k*n+j]
  if(d<cost[i*n+j]-1e-9){cost[i*n+j]=d;next[i*n+j]=next[i*n+k]}
 }
 const value={solids,nodes,cost,next}
 graphs.set(r,value)
 return value
}
function visible(a,b,solids){
 const dx=b.x-a.x,dy=b.y-a.y,length=dx*dx+dy*dy
 for(let s=0;s<solids.length;s++){
  const o=solids[s],ox=o.x-a.x,oy=o.y-a.y,along=ox*dx+oy*dy,u=along<=0?0:along>=length?1:along/length
  const px=ox-u*dx,py=oy-u*dy,near=px*px+py*py,from=ox*ox+oy*oy,r2=o.r*o.r
  if(near<r2-.012&&near<from-.012)return false
 }
 return true
}
const routeFromI=new Int16Array(128),routeFromD=new Float64Array(128),routeToI=new Int16Array(128),routeToD=new Float64Array(128)
export function crystalRoute(start,end,size){
 const {solids,nodes,cost,next}=graph(size)
 if(visible(start,end,solids))return [end]
 const n=nodes.length
 let fc=0,tc=0
 for(let i=0;i<n;i++){
  const p=nodes[i]
  if(visible(start,p,solids)){routeFromI[fc]=i;routeFromD[fc++]=gap(start,p)}
  if(visible(p,end,solids)||visible(end,p,solids)){routeToI[tc]=i;routeToD[tc++]=gap(p,end)}
 }
 let best=Infinity,a=-1,b=-1
 for(let fi=0;fi<fc;fi++){
  const i=routeFromI[fi],di=routeFromD[fi],row=i*n
  for(let ti=0;ti<tc;ti++){
   const j=routeToI[ti],d=di+cost[row+j]+routeToD[ti]
   if(d<best){best=d;a=i;b=j}
  }
 }
 if(a<0)return [end]
 const path=[nodes[a]]
 while(a!==b){a=next[a*n+b];path.push(nodes[a])}
 path.push(end)
 return path
}

export function crystalAuto(robots,side){
 const taken=new Set(),plans=[]
 const mates=robots.slice(side*3,side*3+3)
 const claim=(action,slots)=>slots.filter(slot=>!taken.has(action+slot)&&taken.add(action+slot)).map(slot=>({action,slot}))
 for(const r of mates)for(const c of r.autoPath??[])if(c.slot!==undefined)taken.add(c.action+c.slot)
 const rushers=mates.filter(r=>r.autoPlan==='Midline rush').length
 for(const i of [0,1,2]){
  const r=mates[i]
  if(r.autoPath){plans[i]=structuredClone(r.autoPath);continue}
  const steps=[{action:r.role==='Classifier'?'classifier':'cave'}]
  let plan=r.autoPlan
  if(plan==='Adaptive'){
   if(r.tier==='Third')plan='Preload only'
   else if(i===0&&rushers===0)plan='Midline rush'
   else plan='Wing clear'
  }
  if(plan==='Wing clear'){
   const order=i===0?[0,1,2,3]:i===1?[1,2,0,3]:[3,2,1,0]
   for(const c of claim('wing',order).slice(0,2))steps.push(c,{action:r.role==='Classifier'?'classifier':'cave'})
  }else if(plan==='Midline rush'){
   const order=i===0?[1,2,0,3]:i===1?[5,4,6,7]:[3,4,2,5]
   for(const c of claim('midline',order).slice(0,2))steps.push(c,{action:'cave'})
  }else if(plan==='Preload only'){
   steps.push({action:'move',x:3.2,y:[2.1,5.9,7.1][i]})
  }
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

const [MINE,WING,MIDLINE,STEAL,CAVE_L2,CAVE_L1,CLASSIFIER,FERRY,MARK,CHOKE,GEMSTONE,DEF_JEWEL,CLIMB]=crystalActions.map((_,i)=>i)
const regionAction=[WING,MIDLINE,STEAL]
const regionOf=x=>x<wing+1.2?0:x<=W-wing-1.2?1:2
const passAim={x:2.6,y:4.106}
const ferryMinX=cave.x+cave.r+1.5
const defending=o=>o.act===MARK||o.act===CHOKE||o.act===DEF_JEWEL

export function crystalPartners(b,bots,floor,air){
 const s=b.side,aim=toWorld(passAim,s)
 let freeReceivers=0,stealRisk=0,incomingPasses=0
 for(let i=0;i<bots.length;i++){
  const o=bots[i]
  if(o.docked||o.action==='Recovering')continue
  if(o.side===s){
   if(o!==b&&o.act!==CLIMB&&!o.load&&!defending(o)&&localX(o,s)<wing+2&&o.act!==WING)freeReceivers++
  }else if(!o.load){
   const r=1-gap(o,aim)/6
   if(r>stealRisk)stealRisk=r
  }
 }
 for(let i=0;i<air.length;i++){
  const f=air[i]
  if(f.side===s&&f.kind==='pass')incomingPasses++
 }
 return {
  incomingPasses:Math.min(1,incomingPasses/2),
  freeReceivers:freeReceivers/2,
  stealRisk
 }
}
const sharedSolids=crystalSolids()

export function crystalResults(state,score){
 return [0,1].map(s=>{
  const p=state.points[s],c=state.scored[s],poles=state.cavePoles[s]
  // Color-Sort RP: 4 same-color crystals on a same-colored pole for all 4 colors (repeatable once).
  const fullByColor=colors.map(col=>poles.filter(pole=>pole.color===col&&pole.matched>=4).length)
  const colorSort=Math.min(2,Math.min(...fullByColor))
  const coopertition=state.coopertition[s]>=2?1:0
  const movement=(p.leave+p.climb>=26)?1:0
  const winRp=score[s]>score[1-s]?1:0
  const bonus=[colorSort>0,movement>0]
  return {
   total:score[s],...p,
   crystals:{...c},
   classifierCount:state.classifier[s],
   gemstoneWinner:state.gemstoneWinner===s,
   gemstoneScored:state.gemstoneScored[s],
   climbed:state.climbed[s],
   passes:state.passes[s],stolen:state.stolen[s],
   colorSort,coopertition,movement,winRp,
   qualRp:winRp+coopertition+colorSort+movement,
   bonus,rp:winRp+coopertition+colorSort+movement
  }
 })
}

export function simulateCrystal(project,record=true,autoOnly=false,learning=null){
 checkCrystal(project)
 const robots=project.robots,dt=.05,{auto:autoEnd,teleopStart,endgameStart,teleopEnd,end}=crystalTiming
 const total=autoOnly?teleopStart:end
 const score=[0,0],events=[],frames=[],air=[],chute=[[],[]]
 const both=make=>[make(),make()]
 const state={
  points:both(()=>({leave:0,autoCrystals:0,teleopCrystals:0,climb:0,gemstone:0,credit:0})),
  scored:both(()=>({autoL2:0,autoL1:0,autoClassifier:0,caveL2:0,caveL1:0,classifier:0,gemstone:0})),
  cavePoles:[0,1].map(s=>crystalPoles(s).map(p=>({...p,count:0,matched:0}))),
  classifier:[0,0],coopertition:[0,0],
  gemstoneWinner:-1,gemstoneState:['peg','peg'],gemstoneHolder:[-1,-1],gemstonePos:[toWorld(cave.gemstone,0),toWorld(cave.gemstone,1)],
  gemstoneScored:[false,false],
  climbed:[0,0],passes:[0,0],stolen:[0,0],out:0
 }
 // 48 crystals per MINE (12 per color) minus preloads.
 const mineStock=both(()=>Object.fromEntries(colors.map(c=>[c,crystalPieces.minePerColor])))
 const supplyCount=s=>colors.reduce((sum,c)=>sum+mineStock[s][c],0)
 let ids=0,t=0
 const makePiece=(p,color,extra)=>({id:ids++,x:p.x,y:p.y,color,...extra})
 const floor=[
  ...[0,1].flatMap(s=>wingCrystals.map((p,slot)=>makePiece(toWorld(p,s),p.color,{staged:'wing'+s+slot}))),
  ...midCrystals.map((p,slot)=>makePiece({x:p.x,y:p.y},p.color,{staged:'mid'+slot}))
 ]
 const order=stream(project.seed^0x72b94a2d)
 const plans=[0,1].flatMap(side=>crystalAuto(robots,side))
 const rungUsed=both(()=>[false,false,false])
 const bots=robots.map((r,i)=>{
  const s=+(i>=3)
  let loadColor=null
  if(r.preload){
   const want=r.preloadColor==='auto'?colors[i%3]:r.preloadColor
   loadColor=mineStock[s][want]>0?want:colors.find(c=>mineStock[s][c]>0)
   if(loadColor)mineStock[s][loadColor]--
  }
  const random=k=>stream(project.seed^Math.imul(i*7+k,0x9e3779b9)),repair=random(1)
  return {
   ...crystalStart(i),i,side:s,r:r.size/2,angle:i<3?0:Math.PI,v:0,vx:0,vy:0,wantX:0,wantY:0,
   load:loadColor?1:0,loadColor,hasGemstone:false,
   action:'Ready',intent:'',reason:'',points:0,auto:0,scored:0,collected:0,missed:0,passed:0,stolen:0,fouls:0,
   docked:false,gemstone:false,caveL2:0,caveL1:0,classifier:0,time:{},
   act:-1,next:0,elapsed:0,route:null,goal:null,step:0,cmd:0,left:false,rung:-1,lane:-1,target:null,pole:null,
   mark:-1,backOff:0,staged:false,waiting:0,bumped:-9,blocked:null,driving:false,shadow:[0,0,0,0,0,0],
   stallT:0,stallX:crystalStart(i).x,stallY:crystalStart(i).y,sidestepUntil:0,sidestepDir:1,
   shot:random(2),luck:random(3),fails:repair()<r.failure?teleopStart+repair()*120:Infinity
  }
 })
 const pair=[...Array(36)].map(()=>({touching:false,quiet:0,called:-99,pinA:{time:0,last:-9},pinB:{time:0,last:-9}}))
 // Best GEMSTONE chance on each alliance, which sets what the CLASSIFIER race is worth.
 const gemstoneSkill=both(()=>0).map((_,s)=>Math.max(...robots.slice(s*3,s*3+3).map(r=>r.gemstoneTime>0?r.gemstoneChance:0)))
 // Partners agree on one plan. Without one, or if they disagree, they play the default.
 const teams=[0,1].map(s=>{
  const team=robots.slice(s*3,s*3+3),[a,b,c]=team.map(r=>JSON.stringify(r.alliancePlan))
  return createAlliance(a!==undefined&&a===b&&b===c?team[0].alliancePlan:crystalPlans()[0],team)
 })
 const weightsOf=b=>jobWeights(teams[b.side],b.i%3)
 function agree(){
  for(const s of [0,1])updateAlliance(teams[s],robots.slice(s*3,s*3+3),{t,own:state.classifier[s],other:state.classifier[1-s],
   midfield:floor.some(p=>regionOf(localX(p,s))>0),members:bots.slice(s*3,s*3+3)})
 }
 const cruise=r=>Math.max(.3,r.speed*r.skill)
 const emit=(i,msg)=>{if(record)events.push({i,msg,tick:Math.round(t*10)})}
 const loose=p=>({x:clamp(p.x,.25,W-.25),y:clamp(p.y,.25,H-.25)})
 function drop(p,color){
  const q=loose(p)
  for(const s of [0,1]){
   const lx=localX(q,s)
   if(gap({x:lx,y:q.y},cave)<cave.r+.25){const a=Math.atan2(q.y-cave.y,lx-cave.x);const tx=cave.x+Math.cos(a)*(cave.r+.3);q.x=s?W-tx:tx;q.y=cave.y+Math.sin(a)*(cave.r+.3)}
  }
  floor.push(makePiece(q,color))
 }
 function award(s,points,kind,i=-1){
  score[s]+=points;state.points[s][kind]+=points
  if(i>=0){bots[i].points+=points;if(t<teleopStart)bots[i].auto+=points}
 }
 const referee=stream(project.seed^0x1d872b41)
 function foul(i,points,rule,guaranteed=false){
  if(!guaranteed&&referee()>crystalAssumptions.contactCalls)return
  bots[i].fouls++
  award(1-bots[i].side,points,'credit')
  emit(i,rule+' · '+points+' pts to opponent')
 }
 function snap(){
  if(!record)return
  frames.push({
   t,score:[...score],
   phase:t<autoEnd?0:t<teleopStart?1:t<endgameStart?2:t<teleopEnd?3:4,
   supply:[supplyCount(0),supplyCount(1)],
   classifier:[...state.classifier],
   gemstoneWinner:state.gemstoneWinner,
   gemstonePos:state.gemstonePos.map(p=>({...p})),
   gemstoneState:[...state.gemstoneState],
   poles:state.cavePoles.map(list=>list.map(p=>({count:p.count,matched:p.matched,color:p.color}))),
   pieces:floor.map(p=>[p.x,p.y,p.color,p.id]),
   flight:air.map(f=>{const u=clamp((t-f.start)/(f.land-f.start),0,1);return [f.x+(f.tx-f.x)*u,f.y+(f.ty-f.y)*u,f.color,f.id]}),
   scored:state.scored.map(x=>({...x})),out:state.out,
   bots:bots.map(b=>({x:b.x,y:b.y,angle:b.angle,v:b.v,load:b.load,loadColor:b.loadColor,hasGemstone:b.hasGemstone,
    action:b.action,intent:b.intent,reason:b.reason,points:b.points,collected:b.collected,scored:b.scored,
    missed:b.missed,passed:b.passed,stolen:b.stolen,fouls:b.fouls,docked:b.docked,gemstone:b.gemstone}))
  })
 }

 const distanceTo=(b,p)=>gap(b,p)*1.08
 const seconds=(b,p)=>distanceTo(b,p)/cruise(robots[b.i])

 const openCount=(s,level,color=null)=>{
  const list=state.cavePoles[s]
  let open=0,match=0
  for(let i=0;i<list.length;i++){
   const p=list[i]
   if(p.level===level&&p.count<crystalPieces.poleCapacity){open++;if(color&&p.color===color)match++}
  }
  return {open,match}
 }
 function openPoles(s,level,color=null){
  const polesList=state.cavePoles[s],all=[],matched=[]
  for(let i=0;i<polesList.length;i++){
   const p=polesList[i]
   if(p.level===level&&p.count<crystalPieces.poleCapacity){
    all.push(p);if(color&&p.color===color)matched.push(p)
   }
  }
  return color&&matched.length?matched:all
 }
 function bestPole(b,level,color=null,avoidPole=null){
  const polesList=state.cavePoles[b.side]
  const c=color??b.loadColor
  let hasMatch=false
  if(color)for(let i=0;i<polesList.length;i++){const p=polesList[i];if(p.level===level&&p.count<crystalPieces.poleCapacity&&p.color===color){hasMatch=true;break}}
  let best=null,val=Infinity
  for(let i=0;i<polesList.length;i++){
   const p=polesList[i]
   if(p.level!==level||p.count>=crystalPieces.poleCapacity)continue
   if(hasMatch&&p.color!==color)continue
   const wp=toWorld(p,b.side),match=c&&p.color===c?0:10
   const app=poleApproach(b,p)
   let crowd=p===avoidPole?25:0
   // Neighbouring poles are .66 m apart at bumper range, so a partner's claimed approach blocks them too.
   for(let j=0;j<bots.length;j++){
    const o=bots[j]
    if(o===b||o.side!==b.side)continue
    if(o.pole===p)crowd+=18
    else if(o.pole?gap(poleApproach(o,o.pole),app)<b.r+o.r+.12:o.v<.5&&gap(o,app)<b.r+o.r+.12)crowd+=10
   }
   const v=match+crowd+gap(b,wp)*.5+(c&&p.color===c?-p.count*.35:p.count*.15)
   if(v<val){val=v;best=p}
  }
  return best
 }
 // Approach position around the CAVE perimeter facing a target pole.
 function poleApproach(b,pole){
  const dx=pole.x-cave.x,dy=pole.y-cave.y,d=span(dx,dy)||1
  const dist=cave.r+b.r+.08
  return toWorld({x:cave.x+dx/d*dist,y:cave.y+dy/d*dist},b.side)
 }
 function survey(b){
  const best=[null,null,null],near=[Infinity,Infinity,Infinity],count=[0,0,0]
  for(let fi=0;fi<floor.length;fi++){
   const p=floor[fi],region=regionOf(localX(p,b.side))
   count[region]++
   if(b.skip===p&&t<b.skipUntil)continue
   const d=gap(b,p)
   if(d>=near[region])continue
   let claimed=false
   for(let j=0;j<bots.length;j++){const o=bots[j];if(o!==b&&o.side===b.side&&o.target===p&&gap(o,p)<d+1){claimed=true;break}}
   if(claimed)continue
   best[region]=p;near[region]=d
  }
  // Stay with the CRYSTAL already being fetched unless another is over a metre nearer.
  const own=b.target,region=own&&floor.includes(own)&&!(b.skip===own&&t<b.skipUntil)?regionOf(localX(own,b.side)):-1
  if(region>=0&&gap(b,own)<near[region]+1&&!mates[b.i].some(o=>o.target===own&&gap(o,own)<gap(b,own))){best[region]=own;near[region]=gap(b,own)}
  return {best,near,count}
 }
 const spotsOf=bots.map(b=>({
  mine:mineSpots(b.r,crystalField,sharedSolids).map(p=>toWorld(p,b.side)),
  classifier:classifierSpots(b.r,robots[b.i].shotRange,crystalField).map(p=>toWorld(p,b.side))
 }))
 const mates=bots.map(b=>bots.filter(o=>o!==b&&o.side===b.side))
 // Where partners stand to work or are about to. A robot driving past claims nothing.
 const claims=(b,kind)=>mates[b.i].flatMap(o=>{
  const spot=kind==='mine'?o.act===MINE&&o.lane>=0?spotsOf[o.i].mine[o.lane]:null:o.act===CLASSIFIER?o.spot:null
  return spot?[{...spot,r:o.r}]:[]
 })
 // Claim a loading spot 4 m out. If both are taken, wait clear of the exits (spot 2) and look again.
 function reserveMine(b){
  if(b.lane===0||b.lane===1||gap(b,toWorld(mine,b.side))>4)return
  const k=freeSpot(spotsOf[b.i].mine.slice(0,2),claims(b,'mine'),b.r,p=>gap(b,p))
  b.lane=k<0?-2:k
 }
 const mineSpot=b=>spotsOf[b.i].mine[b.lane===-2?2:b.lane<0?1:b.lane]
 // The nearest free place to score in the CLASSIFIER; the cheapest one if partners fill them all.
 function classifierSpot(b,avoid=null){
  const spots=spotsOf[b.i].classifier,cost=p=>gap(b,p)+(avoid&&gap(p,avoid)<.3?3:0)
  const k=freeSpot(spots,claims(b,'classifier'),b.r,cost)
  return spots[k<0?0:k]
 }
 function shotChance(r,dist){return dist>r.shotRange+.01||r.shotRange<=0?0:r.accuracy*(1-.2*(dist/r.shotRange)**2)}
 function ferrySpot(b){
  const limit=W-wing-b.r-.2
  return toWorld({x:Math.min(localX(b,b.side),limit),y:clamp(b.y,.9,H-.9)},b.side)
 }

 function chooseRung(b){
  const used=[0,0,0]
  for(const o of bots)if(o!==b&&o.side===b.side&&o.rung>=0)used[o.rung]++
  let best=-1,val=Infinity
  caveExit.rungs.forEach((rg,k)=>{
   if(used[k])return
   const d=gap(b,toWorld(rg.approach,b.side))
   if(d<val){val=d;best=k}
  })
  return best
 }

 const winningRace=s=>state.gemstoneWinner>=0?state.gemstoneWinner===s:t>=endgameStart-6&&state.classifier[s]>state.classifier[1-s]
 function canTakeGemstone(b){
  const r=robots[b.i],s=b.side
  return winningRace(s)&&state.gemstoneState[s]==='peg'&&!state.gemstoneScored[s]&&
   r.gemstoneTime>0&&r.gemstoneChance>0&&!b.load&&!b.hasGemstone&&!b.docked&&
   !bots.some(o=>o!==b&&o.side===s&&(o.act===GEMSTONE||o.hasGemstone))
 }

 const climbWait=7
 // Everybody can count both CLASSIFIERs, so a guard can take its place just before the race is judged.
 const losingRace=s=>state.gemstoneWinner>=0?state.gemstoneWinner===1-s:t>=endgameStart-5&&state.classifier[s]<state.classifier[1-s]
 const climbs=r=>r.endgame!=='None'&&r.dockChance>0
 // Seconds before the end at which a robot must turn for the CAVE EXIT, with time for a second attempt.
 const climbLead=(b,r)=>Math.max(r.returnAt,seconds(b,toWorld(caveExit.rungs[0].approach,b.side))+2*(r.alignment+r.dockTime)+1.5)
 function feasible(b,seen){
  const r=robots[b.i],s=b.side,free=!b.load&&!b.hasGemstone
  const hasL2=r.maxCaveLevel>=2&&openCount(s,2).open>0
  const hasL1=openCount(s,1).open>0
  let hasIncomingPass=false
  for(let i=0;i<air.length;i++)if(air[i].side===s&&air[i].kind==='pass'){hasIncomingPass=true;break}
  const inEnd=t>=endgameStart
  const canGem=canTakeGemstone(b)||(b.hasGemstone&&!state.gemstoneScored[s])
  const canDefJewel=losingRace(s)&&!state.gemstoneScored[1-s]&&free
  let hasChokeAlly=false,hasFreeRung=false
  const usedRungs=rungUsed[s]
  const r0=bots[s*3],r1=bots[s*3+1],r2=bots[s*3+2]
  for(let i=0;i<3;i++){const o=bots[s*3+i];if(o!==b&&o.act===CHOKE)hasChokeAlly=true}
  for(let k=0;k<3;k++)if(!usedRungs[k]&&(r0===b||r0.rung!==k)&&(r1===b||r1.rung!==k)&&(r2===b||r2.rung!==k)){hasFreeRung=true;break}
  return [
   free&&supplyCount(s)>0, // MINE
   free&&(!!seen.best[0]||hasIncomingPass), // WING
   free&&!!seen.best[1], // MIDLINE
   free&&!!seen.best[2], // STEAL
   b.load>0&&hasL2, // CAVE_L2
   b.load>0&&hasL1, // CAVE_L1
   b.load>0, // CLASSIFIER
   b.load>0&&r.passAccuracy>0&&localX(b,s)>ferryMinX, // FERRY
   free, // MARK
   free&&!hasChokeAlly, // CHOKE
   canGem, // GEMSTONE
   canDefJewel, // DEF_JEWEL
   t>=endgameStart-climbWait&&hasFreeRung // CLIMB: wait at the rung for the ENDGAME if a last trip no longer fits
  ]
 }

 function features(b,seen,partners){
  const s=b.side,left=teleopEnd-t,inEnd=t>=endgameStart?1:0
  const near=d=>1-Math.min(1,d/10)
  const c2=openCount(s,2,b.loadColor),c1=openCount(s,1,b.loadColor)
  const l2Open=c2.open/4,l1Open=c1.open/8
  const mL2=b.loadColor?+(c2.match>0):l2Open*.5
  const mL1=b.loadColor?+(c1.match>0):l1Open*.5
  let aLoad=0,aCls=0,aCave=0,aDef=0,aFerry=0,aClimb=0,aGem=0,eLoad=0,minEnemy=Infinity
  for(let i=0;i<bots.length;i++){
   const o=bots[i]
   if(o.side===s){
    if(o===b)continue
    if(o.load)aLoad++;if(o.act===CLASSIFIER)aCls++;if(o.act===CAVE_L2||o.act===CAVE_L1)aCave++
    if(defending(o))aDef++;if(o.act===FERRY)aFerry++;if(o.act===CLIMB||o.docked)aClimb++
    if(o.act===GEMSTONE||o.hasGemstone)aGem++
   }else{
    if(o.load)eLoad++
    const d=gap(o,b);if(d<minEnemy)minEnemy=d
   }
  }
  return [
   1,localX(b,s)/W,b.y/H,left/135,Math.max(0,(endgameStart-t)/120),Math.max(0,1-left/20),inEnd,
   clamp((score[s]-score[1-s])/50,-1,1),
   Math.min(1,state.classifier[s]/25),Math.min(1,state.classifier[1-s]/25),
   clamp((state.classifier[s]-state.classifier[1-s])/10,-1,1),
   inEnd&&state.gemstoneWinner===s&&!state.gemstoneScored[s]?1:0,
   inEnd&&state.gemstoneWinner===1-s&&!state.gemstoneScored[1-s]?1:0,
   l2Open,l1Open,mL2,mL1,
   Math.min(1,seen.count[0]/4),Math.min(1,seen.count[1]/8),Math.min(1,seen.count[2]/4),
   near(seen.near[0]),near(seen.near[1]),near(seen.near[2]),near(gap(b,mineSpot(b))),
   aLoad/2,aCls/2,aCave/2,aDef/2,aFerry/2,aClimb/2,aGem/2,
   partners.incomingPasses,partners.freeReceivers,partners.stealRisk,
   eLoad/3,near(minEnemy),
   robots[b.i].maxCaveLevel>=2?1:0,robots[b.i].gemstoneTime>0&&robots[b.i].gemstoneChance>0?1:0,
   0,0
  ]
 }

 // Built-in controller: compares net expected points/s and manages the Classifier race.
 function adaptive(b,seen,allowed,tuning,partners){
  const r=robots[b.i],s=b.side,left=teleopEnd-t,inEnd=t>=endgameStart
  const [classFocus,defence,ferry]=tuning??[.5,.35,.5]
  const allies=bots.filter(o=>o!==b&&o.side===s)
  // Changing jobs halfway wastes the trip so far, so another job must be clearly better.
  const stay=b.load?1.6:1.25
  const bestOf=list=>list.reduce((a,c)=>c[1]*(c[0]===b.act?stay:1)>a[1]*(a[0]===b.act?stay:1)?c:a)

  // A climb is final: turning back near the rung would lose it.
  if(b.act===CLIMB&&allowed[CLIMB]&&climbs(r))return [CLIMB,'Climb the CAVE EXIT before time expires']

  // Holding the GEMSTONE -> score it, unless a defender holds the JEWELRY and only a climb still fits.
  if(b.hasGemstone){
   const held=gap(b,jewelry)>jewelry.r+b.r+.3&&bots.some(o=>o.side!==s&&gap(o,b)<b.r+o.r+.4&&gap(o,jewelry)<gap(b,jewelry))
   const climbTime=seconds(b,toWorld(caveExit.rungs[1].approach,s))+r.alignment+r.dockTime+1.2
   if(held&&left<=climbTime&&left>climbTime-1.2&&allowed[CLIMB]&&r.endgame!=='None'&&r.dockChance>0)return [CLIMB,'Blocked at the JEWELRY: climb instead']
   return [GEMSTONE,'Score the GEMSTONE in the JEWELRY']
  }

  const team=teams[s],job=weightsOf(b),slot=b.i%3
  const guards=team.plan.lost==='own'?r.endgame==='Defend jewelry'||defence>.65:team.plan.lost==='guard'&&team.guard===slot
  // The best carrier takes the GEMSTONE. Before ENDGAME it waits at the CAVE instead of starting another trip.
  if(allowed[GEMSTONE]&&left>=4.2&&r.endgame!=='None'&&(inEnd||team.runner===slot))return [GEMSTONE,'Win 30 pts by moving GEMSTONE to JEWELRY']
  if(allowed[DEF_JEWEL]&&guards&&!allies.some(o=>o.act===DEF_JEWEL))return [DEF_JEWEL,'Contest opponent GEMSTONE at JEWELRY']

  // Endgame priorities (last 15 s).
  if(inEnd){
   // Leave time for traffic and a second attempt: 20 pts is worth far more than one last cycle.
   if(left<=climbLead(b,r)&&!(b.load&&b.staged)&&allowed[CLIMB]&&climbs(r)){
    return [CLIMB,'Climb the CAVE EXIT before time expires']
   }
  }

  // Carrying a CRYSTAL -> choose CAVE L2, CAVE L1, CLASSIFIER, or FERRY.
  if(b.load){
   const options=[]
   const mineReturn=mineSpot(b)
   if(allowed[CAVE_L2]){
    const p=bestPole(b,2,b.loadColor)
    const at=poleApproach(b,p),matched=p.color===b.loadColor,pts=matched?4:2.85
    const dtCycle=seconds(b,at)+r.alignment+r.placeTime+gap(at,mineReturn)/cruise(r)
    const roleMul=job?job.cave:r.role==='Cave cycler'?1.35:r.role==='Classifier'?.85:1
    options.push([CAVE_L2,pts*r.placeAccuracy/dtCycle*roleMul,'Score color-matched CRYSTAL on upper CAVE'])
   }
   if(allowed[CAVE_L1]){
    const p=bestPole(b,1,b.loadColor)
    const at=poleApproach(b,p),pts=p.color===b.loadColor?3:2
    const dtCycle=seconds(b,at)+r.alignment+r.placeTime+gap(at,mineReturn)/cruise(r)
    const roleMul=job?job.cave:r.role==='Cave cycler'?1.3:r.role==='Classifier'?.85:1
    options.push([CAVE_L1,pts*r.placeAccuracy/dtCycle*roleMul,'Score CRYSTAL on lower CAVE'])
   }
   if(allowed[CLASSIFIER]){
    const canShoot=r.shotRange>=2.2
    const at=classifierSpot(b)
    const dist=gap(at,toWorld(classifier,s))
    const acc=canShoot?shotChance(r,dist):r.placeAccuracy
    const handle=canShoot?r.alignment+1/r.throughput:r.alignment+r.placeTime*.7
    const dtCycle=seconds(b,at)+handle+gap(at,mineReturn)/cruise(r)
    // One more CRYSTAL is worth the GEMSTONE swing times how much it moves the chance to win the race.
    // The spread covers what both alliances can still score. Classifier focus .5 is the plain expected value.
    const toEnd=Math.max(0,endgameStart-t),diff=state.classifier[s]-state.classifier[1-s]
    // Partners say where they go. An opponent counts once it stands loaded in front of its CLASSIFIER.
    const going=side=>bots.reduce((n,o)=>n+(o!==b&&o.side===side&&o.load&&(side===s?o.act===CLASSIFIER:localX(o,side)<2.8&&o.y<4.4)),0)
    const ahead=diff+going(s)-going(1-s),spread=Math.sqrt(1+toEnd/12)
    const swing=crystalPoints.gemstone*(gemstoneSkill[s]+gemstoneSkill[1-s])
    const race=toEnd>dtCycle*.5?2*classFocus*swing*Math.exp(-.5*(ahead/spread)**2)/(spread*2.507):0
    const roleMul=job?job.classifier:r.role==='Classifier'?1.45:r.role==='Cave cycler'?.65:1
    // A robot sent to race does so while the race is open, whatever one CRYSTAL adds to the odds.
    const racing=team.jobs[slot]==='race'&&team.racing&&!inEnd
    const effPts=(1+(racing?Math.max(race,4):race))*acc
    options.push([CLASSIFIER,effPts/dtCycle*roleMul,race>1?'Race for CLASSIFIER lead (unlocks 30-pt GEMSTONE)':'Add 1 pt in CLASSIFIER'])
   }
   if(allowed[FERRY]){
    const at=ferrySpot(b)
    const fieldPieces=seen.count[1]+seen.count[2]
    const reload=fieldPieces?1.4:gap(at,mineReturn)/cruise(r)
    const dtCycle=seconds(b,at)+r.alignment+r.placeTime*.5+1.4+reload
    const hasReceiver=partners.freeReceivers>0
    const roleMul=job?job.ferry:r.role==='Feeder'?2.2:fieldPieces?1:.45
    const stealPen=1-partners.stealRisk*.8
    if(left>16&&hasReceiver&&partners.incomingPasses<1&&(fieldPieces>0||r.role==='Feeder'||ferry>=.75)&&roleMul>0){
     options.push([FERRY,2.4*ferry*r.passAccuracy*stealPen/dtCycle*roleMul,'Pass midline CRYSTAL back to wing'])
    }
   }
   if(!options.length)return [CLASSIFIER,'Fallback score in CLASSIFIER']
   return bestOf(options).slice(0,2).length?[bestOf(options)[0],bestOf(options)[2]]:[CLASSIFIER,'Score']
  }

  // Empty-handed -> collect or defend.
  // A last trip must still end in a score before the climb. If not, line up now instead of turning back halfway.
  const inTime=(at,handling)=>{
   if(!climbs(r)||left>40)return true
   const d=gap(b,at)+Math.min(gap(at,toWorld(cave,s))-cave.r,gap(at,toWorld(classifier,s))-2)
   return d*1.15/cruise(r)+handling+r.alignment+Math.min(r.placeTime,1/r.throughput)+Math.max(r.returnAt-2,2*(r.alignment+r.dockTime)+2.5)<left
  }
  const options=[]
  const pickupWorth=[1.15,1.0,r.role==='Balanced'?1.0:1.05]
  seen.best.forEach((p,k)=>{
   if(!p||!allowed[regionAction[k]]||!inTime(p,r.intake))return
   const tTo=seconds(b,p)+r.intake+2.2
   options.push([regionAction[k],pickupWorth[k]*3.5/tTo*(job&&k?job.midfield:1),['Collect wing CRYSTAL','Collect midline CRYSTAL','Steal opposing wing CRYSTAL'][k]])
  })
  if(allowed[WING]&&!seen.best[0]){
   const pass=air.find(f=>f.side===s&&f.kind==='pass')
   if(pass)options.push([WING,3.8/(seconds(b,{x:pass.tx,y:pass.ty})+1.5),'Receive incoming wing pass'])
  }
  if(allowed[MINE]&&inTime(mineSpot(b),r.mineTime)){
   const at=mineSpot(b)
   const feederBias=job?job.mine:r.role==='Feeder'?.7:1
   options.push([MINE,3.4*feederBias/(seconds(b,at)+r.mineTime+2.2),'Load CRYSTAL from MINE'])
  }
  if(!options.length&&allowed[CLIMB]&&climbs(r)&&(inEnd||!guards&&team.runner!==slot))return [CLIMB,'No time for another trip: line up for the climb']
  if(!inEnd){
   const enemies=bots.filter(o=>o.side!==s&&!o.docked)
   const alone=allies.some(defending)?.3:1
   const oppClassThreat=state.classifier[1-s]>=state.classifier[s]-2?1.2:.9
   const guard=(job?job.defend*.16:r.role==='Defense'?1.45:.12)*(.25+1.5*defence)*alone*oppClassThreat*(left<22?.4:1)
   const mineTravellers=enemies.filter(o=>!o.load&&localX(o,1-s)>wing).length
   if(guard>0)options.push([allowed[CHOKE]&&mineTravellers>=2?CHOKE:MARK,guard,mineTravellers>=2?'Guard lane to opposing MINE':'Defend opposing scorer'])
  }
  if(!options.length)return [allowed[CLIMB]?CLIMB:MARK,'Hold position']
  const choice=bestOf(options)
  return [choice[0],choice[2]]
 }

 function interrupted(b){
  const a=b.act
  if(a<0)return true
  if(a===GEMSTONE)return !b.hasGemstone&&!canTakeGemstone(b)
  if(a===DEF_JEWEL)return state.gemstoneScored[1-b.side]||!losingRace(b.side)
  if(a===CLIMB)return false
  if(a<=STEAL||a===MARK||a===CHOKE){
   if(b.load>0||b.hasGemstone)return true
   if(a===MINE&&supplyCount(b.side)<=0)return true
   if(a>=WING&&a<=STEAL&&!floor.includes(b.target)&&!(a===WING&&air.some(f=>f.side===b.side&&f.kind==='pass')))return true
   return false
  }
  return !b.load
 }

 function decide(b){
  if(b.rung>=0&&b.elapsed>0&&b.staged)return
  // Finish a placement or shot that has begun.
  if(b.load&&b.staged&&b.elapsed>0&&b.act>=CAVE_L2&&b.act<=CLASSIFIER)return
  if(t<b.next&&!interrupted(b))return
  const seen=survey(b),allowed=feasible(b,seen),r=robots[b.i]
  const learned=r.learnedCrystalPolicy
  let action,why
  if(learned){
   const partners=crystalPartners(b,bots,floor,air)
   const adviser=learned.adviser
   const advised=adviser?adaptive(b,seen,allowed,adviser==='default'?undefined:adviser,partners)[0]:-1
   if(advised>=0&&allowed[advised]===false){/* keep mask strict */}
   const choice=crystalChoice(learned,features(b,seen,partners),allowed,b.act,learning?.random,advised)
   learning?.onDecision?.(b.i,choice)
   action=choice.action;b.next=t+learned.interval
  }else{
   [action,why]=adaptive(b,seen,allowed,r.crystalTuning,crystalPartners(b,bots,floor,air))
   b.next=t+.5
  }
  if(action!==b.act){
   b.elapsed=0;b.staged=false;b.waiting=t;b.route=null;b.spot=null;b.target=null;b.pole=null;b.mark=-1;b.rung=-1;b.lane=-1
  }
  b.act=action
  if(record){
   b.intent=(learned?'Learned · ':'')+crystalActions[action]
   b.reason=why??crystalActions[action]
  }
  if(action>=WING&&action<=STEAL)b.target=seen.best[action-WING]
 }

 function show(b,label){b.action=label;b.time[label]=(b.time[label]||0)+dt}

 // Bend every wanted velocity around the other robots, from one snapshot of the whole field.
 // A defender may touch the robot it marks. Final climbing moves keep their line.
 const bodies=bots.map(b=>({id:b.i,side:b.side,x:0,y:0,vx:0,vy:0,r:b.r,speed:cruise(robots[b.i]),acceleration:robots[b.i].acceleration,goal:null,want:{vx:0,vy:0},fixed:false}))
 const clear=(x,y,r)=>{
  if(x<r||x>W-r||y<r||y>H-r)return false
  for(let k=0;k<sharedSolids.length;k++){const o=sharedSolids[k],dx=x-o.x,dy=y-o.y,m=o.r+r;if(dx*dx+dy*dy<m*m)return false}
  return true
 }
 // Drivers see opponents a reaction time late and only guess where they go: a loaded robot heads for its CAVE,
 // an empty one for its MINE. Partners tell each other their real goals.
 const seen=bodies.map(o=>({...o,want:undefined})),past=[]
 const guess=[0,1].map(s=>[toWorld(mine,s),toWorld(cave,s)])
 function avoidRobots(){
  past.push(bots.map(b=>[b.x,b.y,b.vx,b.vy,b.load,+b.docked]))
  const lag=Math.round(crystalAssumptions.reaction/dt),old=past.length>lag?past[past.length-1-lag]:past[0]
  if(past.length>lag)past.shift()
  for(const b of bots){
   const [x,y,vx,vy,load,docked]=old[b.i],o=seen[b.i],late=Math.min(lag,past.length)*dt
   o.x=clamp(x+vx*late,b.r,W-b.r);o.y=clamp(y+vy*late,b.r,H-b.r);o.vx=vx;o.vy=vy
   o.fixed=!!docked;o.goal=guess[b.side][load]
  }
  for(const b of bots){
   const o=bodies[b.i]
   o.x=b.x;o.y=b.y;o.vx=b.vx;o.vy=b.vy;o.goal=b.driving?b.goal:null
   o.want={vx:b.wantX,vy:b.wantY};o.fixed=b.docked||!b.driving&&b.v<.3
  }
  for(const b of bots){
   if(!b.driving||b.docked)continue
   // An opponent that stays alongside and slows this robot down is defending. Dodging it for ever would let it herd this robot around,
   // so after .7 s drive on and push. Contact then costs time in collide().
   const others=bodies.map(o=>{
    if(o.side===b.side)return o
    const s=seen[o.id],d=gap(s,b)-b.r-o.r
    b.shadow[o.id]=d<.9&&b.v<.5*bodies[b.i].speed?Math.min(1.4,b.shadow[o.id]+dt):Math.max(0,b.shadow[o.id]-2*dt)
    return o.id===b.mark||b.shadow[o.id]>.7&&!s.fixed?{...s,ignore:true}:s
   })
   const v=steer(bodies[b.i],bodies[b.i].want,others,{dt,margin:crystalAssumptions.driverMargin,clear,symmetry:'mirror'})
   b.wantX=v.vx;b.wantY=v.vy
  }
 }

 function drive(b,goal,label,{reach=.09,finalSpeed=0,direct=false,limit=Infinity}={}){
  const r=robots[b.i]
  if(!b.route||!b.goal||gap(goal,b.goal)>.2){
   b.route=direct?[goal]:crystalRoute(b,goal,r.size)
   if(b.goal){b.goal.x=goal.x;b.goal.y=goal.y}else b.goal={x:goal.x,y:goal.y}
   b.step=0
  }
  let point=b.route[b.step]
  // Steering may carry a robot past a waypoint. Go on as soon as the next one is in sight, never back.
  while(b.step<b.route.length-1&&(gap(b,point)<.3||visible(b,b.route[b.step+1],graph(r.size).solids)))point=b.route[++b.step]
  let dx=point.x-b.x,dy=point.y-b.y,d=span(dx,dy)
  if(b.step===b.route.length-1&&d<=reach){b.wantX=b.wantY=0;b.stallT=0;return true}
  // Progress check: if blocked in traffic for > 1.5 s, recompute route and sidestep symmetrically.
  if(span(b.x-b.stallX,b.y-b.stallY)<.12){
   b.stallT+=dt
   if(b.stallT>1.5&&t>=b.sidestepUntil){
    b.stallT=0;b.route=direct?[goal]:crystalRoute(b,goal,r.size);b.goal={x:goal.x,y:goal.y};b.step=0;point=b.route[0]
    b.blocked=b.blocked??t;b.sidestepUntil=t+.75
    b.sidestepDir=(b.side?-1:1)*(((b.i%3)+Math.round(t*2))%2?1:-1)
    dx=point.x-b.x;dy=point.y-b.y;d=span(dx,dy)
   }
  }else{b.stallT=0;b.stallX=b.x;b.stallY=b.y}
  let remaining=d
  for(let k=b.step+1;k<b.route.length;k++)remaining+=gap(b.route[k-1],b.route[k])
  const speed=Math.min(limit,cruise(r),Math.sqrt(finalSpeed**2+2*r.acceleration*.8*Math.max(0,remaining-reach*.5)))
  d||=1;dx/=d;dy/=d
  if(t<b.sidestepUntil){const ox=dx,oy=dy;dx=ox-oy*.75*b.sidestepDir;dy=oy+ox*.75*b.sidestepDir}
  const m=span(dx,dy)||1
  b.wantX=dx/m*speed;b.wantY=dy/m*speed;b.driving=!direct
  show(b,label)
  return false
 }

 function pickUpFloor(b,p){
  const k=floor.indexOf(p)
  if(k<0)return false
  floor.splice(k,1)
  b.load=1;b.loadColor=p.color;b.collected++;b.act=-1;b.elapsed=0;b.route=null;b.target=null
  if(regionOf(localX(p,b.side))===2){b.stolen++;state.stolen[b.side]++;emit(b.i,'Stole opposing wing CRYSTAL')}
  return true
 }
 function fetchFloor(b,p,label){
  const d=gap(b,p)
  if(d>b.r+.14){drive(b,p,label,{reach:.05,finalSpeed:2});b.elapsed=0;return}
  drive(b,p,'Intaking',{reach:.05,limit:1.6})
  b.elapsed+=dt
  if(b.elapsed>=robots[b.i].intake)pickUpFloor(b,p)
 }
 function chooseMineColor(b){
  const s=b.side,r=robots[b.i],stock=mineStock[s]
  const avail=colors.filter(c=>stock[c]>0)
  if(!avail.length)return null
  // If planning Classifier, pick color with most stock to preserve CAVE-matching colors.
  const wantClass=r.role==='Classifier'&&state.classifier[s]<=state.classifier[1-s]+3
  if(!wantClass){
   if(r.maxCaveLevel>=2){
    const matchL2=avail.filter(c=>openPoles(s,2,c).some(p=>p.color===c))
    if(matchL2.length)return matchL2.reduce((a,c)=>stock[c]>stock[a]?c:a)
   }
   const matchL1=avail.filter(c=>openPoles(s,1,c).some(p=>p.color===c))
   if(matchL1.length)return matchL1.reduce((a,c)=>stock[c]>stock[a]?c:a)
  }
  return avail.reduce((a,c)=>stock[c]>stock[a]?c:a)
 }
 function launch(b,kind,x,y,speed,extra){
  const col=b.loadColor
  b.load=0;b.loadColor=null
  air.push({id:ids++,kind,color:col,x:b.x,y:b.y,tx:x,ty:y,start:t,land:t+gap(b,{x,y})/speed+.12,i:b.i,side:b.side,auto:t<autoEnd,...extra})
  b.act=-1;b.elapsed=0;b.staged=false;b.route=null;b.spot=null;b.pole=null
 }

 function scoreCave(b,level){
  const r=robots[b.i],s=b.side
  if(!b.pole||b.pole.count>=crystalPieces.poleCapacity){
   b.pole=bestPole(b,level,b.loadColor);b.blocked=null;b.route=null
  }else if(b.blocked!==null&&t-b.bumped>.5)b.blocked=null
  else if(b.blocked!==null&&t-b.blocked>1.0&&!b.staged){
   const alt=bestPole(b,level,null,b.pole)??bestPole(b,level===2?1:2,null,b.pole)
   if(alt&&alt!==b.pole){b.pole=alt;b.route=null}
   b.blocked=null
  }
  if(!b.pole){
   const alt=level===2?bestPole(b,1,b.loadColor):null
   if(alt){b.pole=alt}else{b.act=CLASSIFIER;b.elapsed=0;b.route=null;return}
  }
  const at=poleApproach(b,b.pole)
  if(!(b.staged&&gap(b,at)<.45)&&!drive(b,at,'Driving to CAVE L'+b.pole.level,{reach:.22})){b.elapsed=0;b.staged=false;return}
  if(b.staged)b.wantX=b.wantY=0
  const wp=toWorld(b.pole,s)
  b.face=Math.atan2(wp.y-b.y,wp.x-b.x);b.staged=true
  if(t-b.bumped<dt*1.5)b.elapsed=Math.max(0,b.elapsed-dt);else b.elapsed+=dt
  show(b,'Placing CAVE L'+b.pole.level)
  if(b.elapsed<r.alignment+r.placeTime)return
  const col=b.loadColor,matched=col===b.pole.color
  b.load=0;b.loadColor=null;b.elapsed=0;b.staged=false;b.act=-1;b.route=null
  if(b.shot()<r.placeAccuracy&&b.pole.count<crystalPieces.poleCapacity){
   b.pole.count++;if(matched)b.pole.matched++
   b.scored++
   const auto=t<teleopStart
   let pts
   if(b.pole.level===2){
    pts=auto?(matched?crystalPoints.autoL2Match:crystalPoints.autoL2):(matched?crystalPoints.teleopL2Match:crystalPoints.teleopL2)
    b.caveL2++;state.scored[s][auto?'autoL2':'caveL2']++
   }else{
    pts=auto?(matched?crystalPoints.autoL1Match:crystalPoints.autoL1):(matched?crystalPoints.teleopL1Match:crystalPoints.teleopL1)
    b.caveL1++;state.scored[s][auto?'autoL1':'caveL1']++
   }
   award(s,pts,auto?'autoCrystals':'teleopCrystals',b.i)
   emit(b.i,'CAVE L'+b.pole.level+(matched?' color match':'')+' +'+pts)
  }else{
   b.missed++
   drop({x:b.x+(b.shot()-.5)*.4,y:b.y+(b.shot()-.5)*.4},col)
   emit(b.i,'Missed CAVE placement')
  }
  b.pole=null
 }

 function scoreClassifier(b,targetSide=b.side){
  const r=robots[b.i],canShoot=r.shotRange>=2.2&&targetSide===b.side
  if(!b.spot||(b.blocked!==null&&t-b.blocked>1.0&&t-b.bumped<.5&&!b.staged)){
   b.spot=targetSide===b.side?classifierSpot(b,b.spot):toWorld({x:b.r+.04,y:classifier.y},targetSide)
   b.blocked=null;b.route=null
  }
  if(!drive(b,b.spot,'Driving to CLASSIFIER',{reach:.20})){b.elapsed=0;b.staged=false;return}
  const goal=toWorld(classifier,targetSide)
  b.face=Math.atan2(goal.y-b.y,goal.x-b.x);b.staged=true
  if(t-b.bumped<dt*1.5)b.elapsed=Math.max(0,b.elapsed-dt);else b.elapsed+=dt
  show(b,canShoot?'Shooting CLASSIFIER':'Placing CLASSIFIER')
  const need=canShoot?r.alignment+1/r.throughput:r.alignment+r.placeTime*.7
  if(b.elapsed<need)return
  const dist=gap(b,goal),hit=canShoot?b.shot()<shotChance(r,dist):b.shot()<r.placeAccuracy
  if(!hit)b.missed++
  launch(b,'classifier',goal.x,goal.y,canShoot?12:6,{hit,targetSide})
 }

 function scoreGemstone(b){
  const r=robots[b.i],s=b.side
  if(!b.hasGemstone){
   if(!winningRace(s)||state.gemstoneState[s]==='jewelry'||r.gemstoneTime<=0||r.gemstoneChance<=0){b.act=-1;return}
   const target=state.gemstonePos[s]
   if(!drive(b,target,'Driving for GEMSTONE',{reach:cave.r+b.r+.18})){b.elapsed=0;return}
   b.face=Math.atan2(target.y-b.y,target.x-b.x)
   if(t<endgameStart||state.gemstoneWinner!==s){show(b,'Waiting for ENDGAME');return}
   b.elapsed+=dt;show(b,'Picking GEMSTONE')
   if(b.elapsed<r.alignment+r.gemstoneTime*.5)return
   if(state.gemstoneState[s]==='peg'||state.gemstoneState[s]==='floor'){
    state.gemstoneState[s]='held';state.gemstoneHolder[s]=b.i
    b.hasGemstone=true;b.elapsed=0;b.route=null
    emit(b.i,'Picked up GEMSTONE')
   }
   return
  }
  if(!drive(b,jewelry,'Carrying GEMSTONE to JEWELRY',{reach:jewelry.r+b.r+.12})){b.elapsed=0;return}
  b.face=Math.atan2(jewelry.y-b.y,jewelry.x-b.x)
  b.elapsed+=dt;show(b,'Scoring GEMSTONE')
  if(b.elapsed<r.alignment+r.gemstoneTime*.5)return
  b.elapsed=0
  if(b.luck()<r.gemstoneChance){
   b.hasGemstone=false;b.gemstone=true;b.scored++;state.gemstoneState[s]='jewelry';state.gemstoneHolder[s]=-1
   state.gemstonePos[s]={x:jewelry.x,y:jewelry.y};state.gemstoneScored[s]=true
   state.scored[s].gemstone++;award(s,crystalPoints.gemstone,'gemstone',b.i)
   emit(b.i,'GEMSTONE scored in JEWELRY +30')
   b.act=-1;b.route=null
  }else{
   // Failed placement drops Gemstone near Jewelry; robot can retry or yield.
   b.missed++;b.hasGemstone=false;state.gemstoneState[s]='floor';state.gemstoneHolder[s]=-1
   state.gemstonePos[s]=loose({x:b.x+(b.shot()-.5)*.4,y:b.y+(b.shot()-.5)*.4})
   b.act=-1;b.route=null;emit(b.i,'GEMSTONE placement slipped')
  }
 }

 function climb(b){
  const r=robots[b.i],s=b.side
  if(r.endgame==='None'||r.dockChance===0){
   if(drive(b,toWorld({x:3.2,y:2.1},s),'Parking',{reach:.2}))show(b,'Parked')
   return
  }
  if(b.rung<0||rungUsed[s][b.rung]){b.rung=chooseRung(b);b.elapsed=0;b.staged=false;b.route=null}
  if(b.rung<0){
   if(drive(b,toWorld({x:3.2,y:2.1},s),'Parking',{reach:.2}))show(b,'Parked')
   return
  }
  const rg=caveExit.rungs[b.rung]
  if(!b.staged){
   if(!drive(b,toWorld(rg.approach,s),'Returning to CAVE EXIT',{reach:.14}))return
   b.staged=true;b.route=null
  }
  if(!drive(b,toWorld(rg.climb,s),'Lining up with rung',{reach:.08,direct:true}))return
  b.face=-Math.PI/2
  if(t<endgameStart){show(b,'Waiting for ENDGAME');return}
  b.elapsed+=dt;show(b,'Climbing')
  if(b.elapsed<r.alignment+r.dockTime)return
  b.elapsed=0
  if(b.luck()<r.dockChance){
   b.docked=true;rungUsed[s][b.rung]=true;state.climbed[s]++
   award(s,crystalPoints.exitCave,'climb',b.i)
   emit(b.i,'Exited the Cave +20')
  }else emit(b.i,'Climb attempt slipped') // Line up and pull again on the same rung.
 }

 function defend(b,mode){
  const foe=1-b.side,r=robots[b.i]
  if(mode==='jewel'){
   // Guard the JEWELRY or intercept the opponent's Gemstone carrier, releasing pins before the time limit.
   const carrier=bots.find(o=>o.side===foe&&(o.hasGemstone||t>=endgameStart&&!o.load&&!o.docked&&o.v<.5&&gap(o,toWorld(cave,foe))<cave.r+o.r+.4))
   b.mark=carrier?carrier.i:-1
   let guardSpot
   if(carrier&&t<b.backOff){
    const sep=gap(b,carrier)||1,nx=(b.x-carrier.x)/sep,ny=(b.y-carrier.y)/sep
    guardSpot={x:carrier.x+nx*(b.r+carrier.r+1.8)-ny*.6,y:carrier.y+ny*(b.r+carrier.r+1.8)+nx*.6}
   }else{
    guardSpot=carrier?{x:(carrier.x+jewelry.x)/2,y:(carrier.y+jewelry.y)/2}:toWorld({x:W/2-.7,y:jewelry.y},b.side)
   }
   guardSpot={x:clamp(guardSpot.x,b.r+.05,W-b.r-.05),y:clamp(guardSpot.y,b.r+.05,H-b.r-.05)}
   if(drive(b,guardSpot,'Defending JEWELRY',{reach:.12,finalSpeed:1.5}))show(b,'Guarding JEWELRY')
   return
  }
  if(b.mark<0||t>=b.nextMark){
   let best=-Infinity,mark=-1
   for(const o of bots){
    if(o.side!==foe||o.docked)continue
    const lx=localX(o,foe),bound=mode==='choke'?(lx>wing?2:-1)+(o.load?0:.5):o.load*2+o.staged*1.1+(lx<wing+1.5?.6:0)
    const val=bound-gap(o,b)*.3-(bots.some(a=>a!==b&&a.side===b.side&&a.mark===o.i)?2:0)+(o.i===b.mark?.7:0)
    if(val>best){best=val;mark=o.i}
   }
   b.mark=mark;b.nextMark=t+.6
  }
  const o=bots[b.mark]
  if(!o){show(b,'Watching');b.wantX=b.wantY=0;return}
  const goal=o.load?toWorld(localX(o,foe)<2.8?classifier:cave,foe):toWorld(mine,foe)
  let dx=goal.x-o.x,dy=goal.y-o.y,m=span(dx,dy)||1
  const inEnd=t>=endgameStart
  const danger=inAnyZone(o,o.r+.55,foe)
  let target
  if(inEnd&&inClimbZone(b,b.r+.2,foe)){
   target=toWorld({x:clamp(localX(b,foe),b.r+.2,W-b.r-.2),y:caveExit.yMax+b.r+.5},foe)
  }else if(t<b.backOff){
   // Step laterally/away from victim to end the pin before its three-second threshold.
   const sep=gap(b,o)||1,nx=(b.x-o.x)/sep,ny=(b.y-o.y)/sep
   target={x:o.x+nx*(b.r+o.r+2.2)-ny*.8,y:o.y+ny*(b.r+o.r+2.2)+nx*.8}
   }else if(danger){
   // Wait outside the opponent's protected zone along their exit lane.
   if(inMineZone(o,o.r+.55,foe))target=toWorld({x:W-2.75,y:6.15},foe)
   else if(inCaveZone(o,o.r+.55,foe))target=toWorld({x:cave.x+2.45,y:cave.y},foe)
   else if(inClimbZone(o,o.r+.55,foe))target=toWorld({x:3.25,y:2.3},foe)
   else target=toWorld({x:1.45,y:classifier.y},foe)
  }else{
   // Cut the lane: meet the opponent at the first point on its trip this robot can reach in time.
   const spacing=b.r+o.r-.05,pace=cruise(robots[o.i]),mine=cruise(r)
   let reachAt=m
   for(let d=spacing;d<m;d+=.4)if(gap(b,{x:o.x+dx/m*d,y:o.y+dy/m*d})/mine<=(d-spacing)/pace+.1){reachAt=d;break}
   target={x:o.x+dx/m*reachAt,y:o.y+dy/m*reachAt}
  }
  if(mode==='choke'&&localX(o,foe)<W-wing&&!o.load&&t>=b.backOff)target=toWorld({x:W-2.85,y:6.05},foe)
  // Keep defender target strictly outside all opponent protected zones.
  const lx=localX(target,foe)
  if(inCaveOct(lx,target.y,b.r+.25)){
   const a=Math.atan2(target.y-cave.y,lx-cave.x),nx=cave.x+Math.cos(a)*(cave.zoneHalf+b.r+.35)
   target={x:foe?W-nx:nx,y:cave.y+Math.sin(a)*(cave.zoneHalf+b.r+.35)}
  }
  if((W-lx)*.5+(H-target.y)*.866025<1.11+b.r+.25){
   const nx=W-1.95;target.x=foe?W-nx:nx;target.y=Math.min(target.y,6.75)
  }
  if(localX(target,foe)>caveExit.xMin-b.r-.25&&localX(target,foe)<caveExit.xMax+b.r+.25&&target.y<caveExit.yMax+b.r+.25){
   target.y=caveExit.yMax+b.r+.35
  }
  if(localX(target,foe)<classifier.zoneDepth+b.r+.4&&Math.abs(target.y-classifier.y)<classifier.zoneHalf+b.r+.25){
   const nx=classifier.zoneDepth+b.r+.45;target.x=foe?W-nx:nx
  }
  target={x:clamp(target.x,b.r+.05,W-b.r-.05),y:clamp(target.y,b.r+.05,H-b.r-.05)}
  if(t>=(b.replan??0)){b.route=null;b.replan=t+.25}
  if(drive(b,target,mode==='choke'?'Guarding MINE lane':'Defending',{reach:.06,finalSpeed:1.5}))show(b,'Defending')
 }

 function perform(b){
  const r=robots[b.i],s=b.side
  switch(b.act){
   case MINE:{
    reserveMine(b)
    if(!drive(b,mineSpot(b),'Driving to MINE',{reach:b.elapsed?.24:.14})){b.elapsed=0;return}
    if(b.lane<0){show(b,'Waiting');return}
    b.face=s?Math.PI*.75:Math.PI*.25;b.elapsed+=dt;show(b,'Loading MINE')
    if(b.elapsed>=r.mineTime){
     const col=chooseMineColor(b)
     if(col){mineStock[s][col]--;b.load=1;b.loadColor=col;b.collected++;b.act=-1;b.elapsed=0;b.route=null;b.lane=-1}
    }
    return
   }
   case WING:case MIDLINE:case STEAL:{
    if(b.target&&floor.includes(b.target)){fetchFloor(b,b.target,b.act===STEAL?'Stealing CRYSTAL':'Collecting');return}
    // Receiver half of handoff: intercept incoming pass in own wing!
    if(b.act===WING){
     const pass=air.find(f=>f.side===s&&f.kind==='pass')
     if(pass){drive(b,{x:pass.tx,y:pass.ty},'Receiving pass',{reach:.2,finalSpeed:1});return}
    }
    b.act=-1;return
   }
   case CAVE_L2:scoreCave(b,2);return
   case CAVE_L1:scoreCave(b,1);return
   case CLASSIFIER:scoreClassifier(b,s);return
   case FERRY:{
    if(!b.spot)b.spot=ferrySpot(b)
    const rolling=localX(b,s)<=W-wing-b.r-.1
    if(!drive(b,b.spot,'Driving to pass',rolling?{limit:2.2}:{finalSpeed:1})&&!rolling){b.elapsed=0;return}
    b.elapsed+=dt;show(b,'Passing')
    const aim=toWorld(passAim,s)
    b.face=Math.atan2(aim.y-b.y,aim.x-b.x)
    if(b.elapsed<r.alignment+.25||localX(b,s)>W-wing-b.r)return
    const spread=.35+(1-r.passAccuracy)*2.8,ang=b.shot()*2*Math.PI,far=Math.sqrt(b.shot())*spread
    b.passed++;state.passes[s]++
    launch(b,'pass',clamp(aim.x+Math.cos(ang)*far*1.3,.4,W-.4),clamp(aim.y+Math.sin(ang)*far,.4,H-.4),10,{hit:true});return
   }
   case MARK:defend(b,'mark');return
   case CHOKE:defend(b,'choke');return
   case GEMSTONE:scoreGemstone(b);return
   case DEF_JEWEL:defend(b,'jewel');return
   case CLIMB:climb(b);return
  }
 }

 function runAuto(b){
  const s=b.side,c=plans[b.i][b.cmd],done=()=>{b.cmd++;b.checked=false;b.elapsed=0;b.route=null;b.spot=null;b.pole=null;b.staged=false}
  b.intent=c?'AUTO · '+c.action:'AUTO complete'
  b.reason='Programmed AUTO'
  if(!c){show(b,'AUTO complete');return}
  if(c.action==='wait'){b.elapsed+=dt;show(b,'Waiting');if(b.elapsed>=c.seconds)done()}
  else if(c.action==='move'){if(drive(b,toWorld(c,s),'Driving',{reach:.2,finalSpeed:1}))done()}
  else if(c.action==='cave'){
   if(!b.load){done();return}
   const lv=robots[b.i].maxCaveLevel>=2&&openPoles(s,2).length?2:1
   scoreCave(b,lv)
   if(!b.load)done()
  }else if(c.action==='classifier'){
   if(!b.load){done();return}
   scoreClassifier(b,s)
   if(!b.load)done()
  }else{
   const p=floor.find(p=>p.staged===(c.action==='wing'?'wing'+s:'mid')+c.slot)
   const at=c.action==='wing'?toWorld(wingCrystals[c.slot],s):midCrystals[c.slot]
   if(b.load||(!p&&gap(b,at)<1.5)){done();return}
   if(p){
    if(gap(b,p)<b.r+.14&&b.elapsed===0&&!b.checked){
     b.checked=true
     if(b.luck()>crystalAssumptions.autoPickup){delete p.staged;emit(b.i,'AUTO pickup missed');done();return}
    }
    // Stay strictly on own half during AUTO to avoid crossing fouls.
    const targetPos=c.action==='midline'?{x:s?Math.max(W/2+b.r+.04,p.x):Math.min(W/2-b.r-.04,p.x),y:p.y}:p
    if(gap(b,p)<=b.r+.16)fetchFloor(b,p,c.action==='wing'?'Collecting wing':'Racing midline')
    else drive(b,targetPos,c.action==='wing'?'Collecting wing':'Racing midline',{reach:.06,finalSpeed:1.5})
    if(b.load)done()
   }else drive(b,at,'Racing midline',{reach:1.4,finalSpeed:2})
  }
 }

 function move(b){
  const r=robots[b.i],dx=b.wantX-b.vx,dy=b.wantY-b.vy,change=span(dx,dy),k=change?Math.min(1,r.acceleration*dt/change):0
  b.vx+=dx*k;b.vy+=dy*k;b.x+=b.vx*dt;b.y+=b.vy*dt
  b.v=span(b.vx,b.vy)
  const face=b.face??(b.v>.3?Math.atan2(b.vy,b.vx):b.angle)
  b.angle+=clamp(Math.atan2(Math.sin(face-b.angle),Math.cos(face-b.angle)),-7*dt,7*dt)
 }
 const solidSets=sharedSolids
 function contain(b){
  if(b.docked)return
  for(let s=0;s<solidSets.length;s++){
   const o=solidSets[s],dx=b.x-o.x,dy=b.y-o.y,min=o.r+b.r
   if(dx*dx+dy*dy>=min*min)continue
   const d=span(dx,dy)||1,vn=(b.vx*dx+b.vy*dy)/d
   b.x=o.x+dx/d*min;b.y=o.y+dy/d*min
   if(vn<0){b.vx-=vn*dx/d;b.vy-=vn*dy/d}
  }
  b.x=clamp(b.x,b.r,W-b.r);b.y=clamp(b.y,b.r,H-b.r)
 }
 const autoCrossed=bots.map(()=>false)
 function checkPairFoul(off,victim,dir,nx,ny,link){
  const pressing=off.mark===victim.i&&victim.v<.45&&!victim.docked
  // The pin timer counts time the victim is held still, not all contact. Half a second free ends the count.
  const pin=dir<0?link.pinA:link.pinB
  if(pressing){pin.time+=dt;pin.last=t}else if(t-pin.last>.5)pin.time=0
  if(pressing&&pin.time>1.8&&t>off.backOff)off.backOff=t+1.8
  if(pressing&&pin.time>3){foul(off.i,crystalPoints.minorFoul,'Pinning',true);pin.time=0}
  if(t-link.called<4)return
  const zone=victim.side,inEnd=t>=endgameStart
  const cp={x:victim.x+dir*nx*victim.r,y:victim.y+dir*ny*victim.r}
  const pushingInto=off.vx*(victim.x-off.x)+off.vy*(victim.y-off.y)>.15
  if(t<autoEnd){
   if(localX(off,off.side)-off.r>W/2+.0254){link.called=t;foul(off.i,crystalPoints.majorFoul,'AUTO contact across midfield',true)}
  }else if(victim.docked||(inEnd&&inClimbZone(victim,victim.r,zone))){
   link.called=t;foul(off.i,crystalPoints.majorFoul,'Climb Zone protection',true)
  }else if(fullyInZone(victim,victim.r,zone)||(inAnyZone(cp,0,zone)&&(inAnyZone(off,0,zone)||pushingInto))){
   const deep=inAnyZone(off,0,zone)
   link.called=t;foul(off.i,crystalPoints.minorFoul,'Protected Zone contact',deep)
  }
 }
 function collide(){
  for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
   const a=bots[i],b=bots[j],dx=b.x-a.x,dy=b.y-a.y,min=a.r+b.r,link=pair[i*6+j],square=dx*dx+dy*dy
   if(square>=(min+.12)**2){
    if(link.touching&&(link.quiet+=dt)>.6){link.touching=false;link.pinA.time=link.pinB.time=0}
    continue
   }
   if(square>=min*min)continue
   const d=Math.sqrt(square)||.01,nx=dx/d,ny=dy/d,over=min-d
   if(a.docked&&b.docked)continue
   const share=a.docked?0:b.docked?1:(a.side===b.side&&a.staged&&!b.staged)?0:(a.side===b.side&&b.staged&&!a.staged)?1:.5
   a.x-=nx*over*share;a.y-=ny*over*share;b.x+=nx*over*(1-share);b.y+=ny*over*(1-share)
   const closing=(a.vx-b.vx)*nx+(a.vy-b.vy)*ny
   if(closing>0){a.vx-=closing*nx*share;a.vy-=closing*ny*share;b.vx+=closing*nx*(1-share);b.vy+=closing*ny*(1-share)}
   if(a.side!==b.side){
    const slide=((a.vx-b.vx)*-ny+(a.vy-b.vy)*nx)*crystalAssumptions.bumperGrip
    a.vx+=slide*ny*share;a.vy-=slide*nx*share;b.vx-=slide*ny*(1-share);b.vy+=slide*nx*(1-share)
   }
   contain(a);contain(b)
   if(a.side===b.side)continue
   a.bumped=b.bumped=t
   if(a.load)a.blocked??=t
   if(b.load)b.blocked??=t
   if(!link.touching)link.touching=true
   link.quiet=0
   checkPairFoul(a,b,-1,nx,ny,link)
   checkPairFoul(b,a,1,nx,ny,link)
  }
 }

 function processAirAndChutes(){
  for(const s of [0,1]){
   for(let k=chute[s].length-1;k>=0;k--){
    if(t<chute[s][k].ready)continue
    const c=chute[s].splice(k,1)[0]
    mineStock[s][c.color]++
   }
  }
  for(let k=air.length-1;k>=0;k--){
   const f=air[k]
   if(t<f.land)continue
   air.splice(k,1)
   const b=bots[f.i]
   if(f.kind==='pass'){drop({x:f.tx,y:f.ty},f.color);continue}
   // Classifier shot/placement.
   const ts=f.targetSide??f.side
   if(!f.hit){
    if(b.shot()<.08){state.out++;continue}
    drop(toWorld({x:.6+b.shot()*1.6,y:classifier.y+(b.shot()-.5)*2.0},ts),f.color)
   }else{
    state.classifier[ts]++
    if(ts!==f.side)state.coopertition[f.side]++
    b.scored++;b.classifier++
    state.scored[ts][f.auto?'autoClassifier':'classifier']++
    award(ts,crystalPoints.classifier,f.auto?'autoCrystals':'teleopCrystals',ts===f.side?f.i:-1)
    chute[ts].push({color:f.color,ready:t+1.0})
    emit(f.i,(ts!==f.side?'Coopertition ':'')+'CLASSIFIER +1')
   }
  }
 }

 snap()
 const steps=Math.round(total/dt)
 for(let tick=0;tick<steps;tick++){
  t=tick*dt
  const auto=t<autoEnd-1e-9,teleop=t>=teleopStart-1e-9&&t<teleopEnd-1e-9
  if(tick===Math.round(autoEnd/dt)){
   for(const b of bots){b.act=-1;b.elapsed=0;b.route=b.spot=b.target=b.pole=null;b.staged=false}
  }
  if(!autoOnly&&tick===Math.round(endgameStart/dt)){
   for(const b of bots)if(!b.docked)b.next=0
  }
  // At start of Endgame (t = 138 s), judge CLASSIFIER lead for GEMSTONE access.
  if(!autoOnly&&state.gemstoneWinner<0&&t>=endgameStart-1e-9){
   if(state.classifier[0]!==state.classifier[1])state.gemstoneWinner=state.classifier[0]>state.classifier[1]?0:1
   else if(score[0]!==score[1])state.gemstoneWinner=score[0]>score[1]?0:1
   else state.gemstoneWinner=order()<.5?0:1
   emit(state.gemstoneWinner*3,'Endgame: '+(state.gemstoneWinner?'Blue':'Red')+' unlocked GEMSTONE')
  }
  processAirAndChutes()
  if(teleop&&tick%5===0)agree()
  const flip=order()<.5
  for(let k=0;k<6;k++){
   const b=bots[flip?5-k:k],r=robots[b.i]
   b.wantX=b.wantY=0;b.face=undefined;b.driving=false
   if(b.docked){
    b.vx=b.vy=b.v=0;show(b,'Climbed')
   }else if(t>=b.fails&&t<b.fails+r.recovery){
    if(b.hasGemstone){
     b.hasGemstone=false;state.gemstoneState[b.side]='floor';state.gemstoneHolder[b.side]=-1
     state.gemstonePos[b.side]=loose({x:b.x,y:b.y})
    }
    show(b,'Recovering')
   }else if(auto){
    if(r.auto)runAuto(b);else show(b,'AUTO disabled')
   }else if(teleop){
    decide(b);perform(b)
   }else show(b,t<teleopStart?'Transition':'Final')
   if(b.action==='Recovering'||(!auto&&!teleop))b.staged=b.staged&&b.rung>=0
  }
  if(auto||teleop){
   avoidRobots()
   for(const b of bots)if(!b.docked){move(b);contain(b)}
   collide()
  }else for(const b of bots)b.vx=b.vy=b.v=0
  if(auto){
   for(const b of bots){
    if(!b.left&&Math.abs(localX(b,b.side)-crystalField.start)>b.r+.05){
     b.left=true;award(b.side,crystalPoints.leave,'leave',b.i)
    }
    const crossed=localX(b,b.side)-b.r>W/2+.0254
    if(crossed&&!autoCrossed[b.i])foul(b.i,crystalPoints.majorFoul,'AUTO midfield crossing',true)
    autoCrossed[b.i]=crossed
   }
  }
  t=(tick+1)*dt
  if(tick===steps-1)processAirAndChutes()
  if(tick%2===1)snap()
 }
 const results=crystalResults(state,score)
 const caveScored=state.cavePoles.reduce((n,list)=>n+list.reduce((s,p)=>s+p.count,0),0)
 const inventory={
  mine:[supplyCount(0),supplyCount(1)],
  chute:[chute[0].length,chute[1].length],
  floor:floor.length,
  air:air.length,
  held:bots.reduce((n,b)=>n+b.load,0),
  cave:caveScored,
  out:state.out,
  total:supplyCount(0)+supplyCount(1)+chute[0].length+chute[1].length+floor.length+air.length+bots.reduce((n,b)=>n+b.load,0)+caveScored+state.out,
  gemstones:state.gemstoneState.length
 }
 return {
  frames,events,score,results,inventory,
  bonus:results.map(r=>r.bonus.some(Boolean)),
  bots:bots.map(({x,y,angle,v,side,load,loadColor,hasGemstone,action,points,auto,scored,collected,missed,passed,stolen,fouls,docked,gemstone,caveL2,caveL1,classifier:cls,time})=>
   ({x,y,angle,v,side,load,loadColor,hasGemstone,action,points,auto,scored,collected,missed,passed,stolen,fouls,docked,gemstone,caveL2,caveL1,classifier:cls,time}))
 }
}
