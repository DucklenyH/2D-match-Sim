import {seededRandom} from './learn.js'
import {trainingGame} from './training-games.js'
import {createPlans,currentPlan,otherPlan,planMatches,planTrialSeed,recordPlanTrial,startPlanTest} from './alliance-plans.js'

// Finish legacy generations on their original schedule before switching formats.
const trialCount=state=>state.generationStart===undefined?3:state.trials??6
// Checkpoints from before other games were supported are REBUILT runs.
const gameOf=state=>trainingGame(state.version)
const soloMatches=state=>state.entries.length*2*trialCount(state)
const groupMatches=state=>state.groups?state.groups.perGeneration*2*state.trials+state.groups.extra:0
export const matchesPerGeneration=state=>soloMatches(state)+groupMatches(state)+planMatches(state.plans)
export const generationProgress=state=>state.matches-(state.generationStart??state.generation*matchesPerGeneration(state))

export function strategyRobot(entry,strategy=entry,game=trainingGame()){
 const robot={...entry.robot}
 if(!strategy.tuning)return {...robot,[game.policyKey]:strategy.policy}
 delete robot.policy
 delete robot[game.tuningKey]
 if(Array.isArray(strategy.tuning))robot[game.tuningKey]=strategy.tuning
 return robot
}

// Runs without alliance plans leave every robot untouched.
function withPlan(state,robot,game,plan=state.plans&&currentPlan(state.plans)){
 return plan?{...robot,[game.alliancePlans.key]:plan}:robot
}

// Everyone as they would play now, including the alliance plan.
export function rosterRobots(state,game=gameOf(state)){
 return state.entries.map(entry=>withPlan(state,strategyRobot(entry,entry,game),game))
}

export function createEvolution(robots,game=trainingGame()){
 if(!robots.length)throw Error('Evolution needs at least one robot')
 const random=seededRandom(2026)
 const entries=robots.map(source=>{
  const robot=structuredClone(source)
  const learned=robot[game.policyKey]
  if(learned!==undefined&&!game.validPolicy(learned))throw Error('Invalid learned policy')
  const policy=learned?game.upgradePolicy(learned):game.initialPolicy(random)
  delete robot[game.policyKey]
  delete robot.orders
  if(game.alliancePlans)delete robot[game.alliancePlans.key]
  return {robot,policy,wins:0,tuning:learned?undefined:source[game.tuningKey]??'default'}
 })
 const state={version:game.version,trials:game.trials,...(game.confidence?{confidence:game.confidence}:{}),matches:0,generation:0,generationStart:0,entries,last:null,challenge:null}
 if(game.groups&&entries.length>=6)state.groups={...game.groups,extra:0,recent:[],
  stats:{tested:0,screened:0,accepted:0,byKind:{},bySize:{},matches:0}}
 // Groups in earlier checkpoints ignored the draft rule. They keep their original lineups.
 if(state.groups&&game.allianceAllowed)state.groups.drafted=true
 if(game.alliancePlans)state.plans=createPlans(game,robots)
 return state
}

// Redraw until both alliances could have come out of a playoff draft. Games without
// an `allianceAllowed` rule keep their first draw, so older runs replay unchanged.
function drafted(draw,robots,game){
 let ids=draw()
 if(!game.allianceAllowed)return ids
 const fits=()=>[0,3].every(start=>{
  const team=ids.slice(start,start+3)
  return !team.length||game.allianceAllowed(team.map(id=>robots[id]))
 })
 for(let attempt=0;attempt<1000;attempt++){
  if(fits())return ids
  ids=draw()
 }
 throw Error('This roster cannot form alliances that satisfy allianceAllowed')
}

// Archive the complete lineup. Mixing the best individual results can lose
// complementary roles that made those robots effective together.
export function enableHall(state,founders=rosterRobots(state),source=null){
 const first={generation:0,robots:structuredClone(founders)}
 const {hallRounds:rounds=12,hallWinRate:winRate=.625}=gameOf(state)
 state.hall={members:[first],source,rounds,winRate,checks:0,matches:0,promotions:[],last:null}
}

