import {validReefPolicy,reefChoice,reefActions} from './reef-policy.js'
import {reefWasmRoute} from './navigation-wasm.js'
// Rules: supplied 2025GameManual.pdf, pp.19–28, 45–50, 65–73.
// SI internally; public editors convert to imperial. Geometry is nominal, not CAD.
export const reefField={width:17.55,height:8.05,reefX:4.49,reefY:4.025,reefApothem:.83,zoneApothem:1.1875,start:7.56}
export const reefChoices={role:['Balanced','Coral specialist','Algae specialist','Defense'],coralLevel:['L1','L2','L3','L4'],algaeGoal:['Processor','Net'],stationPreference:['Nearest','Upper','Lower'],cage:['None','Shallow','Deep'],humanPlan:['Hold','Return to field','Shoot net']}
export const reefRanges={size:[.55,.96],speed:[.5,6],acceleration:[.5,10],skill:[.1,1],intake:[.1,5],throughput:[.2,10],accuracy:[0,1],alignment:[.1,4],dockTime:[1,30],dockChance:[0,1],failure:[0,1],recovery:[1,30],returnAt:[3,35],netAccuracy:[0,1],humanAccuracy:[0,1],algaeTime:[.2,8],maxLevel:[1,4,1]}
export const reefStrategy=['role','auto','preload','coralLevel','algaeGoal','stationPreference','cage','returnAt','humanPlan','humanAccuracy','autoPath','learnedReefPolicy']
export const localToWorld=(p,s)=>s?{x:reefField.width-p.x,y:reefField.height-p.y}:{...p}
export const reefStart=i=>localToWorld({x:reefField.start,y:[1.45,4.025,6.6][i%3]},+(i>=3))
export function reefTarget(command,robot,slot=0){
 const f=reefField,c=command
 if(c.action==='move')return {x:c.x,y:c.y}
 if(c.action==='station')return {x:1.2,y:c.station?f.height-1.2:1.2}
 if(c.action==='pickup')return {x:1.22,y:[2.35,4.025,5.7][c.slot??0]}
 if(c.action==='net')return {x:f.width/2-1.15,y:5.95}
 if(c.action==='processor')return {x:5.98,y:f.height-robot.size/2-.1}
 if(c.action==='climb')return {x:f.width/2-.15,y:f.height/2+[1.05,2.14,3.24][slot%3]}
 if(c.action==='wait')return reefStart(slot)
 const face=c.face??Math.floor((c.branch??0)/2),a=face*Math.PI/3,tangent=c.action==='algae'?0:((c.branch??0)%2?1:-1)*.165
 const radius=f.reefApothem+robot.size/2+.24
 return {x:f.reefX+Math.cos(a)*radius-Math.sin(a)*tangent,y:f.reefY+Math.sin(a)*radius+Math.cos(a)*tangent}
}
export const defaultReefAuto=slot=>[{action:'score',level:4,branch:[10,0,2][slot%3]},{action:'station',station:slot%3===2?1:0},{action:'score',level:4,branch:[11,1,3][slot%3]}]
export const reefscape={game:{version:2025,name:'REEFSCAPE',...reefField,auto:15,teleop:135,endgame:0},seed:42,robots:Array.from({length:6},(_,i)=>({name:['Atlas','Nova','Titan','Orion','Vega','Apex'][i],size:.8,speed:4.3,acceleration:4.8,skill:.94,capacity:1,intake:.65,throughput:1.1,accuracy:.9,alignment:.25,dockTime:6,dockChance:.88,failure:.02,recovery:5,role:i%3===1?'Balanced':'Coral specialist',auto:true,preload:1,coralLevel:'L4',maxLevel:4,algaeGoal:'Processor',algaeTime:1.1,netAccuracy:.72,stationPreference:'Nearest',cage:'Deep',returnAt:14,humanPlan:'Shoot net',humanAccuracy:.45,autoPath:defaultReefAuto(i)}))}
export function checkReef(p){
 if(p?.game?.version!==2025||!Array.isArray(p.robots)||p.robots.length!==6)throw Error('REEFSCAPE requires six robots.')
 for(const key of ['width','height','auto','teleop','endgame'])if(p.game[key]!==reefscape.game[key])throw Error('Use the manual-backed REEFSCAPE field and match timing.')
 if(!Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647)throw Error('Invalid match seed.')
 for(const r of p.robots){
  if(r.learnedReefPolicy!==undefined&&!validReefPolicy(r.learnedReefPolicy))throw Error('Invalid learned REEFSCAPE policy.')
  if(typeof r.name!=='string'||!r.name.trim()||r.name.length>36)throw Error('Use a robot name of 1–36 characters.')
  for(const [key,[min,max,step]] of Object.entries(reefRanges))if(!Number.isFinite(r[key])||r[key]<min||r[key]>max||step&&!Number.isInteger(r[key]))throw Error('Invalid REEFSCAPE robot '+key)
  for(const [key,options] of Object.entries(reefChoices))if(!options.includes(r[key]))throw Error('Invalid REEFSCAPE '+key)
  if(r.capacity!==1||![0,1].includes(r.preload)||typeof r.auto!=='boolean')throw Error('Start with zero or one CORAL; possession is one of each type.')
  if(!Array.isArray(r.autoPath)||r.autoPath.length>32)throw Error('AUTO supports up to 32 commands.')
  for(const c of r.autoPath){
   if(!['move','score','station','pickup','algae','processor','net','wait'].includes(c.action))throw Error('Unknown AUTO command.')
   const int=(k,a,b)=>Number.isInteger(c[k])&&c[k]>=a&&c[k]<=b
   if(c.action==='score'&&(!int('level',1,4)||!int('branch',0,11)))throw Error('Choose a CORAL level and branch.')
   if(c.action==='station'&&!int('station',0,1)||c.action==='pickup'&&!int('slot',0,2)||c.action==='algae'&&!int('face',0,5))throw Error('Choose an AUTO pickup location.')
   if(c.action==='wait'&&(!Number.isFinite(c.seconds)||c.seconds<0||c.seconds>15))throw Error('Wait must be 0–15 seconds.')
   if(c.action==='move'&&(!Number.isFinite(c.x)||!Number.isFinite(c.y)||c.x<.5||c.x>17.05||c.y<.5||c.y>7.55))throw Error('Keep waypoints inside the field.')
  }
 }
}
export function reefResults(state){
 const coop=state.processor.every(n=>n>=2)
 return [0,1].map(s=>{
  const levels=state.nodes[s].map(row=>row.reduce((n,v)=>n+v,0)),bonuses=[state.leave[s]===3&&state.autoCoral[s]>0,levels.filter(n=>n>=7).length>=(coop?3:4),state.barge[s]>=16||state.cageProtected[s]]
  return {total:state.score[s],coral:state.coral[s],algae:state.algaePoints[s],leave:state.leave[s]*3,barge:state.barge[s],credit:state.credit[s],levels,processor:state.processor[s],net:state.net[s],coop,bonus:bonuses,rp:bonuses.filter(Boolean).length+(state.score[s]>state.score[1-s]?3:state.score[s]===state.score[1-s]?1:0)}
 })
}
const clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),distance=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
// Conservative circular clearance for the hexagon, plus the BARGE center upright.
// Navigation is planned around these fixed solids; AUTO routes are compiled before play.
export function reefSolids(){return [{x:4.49,y:4.025,r:.959},{x:17.55-4.49,y:4.025,r:.959},{x:8.775,y:4.025,r:.29}]}
export function reefRoute(start,end,size){
 const route=reefWasmRoute(start,end,size)
 if(route)return route
 const solids=reefSolids(),clear=size/2+.06
 const valid=p=>p.x>=size/2+.05&&p.x<=17.55-size/2-.05&&p.y>=size/2+.05&&p.y<=8.05-size/2-.05&&Math.min(p.x,17.55-p.x)+Math.min(p.y,8.05-p.y)>=1.6+size*.71
 const visible=(a,b)=>{if(!valid(b))return false;const dx=b.x-a.x,dy=b.y-a.y,l=dx*dx+dy*dy;return solids.every(o=>{const u=l?clamp(((o.x-a.x)*dx+(o.y-a.y)*dy)/l,0,1):0;return Math.hypot(a.x+u*dx-o.x,a.y+u*dy-o.y)>=Math.min(o.r+clear-.025,Math.hypot(a.x-o.x,a.y-o.y)-.001)})}
 if(visible(start,end))return [end]
 const nodes=[start,end];for(const o of solids)for(let k=0;k<16;k++){const a=k*Math.PI/8,p={x:o.x+Math.cos(a)*(o.r+clear+.12),y:o.y+Math.sin(a)*(o.r+clear+.12)};if(valid(p))nodes.push(p)}
 const costs=nodes.map(()=>Infinity),prev=[],visited=new Set();costs[0]=0
 for(let step=0;step<nodes.length;step++){let u=-1;for(let k=0;k<nodes.length;k++)if(!visited.has(k)&&(u<0||costs[k]<costs[u]))u=k;if(u<0||!Number.isFinite(costs[u]))break;if(u===1){const path=[];for(let j=1;j!==0;j=prev[j])path.unshift(nodes[j]);return path}visited.add(u);for(let v=1;v<nodes.length;v++)if(!visited.has(v)&&visible(nodes[u],nodes[v])){const d=costs[u]+distance(nodes[u],nodes[v]);if(d<costs[v]){costs[v]=d;prev[v]=u}}}
 return []
}
export function compileReefAuto(robot,index){
 const side=+(index>=3);let start=reefStart(index)
 return robot.autoPath.map(command=>{const target=command.action==='wait'?start:localToWorld(reefTarget(command,robot,index%3),side),route=command.action==='wait'?[]:reefRoute(start,target,robot.size);if(route.length)start=target;return {...command,target,route}})
}
export function simulateReef(project,record=true,autoOnly=false,learning=null){
 checkReef(project)
 const robots=project.robots,f=reefField,dt=.05,total=autoOnly?18:156
 let seed=project.seed;const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
 const state={score:[0,0],coral:[0,0],algaePoints:[0,0],leave:[0,0],autoCoral:[0,0],barge:[0,0],credit:[0,0],processor:[0,0],net:[0,0],nodes:[0,1].map(()=>Array.from({length:4},()=>Array(12).fill(0))),reefAlgae:[Array(6).fill(true),Array(6).fill(true)],cageProtected:[false,false]}
 const supply=[0,1].map(s=>60-robots.slice(s*3,s*3+3).reduce((a,r)=>a+r.preload,0)),human=[0,1].map(()=>({held:0,thrown:0,scored:0,timer:0})),pieces=[]
 for(let s=0;s<2;s++)for(let k=0;k<3;k++){const p=localToWorld({x:1.22,y:[2.35,4.025,5.7][k]},s);pieces.push({...p,type:'Coral',side:s,slot:k},{...p,x:p.x+.22,type:'Algae',side:s,slot:k})}
 const bots=robots.map((r,i)=>({...reefStart(i),side:+(i>=3),angle:i<3?Math.PI:0,v:0,vx:0,vy:0,load:r.preload,coral:r.preload,algae:0,action:'Ready',points:0,collected:0,scored:0,missed:0,auto:0,docked:false,fouls:0,time:{},cmd:0,elapsed:0,task:null,route:[],step:0,failedAt:random()<r.failure?18+random()*125:Infinity}))
 const programs=robots.map(compileReefAuto),frames=[],events=[],contacts=new Map(),overSide=[0,0]
 const emit=(i,msg,t)=>{if(record)events.push({i,msg,tick:Math.round(t*10)})}
 const credit=(s,n,type,i,t)=>{state.score[s]+=n;state[type][s]+=n;if(i>=0){bots[i].points+=n;if(t<15)bots[i].auto+=n}}
 const foul=(i,n,rule,t)=>{bots[i].fouls++;credit(1-bots[i].side,n,'credit',-1,t);emit(i,rule+' · '+n+' points to opponent',t)}
 const snap=t=>{if(record)frames.push({t,score:[...state.score],pieces:pieces.map(p=>[p.x,p.y,p.type]),nodes:structuredClone(state.nodes),reefAlgae:state.reefAlgae.map(a=>[...a]),supply:[...supply],humans:structuredClone(human),bots:bots.map(b=>({x:b.x,y:b.y,angle:b.angle,v:b.v,load:b.coral+b.algae,coral:b.coral,algae:b.algae,loadType:b.coral?'Coral':b.algae?'Algae':'',action:b.action,intent:b.intent,points:b.points,collected:b.collected,scored:b.scored,fouls:b.fouls,docked:b.docked}))})}
 function availableScore(s,c,r){return c.level<=r.maxLevel&&(c.level===1||!state.nodes[s][c.level-1][c.branch])&&(c.level===1||c.level===4||!state.reefAlgae[s][Math.floor(c.branch/2)]||c.level!==(Math.floor(c.branch/2)%2?2:3))}
 function pickTask(i,t){
  const b=bots[i],r={...robots[i]},s=b.side,local=localToWorld(b,s),reserved=c=>bots.some((o,j)=>j!==i&&o.side===s&&o.task?.action===c.action&&(c.action==='score'?o.task.branch===c.branch&&o.task.level===c.level:c.action==='algae'?o.task.face===c.face:false))
  if(r.learnedReefPolicy){
   const partners=bots.filter((o,j)=>o.side===s&&j!==i),ownFloor=pieces.filter(p=>s?p.x>8.775:p.x<8.775),algaeAvailable=state.reefAlgae[s].filter(Boolean).length,remaining=153-t
   const features=[1,t/153,Math.tanh((state.score[s]-state.score[1-s])/40),algaeAvailable/6,state.nodes[s].slice(1).flat().filter(n=>!n).length/36,b.coral,b.algae,Math.max(0,1-remaining/40),partners.filter(o=>o.task?.action==='algae').length/2,partners.filter(o=>o.task?.action==='score').length/2,local.x/8.775]
   const mask=[!b.algae&&(!!b.coral||supply[s]>0||ownFloor.some(p=>p.type==='Coral')),!b.coral&&!b.algae&&(algaeAvailable>0||ownFloor.some(p=>p.type==='Algae')),!!b.algae,!!b.algae,!b.coral&&!b.algae&&!partners.some(o=>o.task?.action==='defend'),remaining<40]
   const decision=reefChoice(r.learnedReefPolicy,features,mask,learning?.side===s?learning.random:null)
   if(decision){learning?.onDecision?.(i,decision);b.policyDecision=reefActions[decision.action];if(decision.action===5)return {action:'climb'};r.cage='None';r.role=decision.action===0?'Coral specialist':decision.action===4?'Defense':'Algae specialist';if(decision.action===2||decision.action===3)r.algaeGoal=decision.action===2?'Processor':'Net'}
  }
  const target=c=>localToWorld(reefTarget(c,r,i%3),s),distanceCost=c=>distance(b,target(c))
  if(r.cage!=='None'&&153-t<=r.returnAt)return {action:'climb'}
  if(b.algae)return {action:r.algaeGoal==='Net'?'net':'processor'}
  if(b.coral){const options=[];for(let level=1;level<=r.maxLevel;level++)for(let branch=0;branch<12;branch++){const c={action:'score',level,branch};if(availableScore(s,c,r)&&!reserved(c))options.push({...c,utility:([2,3,4,5][level-1]+(r.coralLevel==='L'+level?1.4:0))/(1/r.throughput+r.alignment+distanceCost(c)/(r.speed*r.skill))})}options.sort((a,b)=>b.utility-a.utility);if(options.length)return options[0]}
  if(r.role==='Defense'&&!b.coral&&t<130&&!bots.some((o,j)=>j!==i&&o.side===s&&o.task?.action==='defend')){const opponents=bots.map((o,j)=>({o,j})).filter(({o})=>o.side!==s&&!o.docked&&distance(o,localToWorld({x:4.49,y:4.025},1-s))>2);if(opponents.length)return {action:'defend',opponent:opponents.sort((a,c)=>c.o.coral-a.o.coral)[0].j}}
  if(r.role!=='Coral specialist'){
   const algae=state.reefAlgae[s].map((has,face)=>({has,action:'algae',face})).filter(c=>c.has&&!reserved(c)).sort((a,c)=>distanceCost(a)-distanceCost(c))
   if(algae.length&&(r.role==='Algae specialist'||r.role==='Balanced'&&state.reefAlgae[s].filter(Boolean).length>2))return algae[0]
   const floor=pieces.filter(p=>p.type==='Algae'&&(s?p.x>8.775:p.x<8.775)).sort((a,c)=>distance(b,a)-distance(b,c));if(floor.length&&r.role==='Algae specialist')return {action:'floor',piece:floor[0]}
  }
  const floor=pieces.filter(p=>p.type==='Coral'&&(s?p.x>8.775:p.x<8.775)).sort((a,c)=>distance(b,a)-distance(b,c))
  if(floor.length&&distance(b,floor[0])<2.5)return {action:'floor',piece:floor[0]}
  if(supply[s])return {action:'station',station:r.stationPreference==='Upper'?0:r.stationPreference==='Lower'?1:local.y<f.height/2?0:1}
  return floor.length?{action:'floor',piece:floor[0]}:{action:'climb'}
 }
 function install(i,c,auto){const b=bots[i],r=robots[i];b.task=c;b.elapsed=0;b.step=0;b.taskAge=0;b.target=c.target??(c.action==='floor'?c.piece:c.action==='defend'?bots[c.opponent]:localToWorld(reefTarget(c,r,i%3),b.side));b.route=auto?c.route:reefRoute(b,b.target,r.size)}
 function complete(b,auto){b.task=null;b.elapsed=0;if(auto)b.cmd++}
 function constrain(b,r){const rad=r.size/2; b.x=clamp(b.x,rad+.02,f.width-rad-.02);b.y=clamp(b.y,rad+.02,f.height-rad-.02);for(const o of reefSolids()){const dx=b.x-o.x,dy=b.y-o.y,d=Math.hypot(dx,dy),min=o.r+rad;if(d<min){b.x=o.x+dx/(d||1)*min;b.y=o.y+dy/(d||1)*min;b.vx*=.3;b.vy*=.3}}const x=Math.min(b.x,f.width-b.x),y=Math.min(b.y,f.height-b.y),gap=1.6+r.size*.71-x-y;if(gap>0){b.x+=(b.x<f.width/2?1:-1)*gap/2;b.y+=(b.y<f.height/2?1:-1)*gap/2}}
 snap(0)
 for(let tick=0;tick<total/dt;tick++){
  const t=tick*dt,auto=t<15,enabled=auto||t>=18&&t<153
  if(tick===300){for(const [i,b] of bots.entries()){const x=localToWorld(b,b.side).x;if(Math.abs(x-f.start)>robots[i].size/2){state.leave[b.side]++;state.score[b.side]+=3;b.points+=3;b.auto+=3}b.task=null;b.vx=b.vy=b.v=0}}
  if(tick===3060){for(const [i,b] of bots.entries()){const r=robots[i],p=localToWorld(b,b.side),park=Math.abs(p.x-f.width/2)<=.585+r.size/2&&p.y>=f.height/2+.3-r.size/2;const points=b.docked?(r.cage==='Deep'?12:6):park?2:0;credit(b.side,points,'barge',i,t)}}
  if(enabled)for(let i=0;i<6;i++){
   const b=bots[i],r=robots[i],s=b.side
   const act=name=>{b.action=name;b.time[name]=(b.time[name]||0)+dt}
   if(b.docked||t>=b.failedAt&&t<b.failedAt+r.recovery||auto&&!r.auto){act(b.docked?'Cage secured':auto&&!r.auto?'AUTO disabled':'Repair');b.vx=b.vy=b.v=0;continue}
   if(!b.task){const c=auto?programs[i][b.cmd]:pickTask(i,t);if(!c){act('AUTO complete');b.vx=b.vy=b.v=0;continue}install(i,c,auto)}
   const c=b.task;b.taskAge+=dt;b.intent=c.action==='score'?'Place CORAL on L'+c.level+' branch '+String.fromCharCode(65+c.branch):c.action==='algae'?'Clear blocked REEF face '+(c.face+1):c.action==='station'?'Collect from CORAL STATION':c.action
   if(c.action==='wait'){act('Programmed wait');b.elapsed+=dt;if(b.elapsed>=c.seconds)complete(b,auto);continue}
   if(!auto&&c.action==='defend'){const other=bots[c.opponent],q=localToWorld(other,1-s);if(q.x<6.2){complete(b,false);continue}if(b.taskAge%1<dt){b.target={x:other.x,y:other.y};b.route=reefRoute(b,b.target,r.size);b.step=0}}
   if(!auto&&!r.learnedReefPolicy&&r.cage!=='None'&&153-t<=r.returnAt&&c.action!=='climb'){complete(b,false);continue}
   if(!auto&&c.action==='score'&&!availableScore(s,c,r)){complete(b,false);continue}
   if(b.taskAge>(auto?8:18)){complete(b,auto);act('Replanning');continue}
   let waypoint=b.route[b.step],d=waypoint?distance(b,waypoint):Infinity
   while(waypoint&&b.step<b.route.length-1&&d<.25){b.step++;waypoint=b.route[b.step];d=distance(b,waypoint)}
   const passThrough=c.action==='move'&&auto&&programs[i][b.cmd+1]?.action!=='wait'&&programs[i][b.cmd+1]
   if(passThrough&&distance(b,b.target)<.32){complete(b,auto);act('Driving');continue}
   const arrived=distance(b,b.target)<.16
   if(!arrived){
    if(!waypoint){act('Route blocked');continue}
    let dx=waypoint.x-b.x,dy=waypoint.y-b.y,len=Math.hypot(dx,dy),max=r.speed*r.skill
    if(b.step===b.route.length-1&&!passThrough)max=Math.min(max,Math.sqrt(2*r.acceleration*Math.max(0,d-.04)))
    // TELEOP local avoidance. AUTO follows its compiled path and brakes for traffic.
    for(let j=0;j<6;j++)if(j!==i){const o=bots[j],sep=distance(b,o),safe=(r.size+robots[j].size)/2;if(sep<safe+.9&&(o.x-b.x)*dx+(o.y-b.y)*dy>0){if(auto)max*=clamp((sep-safe)/.5,0,1);else{const sign=i<j?1:-1;dx+=-(o.y-b.y)*sign*(safe+.9-sep)*2;dy+=(o.x-b.x)*sign*(safe+.9-sep)*2}}}
    len=Math.hypot(dx,dy)||1;const tx=dx/len*max,ty=dy/len*max,change=Math.hypot(tx-b.vx,ty-b.vy),a=Math.min(1,r.acceleration*dt/(change||1));b.vx+=(tx-b.vx)*a;b.vy+=(ty-b.vy)*a;b.x+=b.vx*dt;b.y+=b.vy*dt;b.v=Math.hypot(b.vx,b.vy);if(b.v>.05)b.angle=Math.atan2(b.vy,b.vx);constrain(b,r);act(c.action==='defend'?'Defending':'Driving');continue
   }
   b.vx=b.vy=b.v=0;b.elapsed+=dt
   const targetAngle=c.action==='score'||c.action==='algae'?Math.atan2(localToWorld({x:4.49,y:4.025},s).y-b.y,localToWorld({x:4.49,y:4.025},s).x-b.x):b.angle;b.angle+=Math.atan2(Math.sin(targetAngle-b.angle),Math.cos(targetAngle-b.angle))*Math.min(1,dt*8)
   if(b.elapsed<r.alignment){act('Aligning');continue}
   if(c.action==='move'){complete(b,auto);continue}
   if(c.action==='station'||c.action==='pickup'||c.action==='floor'){
    act('Intaking');if(b.elapsed<r.alignment+r.intake)continue
    if(c.action==='station'){if(!b.coral&&supply[s]){b.coral=1;supply[s]--;b.collected++}}
    else{const k=c.action==='floor'?pieces.indexOf(c.piece):pieces.findIndex(p=>p.side===s&&p.slot===c.slot&&p.type==='Coral');if(k>=0){const type=pieces[k].type;if(type==='Coral'&&!b.coral||type==='Algae'&&!b.algae){b[type.toLowerCase()]=1;pieces.splice(k,1);b.collected++}}}complete(b,auto)
   }else if(c.action==='score'){
    act('Placing CORAL');if(b.elapsed<r.alignment+1/r.throughput)continue
    if(b.coral){b.coral=0;if(availableScore(s,c,r)&&random()<r.accuracy){state.nodes[s][c.level-1][c.branch]++;const value=(auto?[3,4,6,7]:[2,3,4,5])[c.level-1];credit(s,value,'coral',i,t);b.scored++;if(auto)state.autoCoral[s]++}else{b.missed++;pieces.push({x:b.x,y:b.y,type:'Coral',side:s,slot:-1})}}complete(b,auto)
   }else if(c.action==='algae'){
    act('Removing ALGAE');if(b.elapsed<r.alignment+r.algaeTime)continue
    if(!b.algae&&state.reefAlgae[s][c.face]){state.reefAlgae[s][c.face]=false;b.algae=1;b.collected++}complete(b,auto)
   }else if(c.action==='processor'||c.action==='net'){
    act(c.action==='net'?'Shooting ALGAE':'Processing ALGAE');if(b.elapsed<r.alignment+1/r.throughput)continue
    if(b.algae){b.algae=0;if(random()<(c.action==='net'?r.netAccuracy:r.accuracy)){credit(s,c.action==='net'?4:6,'algaePoints',i,t);state[c.action][s]++;b.scored++;if(c.action==='processor')human[1-s].held++}else{pieces.push({x:b.x+.3,y:clamp(b.y-.3,.3,7.7),type:'Algae',side:s,slot:-1});b.missed++}}complete(b,auto)
   }else if(c.action==='climb'){
    act(r.cage==='None'?'Parked':'Climbing');if(r.cage!=='None'&&!b.climbAttempt&&b.elapsed>=r.dockTime){b.climbAttempt=true;b.docked=random()<r.dockChance;if(!b.docked)act('Parked after missed climb')}
   }else act('Defending')
   b.load=b.coral+b.algae
  }
  if(enabled){
   for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
    const a=bots[i],b=bots[j],min=(robots[i].size+robots[j].size)/2,d=distance(a,b),key=i+':'+j
    if(d<min){const dx=(b.x-a.x)/(d||1),dy=(b.y-a.y)/(d||1),over=(min-d)/2+.001;if(!a.docked){a.x-=dx*over;a.y-=dy*over}if(!b.docked){b.x+=dx*over;b.y+=dy*over}a.vx*=.6;a.vy*=.6;b.vx*=.6;b.vy*=.6;constrain(a,robots[i]);constrain(b,robots[j])
     if(a.side!==b.side&&!contacts.has(key)){for(const [off,victim] of [[i,j],[j,i]]){const o=bots[off],v=bots[victim],p=localToWorld(v,v.side),reef=distance(p,{x:4.49,y:4.025})<1.371+robots[victim].size/2,barge=Math.abs(p.x-8.775)<.585+robots[victim].size/2&&p.y>4.325-robots[victim].size/2;if(t>=133&&(v.docked||v.action==='Climbing')){foul(off,6,'G428 cage protection',t);state.cageProtected[v.side]=true}else if(reef||barge)foul(off,6,'G427 zone protection',t);else if(auto&&localToWorld(o,o.side).x>9.36+robots[off].size/2)foul(off,6,'G403 AUTO contact',t)}}contacts.set(key,t)
    }else if(d>min+.15)contacts.delete(key)
   }
   for(let s=0;s<2;s++){const invaders=bots.map((b,i)=>({b,i})).filter(({b,i})=>b.side===s&&localToWorld(b,s).x>9.36+robots[i].size/2);if(invaders.length>1){if(overSide[s]===0||Math.floor(overSide[s]/3)<Math.floor((overSide[s]+dt)/3))foul(invaders[1].i,overSide[s]===0?2:6,'G421 multiple defenders',t);overSide[s]+=dt}else overSide[s]=0}
  }
  if(t>=18&&t<153)for(let s=0;s<2;s++){const h=human[s],r=robots[s*3];h.timer+=dt;if(h.held&&h.timer>=3&&(r.humanPlan!=='Hold'||h.held>4)){h.timer=0;h.held--;if(r.humanPlan==='Shoot net'){h.thrown++;if(random()<r.humanAccuracy){state.net[s]++;h.scored++;credit(s,4,'algaePoints',-1,t)}else{const p=localToWorld({x:8.1,y:5+random()*2},s);pieces.push({...p,type:'Algae',side:s,slot:-1})}}else{const p=localToWorld({x:11.57,y:.7},s);pieces.push({...p,type:'Algae',side:s,slot:-1})}}}
  if(tick%2===1)snap((tick+1)*dt)
 }
 const results=reefResults(state)
 return {frames,events,score:state.score,bots,results,bonus:results.map(r=>r.bonus.some(Boolean)),humanPlayers:human}
}
