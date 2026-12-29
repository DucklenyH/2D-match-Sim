import {validReefPolicy} from './reef-policy.js'
import {reefField,reefTarget,reefStart,localToWorld,reefRoute,fieldRoute,reefSolids,coralMarks,feedPoint,inReefZone,inBargeZone,approach,clearPath,branchName,barge} from './reef-field.js'
import {createTactics,usesPlaybook} from './reef-tactics.js'
export {reefField,reefTarget,reefStart,localToWorld,reefRoute,reefSolids} from './reef-field.js'
// Rules: 2025 REEFSCAPE manual V13 with Team Updates 01-21. REEFSCAPE.md lists the audit.
// SI internally; public editors convert to imperial. Geometry is nominal, not CAD.
export const reefChoices={role:['Balanced','Coral specialist','Algae specialist','Defense'],coralLevel:['L1','L2','L3','L4'],algaeGoal:['Processor','Net'],stationPreference:['Nearest','Upper','Lower'],cage:['None','Shallow','Deep'],humanPlan:['Hold','Return to field','Shoot net']}
// Optional hardware: how the robot picks up CORAL. Robots without it use the original controller.
export const coralIntakes=['Station','Floor','Both']
export const reefRanges={size:[.55,.96],speed:[.5,6],acceleration:[.5,10],skill:[.1,1],intake:[.1,5],throughput:[.2,10],accuracy:[0,1],alignment:[.1,4],dockTime:[1,30],dockChance:[0,1],failure:[0,1],recovery:[1,30],returnAt:[3,35],netAccuracy:[0,1],humanAccuracy:[0,1],algaeTime:[.2,8],maxLevel:[1,4,1]}
export const reefStrategy=['role','auto','preload','coralLevel','algaeGoal','stationPreference','cage','returnAt','humanPlan','humanAccuracy','autoPath','learnedReefPolicy','reefTuning','coralIntake','autoRoutes']
export const defaultReefAuto=slot=>[{action:'score',level:4,branch:[10,0,2][slot%3]},{action:'station',station:slot%3===2?1:0},{action:'score',level:4,branch:[11,1,3][slot%3]}]
export const reefscape={game:{version:2025,name:'REEFSCAPE',...reefField,auto:15,teleop:135,endgame:0},seed:42,robots:Array.from({length:6},(_,i)=>({name:['Atlas','Nova','Titan','Orion','Vega','Apex'][i],size:.8,speed:4.3,acceleration:4.8,skill:.94,capacity:1,intake:.65,throughput:1.1,accuracy:.9,alignment:.25,dockTime:6,dockChance:.88,failure:.02,recovery:5,role:i%3===1?'Balanced':'Coral specialist',auto:true,preload:1,coralLevel:'L4',maxLevel:4,algaeGoal:'Processor',algaeTime:1.1,netAccuracy:.72,stationPreference:'Nearest',cage:'Deep',returnAt:14,humanPlan:'Shoot net',humanAccuracy:.45,autoPath:defaultReefAuto(i)}))}
export function checkReef(p){
 if(p?.game?.version!==2025||!Array.isArray(p.robots)||p.robots.length!==6)throw Error('REEFSCAPE requires six robots.')
 for(const key of ['width','height','auto','teleop','endgame'])if(p.game[key]!==reefscape.game[key])throw Error('Use the manual-backed REEFSCAPE field and match timing.')
 if(!Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647)throw Error('Invalid match seed.')
 for(const r of p.robots){
  if(r.learnedReefPolicy!==undefined&&!validReefPolicy(r.learnedReefPolicy))throw Error('Invalid learned REEFSCAPE policy.')
  if(r.coralIntake!==undefined&&!coralIntakes.includes(r.coralIntake))throw Error('Choose a CORAL intake: '+coralIntakes.join(', ')+'.')
  if(r.reefTuning!==undefined&&(!Array.isArray(r.reefTuning)||r.reefTuning.length!==3||!r.reefTuning.every(n=>Number.isFinite(n)&&n>=0&&n<=1)))throw Error('Invalid REEFSCAPE tuning.')
  if(typeof r.name!=='string'||!r.name.trim()||r.name.length>36)throw Error('Use a robot name of 1–36 characters.')
  for(const [key,[min,max,step]] of Object.entries(reefRanges))if(!Number.isFinite(r[key])||r[key]<min||r[key]>max||step&&!Number.isInteger(r[key]))throw Error('Invalid REEFSCAPE robot '+key)
  for(const [key,options] of Object.entries(reefChoices))if(!options.includes(r[key]))throw Error('Invalid REEFSCAPE '+key)
  if(r.capacity!==1||![0,1].includes(r.preload)||typeof r.auto!=='boolean')throw Error('Start with zero or one CORAL; possession is one of each type.')
  // autoRoutes optionally holds one route per starting position and replaces autoPath.
  if(r.autoRoutes!==undefined&&(!Array.isArray(r.autoRoutes)||r.autoRoutes.length!==3))throw Error('Use one AUTO route per starting position.')
  for(const path of [r.autoPath,...r.autoRoutes??[]])if(!Array.isArray(path)||path.length>32)throw Error('AUTO supports up to 32 commands.')
  for(const c of [r.autoPath,...r.autoRoutes??[]].flat()){
   if(!['move','score','station','floor','pickup','algae','processor','net','wait'].includes(c.action))throw Error('Unknown AUTO command.')
   const int=(k,a,b)=>Number.isInteger(c[k])&&c[k]>=a&&c[k]<=b
   if(c.action==='score'&&(!int('level',1,4)||!int('branch',0,11)))throw Error('Choose a CORAL level and branch.')
   if(c.lane!==undefined&&!int('lane',0,2)||c.action==='net'&&c.y!==undefined&&!(c.y>=.5&&c.y<=3.8)||['station','floor'].includes(c.action)&&!int('station',0,1)||c.action==='pickup'&&!int('slot',0,2)||c.action==='algae'&&!int('face',0,5))throw Error('Choose an AUTO pickup location.')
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
// Gives each robot the single route for its own station, for editors that change autoPath.
export const stationAutos=robots=>robots.map((source,i)=>{const r=structuredClone(source);if(r.autoRoutes){r.autoPath=r.autoRoutes[i%3];delete r.autoRoutes}return r})
export function compileReefAuto(robot,index){
 const side=+(index>=3);let start=reefStart(index)
 return (robot.autoRoutes?.[index%3]??robot.autoPath).map(command=>{const target=command.action==='wait'?start:localToWorld(reefTarget(command,robot,index%3),side),route=command.action==='wait'?[]:fieldRoute(start,target,robot.size,side);if(route.length)start=target;return {...command,target,route}})
}
const clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),distance=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
const reach=.3 // How far past the bumpers a ground intake extends, within the 18 in limit (R105).
export function simulateReef(project,record=true,autoOnly=false,learning=null){
 checkReef(project)
 const robots=project.robots,f=reefField,dt=.05,total=autoOnly?18:156
 // Consecutive seeds must not share their first draws, so mix before use (mulberry32).
 let seed=project.seed
 const random=()=>{seed=(seed+0x6d2b79f5)|0;let n=Math.imul(seed^seed>>>15,1|seed);n=n+Math.imul(n^n>>>7,61|n)^n;return((n^n>>>14)>>>0)/4294967296}
 const state={score:[0,0],coral:[0,0],algaePoints:[0,0],leave:[0,0],autoCoral:[0,0],barge:[0,0],credit:[0,0],processor:[0,0],net:[0,0],nodes:[0,1].map(()=>Array.from({length:4},()=>Array(12).fill(0))),reefAlgae:[Array(6).fill(true),Array(6).fill(true)],cageProtected:[false,false]}
 const supply=[0,1].map(s=>60-robots.slice(s*3,s*3+3).reduce((a,r)=>a+r.preload,0)),human=[0,1].map(()=>({held:0,thrown:0,scored:0,timer:0})),pieces=[]
 for(let s=0;s<2;s++)coralMarks.forEach((mark,k)=>{const p=localToWorld(mark,s),q=localToWorld({x:mark.x+.22,y:mark.y},s);pieces.push({...p,type:'Coral',side:s,slot:k},{...q,type:'Algae',side:s,slot:k})})
 // CORAL waiting on the carpet for ground intakes: two spots at each STATION.
 const feeding=[0,1].map(s=>robots.slice(s*3,s*3+3).some(r=>r.coralIntake==='Floor'||r.coralIntake==='Both'))
 const feeds=[0,1].map(()=>Array.from({length:4},()=>({piece:null,timer:.7})))
 const bots=robots.map((r,i)=>({...reefStart(i),side:+(i>=3),angle:i<3?Math.PI:0,v:0,vx:0,vy:0,load:r.preload,coral:r.preload,algae:0,action:'Ready',points:0,collected:0,scored:0,missed:0,auto:0,docked:false,fouls:0,time:{},cmd:0,elapsed:0,task:null,target:null,route:[],step:0,backoff:0,still:0,last:{x:0,y:0},failedAt:random()<r.failure?18+random()*125:Infinity}))
 const programs=robots.map(compileReefAuto),frames=[],events=[],contacts=new Map(),overSide=[0,0]
 const tactics=createTactics({robots,bots,state,pieces,supply})
 const emit=(i,msg,t)=>{if(record)events.push({i,msg,tick:Math.round(t*10)})}
 const credit=(s,n,type,i,t)=>{state.score[s]+=n;state[type][s]+=n;if(i>=0){bots[i].points+=n;if(t<15)bots[i].auto+=n}}
 const foul=(i,n,rule,t)=>{bots[i].fouls++;credit(1-bots[i].side,n,'credit',-1,t);emit(i,rule+' · '+n+' points to opponent',t)}
 const snap=t=>{if(record)frames.push({t,score:[...state.score],pieces:pieces.map(p=>[p.x,p.y,p.type]),nodes:structuredClone(state.nodes),reefAlgae:state.reefAlgae.map(a=>[...a]),supply:[...supply],humans:structuredClone(human),bots:bots.map(b=>({x:b.x,y:b.y,angle:b.angle,v:b.v,load:b.coral+b.algae,coral:b.coral,algae:b.algae,loadType:b.coral?'Coral':b.algae?'Algae':'',action:b.action,intent:b.intent,reason:b.policyDecision,points:b.points,collected:b.collected,scored:b.scored,fouls:b.fouls,docked:b.docked}))})}
 const remove=piece=>{const k=pieces.indexOf(piece);if(k>=0){pieces.splice(k,1);piece.gone=true;return true}return false}
 const guarding=c=>c?.action==='defend'||c?.action==='block'
 function route(b,r){
  b.step=0;b.routeAge=0
  // Line up with a CAGE from the alliance's own side before driving under the BARGE.
  if(b.task.action==='climb'&&(Math.abs(b.y-b.target.y)>.35||Math.abs(b.x-b.target.x)>1.6)){
   const staging={x:b.target.x+(b.side?1.15:-1.15),y:b.target.y}
   b.route=[...fieldRoute(b,staging,r.size,b.side),b.target]
  }else b.route=fieldRoute(b,b.target,r.size,b.side)
 }
 function install(i,c,auto){
  const b=bots[i],r=robots[i]
  b.task=c;b.elapsed=0;b.step=0;b.taskAge=0;b.routeAge=0
  b.target=c.target??(c.piece?approach(c.piece,r.size):guarding(c)?approach(tactics.guardPoint(i),r.size):c.action==='hold'?{x:b.x,y:b.y}:localToWorld(reefTarget(c,r,i%3),c.raid?1-b.side:b.side))
  if(auto)b.route=c.route
  else route(b,r)
  b.intent=c.action==='score'?'Place CORAL on L'+c.level+' branch '+branchName(c.branch):c.action==='algae'?(c.raid?'Take rival REEF ALGAE':'Clear blocked REEF face '+(c.face+1)):c.action==='station'?'Collect from CORAL STATION':
   c.action==='floor'?(c.raid?'Take rival ALGAE':'Collect floor '+(c.piece?.type==='Algae'?'ALGAE':'CORAL')):c.action==='defend'?'Defend '+robots[c.opponent].name:c.action==='block'?'Block rival CORAL STATION':c.action==='net'?'Shoot ALGAE into NET':c.action==='processor'?'Deliver ALGAE to PROCESSOR':c.action==='climb'?(r.cage==='None'?'Park':'Climb '+r.cage.toLowerCase()+' CAGE'):c.action==='hold'?'Wait for a job':c.action
 }
 function complete(b,auto){b.task=null;b.elapsed=0;if(auto)b.cmd++}
 function constrain(b,r){const rad=r.size/2; b.x=clamp(b.x,rad+.02,f.width-rad-.02);b.y=clamp(b.y,rad+.02,f.height-rad-.02);for(const o of reefSolids()){const dx=b.x-o.x,dy=b.y-o.y,min=o.r+rad;if(Math.abs(dx)>=min||Math.abs(dy)>=min)continue;const d=Math.hypot(dx,dy);if(d<min){b.x=o.x+dx/(d||1)*min;b.y=o.y+dy/(d||1)*min;const into=(b.vx*dx+b.vy*dy)/(d||1);if(into<0){b.vx-=dx/(d||1)*into;b.vy-=dy/(d||1)*into}}}const x=Math.min(b.x,f.width-b.x),y=Math.min(b.y,f.height-b.y),gap=1.6+r.size*.71-x-y;if(gap>0){b.x+=(b.x<f.width/2?1:-1)*gap/2;b.y+=(b.y<f.height/2?1:-1)*gap/2}}
 function drive(i,auto,passThrough,close){
  const b=bots[i],r=robots[i],c=b.task
  // Plan again only when a bump or a pass has hidden the next waypoint behind a solid.
  if(!auto&&b.routeAge>1){if(b.route[b.step]&&clearPath(b,b.route[b.step],r.size))b.routeAge=0;else route(b,r)}
  let waypoint=b.route[b.step],d=waypoint?distance(b,waypoint):Infinity
  while(waypoint&&b.step<b.route.length-1&&d<.25){b.step++;waypoint=b.route[b.step];d=distance(b,waypoint)}
  if(!waypoint)return false
  let dx=waypoint.x-b.x,dy=waypoint.y-b.y,max=r.speed*r.skill
  if(b.step===b.route.length-1&&!passThrough)max=Math.min(max,Math.sqrt(2*r.acceleration*Math.max(0,d-Math.max(.04,close-.12))))
  // Threading between hanging CAGES under the BARGE is slow.
  if(Math.abs(b.x-barge.x)<.7&&Math.abs(b.target.x-b.x)>1)max=Math.min(max,2.5)
  const left=distance(b,b.target),across=!auto&&usesPlaybook(r)?(b.side?f.width-b.x:b.x)>9||c.raid:guarding(c)
  // TELEOP local avoidance: both robots keep right, so they pass instead of sliding
  // along together. AUTO follows its compiled path and brakes for traffic.
  for(let j=0;j<6;j++)if(j!==i){
   const o=bots[j]
   if(Math.abs(b.x-o.x)>2.8||Math.abs(b.y-o.y)>2.8)continue
   const sep=distance(b,o),safe=(r.size+robots[j].size)/2,range=safe+(auto?.9:.7)
   // Past midfield, stay off any rival this robot could be penalized for touching (G427).
   if(across&&o.side!==b.side&&sep<safe+.8){
    const q=localToWorld(o,o.side),size=robots[j].size+.6
    if(inReefZone(q,size)||inBargeZone(q,size)){const push=(safe+.8-sep)*8;dx-=(o.x-b.x)*push;dy-=(o.y-b.y)*push;continue}
   }
   // Partners sharing a target take turns: the farther one waits clear of it.
   if(!auto&&b.still<1&&o.side===b.side&&o.target&&o.task&&left<safe+.6&&distance(b.target,o.target)<safe-.1&&distance(o,o.target)<left){max=0;continue}
   if(sep>=range||(o.x-b.x)*dx+(o.y-b.y)*dy<=0)continue
   if(auto){max*=clamp((sep-safe)/.5,0,1);continue}
   if(left<sep||guarding(c)&&c.opponent===j)continue
   const push=(range-sep)*2.4
   dx-=(o.y-b.y)*push;dy+=(o.x-b.x)*push
  }
  // Nose to nose beside a solid: this robot reverses out for a moment.
  if(b.yielding>0){
   b.yielding-=dt
   const o=bots.reduce((a,o)=>o!==b&&(!a||distance(o,b)<distance(a,b))?o:a,null)
   dx=b.x-o.x;dy=b.y-o.y;max=Math.min(1.5,r.speed*r.skill)
  }
  const len=Math.hypot(dx,dy)||1,tx=dx/len*max,ty=dy/len*max,change=Math.hypot(tx-b.vx,ty-b.vy),a=Math.min(1,r.acceleration*dt/(change||1))
  b.vx+=(tx-b.vx)*a;b.vy+=(ty-b.vy)*a;b.x+=b.vx*dt;b.y+=b.vy*dt;b.v=Math.hypot(b.vx,b.vy)
  if(b.v>.2)turn(b,Math.atan2(b.vy,b.vx),.3)
  constrain(b,r)
  return true
 }
 const turn=(b,angle,rate)=>{b.angle+=Math.atan2(Math.sin(angle-b.angle),Math.cos(angle-b.angle))*rate}
 snap(0)
 for(let tick=0;tick<total/dt;tick++){
  const t=tick*dt,auto=t<15,enabled=auto||t>=18&&t<153
  if(tick===300){for(const [i,b] of bots.entries()){const x=localToWorld(b,b.side).x;if(Math.abs(x-f.start)>robots[i].size/2){state.leave[b.side]++;state.score[b.side]+=3;b.points+=3;b.auto+=3}b.task=null;b.vx=b.vy=b.v=0}}
  if(tick===3060){for(const [i,b] of bots.entries()){const r=robots[i],park=inBargeZone(localToWorld(b,b.side),r.size);const points=b.docked?(r.cage==='Deep'?12:6):park?2:0;credit(b.side,points,'barge',i,t)}}
  // Alternate which alliance moves first so contested pieces favor neither color.
  if(enabled)for(let n=0;n<6;n++){
   const i=tick%2?(n+3)%6:n,b=bots[i],r=robots[i],s=b.side
   const act=name=>{b.action=name;b.time[name]=(b.time[name]||0)+dt}
   if(b.docked||t>=b.failedAt&&t<b.failedAt+r.recovery||auto&&!r.auto){act(b.docked?'Cage secured':auto&&!r.auto?'AUTO disabled':'Repair');b.vx=b.vy=b.v=0;continue}
   if(!b.task){const c=auto?programs[i][b.cmd]:tactics.choose(i,t,learning);if(!c){act('AUTO complete');b.vx=b.vy=b.v=0;continue}install(i,c,auto)}
   const c=b.task;b.taskAge+=dt;b.routeAge+=dt
   if(c.action==='wait'){act('Programmed wait');b.elapsed+=dt;if(b.elapsed>=c.seconds)complete(b,auto);continue}
   if(c.action==='hold'){act('Waiting');b.vx=b.vy=b.v=0;if(b.taskAge>.5)complete(b,auto);continue}
   if(!auto){
    if(guarding(c)){
     if(b.taskAge>5||c.action==='defend'&&bots[c.opponent].docked){complete(b,false);act('Replanning');continue}
     if(t<b.backoff){
      // Release a pin by stepping out of the rival's path, on whichever side is closer.
      const o=bots[b.pinned],q=o.target??o,d=distance(o,q)||1,nx=-(q.y-o.y)/d,ny=(q.x-o.x)/d,side=(b.x-o.x)*nx+(b.y-o.y)*ny<0?-1:1
      if(b.taskAge%.25<dt){b.target=approach({x:o.x+nx*side*2.4,y:o.y+ny*side*2.4},r.size);route(b,r)}
     }
     else if(b.taskAge%.25<dt){b.target=approach(tactics.guardPoint(i),r.size);route(b,r)}
    }
    if(c.action!=='climb'){
     if(!usesPlaybook(r)){if(!r.learnedReefPolicy&&r.cage!=='None'&&153-t<=r.returnAt){complete(b,false);act('Replanning');continue}}
     // Ask once more when the last moment to start climbing arrives mid-job.
     else if(t>118&&!b.prompted&&!b.elapsed&&153-t-tactics.climbLead(i)<1){b.prompted=true;complete(b,false);act('Replanning');continue}
    }
    // Give up a raid when a rival reaches that REEF face first: contact there is a foul.
    if(c.raid&&c.action==='algae'&&!b.elapsed&&bots.some(o=>o.side!==s&&distance(o,b.target)<Math.min(1.6,distance(b,b.target)+.4))){complete(b,false);b.raidAfter=t+4;act('Replanning');continue}
    if(c.action==='score'&&!tactics.available(s,c,r)||c.piece?.gone||c.action==='algae'&&!state.reefAlgae[c.raid?1-s:s][c.face]){complete(b,false);act('Replanning');continue}
   }
   if(c.action!=='climb'&&b.taskAge>(auto?8:usesPlaybook(r)?12:18)){complete(b,auto);act('Replanning');continue}
   const next=auto&&programs[i][b.cmd+1],passThrough=c.action==='move'&&next&&next.action!=='wait'
   const targetDistance=distance(b,b.target)
   if(passThrough&&targetDistance<.32){complete(b,auto);act('Driving');continue}
   const ground=c.action==='floor'||c.action==='pickup',close=ground?r.size/2+reach:.16
   if(targetDistance>=close&&(!c.piece||targetDistance>=.16&&distance(b,c.piece)>=close)){
    act(guarding(c)?'Defending':'Driving')
    if(!drive(i,auto,passThrough,close)){act('Route blocked');if(!auto&&b.taskAge>1)complete(b,false)}
    // Robots waiting on each other: push through after a second, then pick another job.
    // Measured from actual movement, since a blocked robot still commands speed.
    b.still=distance(b,b.last)<.1*dt?b.still+dt:Math.max(0,b.still-dt)
    b.last.x=b.x;b.last.y=b.y
    if(!auto&&b.still>1.5&&!(b.yielding>0)&&bots.some((o,j)=>j!==i&&(o.docked||j<i&&o.still>1)&&distance(o,b)<(r.size+robots[j].size)/2+.15))b.yielding=.8
    if(!auto&&b.still>2.5){b.still=0;if(c.action==='climb')route(b,r);else if(!guarding(c))complete(b,false)}
    continue
   }
   b.vx=b.vy=b.v=0;b.elapsed+=dt
   if(guarding(c)){act('Defending');continue}
   const reefSide=c.raid?1-s:s
   if(c.action==='score'||c.action==='algae'){const q=localToWorld({x:4.49,y:4.025},reefSide);turn(b,Math.atan2(q.y-b.y,q.x-b.x),Math.min(1,dt*8))}
   else if(ground)turn(b,Math.atan2(b.target.y-b.y,b.target.x-b.x),Math.min(1,dt*8))
   // Ground intakes drive over the piece; everything else lines up first.
   const setup=ground?0:r.alignment
   if(b.elapsed<setup){act('Aligning');continue}
   if(c.action==='move'){complete(b,auto);continue}
   if(c.action==='station'||ground){
    act('Intaking');if(b.elapsed<setup+r.intake)continue
    if(c.action==='station'){if(!b.coral&&supply[s]){b.coral=1;supply[s]--;b.collected++}}
    else{
     const piece=c.piece??(c.action==='pickup'?pieces.find(p=>p.side===s&&p.slot===c.slot&&p.type==='Coral'):
      pieces.filter(p=>p.type==='Coral'&&distance(p,b)<r.size/2+.8).sort((a,q)=>distance(a,b)-distance(q,b))[0])
     // A ground AUTO step waits for the human player's next CORAL.
     if(!piece&&c.action==='floor'&&b.elapsed<2.5)continue
     if(piece&&!b[piece.type.toLowerCase()]&&remove(piece)){b[piece.type.toLowerCase()]=1;b.collected++}
    }
    complete(b,auto)
   }else if(c.action==='score'){
    act('Placing CORAL');if(b.elapsed<setup+1/r.throughput)continue
    if(b.coral){b.coral=0;if(tactics.available(s,c,r)&&random()<r.accuracy){state.nodes[s][c.level-1][c.branch]++;const value=(auto?[3,4,6,7]:[2,3,4,5])[c.level-1];credit(s,value,'coral',i,t);b.scored++;if(auto)state.autoCoral[s]++}else{b.missed++;pieces.push({x:b.x,y:b.y,type:'Coral',side:s,slot:-1})}}complete(b,auto)
   }else if(c.action==='algae'){
    act('Removing ALGAE');if(b.elapsed<setup+r.algaeTime)continue
    if(!b.algae&&state.reefAlgae[reefSide][c.face]){state.reefAlgae[reefSide][c.face]=false;b.algae=1;b.collected++}complete(b,auto)
   }else if(c.action==='processor'||c.action==='net'){
    act(c.action==='net'?'Shooting ALGAE':'Processing ALGAE');if(b.elapsed<setup+1/r.throughput)continue
    if(b.algae){b.algae=0;if(random()<(c.action==='net'?r.netAccuracy:r.accuracy)){credit(s,c.action==='net'?4:6,'algaePoints',i,t);state[c.action][s]++;b.scored++;if(c.action==='processor')human[1-s].held++}else{const p=localToWorld(b,s);pieces.push({...localToWorld({x:p.x+.3,y:clamp(p.y+.3,.3,7.7)},s),type:'Algae',side:s,slot:-1});b.missed++}}complete(b,auto)
   }else if(c.action==='climb'){
    act(r.cage==='None'||b.climbAttempt?'Parked':'Climbing');if(r.cage!=='None'&&!b.climbAttempt&&b.elapsed>=r.dockTime){b.climbAttempt=true;b.docked=random()<r.dockChance;if(!b.docked)act('Parked after missed climb')}
   }
   b.load=b.coral+b.algae
  }
  if(enabled){
   for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
    const a=bots[i],b=bots[j],min=(robots[i].size+robots[j].size)/2,key=i*6+j
    let contact=contacts.get(key)
    if(!contact&&(Math.abs(a.x-b.x)>=min||Math.abs(a.y-b.y)>=min))continue
    const d=distance(a,b)
    if(d<min){
     const dx=(b.x-a.x)/(d||1),dy=(b.y-a.y)/(d||1),over=(min-d)/2+.001
     if(!a.docked){a.x-=dx*over;a.y-=dy*over}if(!b.docked){b.x+=dx*over;b.y+=dy*over}
     // Equal-mass bumper contact: the closing speed is shared, sliding past keeps most speed.
     const closing=(a.vx-b.vx)*dx+(a.vy-b.vy)*dy
     if(closing>0){const share=closing/2;a.vx-=dx*share;a.vy-=dy*share;b.vx+=dx*share;b.vy+=dy*share}
     a.vx*=.94;a.vy*=.94;b.vx*=.94;b.vy*=.94;constrain(a,robots[i]);constrain(b,robots[j])
     if(a.side!==b.side){
      if(!contact)contacts.set(key,contact={fouled:0,pin:0,away:0,x:[a.x,b.x],y:[a.y,b.y]})
      // One zone foul per contact, whenever either robot is inside its own protected zone.
      for(const [off,victim,bit] of [[i,j,1],[j,i,2]])if(!(contact.fouled&bit)){
       const o=bots[off],v=bots[victim],p=localToWorld(v,v.side),size=robots[victim].size,before=bots[off].fouls
       if(t>=133&&(v.docked||v.action==='Climbing')){foul(off,6,'G428 cage protection',t);state.cageProtected[v.side]=true}
       else if(inReefZone(p,size)||inBargeZone(p,size))foul(off,6,'G427 zone protection',t)
       else if(auto&&localToWorld(o,o.side).x>9.36+robots[off].size/2)foul(off,6,'G403 AUTO contact',t)
       if(bots[off].fouls>before)contact.fouled|=bit
      }
     }
    }
    if(contact){
     // G425: the count runs until the robots separate or either moves 6 ft for 3 s.
     const moved=[a,b].some((o,k)=>Math.hypot(o.x-contact.x[k],o.y-contact.y[k])>=1.83)
     if(d>=1.83||moved){contact.away+=dt;if(contact.away>3||d>min+.6&&!contact.pin)contacts.delete(key)}
     else{
      contact.away=0
      const defender=guarding(a.task)?i:guarding(b.task)?j:-1
      if(d>min+.3&&!contact.pin)contacts.delete(key)
      // Only time spent actually holding the rival in place counts.
      else if(defender>=0&&!auto&&d<min+.3&&bots[defender===i?j:i].v<.8){
       const old=contact.pin;contact.pin+=dt
       if(contact.pin>=1.5&&t>=bots[defender].backoff){bots[defender].backoff=t+3.6;bots[defender].pinned=defender===i?j:i}
       if(old<3&&contact.pin>=3)foul(defender,2,'G425 pinning',t)
       else if(contact.pin>=6&&Math.floor(old/3)<Math.floor(contact.pin/3))foul(defender,6,'G425 pinning',t)
      }
     }
    }
   }
   for(let s=0;s<2;s++){const invaders=[];for(let i=s*3;i<s*3+3;i++)if((s?f.width-bots[i].x:bots[i].x)>9.36+robots[i].size/2)invaders.push(i);if(invaders.length>1){if(overSide[s]===0||Math.floor(overSide[s]/3)<Math.floor((overSide[s]+dt)/3))foul(invaders[1],overSide[s]===0?2:6,'G421 multiple defenders',t);overSide[s]+=dt}else overSide[s]=0}
   for(let s=0;s<2;s++)if(feeding[s])feeds[s].forEach((feed,k)=>{
    if(feed.piece&&!feed.piece.gone)return
    if(feed.piece){feed.piece=null;feed.timer=0}
    feed.timer+=dt
    if(feed.timer<.8||!supply[s])return
    const p=feedPoint(k>>1,k%2),spread=auto?0:.3
    feed.piece={...localToWorld({x:p.x+(random()-.5)*spread,y:p.y+(random()-.5)*spread},s),type:'Coral',side:s,slot:-1};pieces.push(feed.piece);supply[s]--
   })
  }
  if(t>=18&&t<153)for(let s=0;s<2;s++){const h=human[s],r=robots[s*3];h.timer+=dt;if(h.held&&h.timer>=3&&(r.humanPlan!=='Hold'||h.held>4)){h.timer=0;h.held--;if(r.humanPlan==='Shoot net'){h.thrown++;if(random()<r.humanAccuracy){state.net[s]++;h.scored++;credit(s,4,'algaePoints',-1,t)}else{const p=localToWorld({x:8.1,y:1.05+random()*2},s);pieces.push({...p,type:'Algae',side:s,slot:-1})}}else{const p=localToWorld({x:11.57,y:.7},s);pieces.push({...p,type:'Algae',side:s,slot:-1})}}}
  if(tick%2===1)snap((tick+1)*dt)
 }
 const results=reefResults(state)
 return {frames,events,score:state.score,bots,results,bonus:results.map(r=>r.bonus.some(Boolean)),humanPlayers:human}
}