export async function challengeHall(state,play){
 const {hall,generation}=state
 if(!hall||generation%10!==0||generation===0||hall.last?.generation===generation)return
 const incumbent=hall.members.at(-1)
 const robots=rosterRobots(state)
 const random=seededRandom(generation^0x74ab1629)
 const order=robots.map((_,i)=>i)
 for(let i=order.length-1;i>0;i--){
  const j=Math.floor(random()*(i+1))
  ;[order[i],order[j]]=[order[j],order[i]]
 }
 // Matched hardware, both colors, fresh seeds. Ensure every design plays.
 const jobs=[]
 const rounds=Math.max(hall.rounds??12,Math.ceil(robots.length/3))
 for(let round=0;round<rounds;round++){
  // The first robot rotates, so every design plays even when a draft rule redraws its partners.
  let first=true
  const ids=drafted(()=>{
   if(first){first=false;return [0,1,2].map(i=>order[(round*3+i)%order.length])}
   const lead=order[round%order.length],rest=order.filter(id=>id!==lead)
   return [lead,...[0,1].map(()=>rest.splice(Math.floor(random()*rest.length),1)[0])]
  },robots,gameOf(state))
  const team=ids.map(id=>robots[id])
  const rival=ids.map(id=>incumbent.robots[id])
  const seed=Math.floor(random()*2147483648)
  jobs.push(play({robots:[...team,...rival],seed,slot:0}),play({robots:[...rival,...team],seed,slot:3}))
 }
 const outcomes=await Promise.all(jobs)
 let wins=0,losses=0,total=0
 outcomes.forEach(({red,blue},i)=>{
  const margin=i%2?blue-red:red-blue
  wins+=Number(margin>0)
  losses+=Number(margin<0)
  total+=margin
 })
 const promoted=wins>=Math.ceil(jobs.length*(hall.winRate??.625))&&total>0
 hall.checks++
 hall.matches+=jobs.length
 hall.last={generation,opponent:incumbent.generation,wins,losses,games:jobs.length,margin:total/jobs.length,promoted}
 if(promoted){
  hall.members.push({generation,robots:structuredClone(robots)})
  hall.promotions.push(generation)
  // Replays retain every inducted roster. Keep the founder and five recent
  // champions in memory for opponent sampling.
  if(hall.members.length>6)hall.members.splice(1,1)
 }
}

function offspring(parent,donor,random,game){
 const {actions,mutation=1,savedFeatureCount}=game
 // A run saved with an earlier, shorter feature row keeps evolving in that layout.
 const saved=[parent,donor].every(policy=>policy.weights.length===actions.length*savedFeatureCount)
 const featureCount=saved?savedFeatureCount:game.featureCount
 const length=actions.length*featureCount
 if(parent.weights.length!==length)parent=game.upgradePolicy(parent)
 if(donor.weights.length!==length)donor=game.upgradePolicy(donor)
 // Cross over one complete action's feature weights, then perturb sparse coefficients.
 const start=random()<.35?Math.floor(random()*actions.length)*featureCount:-featureCount
 const scale=(random()<.2 ? .25 : .045)*mutation
 const weights=parent.weights.map((weight,i)=>{
  if(i>=start&&i<start+featureCount)weight=donor.weights[i]
  if(random()<.08)weight+=(random()+random()-1)*scale
  return Math.max(-20,Math.min(20,weight))
 })
 return {...parent,weights}
}

function propose(entry,donor,random,generation,game,imitate){
 // Regularly challenge learned policies with the simulator's adaptive controller.
 if(!entry.tuning&&(!(entry.result?.trials>=6)||generation%4===0))return {tuning:'default'}
 if(!entry.tuning||generation%3===1){
  const parent=entry.tuning&&imitate?imitate(entry.robot,entry.tuning,random):
   entry.tuning&&random()<.5?game.initialPolicy(random,entry.policy.version):entry.policy
  return {policy:offspring(parent,donor.policy,random,game)}
 }
 // Evolve each built-in controller setting independently.
 const tuning=Array.isArray(entry.tuning)?entry.tuning.slice():[...game.defaultTuning]
 const gene=Math.floor(random()*3)
 if(Array.isArray(donor.tuning)&&random()<.3)tuning[gene]=donor.tuning[gene]
 tuning[gene]=Math.max(0,Math.min(1,tuning[gene]+(random()-.5)*.8))
 if(gene===0&&tuning[0]===0)tuning[0]=random()*.4
 return {tuning}
}

