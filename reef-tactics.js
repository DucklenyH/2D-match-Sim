import {reefChoice,reefActions,reefPlayActions,reefPlayFeatures} from './reef-policy.js'
import {reefField as f,barge,localToWorld,reefTarget,stationPoint,blockedByAlgae,inReefZone} from './reef-field.js'

const clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),distance=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
const play=Object.fromEntries(reefPlayActions.map((name,i)=>[name,i]))
// Built-in controller settings: ALGAE first, Defense, Raid. Stored in robot.reefTuning.
export const reefTuningNames=['Algae','Defense','Raid']
export const defaultReefTuning=[.5,.3,.3]
export const usesPlaybook=r=>r.learnedReefPolicy?.version===2||!r.learnedReefPolicy&&(!!r.reefTuning||!!r.coralIntake)
const jobs=new Set(['defend','block'])

// Task selection only. reefscape.js owns motion, rules and scoring; everything here reads
// the shared match state and returns the next command for one robot.
export function createTactics({robots,bots,state,pieces,supply}){
 const sideOf=i=>+(i>=3)
 const world=(c,r,i,s)=>localToWorld(reefTarget(c,r,i%3),s)
 function available(s,c,r){
  const {level,branch}=c
  if(level>r.maxLevel)return false
  if(level===1)return true
  const face=Math.floor(branch/2)
  return !state.nodes[s][level-1][branch]&&!(state.reefAlgae[s][face]&&blockedByAlgae(level,face))
 }
 const pace=r=>r.speed*r.skill*.72
 // Straight-line distance plus a detour when the REEF is in the way, and one speed ramp.
 function travel(b,target,r){
  let d=distance(b,target)
  for(const x of [f.reefX,f.width-f.reefX]){
   const dx=target.x-b.x,dy=target.y-b.y,l=dx*dx+dy*dy||1,u=clamp(((x-b.x)*dx+(f.reefY-b.y)*dy)/l,0,1)
   const near=Math.hypot(b.x+u*dx-x,b.y+u*dy-f.reefY)
   if(near<1.2&&u>.05&&u<.95)d+=(1.2-near)*1.1
  }
  return d/pace(r)+r.speed*r.skill/r.acceleration*.35
 }
 // Time needed to be hanging (or parked) from here.
 function climbLead(i){
  const r=robots[i],b=bots[i],target=world({action:'climb'},r,i,sideOf(i))
  return travel(b,target,r)+(r.cage==='None'?.3:r.alignment+r.dockTime)+.9
 }

 // The best concrete command for each action, or null when it is not possible right now.
 function options(i,t){
  const b=bots[i],r=robots[i],s=b.side,remaining=153-t,choices=Array(reefPlayActions.length).fill(null)
  const mates=[0,1,2].map(k=>s*3+k).filter(j=>j!==i),rivals=[0,1,2].map(k=>(1-s)*3+k)
  const set=(name,task,cost)=>{if(task&&Number.isFinite(cost))choices[play[name]]={...task,cost}}
  // G421 allows one robot past midfield at a time.
  const away=mates.some(j=>bots[j].task?.raid||jobs.has(bots[j].task?.action)||localToWorld(bots[j],s).x>9)
  const claimed=test=>mates.some(j=>bots[j].task&&test(bots[j].task))
  // A partner heading for the same spot costs a queue.
  const crowd=target=>mates.reduce((n,j)=>n+(bots[j].target&&!bots[j].docked&&distance(bots[j].target,target)<r.size?1.2:0),0)
  const best=(name,list)=>{let task=null,cost=Infinity;for(const [c,n] of list)if(n<cost){cost=n;task=c}set(name,task,cost)}

  if(b.coral){
   // The same physical branch can be considered at several scoring levels.
   const costs=[],groups=[[4],[3,2],[1]]
   groups.forEach((levels,k)=>{
    let task=null,rate=0
    for(let branch=0;branch<12;branch++){
     const open=levels.filter(level=>available(s,{level,branch},r)&&(level===1||!claimed(c=>c.action==='score'&&c.level===level&&c.branch===branch)))
     if(!open.length)continue
     if(costs[branch]===undefined){
      const target=world({action:'score',branch},r,i,s)
      costs[branch]=travel(b,target,r)+crowd(target)+r.alignment+1/r.throughput
     }
     const cost=costs[branch]
     const level=open[0],value=[2,3,4,5][level-1]/(cost+2)
     if(value>rate){rate=value;task={action:'score',level,branch,cost}}
    }
    if(task)choices[play['Score L4']+k]=task
   })
  }else{
   if(supply[s]&&r.coralIntake!=='Floor')best('Station CORAL',[0,1].flatMap(station=>[0,1,2].filter(lane=>!claimed(c=>c.action==='station'&&c.station===station&&(c.lane===lane||!c.lane||!lane))).map(lane=>{
    const target=localToWorld(stationPoint(station,lane),s)
    const blocked=rivals.some(j=>distance(bots[j],target)<1.1)?3:0
    return [{action:'station',station,lane},travel(b,target,r)+blocked+r.alignment+r.intake]
   })))
   if(r.coralIntake!=='Station')best('Floor CORAL',pieces.filter(p=>p.type==='Coral'&&(s?p.x>barge.x:p.x<barge.x)&&!claimed(c=>c.piece===p)).map(piece=>[{action:'floor',piece},travel(b,piece,r)+r.intake]))
  }
  if(!b.algae){
   const cost=target=>travel(b,target,r)+crowd(target)+r.alignment+r.algaeTime
   best('Clear own ALGAE',state.reefAlgae[s].flatMap((has,face)=>!has||claimed(c=>c.action==='algae'&&!c.raid&&c.face===face)?[]:[[{action:'algae',face},cost(world({action:'algae',face},r,i,s))]]))
   const loose=pieces.filter(p=>p.type==='Algae'&&!claimed(c=>c.piece===p))
   best('Loose ALGAE',loose.filter(p=>localToWorld(p,s).x<9.36).map(piece=>[{action:'floor',piece},travel(b,piece,r)+r.intake]))
   // Leave faces that a rival is using (G427).
   if(!(t<b.raidAfter)&&!away)best('Raid ALGAE',[
    ...state.reefAlgae[1-s].flatMap((has,face)=>{
     if(!has)return []
     const target=world({action:'algae',face},r,i,1-s)
     return rivals.some(j=>distance(bots[j],target)<1.5||bots[j].target&&distance(bots[j].target,target)<1)?[]:[[{action:'algae',face,raid:true},cost(target)+.6]]
    }),
    ...loose.filter(p=>localToWorld(p,s).x>=9.36).map(piece=>[{action:'floor',piece,raid:true},travel(b,piece,r)+r.intake+.6])
   ])
  }else{
   const local=localToWorld(b,s),far=local.x>barge.x
   let y=clamp(local.y,.8,3.4)
   for(const j of mates)if(bots[j].task?.action==='net'&&Math.abs(bots[j].task.y-y)<r.size+.05)y=bots[j].task.y+(bots[j].task.y<2.1?1:-1)*(r.size+.1)
   const net={action:'net',y,far}
   set('NET',net,travel(b,world(net,r,i,s),r)+r.alignment+1/r.throughput)
   set('PROCESSOR',{action:'processor'},travel(b,world({action:'processor'},r,i,s),r)+r.alignment+1/r.throughput)
  }
  if(!b.coral&&!b.algae&&remaining>4&&!away){
   best('Defend scorer',rivals.filter(j=>!bots[j].docked).map(j=>[{action:'defend',opponent:j},travel(b,bots[j],r)-1.5*bots[j].coral-bots[j].algae]))
   best('Block station',[0,1].map(station=>{
    const spot=localToWorld(stationPoint(station),1-s)
    const waiting=rivals.filter(j=>bots[j].task?.action==='station'&&bots[j].task.station===station).length
    return [{action:'block',station,waiting},travel(b,spot,r)-waiting]
   }))
  }
  if(remaining<45)set('Climb',{action:'climb'},climbLead(i))
  return choices
 }

 const open=(s,levels,r)=>{let n=0;for(const level of levels)if(level<=r.maxLevel)for(let branch=0;branch<12;branch++)n+=available(s,{level,branch},r);return n}
 function features(i,t){
  const b=bots[i],r=robots[i],s=b.side,remaining=153-t,slack=remaining-climbLead(i)
  const mates=[0,1,2].map(k=>s*3+k).filter(j=>j!==i),rivals=[0,1,2].map(k=>(1-s)*3+k)
  const count=(ids,test)=>ids.reduce((n,j)=>n+Number(!!test(bots[j])),0)
  const mid=barge.x,own=p=>s?p.x>mid:p.x<mid
  let loose=0,far=0,coral=0
  for(const p of pieces)if(p.type==='Algae'){if(own(p))loose++;else far++}else if(own(p))coral++
  return [1,remaining/135,clamp(1-remaining/40,0,1),clamp(1-slack/8,0,1),Number(slack<1),b.coral,b.algae,
   open(s,[4],r)/12,open(s,[2,3],r)/24,state.reefAlgae[s].filter(Boolean).length/6,Math.min(1,loose/4),
   Math.min(1,(state.reefAlgae[1-s].filter(Boolean).length+far)/8),Math.min(1,coral/4),Math.min(1,supply[s]/30),
   Math.tanh((state.score[s]-state.score[1-s])/30),count(mates,o=>['score','station'].includes(o.task?.action)||o.task?.piece?.type==='Coral')/2,
   count(mates,o=>o.algae||o.task?.action==='algae'||o.task?.piece?.type==='Algae')/2,count(mates,o=>o.task?.raid||jobs.has(o.task?.action)),
   count(rivals,o=>o.coral&&!inReefZone(localToWorld(o,1-s),r.size))/3,0,localToWorld(b,s).x/f.width]
 }
 const near=choices=>choices.map(c=>c?1/(1+Math.max(0,c.cost)/2.5):0)

 // Built-in play: points per second for each option, shifted by role and three settings.
 function adaptive(i,t,choices){
  const b=bots[i],r=robots[i],s=b.side,[algae,defense,raid]=r.reefTuning??defaultReefTuning,slack=153-t-climbLead(i)
  const mates=[0,1,2].map(k=>s*3+k).filter(j=>j!==i),scores=Array(choices.length).fill(-Infinity)
  const rate=(name,value,after=0)=>{const k=play[name],c=choices[k];if(c&&c.cost+after<Math.max(slack,.01))scores[k]=value/(Math.max(.3,c.cost)+after)}
  const high=open(s,[4],r),mid=open(s,[2,3],r),next=high?5:mid?3.6:2
  const coralBias=r.role==='Coral specialist'?1.3:r.role==='Algae specialist'?.6:r.role==='Defense'?.8:1
  const algaeBias=(r.role==='Algae specialist'?1.7:r.role==='Coral specialist'?.7:1)*(.4+1.2*algae)*
   .75**mates.filter(j=>bots[j].algae||bots[j].task?.action==='algae').length
  const deliver=r.alignment+1/r.throughput,netPoints=4*r.netAccuracy
  rate('Score L4',5*r.accuracy,1);rate('Score L2 / L3',3.6*r.accuracy,1);rate('Score L1',2*r.accuracy,1)
  rate('Station CORAL',next*r.accuracy*coralBias,1.2+deliver)
  rate('Floor CORAL',next*r.accuracy*coralBias,1.2+deliver)
  // Own REEF ALGAE also unlocks branches, which matters once L4 is full.
  rate('Clear own ALGAE',(netPoints+(high>3?.6:2.2))*algaeBias*(b.coral?.55:1),1.3+deliver)
  rate('Loose ALGAE',netPoints*algaeBias*(b.coral?.55:1),1+deliver)
  // Taking rival ALGAE gains the NET shot and denies theirs.
  rate('Raid ALGAE',netPoints*2*raid*1.5*(b.coral?.4:1),1+deliver)
  rate('NET',netPoints*1.6,0)
  rate('PROCESSOR',(6*r.accuracy-4*(robots[(1-s)*3].humanPlan==='Hold'?0:robots[(1-s)*3].humanAccuracy))*1.1,0)
  const guard=(r.role==='Defense'?.35+1.1*defense:.85*defense)*(high>6?.7:1)
  const k=play['Defend scorer'],m=play['Block station']
  if(slack>5){if(choices[k])scores[k]=guard;if(choices[m])scores[m]=guard*(choices[m].waiting?1.1:.5)}
  // Climb once nothing else fits. Everything above is already limited to the time left.
  if(choices[play.Climb])scores[play.Climb]=slack<1?100:.02
  let action=-1,max=-Infinity
  scores.forEach((n,k)=>{if(choices[k]&&n>max){max=n;action=k}})
  return action
 }

 function playbook(i,t,learning){
  const b=bots[i],r=robots[i],choices=options(i,t)
  let decision
  if(r.learnedReefPolicy?.version===2){
   decision=reefChoice(r.learnedReefPolicy,features(i,t),choices.map(Boolean),learning?.side===b.side?learning.random:null,near(choices),learning?.actionOnly)
  }else{
   const action=adaptive(i,t,choices)
   decision=action<0?null:{action}
  }
  if(!decision)return {action:'hold'}
  learning?.onDecision?.(i,decision)
  b.policyDecision=reefPlayActions[decision.action]
  return choices[decision.action]
 }

 // The original six-action controller, used by robots saved before the playbook existed.
 function original(i,t,learning){
  const b=bots[i],r={...robots[i]},s=b.side,local=localToWorld(b,s),reserved=c=>bots.some((o,j)=>j!==i&&o.side===s&&o.task?.action===c.action&&(c.action==='score'?o.task.branch===c.branch&&o.task.level===c.level:c.action==='algae'?o.task.face===c.face:false))
  const onSide=p=>s?p.x>barge.x:p.x<barge.x
  if(r.learnedReefPolicy){
   const partners=bots.filter((o,j)=>o.side===s&&j!==i),ownFloor=pieces.filter(onSide),algaeAvailable=state.reefAlgae[s].filter(Boolean).length,remaining=153-t
   const seen=[1,t/153,Math.tanh((state.score[s]-state.score[1-s])/40),algaeAvailable/6,state.nodes[s].slice(1).flat().filter(n=>!n).length/36,b.coral,b.algae,Math.max(0,1-remaining/40),partners.filter(o=>o.task?.action==='algae').length/2,partners.filter(o=>o.task?.action==='score').length/2,local.x/barge.x]
   const mask=[!b.algae&&(!!b.coral||supply[s]>0||ownFloor.some(p=>p.type==='Coral')),!b.coral&&!b.algae&&(algaeAvailable>0||ownFloor.some(p=>p.type==='Algae')),!!b.algae,!!b.algae,!b.coral&&!b.algae&&!partners.some(o=>o.task?.action==='defend'),remaining<40]
   const decision=reefChoice(r.learnedReefPolicy,seen,mask,learning?.side===s?learning.random:null,undefined,learning?.actionOnly)
   if(decision){learning?.onDecision?.(i,decision);b.policyDecision=reefActions[decision.action];if(decision.action===5)return {action:'climb'};r.cage='None';r.role=decision.action===0?'Coral specialist':decision.action===4?'Defense':'Algae specialist';if(decision.action===2||decision.action===3)r.algaeGoal=decision.action===2?'Processor':'Net'}
  }
  const distanceCost=c=>distance(b,world(c,r,i,s))
  if(r.cage!=='None'&&153-t<=r.returnAt)return {action:'climb'}
  if(b.algae)return {action:r.algaeGoal==='Net'?'net':'processor'}
  if(b.coral){const list=[];for(let level=1;level<=r.maxLevel;level++)for(let branch=0;branch<12;branch++){const c={action:'score',level,branch};if(available(s,c,r)&&!reserved(c))list.push({...c,utility:([2,3,4,5][level-1]+(r.coralLevel==='L'+level?1.4:0))/(1/r.throughput+r.alignment+distanceCost(c)/(r.speed*r.skill))})}list.sort((a,b)=>b.utility-a.utility);if(list.length)return list[0]}
  if(r.role==='Defense'&&!b.coral&&t<130&&!bots.some((o,j)=>j!==i&&o.side===s&&o.task?.action==='defend')){const opponents=bots.map((o,j)=>({o,j})).filter(({o})=>o.side!==s&&!o.docked&&distance(o,localToWorld({x:4.49,y:4.025},1-s))>2);if(opponents.length)return {action:'defend',opponent:opponents.sort((a,c)=>c.o.coral-a.o.coral)[0].j}}
  if(r.role!=='Coral specialist'){
   const algae=state.reefAlgae[s].map((has,face)=>({has,action:'algae',face})).filter(c=>c.has&&!reserved(c)).sort((a,c)=>distanceCost(a)-distanceCost(c))
   if(algae.length&&(r.role==='Algae specialist'||r.role==='Balanced'&&state.reefAlgae[s].filter(Boolean).length>2))return algae[0]
   const floor=pieces.filter(p=>p.type==='Algae'&&onSide(p)).sort((a,c)=>distance(b,a)-distance(b,c));if(floor.length&&r.role==='Algae specialist')return {action:'floor',piece:floor[0]}
  }
  const floor=pieces.filter(p=>p.type==='Coral'&&onSide(p)).sort((a,c)=>distance(b,a)-distance(b,c))
  if(floor.length&&distance(b,floor[0])<2.5)return {action:'floor',piece:floor[0]}
  if(supply[s]){
   // Two robots fit at a STATION. A third uses the other one instead of wedging in.
   const preferred=r.stationPreference==='Upper'?0:r.stationPreference==='Lower'?1:local.y<f.height/2?0:1
   for(const station of [preferred,1-preferred]){
    const used=bots.filter((o,j)=>j!==i&&o.side===s&&o.task?.action==='station'&&o.task.station===station).map(o=>o.task.lane??0)
    if(!used.length)return {action:'station',station,lane:local.x>2?1:2}
    if(used.length===1&&used[0])return {action:'station',station,lane:3-used[0]}
   }
   return {action:'station',station:preferred,lane:1}
  }
  return floor.length?{action:'floor',piece:floor[0]}:{action:'climb'}
 }

 // Where a defender should stand: between a rival and its goal, outside protected zones.
 function guardPoint(i){
  const c=bots[i].task,r=robots[i],s=sideOf(i)
  if(c.action==='block'){const q=stationPoint(c.station);return localToWorld({x:q.x+.25,y:q.y+(c.station?-.35:.35)},1-s)}
  const o=bots[c.opponent],q=localToWorld(o,1-s),size=robots[c.opponent].size
  const reef={x:f.reefX,y:f.reefY},goal=o.coral||o.algae?reef:{x:1.2,y:q.y<f.reefY?1.2:f.height-1.2}
  let target
  if(inReefZone(q,size+1.2)){
   // Wait on the rival's way out rather than touching it inside the REEF ZONE.
   target={x:2.2,y:q.y<f.reefY?1.9:f.height-1.9}
  }else{
   const d=distance(q,goal)||1,gap=(size+r.size)/2+.05
   target={x:q.x+(goal.x-q.x)/d*gap,y:q.y+(goal.y-q.y)/d*gap}
   if(inReefZone(target,r.size))target={x:q.x,y:q.y}
  }
  return localToWorld({x:clamp(target.x,.9,f.width-.9),y:clamp(target.y,.7,f.height-.7)},1-s)
 }
 return {
  available,climbLead,guardPoint,
  // `probe` lets tests inspect the options and features behind a decision.
  probe:(i,t)=>({choices:options(i,t),features:features(i,t),names:reefPlayFeatures}),
  choose:(i,t,learning)=>usesPlaybook(robots[i])?playbook(i,t,learning):original(i,t,learning)
 }
}
