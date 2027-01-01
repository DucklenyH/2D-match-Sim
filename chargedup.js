import {chargedSegment,chargedWasmRoute} from './navigation-wasm.js'
// CHARGED UP model facts come only from the user-supplied 2023 Game Manual.
// Robot performance and action choices are simulator assumptions, not manual rules.
const W=16.54,H=8.02
export const chargedUp={
 game:{name:'CHARGED UP',version:2023,width:W,height:H,auto:15,transition:3,teleop:135,
  communityDepth:4.55,communityWidth:5.49,gridDepth:1.45,stationX:3.94,stationWidth:2.47,stationDepth:1.93},
 seed:42,
 robots:['Atlas','Nova','Titan','Orion','Vega','Apex'].map((name,i)=>({
  name,role:'Cycle',guard:2.2,speed:[3.9,3.3,4.4,3.6,4.2,3.7][i],acceleration:4,size:.8,skill:.93,
  capacity:1,intake:.45,throughput:2,accuracy:.87,alignment:.4,range:1.1,failure:.03,recovery:6,
  autoPath:i%3===1?[{action:'score',row:1,node:4},{action:'dock'}]:i%3===0?[{action:'score',row:1,node:1},{action:'pickup',slot:0},{action:'score',row:1,node:2}]:[{action:'score',row:1,node:7},{action:'pickup',slot:3},{action:'score',row:1,node:8}],
  feedPlan:'Hold for handoff',dropToHybrid:.65,auto:true,preload:true,dock:i%3>=1,dockTime:5,dockChance:.85,returnAt:10,preloadType:i%3===1?'Cube':'Cone',nodePreference:'Middle'
 }))
}
const nodeKinds=['Cube','Cone','Cone','Cone','Cube','Cone','Cone','Cone','Cube']
const dist=(x,y)=>Math.hypot(x,y)
const clamp=(x,min,max)=>Math.max(min,Math.min(max,x))
const sideX=(side,x)=>side?W-x:x
const sideY=(side,y)=>y

export function checkCharged(p){
 if(!p||p.game?.version!==2023||p.game.name!=='CHARGED UP'||p.game.width!==W||p.game.height!==H||
  p.game.auto!==15||p.game.transition!==3||p.game.teleop!==135||p.robots?.length!==6||
  !Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647)throw Error('Invalid CHARGED UP project')
 const ref=chargedUp.robots[0]
 for(const r of p.robots){
  if(!Array.isArray(r.autoPath)||r.autoPath.length>30||r.autoPath.some(c=>!['move','score','pickup','dock'].includes(c?.action)||c.action==='move'&&(!Number.isFinite(c.x+c.y)||c.x<1.9||c.x>8||c.y<.6||c.y>7.4)||c.action==='pickup'&&(!Number.isInteger(c.slot)||c.slot<0||c.slot>3)||c.action==='score'&&((c.row!==undefined&&(!Number.isInteger(c.row)||c.row<0||c.row>2))||(c.node!==undefined&&(!Number.isInteger(c.node)||c.node<0||c.node>8)))))throw Error('Invalid programmed AUTO route')
  for(const key of ['size','speed','acceleration','intake','throughput','dockTime'])if(!Number.isFinite(r[key])||r[key]<=0)throw Error('Invalid '+key)
  for(const key of ['skill','accuracy','failure','dockChance'])if(!Number.isFinite(r[key])||r[key]<0||r[key]>1)throw Error('Invalid '+key)
  for(const key of Object.keys(ref))if(!(key in r)||typeof r[key]!==typeof ref[key])throw Error('Check '+key+' for '+(r.name||'robot'))
  if(!r.name.trim()||r.name.length>36||r.capacity!==1||!['Cycle','Rapid','Defense','Adaptive'].includes(r.role)||
   !['Cone','Cube'].includes(r.preloadType)||!['Bottom','Middle','Top'].includes(r.nodePreference)||
   !Number.isFinite(r.speed)||r.speed<.5||r.speed>6||!Number.isFinite(r.accuracy)||r.accuracy<0||r.accuracy>1||
   !Number.isFinite(r.throughput)||r.throughput<.2||r.throughput>10||!Number.isFinite(r.dockChance)||r.dockChance<0||r.dockChance>1||
   !Number.isFinite(r.returnAt)||r.returnAt<1||r.returnAt>30)throw Error('Check robot settings for '+r.name)
 }
 return p
}