// Draw without replacement until the pool is exhausted, including for small rosters.
function drawLineup(available,random,slot,index){
 const pool=[],ids=[]
 for(let i=0;i<6;i++){
  if(i===slot){ids.push(index);continue}
  if(!pool.length)pool.push(...available)
  ids.push(pool.splice(Math.floor(random()*pool.length),1)[0])
 }
 return ids
}

function startPair(state,index,trial){
 const {entries,matches,generation}=state,game=gameOf(state)
 const random=seededRandom(Math.imul(matches/2+1,0x9e3779b9))
 const others=entries.map((_,i)=>i).filter(i=>i!==index)
 if(!others.length)others.push(index)
 const donor=others[Math.floor(random()*others.length)]
 const recall=state.hall&&(generation+index)%7===0
 const champion=recall?state.hall.members.at(-1).robots[index]:null
 const challenge=state.challenge??{
  candidate:trialCount(state)===3?offspring(entries[index].policy,entries[donor].policy,random,game):
   champion?.[game.policyKey]?{policy:structuredClone(champion[game.policyKey])}:
   champion?{tuning:champion[game.tuningKey]??'default'}:
   propose(entries[index],entries[donor],random,generation,game,state.groups&&game.imitate),
  points:0,margin:0,improved:0,baselineActions:game.actions.map(()=>0),candidateActions:game.actions.map(()=>0)
 }
 const side=(generation+index+trial)%2
 const slot=side*3+(index+trial)%3
 const lineup=drafted(()=>drawLineup(others,random,slot,index),entries.map(entry=>entry.robot),game)
 return {...challenge,slot,lineup,seed:Math.floor(random()*2147483648)}
}

function teammateOrOpponent(state,id,i,slot,seed,trial,game){
 const entry=state.entries[id]
 // Longer schedules repeat the same six-trial mix of opponents.
 const phase=trial%6
 if(Math.floor(i/3)!==Math.floor(slot/3)){
  if(state.hall&&phase>=3){
   const members=state.hall.members
   const opponent=phase===3?members[0]:phase===4?members.at(-1):members[seed%members.length]
   return opponent.robots[id]
  }
  if(phase>=(state.hall?2:3))return withPlan(state,strategyRobot(entry,{tuning:'default'},game),game,state.plans?.standard)
 }
 return withPlan(state,strategyRobot(entry,entry,game),game)
}

function prepare(state){
 const {matches,entries}=state,game=gameOf(state)
 const trials=trialCount(state)
 const pair=Math.floor(generationProgress(state)/2),trial=pair%trials
 const index=Math.floor(pair/trials)%entries.length,entry=entries[index]
 const challenger=matches%2===1
 const challenge=challenger?state.challenge:startPair(state,index,trial)
 const {slot,lineup,seed,candidate}=challenge
 const proposal=trials===3?{policy:candidate}:candidate
 const robots=lineup.map((id,i)=>{
  if(i===slot)return withPlan(state,strategyRobot(entry,challenger?proposal:entry,game),game)
  return teammateOrOpponent(state,id,i,slot,seed,trial,game)
 })
 return {robots,seed,slot,challenge,trial,trials,index,proposal,challenger}
}

export function playTrial({robots,seed,slot,slots},field){
 const game=trainingGame(field.version)
 const counts=()=>game.actions.map(()=>0)
 const actions=slots?slots.map(counts):counts()
 const [red,blue]=game.simulate({...game.project,game:field,robots,seed},false,false,{
  actionOnly:true,
  onDecision(i,{action}){
   if(slots){
    const member=slots.indexOf(i)
    if(member>=0)actions[member][action]++
   }else if(i===slot)actions[action]++
  }
 }).score
 return {red,blue,actions}
}

function promote(entry,proposal){
 entry.tuning=proposal.tuning
 if(proposal.policy)entry.policy=proposal.policy
 entry.wins++
}

function finishGeneration(state){
 state.generation++
 state.generationStart=state.matches
 if(state.groups)state.groups.extra=0
 if(state.plans)state.plans.extra=state.plans.done=0
}

