import {simulateSeason} from './match2026.js'
import {newPolicy,reinforce,policyActions,upgradePolicy} from './policy.js'
import {shotLimit} from './season.js'

export function seededRandom(seed){return ()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)}
const clone=structuredClone
const rank=(a,b)=>b.wins-a.wins||b.ties-a.ties||b.margin-a.margin

export async function trainPolicies(project,{matches=256,validation=8,opponents:opponentPool,validationOpponents}={},progress=()=>{},cancelled=()=>false,play=simulateSeason){
 if(!Number.isInteger(matches)||matches<4||matches>20000||!Number.isInteger(validation)||validation<1||validation>100)throw Error('Invalid training match counts')
 const resume=Math.max(0,...project.robots.slice(0,3).map(r=>r.learnedPolicy?.episodes??0))
 const random=seededRandom(project.seed^resume^0x4c454152)
 const original=clone(project.robots.slice(0,3)),opponent=clone(project.robots.slice(3))
 const clean=team=>team.map(r=>{const bot=clone(r);delete bot.orders;return bot})
 const foes=(opponentPool?.length?opponentPool:[opponent]).map(clean)
 const holdouts=(validationOpponents?.length?validationOpponents:foes).map(clean)
 const learner=clean(original).map(r=>({...r,learnedPolicy:r.learnedPolicy?upgradePolicy(r.learnedPolicy):newPolicy(random)}))
 const archive=[clone(learner)],history=[],usage=Array(policyActions.length).fill(0),robotUsage=learner.map(()=>Array(policyActions.length).fill(0))
 let baseline=0,played=0
 const check=()=>{if(cancelled())throw Error('Training stopped.')}
 const pause=()=>new Promise(resolve=>setTimeout(resolve,0))
 for(let episode=0;episode<matches;episode++){
  check()
  const snapshot=episode%4===0?null:episode%4===1?archive[Math.floor(random()*archive.length)]:clone(learner)
  const selectedFoe=foes[Math.floor(random()*foes.length)]
  const rivals=snapshot?selectedFoe.map((r,i)=>({...r,learnedPolicy:clone(snapshot[i]?.learnedPolicy)})):selectedFoe
  const side=episode%2,team=clone(learner),traces=[[],[],[]]
  const model={...project,seed:(project.seed+resume+episode)%2147483648,robots:side?[...rivals,...team]:[...team,...rivals],
   outpost:side?[project.outpost?.[1]??'Feed on request',project.outpost?.[0]??'Feed on request']:project.outpost}
  const result=play(model,false,false,{random,onDecision:(i,step)=>{
   if(Number(i>=3)===side){traces[i%3].push(step);usage[step.action]++;robotUsage[i%3][step.action]++}
  }})
  const margin=result.score[side]-result.score[1-side],win=Math.sign(margin)
  const roleFor=action=>action===1?1:action===2||action===3?2:action===4?3:0
  const roleMass=traces.map(trace=>{
   const counts=Array(4).fill(0)
   for(const step of trace)counts[roleFor(step.action)]++
   const total=counts.reduce((sum,count)=>sum+count,0)||1
   return counts.map(count=>count/total)
  })
  const allianceCounts=Array(4).fill(0)
  roleMass.forEach(dist=>dist.forEach((share,role)=>allianceCounts[role]+=share))
  const coverage=allianceCounts.filter(count=>count>=.24).length/4
  let overlap=0,pairs=0
  for(let a=0;a<roleMass.length;a++)for(let b=a+1;b<roleMass.length;b++){
   overlap+=roleMass[a].reduce((sum,share,role)=>sum+Math.min(share,roleMass[b][role]),0);pairs++
  }
  overlap/=Math.max(1,pairs)
  const capabilities=learner.map(robot=>[
   .4*Math.min(1,robot.capacity/30)+.3*Math.min(1,robot.speed/4)+.3*Math.min(1,.5/Math.max(.05,robot.intake)),
   .5*Math.min(1,Math.min(robot.throughput,shotLimit(robot))/12)+.5*robot.accuracy,
   .65*Math.min(1,robot.speed/4)+.35*Math.min(1,robot.acceleration/6),
   .5*Math.min(1,robot.speed/4)+.3*Math.min(1,robot.capacity/30)+.2*Math.min(1,.5/Math.max(.05,robot.intake))
  ])
  const assignments=roleMass.reduce((sum,dist,i)=>sum+dist.reduce((value,share,role)=>value+share*capabilities[i][role],0),0)/roleMass.length
  const coordination=.08*coverage+.05*(1-overlap)+.05*(assignments-.5)
  const teamReward=.7*Math.tanh(margin/80)+.3*win+coordination
  const robots=result.bots?.filter(bot=>bot.side===side)??learner.map(()=>({points:0,fouls:0}))
  let rewardTotal=0
  learner.forEach((r,i)=>{
   const bot=robots[i],time=bot.time??{}
   const productive=['Scoring','Feeding','Intaking','Loading','Pressing','Guarding','Climbing','Aiming','Aligning'].reduce((sum,key)=>sum+(time[key]||0),0)
   const travel=time.Travel||0,idle=(time.Idle||0)+(time.Waiting||0)+(time.Repair||0),stuck=time.Stuck||0
   const total=Math.max(1,productive+travel+idle+stuck)
   const reward=Math.max(-1,Math.min(1,teamReward+.12*Math.tanh(bot.points/45)-.08*Math.min(1,bot.fouls)-.025*travel/total-.08*idle/total-.12*stuck/total))
   rewardTotal+=reward
   reinforce(r.learnedPolicy,traces[i],reward,baseline)
  })
  baseline=.92*baseline+.08*rewardTotal/learner.length;played++
  if((episode+1)%Math.max(1,Math.floor(matches/4))===0){
   archive.push(clone(learner));if(archive.length>5)archive.splice(1,1)
   history.push({matches:episode+1,rewardAverage:baseline,scoreMargin:margin,won:margin>0})
  }
  progress({stage:'Self-play training',completed:played,training:episode+1,total:matches+72*validation,usage:[...usage]})
  await pause()
 }
 // Selection and reporting use separate seeds. Freeze opponents and policies first.
 const validationRivals=holdouts.flatMap(foe=>[foe,foe.map((r,i)=>({...r,learnedPolicy:clone(learner[i]?.learnedPolicy)}))])
 async function evaluate(team,offset){
  const stats={wins:0,ties:0,margin:0,n:0}
  for(let trial=0;trial<validation;trial++)for(const foe of validationRivals)for(let side=0;side<2;side++){
   check()
   const {score}=play({...project,seed:(project.seed+offset+trial)%2147483648,
    robots:side?[...foe,...team]:[...team,...foe],
    outpost:side?[project.outpost?.[1]??'Feed on request',project.outpost?.[0]??'Feed on request']:project.outpost},false)
   const margin=score[side]-score[1-side]
   stats.wins+=Number(margin>0);stats.ties+=Number(margin===0);stats.margin+=margin;stats.n++;played++
   progress({stage:offset===1000000?'Selecting checkpoint':'Testing on fresh seeds',completed:played,training:matches,usage:[...usage]})
   await pause()
  }
  return stats
 }
 const candidates=archive.slice(1)
 if(!candidates.length)candidates.push(clone(learner))
 const selection=[]
 for(const team of candidates)selection.push({team,...await evaluate(team,1000000)})
 selection.sort(rank)
 const best=selection[0].team
 const before=await evaluate(clean(original),2000000),after=await evaluate(best,2000000)
 return {team:best,before,after,trainingMatches:matches,matches:played,history,actions:policyActions.map((name,i)=>({name,count:usage[i]})),
  robotActions:robotUsage.map(counts=>policyActions.map((name,i)=>({name,count:counts[i]}))),
  improved:rank(after,before)<0,algorithm:'League self-play with score-shaped rewards, alliance role coverage and hardware fit, learned FUEL regions and target selection, and held-out validation',version:3}
}