function makePieces(robots,random){
 const pieces=[]
 const put=(x,y,type,side)=>pieces.push({x,y,type,side,loaded:false})
 for(let side=0;side<2;side++){
  const team=robots.slice(side*3,side*3+3)
  let cones=27,cubes=22
  for(let slot=0;slot<3;slot++){
   if(!team[slot].preload)continue
   const type=team[slot].preloadType
   if(type==='Cone')cones--;else cubes--
  }
  for(let slot=0;slot<4;slot++){
   const type=slot%2?'Cube':'Cone'
   if(type==='Cone')cones--;else cubes--
   const x=sideX(side,7.12),y=3.44+slot*1.22
   put(x,y,type,side);pieces[pieces.length-1].staged=slot
  }
  let index=0
  for(let j=0;j<cones;j++){
   const x=sideX(side,1.35+(index%6)*.42+random()*.15)
   const y=.62+Math.floor(index/6)*.82+random()*.12
   put(sideX(1-side,.65),.7+(index%2)*1.1,'Cone',side);pieces[pieces.length-1].release=18+index*3;index++
  }
  index=0
  for(let j=0;j<cubes;j++){
   const x=sideX(side,1.55+(index%6)*.43+random()*.14)
   const y=H-.62-Math.floor(index/6)*.82-random()*.12
   put(sideX(1-side,.65),.7+(index%2)*1.1,'Cube',side);pieces[pieces.length-1].release=19.5+index*3;index++
  }
 }
 return pieces
}

function scoreGrid(grid,pieceType,rowPreference,random,auto,targetNode,targetRow){
 const order=targetRow!==undefined?[targetRow]:rowPreference==='Top'?[2,1,0]:rowPreference==='Bottom'?[0,1,2]:[1,2,0]
 let row=-1,node=-1
 for(const candidate of order){
  const possible=[]
  for(let i=0;i<9;i++)if(candidate===0||nodeKinds[i]===pieceType){
   const cell=grid[candidate][i]
   if(cell.count===0||grid.every(line=>line.every(n=>n.count>0)))possible.push(i)
  }
  if(targetNode!==undefined&&!possible.includes(targetNode))return null
  if(possible.length){row=candidate;node=targetNode??possible[Math.floor(random()*possible.length)];break}
 }
 if(row<0)return null
 const cell=grid[row][node],full=grid.every(line=>line.every(n=>n.count>0))
 const first=cell.count===0
 cell.count++
 const points=first?(auto?[3,4,6][row]:[2,3,5][row]):full&&cell.count===2?3:0
 return {row,node,points,supercharged:!first&&full&&cell.count===2}
}
function rowLinks(grid){
 let total=0
 for(const row of grid){let run=0;for(let i=0;i<9;i++){
  if(row[i].count)run++;else{total+=Math.floor(run/3);run=0}
 }total+=Math.floor(run/3)}
 return total
}