function recordTrial(state,{slot,trial,trials,index,proposal,challenger,challenge},{red,blue,actions}){
 const entries=state.entries,entry=entries[index]
 const totals=challenger?challenge.candidateActions:challenge.baselineActions
 actions.forEach((count,i)=>totals[i]+=count)
 const margin=slot<3?red-blue:blue-red
 state.last={name:entry.robot.name,red,blue}
 state.matches++
 state.challenge=challenge
 if(!challenger){
  challenge.baseline=margin
  return
 }
 // Require repeatable gains across stations, even if one trial had a huge margin.
 challenge.points+=Math.sign(margin)-Math.sign(challenge.baseline)
 challenge.margin+=margin-challenge.baseline
 challenge.squares=(challenge.squares??0)+(margin-challenge.baseline)**2
 challenge.improved=(challenge.improved??0)+Number(margin>challenge.baseline)
 if(trial===trials-1){
  const mean=challenge.margin/trials
  const error=Math.sqrt(Math.max(0,challenge.squares/trials-mean*mean)/(trials-1))
  // Large schedules compare the average gain with its own noise. A fixed share of
  // improved trials would reject modest real gains more often as trials increase.
  const promoted=state.confidence?mean>0&&mean>=state.confidence*error:trials===3?(challenge.points||challenge.margin)>0:
   challenge.points>=0&&challenge.margin>0&&challenge.improved>=Math.ceil(trials*2/3)
  entry.result={promoted,margin:challenge.margin/trials,trials,
   improved:trials>3?challenge.improved:undefined,
   actions:promoted?challenge.candidateActions:challenge.baselineActions}
  if(state.groups)delete entry.groupActions
  if(promoted)promote(entry,proposal)
  if(!entry.tuning)entry.policy.episodes+=trials
  state.challenge=null
  if(index===entries.length-1&&!state.groups?.perGeneration&&!state.plans?.perGeneration)finishGeneration(state)
 }
}

// Number contexts independently of how many matches earlier groups earned.
// Odd multipliers and xor shifts permute IDs within the simulator's 31-bit range.
function groupSeed(state,number,offset){
 const group=state.generation*state.groups.perGeneration+number
 let seed=(group*(1+3*state.trials)+offset+1)&0x7fffffff
 seed=Math.imul(seed^seed>>>16,0x7feb352d)&0x7fffffff
 seed=Math.imul(seed^seed>>>15,0x846ca68b)&0x7fffffff
 return seed^seed>>>16
}

function changed(old,next,game){
 if(!next)return false
 if(!!old.tuning!==!!next.tuning)return true
 if(!old.tuning)return old.policy.weights.some((weight,i)=>weight!==next.policy.weights[i])||
  old.policy.weights.length!==next.policy.weights.length
 const settings=value=>value==='default'?game.defaultTuning:value
 return settings(old.tuning).some((value,i)=>value!==settings(next.tuning)[i])
}

function startGroup(state){
 const {groups,entries,generation}=state,game=gameOf(state)
 const number=groups.stats.tested%groups.perGeneration
 const random=seededRandom(groupSeed(state,number,0))
 const size=random()<groups.trioShare?3:2
 // Members come from one legal alliance of a legal lineup, so every trial can be completed.
 const pool=groups.drafted?drafted(()=>drawLineup(entries.map((_,i)=>i),random),entries.map(entry=>entry.robot),game).slice(0,3):
  entries.map((_,i)=>i)
 const members=Array.from({length:size},()=>pool.splice(Math.floor(random()*pool.length),1)[0])
 const originals=members.map(id=>{
  const {tuning,policy}=entries[id]
  return tuning?{tuning}:{policy}
 })
 let candidates,kind='random'
 if(random()<groups.complementary&&game.groupProposal){
  const team=members.map((id,i)=>({robot:entries[id].robot,strategy:originals[i]}))
  for(let attempt=0;attempt<8;attempt++){
   const proposal=game.groupProposal(structuredClone(team),random)
   if(!proposal)break
   if(proposal.length===size&&originals.every((old,i)=>changed(old,proposal[i],game))){
    candidates=proposal
    kind='complementary'
    break
   }
  }
 }
 candidates??=members.map((id,i)=>{
  for(let attempt=0;attempt<8;attempt++){
   let donor=Math.floor(random()*(entries.length-1))
   if(donor>=id)donor++
   const next=propose(entries[id],entries[donor],random,generation,game,game.imitate)
   if(changed(originals[i],next,game))return next
  }
  // Even a clamped setting or an unchanged crossover must change this member.
  const tuning=[...game.defaultTuning]
  tuning[0]=(Array.isArray(originals[i].tuning)?originals[i].tuning:tuning)[0]===1?0:1
  return {tuning}
 })
 state.challenge={number,members,originals,candidates,kind}
 startStage(state,'screen')
}

