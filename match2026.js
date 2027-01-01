import {routine,planRoute,routePoint} from './auto.js'
import {Fuel,constrain} from './fuel.js'
import {Referee,atTower} from './referee.js'
import {rules,calculate} from './rebuilt.js'
import {policyActions,policyChoice} from './policy.js'
import {W,H,hub,mid,zone,surface,elevation,period,active,wallX,wallY,towerY,intakeY,boundaries,hasTurret,shotLimit,checkSeason} from './season.js'

// Independent streams keep the opposing designs' random draws paired across trials.
function stream(seed){
 return ()=>{
  seed=(seed+0x6d2b79f5)>>>0
  let x=Math.imul(seed^(seed>>>15),seed|1)
  x^=x+Math.imul(x^(x>>>7),x|61)
  return ((x^(x>>>14))>>>0)/4294967296
 }
}
// A defender leaning on a shooter costs accuracy, never fire rate.
const contactAccuracy=.85
// Locked wheels resist a push four times as well as rolling ones. They still slide.
const lockedShare=.2,stopped=.35
const distance=(x,y)=>Math.sqrt(x*x+y*y)
const turnError=(target,angle)=>Math.atan2(Math.sin(target-angle),Math.cos(target-angle))
const rotate=(target,angle,step)=>angle+Math.max(-step,Math.min(step,turnError(target,angle)))
function createMatch(p,{record=false,learning=null}={}){
 p=checkSeason(p)
 const config=p.robots,events=[],score=[0,0],rows=[Array(13).fill(0),Array(13).fill(0)]
 const tie=stream(p.seed^0x72b94a2d)()<.5?0:1
 let first=tie,tick=0,observed
 const bots=config.map((r,i)=>{
  const side=+(i>=3),slot=i%3
  const rng=stream(p.seed^Math.imul(i+1,0x9e3779b9))
 
  const x=wallX(side,zone-r.size/2-.012),y=wallY(side,[1.8,3.05,6.18][slot])
  
  return {x,y,side,slot,r:r.size/2,height:r.height,angle:side?Math.PI:0,turretAngle:hasTurret(r)?(side?Math.PI:0):undefined,vx:0,vy:0,v:0,target:x,ty:y,load:r.preload,points:0,collected:0,scored:0,
   auto:0,missed:0,transferred:0,fouls:0,docked:false,autoUp:false,level:0,action:'Ready',time:{},elapsed:0,
   task:'Shoot',pick:-1,intakeClock:0,lastPickup:0,mark:-1,stuck:0,repair:rng()<r.failure?Math.floor(rng()*1600):-9999,
   aim:stream(p.seed^Math.imul(i+9,0x85ebca6b)),climb:stream(p.seed^Math.imul(i+3,0xc2b2ae35)),
   eject:stream(p.seed^Math.imul(i+7,0x27d4eb2d)),attempted:false,autoTried:false}
 })
 const orders=config.map(r=>[...(r.orders||[])].sort((a,b)=>b.t-a.t))
 const paths=config.map((r,i)=>{
  const b=bots[i]
  return planRoute({x:b.x,y:b.y},(r.autoPath??routine(r,i)).map(w=>({...w,x:wallX(b.side,w.x),y:wallY(b.side,w.y)})),r)
 })
 const fuel=new Fuel(bots,config,stream(p.seed^0x52fa39))
 function event(i,msg){if(record)events.push({tick:tick+1,i,msg})}
 const ref=new Referee(bots,rows,score,event)
 const contacts=new Uint8Array(6),shared=new Uint8Array(6)
 const outpost=p.outpost??['Feed on request','Feed on request']
 const humans=[0,1].map(side=>({released:0,thrown:0,scored:0,next:0,random:stream(p.seed^Math.imul(side+17,0x678dde33))}))
 function releaseFuel(side){
  if(fuel.feed(side))humans[side].released++
 }
 function creditHuman(side,window){
  rows[side][window]++;score[side]++;humans[side].scored++
 }
 function runOutposts(n){
  if(n<2||n>7)return
  for(const [side,human] of humans.entries()){
   if(tick<human.next||fuel.chutes[side].length===0)continue
   const plan=outpost[side]
   if(plan==='Feed on request')continue
   const teammateReady=bots.some((b,i)=>b.side===side&&b.collectTo>b.load&&wallX(side,b.x)<2.2&&wallY(side,b.y)>5.9)
   if(plan==='Open chute'||plan==='Adaptive'&&teammateReady){
    releaseFuel(side)
    human.next=tick+3
   }else if(active(n,side,first)){
    if(fuel.launchHuman(side,n-1,tick,human.random))human.thrown++
    human.next=tick+12
   }
  }
 }
 function capture(t){
  const phase=period(t)
  return {phase,first:t>=230?first:null,active:[0,1].map(s=>active(phase,s,first)),
   score:[...score],humans:humans.map(({released,thrown,scored})=>({released,thrown,scored})),fuel:fuel.snapshot(),chutes:fuel.chutes.map(a=>a.length),
   flight:fuel.air.map(f=>[f.i,f.id,f.x,f.y,f.z]),
   bots:bots.map(({x,y,v,target,ty,action,load,points,scored,collected,transferred,level,autoUp,angle,turretAngle,fouls,mark,mode,intent,reason,defended,time})=>({x,y,v,target,ty,action,load,points,scored,collected,transferred,level,autoUp,angle,turretAngle,fouls,mark,mode,intent,reason,defended,time:{...time},surface:surface(x,y),z:elevation(x,y)}))}
 }
 function credit(i,w){
  const b=bots[i],s=b.side
  rows[s][w]++;score[s]++;b.scored++;b.points++
  if(w===0)b.auto++
  event(i,'FUEL +1')
 }
 function act(b,label){
  if(label!==b.action)b.elapsed=0
  b.action=label;b.elapsed++
  b.time[label]=(b.time[label]||0)+.1
  if(b.learnedAction===undefined){
   const reasons={
    Intaking:b.intent||'Collecting FUEL at the current target',Loading:'Loading from the OUTPOST',Feeding:'Ferrying FUEL toward the home zone',
    Scoring:'Shooting carried FUEL toward the HUB',Aiming:'Aligning before a shot',Aligning:'Aligning with the TOWER',
    Pressing:'Closing on the selected opponent',Guarding:'Maintaining defensive position',Waiting:'Waiting for the next playable phase',
    Repair:'Recovering from a simulated failure',Climbing:'Attempting the selected TOWER level',Searching:'Searching for an available FUEL patch',
    Returning:'Returning toward the alliance zone or TOWER',Staging:'Staging FUEL for the next scoring window',Driving:'Following the AUTO route or drive instruction'
   }
   if(reasons[label])b.reason=reasons[label]
  }
 }
 // Pick the cheapest accessible crossing only when a barrier lies on the path.
 function steer(i,x,y,reach,label,speedLimit=Infinity){
  const b=bots[i],r=config[i]
  let passThrough=false
  // A sustained blockage can justify choosing another approach, unlike a momentary detour.
  if(b.crossing&&!b.crossing.entered&&b.stuck>=20)b.crossing=null
  if(b.crossing&&(b.x-b.crossing.h)*b.crossing.dir>1.14)b.crossing=null
  if(!b.crossing&&distance(x-b.x,y-b.y)<=reach){b.target=x;b.ty=y;return true}
  const right=b.crossing?b.crossing.dir>0:x>b.x
  for(const h of tick<200?[]:right?[hub,W-hub]:[W-hub,hub]){
   const dir=right?1:-1
   const committed=b.crossing?.h===h
   if(!committed&&((x-h)*dir<.35||(b.x-h)*dir>1.14))continue
   const entry=h-dir*1.2,exit=h+dir*1.22
   if(!committed){
    let best=Infinity
    for(const lane of [.63,2.48,H-2.48,H-.63]){
     const trench=lane<1||lane>H-1
     if(trench&&r.height>.5652)continue
     let cost=Math.abs(b.y-lane)+.65*Math.abs(y-lane)+(trench===(r.route==='Trench')?0:1.5)
     for(const o of bots)if(o!==b&&Math.abs(o.y-lane)<.85&&Math.abs(o.x-h)<1.6)cost+=2.8
     if(cost<best){best=cost;b.lane=lane}
    }
    b.cross=entry
    b.crossing={h,dir,entered:false}
   }
   reach=0 // Crossing guides are intermediate targets, not stopping zones.
   y=b.lane
   if(Math.abs(b.y-y)<.19||(b.x-h)*dir>=-.65)b.crossing.entered=true
   x=b.crossing.entered?exit:entry
   passThrough=b.crossing.entered
   break
  }
  b.target=x;b.ty=y
  let dx=x-b.x,dy=y-b.y
  const d=distance(dx,dy)||.01
  const ground=surface(b.x,b.y),bump=ground==='Bump'
  const brakingDistance=passThrough?d+1.2:d
  const speed=Math.min(speedLimit,brakingDistance*5,r.speed*r.skill*(bump?.58:1),Math.sqrt(2*r.acceleration*Math.max(0,brakingDistance-reach*.8)+(.05*r.acceleration)**2)-.05*r.acceleration)
  let ux=dx/d,uy=dy/d
  for(let j=0;j<6;j++){
   const o=bots[j]
   if(tick<200||i===j||b.mark===j||label==='Returning'&&o.side===b.side&&d<.52)continue
   const ax=o.x-b.x,ay=o.y-b.y,m=distance(ax,ay)
   if(m>1.42||ax*ux+ay*uy<.05)continue
   const cross=ax*uy-ay*ux
   if(Math.abs(cross)>.94)continue
   const k=(cross<-.06?-1:1)*Math.min(2,(1.44-m)*3)
   ux-=ay*k/m;uy+=ax*k/m
  }
  const factor=speed/(distance(ux,uy)||1)
  b.wantX=ux*factor;b.wantY=uy*factor
  if(!Number.isFinite(speedLimit))act(b,ground==='Carpet'?label:ground)
  return false
 }
 function findFuel(i,n){
  const b=bots[i],r=config[i],s=b.side
  if(fuel.floor){
   b.pick=fuel.floor.findFuel(b,r,bots,n,tick,zone,intakeY[b.slot])
   return fuel.all[b.pick]??null
  }
  let best=Infinity,chosen=null,currentCost=Infinity
  const counts=new Map(),key=(x,y)=>Math.floor(x)+32*Math.floor(y)
  for(const f of fuel.all)if(f.cell>=0){const k=key(f.x,f.y);counts.set(k,(counts.get(k)||0)+1)}
  for(const f of fuel.all){
   if(f.cell<0||b.avoidFuel===f.id&&tick<b.retryFuelAt)continue
   const x=wallX(s,f.x),y=wallY(s,f.y)
   if(r.learnedPolicy&&b.learnedRegion!==undefined){
    const region=x<zone+1.2?0:x<=W/2?1:x<W-zone-1.18?2:-1
    if(region!==b.learnedRegion)continue
   }
   if(x>W-zone-1.18||n===0&&x>W/2)continue
   const d2=(b.x-f.x)**2+(b.y-f.y)**2
   let nearby=0
   for(let dx=-1;dx<=1;dx++)for(let dy=-1;dy<=1;dy++)nearby+=counts.get(key(f.x+dx,f.y+dy))||0
   const available=Math.max(1,Math.min(r.capacity-b.load,nearby))
   let travel=Math.sqrt(d2)/Math.max(.1,r.speed*r.skill)
   // Crossing time includes the detour to a legal lane, not just straight-line distance.
   for(const h of [hub,W-hub])if((b.x-h)*(f.x-h)<0){
    const lanes=r.height>.5652?[2.48,H-2.48]:[.63,2.48,H-2.48,H-.63]
    travel+=.65+Math.min(...lanes.map(lane=>Math.abs(b.y-lane)+Math.abs(f.y-lane)))/Math.max(.1,r.speed*r.skill)
   }
   let cost=(travel+.35+available*r.intake/Math.max(1,Math.floor(r.size/.15)))/Math.sqrt(available)
   cost+=.025*Math.abs(y-intakeY[b.slot])
   if(r.source==='Neutral'&&x<1.1&&d2>1)cost+=1.5
   if(b.mode==='Raid'&&n!==0&&x<W/2&&d2>1)cost+=1
   if(b.intent==='Collect at home'&&x>zone+1.2)cost+=.25
   if(b.mode==='Relay'&&x<zone+1.19)continue
   let alliedClaims=0
   for(const o of bots)if(o!==b&&o.side===s){
    const other=fuel.all[o.pick]
    if(other?.cell>=0&&distance(other.x-f.x,other.y-f.y)<1.35)alliedClaims++
   }
   // A small patch is a poor shared target; a dense pile can support more
   // than one robot, especially because each intake pass collects several.
   if(alliedClaims)cost+=alliedClaims*Math.max(.2,1.8-Math.min(1.6,nearby*.04))
   if(f.id===b.pick)currentCost=cost
   if(cost<best){chosen=f;best=cost}
  }
  // Keep a productive target unless another patch is substantially better.
  if(Number.isFinite(currentCost)&&currentCost<=best*1.25+.08)chosen=fuel.all[b.pick]??chosen
  b.pick=chosen?.id??-1
  return chosen
 }
 function countSupply(){
  const supply=[{home:0,far:0,neutral:0},{home:0,far:0,neutral:0}]
  for(const piece of fuel.all){
   if(piece.cell<0)continue
   for(const side of [0,1]){
    const x=wallX(side,piece.x)
    if(x<zone+1.2)supply[side].home++
    else if(x>W/2&&x<W-zone-1.18)supply[side].far++
    if(x>=zone+1.2&&x<=W-zone-1.18)supply[side].neutral++
   }
  }
  return supply
 }
 function observeTeleop(n){
  const supply=fuel.floor?fuel.floor.supply(zone):countSupply()
  return {supply,robots:bots.map((b,i)=>({
   index:i,x:b.x,y:b.y,side:b.side,load:b.load,points:b.points,action:b.action,mode:b.mode,mark:b.mark,
   scoring:active(n,b.side,first)&&b.load>0&&['Scoring','Aiming'].includes(b.action)&&
    wallX(b.side,b.x)<zone+.4&&withinShotRange(config[i],b)
  }))}
 }
 function chooseTeleop(i,on,returningSoon,behind,n){
  const b=bots[i],r=config[i],side=b.side
  const own=observed.supply[side],others=observed.robots
  const [tempo,defense,raid]=r.teleopTuning??[.5,.5,.5]
  const allies=others.filter((robot,j)=>j!==i&&robot.side===side)
  const {target,pressure}=others.reduce((best,opponent,j)=>{
   if(opponent.side===side||!opponent.scoring)return best
   if(allies.some(ally=>ally.mark===j))return best
   // Both shooter types can hold position and unload through contact.
   const opportunity=12+.22*opponent.load-distance(b.x-opponent.x,b.y-opponent.y)
   return opportunity>best.pressure?{target:j,pressure:opportunity}:best
  },{target:-1,pressure:0})
  // A saved specialist keeps a job preference. It still reacts to supply and timing.
  // Defense is a phase job: help score whenever our HUB is active, then
  // pressure a live opposing shooter during their active window.
  if(r.role==='Defense'&&!on&&!returningSoon)return {mode:'Defense',target,intent:'Disrupt scoring'}
  if(r.role==='Relay'&&!returningSoon&&(!on||!r.teleopTuning))return {mode:'Relay',intent:'Supply teammates'}
  if(on){
   const peersScoring=allies.filter(ally=>ally.scoring).length
   const behindLate=behind&&boundaries[n+1]-tick<55
   const mode=r.role==='Rapid'||(b.load>0&&own.home<8+tempo*10&&peersScoring===0)||behindLate?'Rapid':
    r.role==='Raid'&&own.home<6?'Raid':'Cycle'
   return {mode,intent:b.load>=tripLoad(r,mode)?'Deliver FUEL':
    own.home>=8?'Collect at home':'Collect for scoring'}
  }
  if(r.role==='Overrun'&&(tick-boundaries[n])<25)return {mode:'Overrun',intent:'Use scoring allowance'}
  if(returningSoon)return {mode:'Stockpile',intent:'Prepare for HUB opening'}
  if(b.task==='Relay'&&b.load>0&&wallX(side,b.x)>zone+1.2)return {mode:'Raid',intent:'Relay FUEL home'}
  const allyDefends=allies.some(ally=>ally.mode==='Defense'||ally.mode==='Hybrid')
  if(target>=0&&pressure>(r.role==='Hybrid'?2:9)-defense*8&&(!allyDefends||defense>.8)&&b.load<r.capacity*.75)
   return {mode:'Hybrid',target,intent:'Pressure active shooter'}
  if(b.load>=r.capacity&&(own.home>=12||wallX(side,b.x)<zone+1.2))
   return {mode:'Stockpile',intent:'Stage loaded robot'}
  if(own.far>=Math.max(5,own.home*(behind?.85:1.4)-raid*12)&&(r.role!=='Stockpile'||raid>.65))
   return {mode:'Raid',intent:'Recover far-side FUEL'}
  return {mode:'Stockpile',intent:own.home>=6?'Collect at home':'Build a FUEL reserve'}
 }
 function tripLoad(robot,mode){
  if(mode==='Rapid')return Math.min(6,robot.capacity)
  const tempo=robot.teleopTuning?.[0]
  return tempo===undefined?robot.capacity:Math.max(1,Math.ceil(robot.capacity*(1-.6*tempo)))
 }
 function observeRegions(b){
  const s=b.side
  const regionCounts=[0,0,0],nearest=[Infinity,Infinity,Infinity]
  for(const piece of fuel.all)if(piece.cell>=0){
   const x=wallX(s,piece.x),region=x<zone+1.2?0:x<=W/2?1:x<W-zone-1.18?2:-1
   if(region>=0){regionCounts[region]++;nearest[region]=Math.min(nearest[region],distance(piece.x-b.x,piece.y-b.y))}
  }
  return {regionCounts,nearest}
 }
 function learnedDecision(i,n,on){
  const b=bots[i],r=config[i],s=b.side,own=observed.supply[s]
  const {regionCounts,nearest}=fuel.floor?fuel.floor.regions(b,zone):observeRegions(b)
  const canDefend=!on&&observed.robots.some(o=>o.side!==s&&o.scoring)
  const space=b.load<r.capacity
  const allowed=[space&&regionCounts[0]>0,b.load>0,canDefend,!on,b.load>0,space&&regionCounts[1]>0,space&&regionCounts[2]>0]
  if(!allowed.some(Boolean))allowed[1]=true
  if(b.learnedAction===undefined||!allowed[b.learnedAction]||b.lastPhase!==n||tick>=b.nextDecision){
   const allies=observed.robots.filter((o,j)=>o.side===s&&j!==i),enemies=observed.robots.filter(o=>o.side!==s)
   const load=b.load/r.capacity
   const proximity=nearest.map(value=>1-Math.min(1,value/Math.hypot(W,H)))
   const scoring=enemies.filter(o=>o.scoring)
   const nearestEnemy=enemies.reduce((best,enemy)=>{
    const d=distance(enemy.x-b.x,enemy.y-b.y)
    return d<best.distance?{enemy,distance:d}:best
   },{enemy:null,distance:Infinity}).enemy
   const scoringTarget=scoring.reduce((best,enemy)=>{
    const value=enemy.points/100+enemy.load/160-distance(enemy.x-b.x,enemy.y-b.y)/W
    return value>best.value?{enemy,value}:best
   },{enemy:null,value:-Infinity}).enemy
   const features=[1,load,+on,+active(n,1-s,first),(boundaries[n+1]-tick)/300,(1630-tick)/1400,
    Math.max(-1,Math.min(1,(score[s]-score[1-s])/150)),wallX(s,b.x)/W,wallY(s,b.y)/H,b.v/6,
    Math.min(1,own.home/100),Math.min(1,own.neutral/200),Math.min(1,own.far/100),
    allies.filter(o=>o.scoring).length/2,scoring.length/3,
    allies.filter(o=>['Intaking','Loading'].includes(o.action)).length/2,allies.filter(o=>o.mode==='Defense'||o.mark>=0).length/2,
    allies.filter(o=>o.mode==='Relay'||o.action==='Feeding').length/2,allies.reduce((v,o)=>v+o.load,0)/200,
    Math.min(...enemies.map(o=>distance(o.x-b.x,o.y-b.y)))/W,+hasTurret(r),r.capacity/100,r.throughput/30,
    load*on,load*!on,Math.min(1,own.home/100)*on,Math.min(1,own.neutral/200)*!on,b.slot/2,
    ...policyActions.map((_,a)=>+(b.learnedAction===a)),...proximity]
   const choice=policyChoice(r.learnedPolicy,features,allowed,learning?.random,learning?.actionOnly)
   learning?.onDecision?.(i,{features, ...choice})
   const changed=b.learnedAction!==choice.action
   b.learnedAction=choice.action;b.nextDecision=tick+30;b.lastPhase=n
   b.learnedRegion=choice.action===0?0:choice.action===5?1:choice.action===6?2:undefined
   b.defenseTarget=choice.action===2?scoringTarget?.index:choice.action===3?nearestEnemy?.index:undefined
   if(choice.action===4&&changed){b.relayLeg=wallY(s,b.y)<mid?1:0;b.relayGoalY=wallY(s,b.y)<mid?2.3:5.77}
   if(changed)b.pick=-1
   b.mode=['Cycle','Rapid','Hybrid','Hybrid','Relay','Cycle','Raid'][choice.action]
   b.task=['Fetch','Shoot','Fetch','Fetch','Relay','Fetch','Fetch'][choice.action]
   const region=choice.action===0?0:choice.action===5?1:2
   const regionName=['home-side','midfield','far-side'][region]
   const why=choice.action===0||choice.action===5||choice.action===6?'Collect '+regionName+' FUEL ('+regionCounts[region]+' available; '+Math.round(nearest[region]*3.28084)+' ft to nearest)':
    choice.action===1?'Shoot '+b.load+' carried FUEL; '+(on?'HUB active':'score or reserve while inactive'):
    choice.action===2?'Defend the active opposing shooter'+(scoringTarget?' at '+Math.round(distance(scoringTarget.x-b.x,scoringTarget.y-b.y)*3.28084)+' ft':''):
    choice.action===3?'Pressure the nearest opponent'+(nearestEnemy?' at '+Math.round(distance(nearestEnemy.x-b.x,nearestEnemy.y-b.y)*3.28084)+' ft':''):
    'Ferry loaded FUEL toward the home side'
   b.reason=why
  }
  b.intent='Learned · '+policyActions[b.learnedAction]
 }
 function withinShotRange(r,b){
  return !r.shotRange||distance(b.x-wallX(b.side,hub),b.y-mid)<=r.shotRange
 }
 // Hardware range never overrides the alliance-zone rule. A range of 0 is unlimited.
 function canShoot(r,b){
  return wallX(b.side,b.x)<=zone&&withinShotRange(r,b)
 }
 // Find a legal spot within range, keeping the bumpers clear of the HUB face.
 function shotPosition(r,b){
  const s=b.side,local=wallX(s,b.x)
  if(!r.shotRange)return {x:wallX(s,Math.min(local,zone-.15)),y:b.y,reach:.08}
  const clearance=hub-zone+b.r+.01,range=r.shotRange*.85
  let dx=hub-Math.min(local,hub-clearance),dy=b.y-mid
  const scale=Math.min(1,range/distance(dx,dy))
  dx*=scale;dy*=scale
  if(dx<clearance){
   dx=clearance
   const width=Math.sqrt(Math.max(0,range*range-dx*dx))
   dy=Math.max(-width,Math.min(width,dy))
  }
  // Very short ranges leave little room to stop between the HUB and the range limit.
  return {x:wallX(s,hub-dx),y:mid+dy,reach:.02}
 }
 const enemies=side=>side?7:56
 function shotAccuracy(i){
  const r=config[i],b=bots[i],s=b.side
  const rangeFt=distance(wallX(s,b.x)-hub,wallY(s,b.y)-mid)*3.28084
  return Math.max(0,r.accuracy-Math.min(.28,Math.max(0,rangeFt-8)*.008))*(contacts[i]&enemies(s)?contactAccuracy:1)
 }
 function underPressure(i){
  const b=bots[i]
  return bots.some((o,j)=>o.side!==b.side&&
   ((contacts[i]&(1<<j))||o.mark===i&&distance(b.x-o.x,b.y-o.y)<1.25))
 }
 // A shooter must first slow to its firing limit by itself. After that, being shoved
 // does not count as driving, so it keeps firing. Under contact, braking time stands
 // in for measured speed because the push hides the robot's own motion.
 function steady(i,limit){
  const b=bots[i],brake=target=>tick+Math.ceil(Math.max(0,b.v-target)/(config[i].acceleration*.1))
  if(b.holdTick!==tick-1){b.steady=b.xLock=false;b.steadyAt=brake(limit);b.lockAt=brake(stopped)}
  b.holdTick=tick
  b.steady||=b.v<=limit||contacts[i]!==0&&tick>=b.steadyAt
  b.xLock=!b.wantX&&!b.wantY&&(b.xLock||b.v<=stopped||contacts[i]!==0&&tick>=b.lockAt)
  return b.steady
 }
 function turretReady(b,defended=false){
  b.aimHeading=Math.atan2(mid-b.y,wallX(b.side,hub)-b.x)
  if(defended&&b.turretAngle!==undefined){b.turretAngle=b.aimHeading;return true}
  if(Math.abs(turnError(b.aimHeading,b.turretAngle??b.angle))<=.25)return true
  act(b,'Aiming')
  return false
 }
 // Where this robot can pick up a loose piece without leaving its legal firing area.
 function firingSpot(r,b,f){
  const x=wallX(b.side,Math.max(b.r,Math.min(zone-b.r-.02,wallX(b.side,f.x)))),y=Math.max(b.r,Math.min(H-b.r,f.y))
  if(distance(f.x-x,f.y-y)>b.r+.3)return null
  return r.shotRange&&distance(x-wallX(b.side,hub),y-mid)>r.shotRange-.1?null:{x,y}
 }
 // Nearest piece a turret can sweep up while it keeps firing. Keeps its current pick unless another is clearly closer.
 function sweepFuel(i){
  const b=bots[i],r=config[i]
  let best=Infinity,chosen=null
  for(const f of fuel.all){
   if(f.cell<0||b.avoidFuel===f.id&&tick<b.retryFuelAt||!firingSpot(r,b,f))continue
   let cost=distance(f.x-b.x,f.y-b.y)
   if(f.id===b.pick)cost=cost*.8-.05
   for(const o of bots)if(o!==b&&o.side===b.side){
    const other=fuel.all[o.pick]
    if(other?.cell>=0&&distance(other.x-f.x,other.y-f.y)<.8)cost++
   }
   if(cost<best){best=cost;chosen=f}
  }
  b.pick=chosen?.id??-1
  return chosen
 }
 // Drive to a collection target while the turret unloads. A target inside the firing area
 // is approached at the moving-shot limit. Otherwise the robot drives normally and fires
 // only while it happens to be slow enough.
 function collectAndShoot(i,x,y,reach,limit,capped,window,labels){
  const b=bots[i],r=config[i]
  if(capped)b.crossing=null
  // A finite limit leaves the action label to this function, so the launcher clock is not reset.
  const arrived=steer(i,x,y,reach,labels[0],capped?limit:r.speed*r.skill)
  b.aimHeading=Math.atan2(mid-b.y,wallX(b.side,hub)-b.x)
  const settled=capped?steady(i,limit+1e-8):b.v<=limit+1e-8
  if(!settled||Math.abs(turnError(b.aimHeading,b.turretAngle))>.25){act(b,labels[+arrived]);return}
  act(b,'Scoring')
  if(!r.learnedPolicy)b.reason='Shooting on the move while collecting FUEL'
  shootHub(i,window)
 }
 function patrol(i,home,label){
  const b=bots[i],s=b.side
  const lane=[1.7,3.15,6.15][b.slot]
  const goals=home?[[2.9,lane+.28],[1.95,lane-.48]]:[[zone+1.7,lane+.28],[W/2+.45,lane-.48]]
  if(b.patrolHome!==home){b.patrolHome=home;b.patrolLeg=0}
  let [x,y]=goals[b.patrolLeg??0]
  if(distance(wallX(s,x)-b.x,wallY(s,y)-b.y)<.26||b.stuck>=15&&tick%15===0){
   b.patrolLeg=1-(b.patrolLeg??0)
   ;[x,y]=goals[b.patrolLeg]
  }
  if(steer(i,wallX(s,x),wallY(s,y),.08,label))act(b,label)
 }
 function decide(i,n){
  const b=bots[i],r=config[i],s=b.side,auto=n===0,t=auto?tick:tick-30
  if(!auto&&b.stuck>=18&&b.pick>=0){b.avoidFuel=b.pick;b.retryFuelAt=tick+35;b.pick=-1}
  b.aimHeading=undefined;b.defended=false;b.collectTo=0;b.wantX=b.wantY=0;b.ordered=false;b.mark=-1;b.target=b.x;b.ty=b.y
  if(n===1||n===8){b.reason='Driving disabled during the assessment period';act(b,'Assessment');return}
  if(b.docked||auto&&b.autoUp){act(b,'Climbed');return}
  if(auto&&!r.auto||t>=b.repair&&t<b.repair+r.recovery*10){
   act(b,auto&&!r.auto?'Waiting':'Repair');return
  }
  if(orders[i].length){
   const command=orders[i].find(o=>o.t<=tick)
   if(command&&tick-command.t<80){
    const x=Math.min(W-b.r,Math.max(b.r,command.x)),y=Math.min(H-b.r,Math.max(b.r,command.y))
    b.ordered=true
    if(command.intake)b.collectTo=r.capacity
    if(steer(i,x,y,.12,'Driving'))act(b,'On target')
    return
   }
  }
  const climbTravel=distance(wallX(s,b.x)-(.99+b.r),wallY(s,b.y)-(towerY+(b.slot-1)*.9))/Math.max(.1,r.speed*r.skill)+
   (wallX(s,b.x)>zone?1.2:0)+r.dockTime+1
  const climbLead=Math.max(r.returnAt,Math.min(climbTravel,8))
  const climbing=auto?r.autoClimb&&!b.autoTried&&200-tick<=r.autoReturn*10:
   n===7&&r.level&&!b.attempted&&1630-tick<=climbLead*10
  if(climbing){
   b.task='Climb'
   b.reason=auto?'Attempting the AUTO TOWER level':'Returning for the selected endgame TOWER level'
   const approach=wallY(s,towerY+(b.slot-1)*.9)
   if(Math.abs(b.y-approach)>.22&&wallX(s,b.x)<2.6){
    const local=wallX(s,b.x)
    const targetY=!auto&&local<2.15?b.y:approach
    steer(i,wallX(s,2.62),targetY,.05,'Returning');return
   }
   if(!steer(i,wallX(s,.99+b.r),approach,.078,'Returning'))return
   if(!atTower(b)){act(b,'Aligning');return}
   act(b,'Climbing')
   if(b.elapsed>=r.dockTime*10)finishClimb(i,auto)
   return
  }
  const turret=hasTurret(r)
  const throughput=Math.min(r.throughput,shotLimit(r))
  const movingLimit=Math.min(turret?r.movingShotSpeed||0:0,r.speed*r.skill)
  const shotAllowed=canShoot(r,b)
  const movingShot=movingLimit>0&&shotAllowed
  if(auto){
   const path=paths[i],j=path.findIndex(w=>tick<w.end),w=path[j]
   if(!w){act(b,'Waiting');return}
   b.reason='AUTO path waypoint: '+w.action

   if(w.action==='Intake'){
    if(wallX(s,b.x)<1.65&&wallY(s,b.y)>6.5&&tick%3===0&&outpost[s]==='Feed on request')releaseFuel(s)
    b.collectTo=r.capacity
   }
   if(w.action!=='Shoot'){
    const a=routePoint(path[j-1],w,tick),next=routePoint(path[j-1],w,tick+1)
    const vx=(next.x-a.x)*10+3*(a.x-b.x),vy=(next.y-a.y)*10+3*(a.y-b.y)
    const top=r.speed*r.skill*(surface(b.x,b.y)==='Bump'?.58:1)
    const factor=Math.min(1,top/(distance(vx,vy)||1))
    b.wantX=vx*factor;b.wantY=vy*factor;b.target=w.x;b.ty=w.y
    act(b,w.action==='Intake'?'Intaking':'Driving')
    return
   }
   const arrived=steer(i,w.x,w.y,.15,'Driving',movingShot?movingLimit:Infinity)
   if(!arrived&&!movingShot)return
   if(b.v>(movingShot?movingLimit+1e-8:.35)||!b.load){act(b,'On target');return}
   if(!shotAllowed){
    act(b,'On target')
    b.reason='AUTO waypoint is outside '+(wallX(s,b.x)>zone?'the alliance zone':'shooting range')
    return
   }
   if(!turretReady(b))return
   act(b,'Scoring')
   shootHub(i,0)
   return
  }
  const on=active(n,s,first)
  const local=wallX(s,b.x)
  const cruise=Math.max(.1,r.speed*r.skill)
  const returnTravel=distance(local-2.88,wallY(s,b.y)-intakeY[b.slot])/cruise+
   (local>zone?1.2:0)+cruise/(2*r.acceleration)
  const returningSoon=!on&&active(n+1,s,first)&&boundaries[n+1]-tick<Math.max(45,(returnTravel+r.alignment+.6)*10)
  const behind=score[s]<score[1-s]
  // All six robots decide against the same recent observation.
  if(r.learnedPolicy)learnedDecision(i,n,on)
  else if(!b.mode||b.lastPhase!==n||tick%10===0&&(r.policy||returningSoon||!b.crossing&&b.task!=='Relay')){
   const decision=r.policy?{mode:r.policy[(on?0:2)+Number(behind)],intent:'Custom playbook'}:chooseTeleop(i,on,returningSoon,behind,n)
   if(decision.mode!==b.mode){
    // Cycle/Rapid/Raid changes should not abandon a collection trip with one piece.
    if(['Defense','Hybrid','Relay'].includes(decision.mode)||['Defense','Hybrid','Relay'].includes(b.mode)){
     b.pick=-1;b.task=b.load?'Shoot':'Fetch'
    }
   }
   b.mode=decision.mode
   b.intent=decision.intent
   b.reason=decision.reason??decision.intent
   b.defenseTarget=decision.target
   b.lastPhase=n
  }
  const defend=!auto&&(b.mode==='Defense'||b.mode==='Hybrid'&&!on)
  if(defend){
   // Keep a useful mark, otherwise intercept a nearby opponent instead of chasing a station number.
   const candidates=bots.map((o,j)=>({o,j})).filter(({o})=>o.side!==s&&!o.docked&&!(n===7&&atTower(o)))
   const eligible=candidates.find(({j})=>j===b.defenseTarget)
   const fallback=candidates.sort((a,c)=>distance(b.x-a.o.x,b.y-a.o.y)-distance(b.x-c.o.x,b.y-c.o.y))[0]
   const chosen=eligible??fallback
   if(!chosen){patrol(i,false,'Guarding');return}
   const {j,o}=chosen,pin=ref.pins.get(i*6+j)
   if(pin?.count>=23){
    if(b.releaseTarget!==j){
     b.releaseTarget=j
     const goals=Array.from({length:8},(_,k)=>{
      const angle=k*Math.PI/4
      return {x:Math.max(b.r,Math.min(W-b.r,b.x+3.1*Math.cos(angle))),y:Math.max(b.r,Math.min(H-b.r,b.y+3.1*Math.sin(angle)))}
     })
     b.releaseGoal=goals.sort((a,c)=>distance(c.x-o.x,c.y-o.y)-distance(a.x-o.x,a.y-o.y))[0]
    }
    b.intent='Release defensive pressure'
    if(steer(i,b.releaseGoal.x,b.releaseGoal.y,.15,'Releasing'))act(b,'Guarding')
   }else{
    b.releaseTarget=-1
    b.mark=j
    if(steer(i,o.x+o.vx*.18,o.y+o.vy*.18,.05,'Defending'))act(b,'Pressing')
   }
   return
  }
  if(b.mode==='Relay'||(!r.learnedPolicy&&!on&&!returningSoon&&b.mode==='Raid'&&local>zone+1.2&&b.load&&(b.load>=r.capacity||b.task==='Relay'))){
   const goalY=b.task==='Relay'&&b.relayGoalY!==undefined?b.relayGoalY:wallY(s,b.y)<mid?2.3:5.77
   const tx=wallX(s,2.1),ty=wallY(s,goalY)
   if(b.load>=r.capacity||b.load&&b.task==='Relay'||b.load&&tick-b.lastPickup>20){
    if(b.task!=='Relay'){
     b.relayLeg=wallY(s,b.y)<mid?1:0
     b.relayGoalY=goalY
    }
    b.task='Relay';b.pick=-1
    b.aimHeading=Math.atan2(ty-b.y,tx-b.x)
    if(movingLimit&&turret){
     // Sweep within the neutral zone while unloading, then collect there again.
     // Alternate the destination so reaching an edge does not park the robot.
     const sweepX=Math.max(zone+1.65,Math.min(W-zone-1.65,local))
     let sweepY=b.relayLeg?H-2.1:2.1
     if(distance(local-sweepX,wallY(s,b.y)-sweepY)<.65){
      b.relayLeg=1-b.relayLeg;sweepY=b.relayLeg?H-2.1:2.1
     }
     steer(i,wallX(s,sweepX),wallY(s,sweepY),.08,'Feeding',movingLimit)
    }
    const defended=underPressure(i),settled=steady(i,turret&&movingLimit?movingLimit+1e-8:stopped)
    b.defended=defended
    if(turret&&defended)b.turretAngle+=turnError(b.aimHeading,b.turretAngle)
    const aim=b.turretAngle??b.angle
    if(!settled&&!(turret&&defended)||Math.abs(turnError(b.aimHeading,aim))>.25){
     act(b,'Aiming');return
    }
    act(b,'Feeding')
    const shots=k=>Math.floor(Math.max(0,k/10-r.alignment)*throughput+1e-8)
    const count=Math.min(b.load,shots(b.elapsed)-shots(b.elapsed-1))
    for(let k=0;k<count;k++){
     b.load--;b.transferred++;fuel.relay(b,i,tick,tx,ty)
    }
    return
   }
   b.task='Fetch';b.collectTo=r.capacity
   let f=fuel.all[b.pick]
   if(!f||f.cell<0||tick%4===i%4)f=findFuel(i,n)
   if(f&&!steer(i,f.x,f.y,.08,'Collecting'))return
   if(!f){patrol(i,false,'Searching');return}
   act(b,'Intaking')
   return
  }
  const shoot=r.learnedPolicy?b.learnedAction===1:on||b.mode==='Overrun'&&n>=3&&n<=6&&(tick-330)%250<25
  const limit=r.learnedPolicy?r.capacity:shoot?tripLoad(r,b.mode):r.capacity
  if(b.task==='Climb')b.task=b.load?'Shoot':'Fetch'
  if(!b.load)b.task='Fetch'
  if(!shoot&&!r.learnedPolicy){
   if(returningSoon||b.load>=r.capacity){
    b.collectTo=r.capacity
    b.intent=returningSoon?'Return for HUB opening':'Stage loaded robot for next shift'
    if(steer(i,wallX(s,2.88),wallY(s,intakeY[b.slot]),.24,'Staging'))act(b,'Staged')
    return
   }
   b.task='Fetch'
  }
  if(b.task==='Relay')b.task=b.load?'Shoot':'Fetch'
  const closing=on&&!active(n+1,s,first)
  const deliveryTime=returnTravel+r.alignment+b.load/throughput+.6
  if(!r.learnedPolicy&&b.load&&closing&&(boundaries[n+1]-tick)/10<=deliveryTime)b.intent='Return before HUB closes'
  if(!r.learnedPolicy&&b.task==='Fetch'&&shoot&&(b.load>=limit||b.load&&
   (tick-b.lastPickup>27||closing&&(boundaries[n+1]-tick)/10<=deliveryTime)))b.task='Shoot'
  const allowance=n>=3&&n<=6&&tick-boundaries[n]<25
  const window=on?n-1:r.learnedPolicy&&!allowance?-1:n-2
  const defended=shotAllowed&&underPressure(i)
  // A turret may unload while it collects, but only when these shots are meant to score.
  const sweeping=movingShot&&b.load>0&&(r.learnedPolicy?on:shoot)
  // A robot already firing when a defender arrives finishes unloading in place.
  const holding=sweeping&&defended&&b.action==='Scoring'
  if(b.task==='Fetch'&&!holding){
   b.collectTo=limit
   if(wallX(s,b.x)<1.65&&wallY(s,b.y)>6.5&&tick%3===0&&outpost[s]==='Feed on request')releaseFuel(s)
   let f=fuel.all[b.pick]
   if(!f||f.cell<0||tick%4===i%4||b.stuck>10)f=findFuel(i,n)
   if((!r.learnedPolicy||b.learnedRegion===0)&&r.source==='Home first'&&b.slot===2&&outpost[s]!=='Shoot at HUB'&&fuel.chutes[s].length&&b.collected<24&&(!f||wallX(s,f.x)>1.8)){
    const x=wallX(s,.8),y=wallY(s,7.28)
    if(sweeping)collectAndShoot(i,x,y,.3,movingLimit,!r.shotRange||distance(x-wallX(s,hub),y-mid)<r.shotRange-.1,window,['Outpost','Loading'])
    else if(steer(i,x,y,.3,'Outpost'))act(b,'Loading')
    return
   }
   if(!f){patrol(i,false,'Searching');return}
   if(sweeping){
    const spot=firingSpot(r,b,f)
    collectAndShoot(i,spot?.x??f.x,spot?.y??f.y,.08,movingLimit,Boolean(spot),window,['Collecting','Intaking'])
    return
   }
   if(!steer(i,f.x,f.y,.08,'Collecting'))return
   act(b,'Intaking')
   return
  }
  if(sweeping&&!defended){
   let f=fuel.all[b.pick]
   if(!f||f.cell<0||!firingSpot(r,b,f)||tick%4===i%4)f=sweepFuel(i)
   if(f){
    const spot=firingSpot(r,b,f)
    b.defended=false;b.collectTo=r.capacity
    collectAndShoot(i,spot.x,spot.y,.08,movingLimit,true,window,['Aiming','Aiming'])
    return
   }
  }
  b.pick=-1
  b.defended=defended
  if(!shotAllowed){
   const spot=shotPosition(r,b)
   steer(i,spot.x,spot.y,spot.reach,'Returning')
   if(r.shotRange)b.reason='Driving to a legal position within shooting range'
   return
  }
  // Hold here and shoot over any defender. Driving away would only delay the shots.
  const settled=steady(i,shoot&&movingShot?movingLimit+1e-8:stopped)
  if(!settled&&!(turret&&defended)){act(b,'Aiming');return}
  if(!turretReady(b,defended))return
  act(b,'Scoring')
  shootHub(i,window)
 }
 function finishClimb(i,auto){
  const b=bots[i],r=config[i]
  if(auto)b.autoTried=true
  else b.attempted=true
  if(b.climb()<r.dockChance){
   if(auto){b.autoUp=true;event(i,'AUTO L1 reached')}
   else{b.docked=true;b.level=r.level;event(i,'Level '+r.level+' reached')}
  }else event(i,'Climb missed')
 }
 // Fire the pieces due this tick from the time spent in the current shooting action.
 function shootHub(i,window){
  const b=bots[i],r=config[i],throughput=Math.min(r.throughput,shotLimit(r))
  const shots=k=>Math.floor(Math.max(0,k/10-r.alignment)*throughput+1e-8)
  const count=Math.min(b.load,shots(b.elapsed)-shots(b.elapsed-1))
  if(count)ref.launch(i)
  for(let k=0;k<count;k++){b.load--;fuel.launch(b,i,window,tick,b.aim()<shotAccuracy(i))}
 }
 function motion(n){
  contacts.fill(0);shared.fill(0)
  for(let i=0;i<6;i++){
   const b=bots[i],r=config[i],step=r.acceleration*.1
   b.oldX=b.x;b.oldY=b.y
   const dx=b.wantX-b.vx,dy=b.wantY-b.vy,k=Math.min(1,step/(distance(dx,dy)||1))
   b.vx+=dx*k;b.vy+=dy*k
   if(b.docked||b.autoUp)b.vx=b.vy=0
   b.x+=b.vx*.1;b.y+=b.vy*.1
   if(n===0&&!b.ordered&&wallX(b.side,b.x)>W/2-b.r){
    const limit=Math.max(W/2-b.r,wallX(b.side,b.oldX))
    b.x=wallX(b.side,Math.min(limit,wallX(b.side,b.x)))
   }
   constrain(b,b.r,true)
  }
  for(let pass=0;pass<64;pass++){
   let changed=false
   for(let i=1;i<6;i++)for(let j=0;j<i;j++){
    const a=bots[i],b=bots[j],dx=a.x-b.x,dy=a.y-b.y,d=distance(dx,dy)||.001
    if(d>a.r+b.r+.003)continue
    contacts[i]|=1<<j;contacts[j]|=1<<i
    const overlap=a.r+b.r-d
    if(overlap<=0)continue
    const lockA=a.xLock&&a.holdTick===tick,lockB=b.xLock&&b.holdTick===tick
    const share=a.docked||a.autoUp?0:b.docked||b.autoUp?1:lockA===lockB?.5:lockA?lockedShare:1-lockedShare
    const factor=(overlap+.00001)/d
    a.x+=dx*factor*share;a.y+=dy*factor*share
    b.x-=dx*factor*(1-share);b.y-=dy*factor*(1-share)
    constrain(a,a.r,true);constrain(b,b.r,true);changed=true
   }
   if(!changed)break
  }
  for(let i=0;i<6;i++){
   const b=bots[i]
   b.vx=(b.x-b.oldX)*10;b.vy=(b.y-b.oldY)*10;b.v=distance(b.vx,b.vy)
   b.stuck=b.v<.2&&(b.wantX||b.wantY)?b.stuck+1:0
   const productive=['Scoring','Feeding','Intaking','Loading','Pressing','Guarding','Climbing','Aiming','Aligning'].includes(b.action)
   if(b.v>.55&&!productive)b.time.Travel=(b.time.Travel||0)+.1
   else if(b.v<.2&&!productive)b.time.Idle=(b.time.Idle||0)+.1
   if(b.stuck>=10)b.time.Stuck=(b.time.Stuck||0)+.1
   const target=b.aimHeading??(b.action==='Scoring'?Math.atan2(mid-b.y,wallX(b.side,hub)-b.x):undefined)
   const travel=b.v>.1?Math.atan2(b.vy,b.vx):b.angle
   if(b.turretAngle!==undefined){
   b.angle=rotate(travel,b.angle,.68)
   b.turretAngle=rotate(target??b.angle,b.turretAngle,b.action==='Aiming'||b.action==='Scoring'?1:.9)
  }else b.angle=rotate(target??travel,b.angle,b.action==='Aiming'||b.action==='Scoring'?1:.68)
   fuel.push(b,shared,i,tick,config[i].intake)
  }
  ref.observe(n,contacts,shared)
 }
 function advance(){
  const n=period(tick)
  if(tick===230){
   for(const b of bots)if(b.autoUp){b.autoUp=false;b.task=b.load?'Shoot':'Fetch'}
  }
  if(n>=2&&n<=7&&(!observed||tick%10===0||period(tick-1)!==n))observed=observeTeleop(n)
  for(let j=0;j<6;j++)decide((tick+j)%6,n)
  if(n!==1&&n!==8)motion(n)
  else for(const b of bots)b.v=b.vx=b.vy=0
  runOutposts(n)
  fuel.advanceAir(tick+1,bots,credit,creditHuman);fuel.step();fuel.step()
  if(tick===199||tick===1659)bots.forEach((b,i)=>{
   const s=b.side,auto=tick===199
   if(auto?!b.autoUp||rows[s][7]>=rules.points.maxAuto:!b.docked)return
   const pts=auto?rules.points.autoLevel1:rules.points.teleop[b.level]
   if(auto){rows[s][7]++;b.auto+=pts}
   else rows[s][8+b.slot]=b.level
   b.points+=pts;score[s]+=pts;event(i,'TOWER +'+pts)
  })
  if(tick===229)first=rows[0][0]===rows[1][0]?tie:Number(rows[1][0]>rows[0][0])
  tick++
 }
 function finish(){
  const results=calculate(rows,p.game.event,tie)
  if(results.some((r,s)=>r.total!==score[s]))throw Error('Score reconciliation failed')
  return {events,bots,score,rows,results,first,humanPlayers:humans.map(({released,thrown,scored})=>({released,thrown,scored})),bonus:results.map(r=>r.bonus.some(Boolean)),remaining:fuel.all.filter(f=>f.cell>=0).length+fuel.chutes.flat().length+fuel.air.length}
 }
 return {score,bots,events,advance,finish,get tick(){return tick},capture:()=>capture(tick)}
}
export function simulateSeason(p,record=true,autoOnly=false,learning=null){
 const match=createMatch(p,{record,learning}),frames=[]
 if(record)frames.push(match.capture())
 while(match.tick<(autoOnly?boundaries[2]:boundaries.at(-1))){
  match.advance()
  if(record)frames.push(match.capture())
 }
 if(autoOnly)return {score:match.score,bots:match.bots,frames,events:match.events}
 return {frames,...match.finish()}
}