export function simulateCharged(p,record=true){
 checkCharged(p)
 const g=p.game,robots=p.robots,total=g.auto+g.transition+g.teleop+3
 let seed=p.seed>>>0
 const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
 const score=[0,0],events=[],frames=[],pieces=makePieces(robots,random)
 const grids=[0,1].map(()=>Array.from({length:3},()=>Array.from({length:9},()=>({count:0}))))
 const bots=robots.map((r,i)=>({x:sideX(+(i>=3),2.25),y:[3.1,5.1,7.1][i%3],side:+(i>=3),v:0,vx:0,vy:0,
  target:sideX(+(i>=3),2.25),ty:[3.1,5.1,7.1][i%3],angle:0,action:'Ready',load:r.preload?1:0,loadType:r.preload?r.preloadType:null,
  points:0,scored:0,collected:0,missed:0,fouls:0,docked:false,dockFailed:false,autoDocked:false,elapsed:0,
  startLoad:r.preload?r.preloadType:null,inside:false,time:{},fail:random()<r.failure?Math.floor(random()*total):-1}))
 const metrics=[{grid:0,charge:0,mobility:0,links:0,supercharged:0},{grid:0,charge:0,mobility:0,links:0,supercharged:0}]
 const ev=(tick,i,msg)=>{if(record)events.push({tick,i,msg})}
 const capture=(tick,phase)=>{if(record)frames.push({score:[...score],phase,nodes:grids.map(grid=>grid.map(row=>row.map(node=>node.count))),pieces:pieces.filter(f=>!f.loaded&&!f.release).map(f=>[f.x,f.y,f.type,f.side]),
  bots:bots.map(({x,y,v,vx,vy,target,ty,angle,action,load,loadType,points,scored,collected,missed,docked})=>({x,y,v,vx,vy,target,ty,angle,action,load,loadType,points,scored,collected,missed,docked}))})}
 const align=(b,x,y,dt)=>{
  const target=Math.atan2(y-b.y,x-b.x),delta=Math.atan2(Math.sin(target-b.angle),Math.cos(target-b.angle))
  b.angle+=clamp(delta,-3*dt,3*dt);b.v=b.vx=b.vy=0
  return Math.abs(delta)<.08
 }
 // Static obstacles cannot change a failed search until its exact inputs change.
 const unreachable=new WeakMap()
 const move=(b,r,x,y,dt)=>{
  // Clearance includes the bumper envelope. Route around the station unless docking.
  // TELEOP steering yields around traffic; AUTO keeps its programmed targets.
  if(!b.autoDriving){for(const other of bots){if(other===b)continue;const dx=other.x-b.x,dy=other.y-b.y,d=Math.hypot(dx,dy),reach=r.size+.45
   if(d>0&&d<reach&&(x-b.x)*dx+(y-b.y)*dy>0){const turn=b.side===other.side?(bots.indexOf(b)<bots.indexOf(other)?1:-1):1;x=b.x-dy/d*reach*turn;y=clamp(b.y+dx/d*reach*turn,r.size/2+.1,H-r.size/2-.1);break}
  }}
  const originalX=x,originalY=y
  const margin=r.size/2+.08
  const blocked=(px,py)=>[0,1].some(side=>{
   const xx=sideX(side,px)
   if(xx<1.43+margin&&py>2.52-margin)return true
   if(xx<3.36+margin&&Math.abs(py-2.52)<margin+.07)return true
   if(!b.approachingStation&&Math.abs(xx-3.94)<.965+margin&&Math.abs(py-5.27)<1.235+margin)return true
   return false
  })
  const clear=(tx,ty)=>{const wasm=chargedSegment(b,tx,ty,margin,!!b.approachingStation,.12);if(wasm!==undefined)return !!wasm;const n=Math.ceil(Math.hypot(tx-b.x,ty-b.y)/.12);for(let j=1;j<=n;j++)if(blocked(b.x+(tx-b.x)*j/n,b.y+(ty-b.y)*j/n))return false;return true}
  if(!clear(x,y)){
   const key=[x.toFixed(2),y.toFixed(2),b.approachingStation].join(':')
   if(b.navKey!==key||!b.nav?.length){
    const last=unreachable.get(b),approach=!!b.approachingStation
    const repeat=last&&last.x===x&&last.y===y&&last.bx===b.x&&last.by===b.y&&last.approach===approach&&last.margin===margin
    const wasmRoute=repeat?[]:chargedWasmRoute(b,{x,y},margin,approach)
    if(!repeat&&wasmRoute?.length===0)unreachable.set(b,{x,y,bx:b.x,by:b.y,approach,margin})
    if(wasmRoute){
     b.nav=wasmRoute
    }else{
     const points=[{x:b.x,y:b.y},{x,y}]
     for(const side of [0,1])for(const xx of [1.43+margin+.12,2.975-margin-.12,4.905+margin+.12,3.36+margin+.12])for(const yy of [2.52-margin-.2,2.52+margin+.2,4.035-margin-.12,6.505+margin+.12]){
      const px=sideX(side,xx);if(yy>margin&&yy<H-margin&&!blocked(px,yy))points.push({x:px,y:yy})
     }
     const visible=(a,z)=>{const n=Math.ceil(Math.hypot(a.x-z.x,a.y-z.y)/.1);for(let j=1;j<=n;j++)if(blocked(a.x+(z.x-a.x)*j/n,a.y+(z.y-a.y)*j/n))return false;return true}
     const costs=points.map(()=>Infinity),prev=points.map(()=>-1),done=new Set();costs[0]=0
     while(done.size<points.length){let u=-1;for(let j=0;j<points.length;j++)if(!done.has(j)&&(u<0||costs[j]<costs[u]))u=j
      if(u<0||!Number.isFinite(costs[u])||u===1)break;done.add(u)
      for(let v=0;v<points.length;v++)if(!done.has(v)&&visible(points[u],points[v])){const cost=costs[u]+Math.hypot(points[u].x-points[v].x,points[u].y-points[v].y);if(cost<costs[v]){costs[v]=cost;prev[v]=u}}
     }
     b.nav=[];if(Number.isFinite(costs[1]))for(let v=1;v>0;v=prev[v])b.nav.unshift(points[v])
    }
    b.navKey=key
   }
   while(b.nav?.length&&Math.hypot(b.nav[0].x-b.x,b.nav[0].y-b.y)<.14)b.nav.shift()
   if(!b.nav?.length){b.v=b.vx=b.vy=0;return false}
   x=b.nav[0].x;y=b.nav[0].y
  }else{b.nav=null;b.navKey=null}

  const dx=x-b.x,dy=y-b.y,d=dist(dx,dy),maxSpeed=r.speed*r.skill
  if(d<.06){b.vx=0;b.vy=0;b.v=0;return Math.hypot(b.x-originalX,b.y-originalY)<.08}
  const desired=Math.min(maxSpeed,Math.sqrt(2*r.acceleration*d)),scale=desired/(d||1)
  const ax=dx*scale-b.vx,ay=dy*scale-b.vy,a=dist(ax,ay),limit=r.acceleration*dt
  if(a>limit){b.vx+=ax*limit/a;b.vy+=ay*limit/a}else{b.vx=dx*scale;b.vy=dy*scale}
  const step=dist(b.vx*dt,b.vy*dt)
  if(step>=d){b.x=x;b.y=y;b.vx=0;b.vy=0;b.v=0;return Math.hypot(b.x-originalX,b.y-originalY)<.08}
  if(blocked(b.x+b.vx*dt,b.y+b.vy*dt)){
   if(!blocked(b.x+b.vx*dt,b.y))b.vy=0
   else if(!blocked(b.x,b.y+b.vy*dt))b.vx=0
   else{b.nav=null;b.navKey=null;b.v=b.vx=b.vy=0;return false}
  }
  b.x=clamp(b.x+b.vx*dt,r.size/2,W-r.size/2);b.y=clamp(b.y+b.vy*dt,r.size/2,H-r.size/2);b.v=dist(b.vx,b.vy)
  b.angle=Math.atan2(b.vy,b.vx)
  return false
 }
 const protectedArea=(side,b)=>{const x=sideX(side,b.x),r=.05;return x<6.71+r&&b.y<1.26+r||x<(b.y<4.05?3.36:4.91)+r&&b.y>2.52-r}
 const contacts=new Map()
 const resolveContacts=(tick)=>{for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
  const a=bots[i],b=bots[j],dx=b.x-a.x,dy=b.y-a.y,d=Math.hypot(dx,dy)||.001,limit=(robots[i].size+robots[j].size)/2
  if(d>=limit){contacts.delete(i+':'+j);continue}
  const overlap=limit-d,nx=dx/d,ny=dy/d
  a.x=clamp(a.x-nx*overlap/2,robots[i].size/2,W-robots[i].size/2);a.y=clamp(a.y-ny*overlap/2,robots[i].size/2,H-robots[i].size/2)
  b.x=clamp(b.x+nx*overlap/2,robots[j].size/2,W-robots[j].size/2);b.y=clamp(b.y+ny*overlap/2,robots[j].size/2,H-robots[j].size/2)
  a.v=a.vx=a.vy=b.v=b.vx=b.vy=0
  const key=i+':'+j,last=contacts.get(key)??-1
  if(a.side!==b.side&&last<0){
   const offender=protectedArea(a.side,a)&&b.action==='Defending'?j:protectedArea(b.side,b)&&a.action==='Defending'?i:-1
   if(offender>=0){const side=bots[offender].side;score[1-side]+=5;bots[offender].fouls++;ev(tick,offender,'G207 protected-zone contact +5 to opponent');contacts.set(key,tick)}
  }
  contacts.set(key,tick)
 }}
 const station=(side)=>({x:sideX(side,g.stationX),y:5.27})
 capture(0,'Auto')
 for(let tick=0;tick<total*10;tick++){
  const t=tick/10,phase=t<15?'Auto':t<18?'Transition':t<153?'Teleop':'Final'
  if(t>=18&&t<153&&tick%30===0)for(let side=0;side<2;side++){
   if(robots[side*3].feedPlan!=='Single station feed')continue
   const waiting=pieces.filter(f=>!f.loaded&&!f.release&&f.fed&&f.side===side).length
   if(waiting>=2)continue
   const f=pieces.find(f=>!f.loaded&&f.release&&f.side===side)
   if(f){f.release=0;f.fed=true;f.x=sideX(1-side,1.34+(random()-.5)*.35);f.y=.65+random()*1.1}
  }
  for(let j=0;j<6;j++){
   const i=(j+tick)%6,r=robots[i],b=bots[i],side=b.side,home=sideX(side,0),gridX=sideX(side,1.43+r.size/2+.12),remaining=153-t
   if(phase==='Teleop'&&b.autoDocked&&b.docked&&!b.autoExited){b.autoExited=true;b.docked=false;b.elapsed=0;b.leavingStation=true;b.stationEntry=false}
   b.approachingStation=!!b.leavingStation
   if(b.leavingStation){const ex=sideX(side,5.6);if(move(b,r,ex,5.27,.1))b.leavingStation=false;b.action='Leaving Charge Station';continue}
   b.autoDriving=phase==='Auto'
   const auto=phase==='Auto',endgame=phase==='Teleop'&&remaining<=30
   if(phase==='Transition'||phase==='Final'||auto&&!r.auto||b.docked||b.fail>=0&&t>=b.fail&&t<b.fail+r.recovery){b.v=b.vx=b.vy=0;b.action=b.docked?'Docked':phase==='Transition'?'Transition':phase==='Final'?'Assessment':auto&&!r.auto?'Waiting':'Repair';continue}
   const command=auto?r.autoPath?.[b.autoStep||0]:null
   if(auto&&!command){b.action='AUTO routine complete';b.v=b.vx=b.vy=0;continue}
   if(auto&&command.action==='move'){b.target=sideX(side,command.x);b.ty=command.y;if(move(b,r,b.target,b.ty,.1))b.autoStep=(b.autoStep||0)+1;b.action='AUTO waypoint';continue}
   if(auto&&command.action==='score'&&!b.load){b.autoStep=(b.autoStep||0)+1;continue}
   if(auto&&command.action==='pickup'&&b.load){b.action='AUTO waiting to unload';b.v=b.vx=b.vy=0;continue}
   if(auto&&command.action==='dock'&&!r.dock){b.autoStep=(b.autoStep||0)+1;continue}
   const allowDock=r.dock&&(endgame&&remaining<=r.returnAt||auto&&command?.action==='dock')
   if(allowDock){
    b.approachingStation=true
    const goal=station(side);goal.y=5.27+(i%3-1)*.7
    if(!b.stationEntry&&Math.abs(sideX(side,b.x)-3.94)>.5){b.approachingStation=false;const ex=sideX(side,sideX(side,b.x)<3.94?2.975-r.size/2-.12:4.905+r.size/2+.12);if(move(b,r,ex,goal.y,.1))b.stationEntry=true;b.action='Approaching station ramp';continue}
    b.target=goal.x;b.ty=goal.y
    if(move(b,r,goal.x,goal.y,.1)){if(!align(b,sideX(side,0),b.y,.1)){b.action='Aligning on Charge Station';continue}b.action='Docking';b.elapsed+=.1
     if(b.elapsed>=r.dockTime){b.elapsed=0
      if(random()<r.dockChance){b.docked=true;b.autoDocked=auto;ev(tick,i,auto?'AUTO station ready':'Endgame station ready')}
      else{b.dockFailed=true;ev(tick,i,'Charge Station approach missed')}
     }
    }else{b.action='Returning to Charge Station';b.elapsed=0}
    continue
   }
   if(auto&&command?.action==='pickup'&&!pieces.some(f=>!f.loaded&&f.side===side&&f.staged===command.slot)){b.autoStep=(b.autoStep||0)+1;b.action='AUTO pickup unavailable';continue}
   if(!auto&&!b.load&&(r.role==='Defense'||r.role==='Adaptive'&&score[side]>score[1-side]+12)){
    const opponents=bots.filter(o=>o.side!==side&&!o.docked),target=opponents.sort((a,z)=>Math.hypot(a.x-b.x,a.y-b.y)-Math.hypot(z.x-b.x,z.y-b.y))[0]
    if(target){const home=sideX(side,target.x),safeX=home<(target.y<4.05?3.36:4.91)+r.size/2+.25&&target.y>2.52-r.size/2?sideX(side,(target.y<4.05?3.36:4.91)+r.size/2+.25):target.x
     b.target=safeX;b.ty=target.y;move(b,r,safeX,target.y,.1);b.action='Defending';continue}
   }
   if(!b.load){
    if(auto&&command.action!=='pickup'){b.action='AUTO routine waiting';b.v=b.vx=b.vy=0;continue}
    let chosen=-1,best=Infinity
    for(let k=0;k<pieces.length;k++){
     const f=pieces[k];if(f.loaded||f.release&&(auto||f.side!==side))continue
     if(auto&&(f.side!==side||f.staged!==command?.slot))continue
     if(auto&&((side===0&&f.x>W/2)||(side===1&&f.x<W/2)))continue
     if(!grids[side].some((row,ri)=>row.some((n,ni)=>!n.count&&(ri===0||nodeKinds[ni]===f.type))))continue
     const d=dist(f.x-b.x,f.y-b.y)
     const cost=d+(f.side!==side&&t<18?10:0)
     const claimed=bots.some((other,oi)=>oi!==i&&other.pickup===k&&!other.load);if(!claimed&&cost<best){best=cost;chosen=k}
    }
    if(chosen>=0){b.pickup=chosen;const f=pieces[chosen];b.target=f.x;b.ty=f.y
     if(move(b,r,f.x,f.y,.1)){if(f.release&&!align(b,sideX(1-side,0),b.y,.1)){b.action='Aligning to substation';continue}b.action=f.release?'Requesting human-player handoff':auto?'AUTO programmed pickup':'Intaking';b.elapsed+=.1
      if(b.elapsed>=r.intake){b.load=1;b.loadType=f.type;f.loaded=true;b.collected++;b.pickup=null;b.elapsed=0;if(auto)b.autoStep=(b.autoStep||0)+1;ev(tick,i,'Collected '+f.type)}
     }else{b.action='Collecting';b.elapsed=0}
     continue
    }
   }
   if(b.load){
    if(auto&&command.action!=='score'){b.action='AUTO routine waiting';b.v=b.vx=b.vy=0;continue}
    if(!auto&&b.gridPlan&&grids[side][b.gridPlan.row][b.gridPlan.node].count)b.gridPlan=null
    if(auto&&!b.gridPlan){const row=command.row??['Bottom','Middle','Top'].indexOf(r.nodePreference),column=command.node??(b.loadType==='Cube'?[0,4,8][i%3]:[1,3,7][i%3]);b.gridPlan={row,node:column}}
    if(!b.gridPlan){
     const order=r.nodePreference==='Top'?[2,1,0]:r.nodePreference==='Bottom'?[0,1,2]:[1,2,0]
     for(const row of order){const options=[];for(let n=0;n<9;n++)if((row===0||nodeKinds[n]===b.loadType)&&!grids[side][row][n].count&&!bots.some((o,k)=>k!==i&&o.side===side&&o.gridPlan?.node===n))options.push(n)
      if(options.length){options.sort((a,z)=>Math.abs(2.52+(a+.5)*5.49/9-b.y)-Math.abs(2.52+(z+.5)*5.49/9-b.y));b.gridPlan={node:options[0],row};break}
     }
    }
    if(!b.gridPlan){b.action='Waiting for compatible GRID node';continue}
    b.target=gridX;b.ty=clamp(2.52+((b.gridPlan?.node??4)+.5)*5.49/9,2.52+r.size/2+.1,H-r.size/2-.1)
    if(move(b,r,b.target,b.ty,.1)){if(!align(b,sideX(side,0),b.y,.1)){b.action='Aligning '+['bottom','middle','top'][b.gridPlan?.row??0]+' node '+((b.gridPlan?.node??4)+1);continue}b.action='Scoring '+['bottom','middle','top'][b.gridPlan?.row??0]+' node '+((b.gridPlan?.node??4)+1);b.elapsed+=.1
     if(b.elapsed>=r.alignment+1/r.throughput){
      b.elapsed=0;b.load=0
      if(random()<r.accuracy){
       const placed=scoreGrid(grids[side],b.loadType,r.nodePreference,random,auto,b.gridPlan?.node,b.gridPlan?.row)
       if(placed){score[side]+=placed.points;b.points+=placed.points;b.scored++;metrics[side].grid+=placed.points
        if(placed.supercharged)metrics[side].supercharged+=3
        ev(tick,i,'Scored '+b.loadType+' on '+['bottom','middle','top'][placed.row]+' row +'+placed.points)
       }
      }else{b.missed++;
       const node=b.gridPlan?.node,row=b.gridPlan?.row
       if(row>0&&node!==undefined&&!grids[side][0][node].count&&random()<r.dropToHybrid){grids[side][0][node].count=1;const points=auto?3:2;score[side]+=points;metrics[side].grid+=points;b.points+=points;b.scored++;ev(tick,i,'Missed upper placement fell into HYBRID +'+points)}
       else pieces.push({x:b.x+.2,y:b.y,type:b.loadType,side,loaded:false})
       ev(tick,i,'Missed grid placement')}

      b.gridPlan=null;if(auto)b.autoStep=(b.autoStep||0)+1
     }
    }else{b.action='Delivering';b.elapsed=0}
    continue
   }
   const targetX=sideX(side,5.7),targetY=sideY(side,1.8+(i%3)*2.2)
   b.target=targetX;b.ty=targetY
   if(move(b,r,targetX,targetY,.1))b.action='Searching';else b.action='Traveling'
  }
  resolveContacts(tick)
  // Score the resulting position even when a waypoint or docking step returned early.
  if(phase==='Auto')bots.forEach((b,i)=>{
   if(b.inside)return
   const radius=robots[i].size/2,side=b.side
   const depth=b.y+radius<4.05?3.36:4.91
   if(sideX(side,b.x)-radius<=depth&&b.y+radius>=2.52)return
   b.inside=true
   score[side]+=3;b.points+=3;metrics[side].mobility+=3
   ev(tick,i,'Mobility +3')
  })
  if(tick===179){for(let side=0;side<2;side++){
   const docked=bots.filter(b=>b.side===side&&b.docked),b=docked[0]
   if(b){const points=Math.abs(b.x-sideX(side,3.94))<.22?12:8;score[side]+=points;metrics[side].charge+=points;b.points+=points}
  }}
  capture(tick+1,phase)
 }
 for(let side=0;side<2;side++){
  const links=rowLinks(grids[side]),coop=grids[side].reduce((n,row)=>n+row.slice(3,6).reduce((count,node)=>count+(node.count>0),0),0)
  metrics[side].links=links
  const linkPoints=links*5
  score[side]+=linkPoints;metrics[side].grid+=linkPoints
  const docked=bots.filter(b=>b.side===side&&b.docked)
  const parked=bots.filter(b=>b.side===side&&!b.docked&&sideX(side,b.x)+robots[bots.indexOf(b)].size/2<=(b.y<4.05?3.36:4.91)&&b.y-robots[bots.indexOf(b)].size/2>=2.52)
  if(parked.length){const points=2*parked.length;score[side]+=points;metrics[side].park=points}
  const engaged=docked.length>0&&docked.every(b=>Math.abs(b.x-sideX(side,3.94))<.48&&Math.abs(b.y-5.27)<1.05)&&Math.abs(docked.reduce((sum,b)=>sum+(b.x-sideX(side,3.94)),0))<.22
  if(engaged){const extra=docked.length*10;score[side]+=extra;metrics[side].charge+=extra}
  if(!engaged){score[side]+=docked.length*6;metrics[side].charge+=docked.length*6}
  metrics[side].coop=coop
 }
 const rp=[0,0]
 for(let side=0;side<2;side++){
  const sustainThreshold=metrics[0].coop>=3&&metrics[1].coop>=3?5:6
  const sustain=metrics[side].links>=sustainThreshold,activation=metrics[side].charge>=26
  if(sustain)rp[side]++;if(activation)rp[side]++
  if(score[side]>score[1-side])rp[side]+=2;else if(score[side]===score[1-side])rp[side]++
 }
 if(record&&frames.length)frames[frames.length-1].score=[...score]
 const results=metrics.map((m,side)=>({total:score[side],grid:m.grid,charge:m.charge,park:m.park||0,mobility:m.mobility,links:m.links,coop:m.coop,rp:rp[side],
  bonus:[m.links>=(metrics[0].coop>=3&&metrics[1].coop>=3?5:6),m.charge>=26,score[side]>score[1-side]]}))
 return {score,frames,events,bots,results,bonus:results.map(x=>x.bonus)}
}