const contrast=()=>({sum:0,squares:0})
function add(total,value){
 total.sum+=value
 total.squares+=value*value
}

function startStage(state,stage){
 const group=state.challenge,game=gameOf(state)
 const arms=stage==='audit'?2+group.members.length:2
 if(stage!=='screen')state.groups.extra+=arms*state.trials
 Object.assign(group,{stage,trial:0,arm:0,arms,margins:[],gain:contrast(),
  actions:group.members.map(()=>game.actions.map(()=>0))})
 if(stage==='audit'){
  group.parts=group.members.map(contrast)
  group.interaction=contrast()
 }
}

function groupJob(state,trial,arm){
 const {entries,challenge,trials}=state,game=gameOf(state)
 const {number,members,originals,candidates,stage}=challenge
 const offset=['screen','confirm','audit'].indexOf(stage)*trials+trial+1
 const seed=groupSeed(state,number,offset),random=seededRandom(seed)
 const side=(state.generation+number+trial)%2
 const slots=members.map((_,i)=>side*3+(number+trial+i)%3)
 const draw=()=>{
  const pool=entries.map((_,i)=>i).filter(id=>!members.includes(id))
  return Array.from({length:6},(_,slot)=>members[slots.indexOf(slot)]??pool.splice(Math.floor(random()*pool.length),1)[0])
 }
 const lineup=state.groups.drafted?drafted(draw,entries.map(entry=>entry.robot),game):draw()
 const robots=lineup.map((id,slot)=>{
  const i=slots.indexOf(slot)
  if(i>=0){
   // Audit arms after the full group each swap in just one candidate.
   const strategies=arm===1||arm===2+i?candidates:originals
   return withPlan(state,strategyRobot(entries[id],strategies[i],game),game)
  }
  return teammateOrOpponent(state,id,slot,slots[0],seed,trial,game)
 })
 return {robots,seed,slot:slots[0],slots}
}

function finishStage(state){
 const {challenge,groups,entries,trials}=state
 const {stage,members,candidates,actions,number,kind}=challenge
 function summary({sum,squares}){
  const mean=sum/trials
  return {mean,se:Math.sqrt(Math.max(0,squares/trials-mean*mean)/(trials-1))}
 }
 const gain=summary(challenge.gain)
 if(stage==='audit'){
  challenge.audit={group:gain,parts:challenge.parts.map(summary),interaction:summary(challenge.interaction)}
 }else{
  challenge[stage]=gain
  if(gain.mean>0&&gain.mean>=(stage==='screen'?1:.5)*gain.se){
   if(stage==='screen')return startStage(state,'confirm')
   members.forEach((id,i)=>{
    const entry=entries[id]
    promote(entry,candidates[i])
    if(!entry.tuning)entry.policy.episodes+=trials
    entry.groupActions=actions[i]
   })
   return startStage(state,'audit')
  }
 }
 const {screen,confirm=null,audit=null}=challenge
 const accepted=!!audit,size=members.length
 const record={generation:state.generation+1,members:members.map(id=>entries[id].robot.name),
  kind,size,screen,confirm,accepted,audit}
 const {stats,recent}=groups
 const counts=()=>({tested:0,screened:0,accepted:0})
 const byKind=stats.byKind[kind]??=counts()
 const bySize=stats.bySize[size]??=counts()
 for(const totals of [stats,byKind,bySize]){
  totals.tested++
  if(confirm)totals.screened++
  if(accepted)totals.accepted++
 }
 recent.push(record)
 if(recent.length>400)recent.shift()
 if(accepted)groups.lastAccepted=record
 state.challenge=null
 if(number+1===groups.perGeneration&&!state.plans?.perGeneration)finishGeneration(state)
}

function recordGroup(state,{slot},{red,blue,actions}){
 const group=state.challenge
 const {members,margins,arm}=group
 state.matches++
 state.groups.stats.matches++
 state.last={name:members.map(id=>state.entries[id].robot.name).join(', '),red,blue}
 margins.push(slot<3?red-blue:blue-red)
 if(arm===1)actions.forEach((counts,i)=>counts.forEach((count,j)=>group.actions[i][j]+=count))
 if(++group.arm<group.arms)return
 const gain=margins[1]-margins[0]
 add(group.gain,gain)
 if(group.stage==='audit'){
  // Pair the interaction itself within each trial to retain covariance.
  let interaction=gain
  group.parts.forEach((part,i)=>{
   const delta=margins[2+i]-margins[0]
   add(part,delta)
   interaction-=delta
  })
  add(group.interaction,interaction)
 }
 margins.length=0
 group.arm=0
 if(++group.trial===state.trials)finishStage(state)
}

