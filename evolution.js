import {seededRandom} from './learn.js'
import {trainingGame} from './training-games.js'

// Finish legacy generations on their original schedule before switching formats.
const trialCount=state=>state.generationStart===undefined?3:state.trials??6
// Checkpoints from before other games were supported are REBUILT runs.
const gameOf=state=>trainingGame(state.version)
export const matchesPerGeneration=state=>state.entries.length*2*trialCount(state)
export const generationProgress=state=>state.matches-(state.generationStart??state.generation*matchesPerGeneration(state))

export function strategyRobot(entry,strategy=entry,game=trainingGame()){
 const robot={...entry.robot}
 if(!strategy.tuning)return {...robot,[game.policyKey]:strategy.policy}
 delete robot.policy
 delete robot[game.tuningKey]
 if(Array.isArray(strategy.tuning))robot[game.tuningKey]=strategy.tuning
 return robot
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
  return {robot,policy,wins:0,tuning:learned?undefined:source[game.tuningKey]??'default'}
 })
 return {version:game.version,trials:game.trials,...(game.confidence?{confidence:game.confidence}:{}),matches:0,generation:0,generationStart:0,entries,last:null,challenge:null}
}

// Archive the complete lineup. Mixing the best individual results can lose
// complementary roles that made those robots effective together.
export function enableHall(state,founders=state.entries.map(entry=>strategyRobot(entry,entry,gameOf(state))),source=null){
 const first={generation:0,robots:structuredClone(founders)}
 const {hallRounds:rounds=12,hallWinRate:winRate=.625}=gameOf(state)
 state.hall={members:[first],source,rounds,winRate,checks:0,matches:0,promotions:[],last:null}
}

export async function challengeHall(state,play){
 const {hall,generation,entries}=state
 if(!hall||generation%10!==0||generation===0||hall.last?.generation===generation)return
 const incumbent=hall.members.at(-1)
 const robots=entries.map(entry=>strategyRobot(entry,entry,gameOf(state)))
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
  const ids=[0,1,2].map(i=>order[(round*3+i)%order.length])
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

function offspring(parent,donor,random,{actions,featureCount,mutation=1}){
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

function propose(entry,donor,random,generation,game){
 // Regularly challenge learned policies with the simulator's adaptive controller.
 if(!entry.tuning&&(!(entry.result?.trials>=6)||generation%4===0))return {tuning:'default'}
 if(!entry.tuning||generation%3===1){
  const parent=entry.tuning&&random()<.5?game.initialPolicy(random):entry.policy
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
   propose(entries[index],entries[donor],random,generation,game),
  points:0,margin:0,improved:0,baselineActions:game.actions.map(()=>0),candidateActions:game.actions.map(()=>0)
 }
 const side=(generation+index+trial)%2
 const slot=side*3+(index+trial)%3
 // Draw without replacement until the pool is exhausted, including for small rosters.
 const pool=[],lineup=[]
 for(let i=0;i<6;i++){
  if(i===slot){lineup.push(index);continue}
  if(!pool.length)pool.push(...others)
  lineup.push(pool.splice(Math.floor(random()*pool.length),1)[0])
 }
 return {...challenge,slot,lineup,seed:Math.floor(random()*2147483648)}
}

function prepare(state){
 const {matches,entries}=state,game=gameOf(state)
 const trials=trialCount(state)
 const pair=Math.floor(generationProgress(state)/2),trial=pair%trials
 const index=Math.floor(pair/trials)%entries.length,entry=entries[index]
 const challenger=matches%2===1
 const challenge=challenger?state.challenge:startPair(state,index,trial)
 const {slot,lineup,seed,candidate}=challenge
 // Longer schedules repeat the same six-trial mix of opponents.
 const phase=trial%6
 const proposal=trials===3?{policy:candidate}:candidate
 const robots=lineup.map((id,i)=>{
  if(i===slot)return strategyRobot(entry,challenger?proposal:entry,game)
  if(Math.floor(i/3)!==Math.floor(slot/3)){
   if(state.hall&&phase>=3){
    const members=state.hall.members
    const opponent=phase===3?members[0]:phase===4?members.at(-1):members[seed%members.length]
    return opponent.robots[id]
   }
   if(phase>=(state.hall?2:3))return strategyRobot(entries[id],{tuning:'default'},game)
  }
  return strategyRobot(entries[id],entries[id],game)
 })
 return {robots,seed,slot,challenge,trial,trials,index,proposal,challenger}
}

export function playTrial({robots,seed,slot},field){
 const game=trainingGame(field.version)
 const actions=game.actions.map(()=>0)
 const [red,blue]=game.simulate({...game.project,game:field,robots,seed},false,false,{
  onDecision(i,{action}){if(i===slot)actions[action]++}
 }).score
 return {red,blue,actions}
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
  if(promoted){
   entry.tuning=proposal.tuning
   if(proposal.policy)entry.policy=proposal.policy
   entry.wins++
  }
  if(!entry.tuning)entry.policy.episodes+=trials
  state.challenge=null
  if(index===entries.length-1){
   state.generation++
   state.generationStart=state.matches
  }
 }
}

export function stepEvolution(state,game){
 const job=prepare(state)
 recordTrial(state,job,playTrial(job,game))
}

// The roster changes only after all paired trials for one challenger finish.
// Dispatch those matches together and reduce their results in the original order.
export async function evaluateChallenger(state,play){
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