// Both arms use the same six robots, seed and colour. Only one alliance's plan differs.
function planJob(state,trial,arm){
 const {entries,challenge,plans,hall}=state,game=gameOf(state)
 const seed=planTrialSeed(plans,challenge,trial),random=seededRandom(seed)
 // Every kind of opponent is met on both colours within twelve trials.
 const side=(trial+Math.floor(trial/6))%2,phase=trial%6
 const lineup=drafted(()=>drawLineup(entries.map((_,i)=>i),random),entries.map(entry=>entry.robot),game)
 const robots=lineup.map((id,i)=>{
  const entry=entries[id],now=strategyRobot(entry,entry,game)
  if(Math.floor(i/3)===side)return withPlan(state,now,game,challenge.plans[arm])
  if(phase===1)return withPlan(state,strategyRobot(entry,{tuning:'default'},game),game,plans.standard)
  if(hall&&phase>=4)return (phase===4?hall.members.at(-1):hall.members[seed%hall.members.length]).robots[id]
  if(phase===4)return withPlan(state,now,game,plans.standard)
  if(phase===2||phase===5)return withPlan(state,now,game,otherPlan(plans,seed))
  return withPlan(state,now,game)
 })
 return {robots,seed,slot:side*3}
}

function recordPlan(state,{slot},{red,blue}){
 const {plans,challenge}=state
 state.matches++
 state.last={name:'Alliance plan '+challenge.id,red,blue}
 const margin=slot<3?red-blue:blue-red
 if(!recordPlanTrial(plans,gameOf(state).alliancePlans,challenge,margin,state.generation+1))return
 state.challenge=null
 if(plans.done===plans.perGeneration)finishGeneration(state)
}

// Single robots change first in each generation, then groups, then alliance plans.
function currentTest(state){
 const progress=generationProgress(state),solo=soloMatches(state),{groups,plans}=state
 if(progress<solo||!groups&&!plans)return
 if(groups&&progress<solo+groupMatches(state)){
  if(!state.challenge)startGroup(state)
  return {job:groupJob,record:recordGroup,trials:state.trials}
 }
 if(!state.challenge){
  const {key}=gameOf(state).alliancePlans
  const champion=state.hall?.members.at(-1).robots[0]?.[key]
  state.challenge=startPlanTest(plans,gameOf(state).alliancePlans,[plans.standard,...(champion?[champion]:[])])
 }
 return {job:planJob,record:recordPlan,trials:state.challenge.trials,arms:2}
}

export function stepEvolution(state,game){
 const test=currentTest(state)
 if(test){
  const job=test.job(state,state.challenge.trial,state.challenge.arm)
  return test.record(state,job,playTrial(job,game))
 }
 const job=prepare(state)
 recordTrial(state,job,playTrial(job,game))
}

// The roster changes only after all paired trials for one challenger finish.
// Dispatch those matches together and reduce their results in the original order.
export async function evaluateChallenger(state,play){
 const test=currentTest(state)
 if(test){
  // Only the remaining arms in this stage can be dispatched together.
  const {trial:first,arm:next}=state.challenge,arms=test.arms??state.challenge.arms,jobs=[]
  for(let trial=first;trial<test.trials;trial++){
   for(let arm=trial===first?next:0;arm<arms;arm++)jobs.push(test.job(state,trial,arm))
  }
  const results=await Promise.all(jobs.map(job=>play(job)))
  results.forEach((result,i)=>test.record(state,jobs[i],result))
  return
 }
 const cursor={...state}
 const tasks=[]
 do{
  const job=prepare(cursor)
  tasks.push(play({robots:job.robots,seed:job.seed,slot:job.slot}))
  cursor.challenge=job.challenge
  cursor.matches++
 }while(generationProgress(cursor)%(2*trialCount(cursor)))
 for(const result of await Promise.all(tasks))recordTrial(state,prepare(state),result)
}
