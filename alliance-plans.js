import {seededRandom} from './random.js'

// Three robots that must change together lose every test that changes only one of them.
// This file keeps a small population of whole-alliance plans and tests them as units.
//
// One plan is current: every alliance in training and in championships uses it.
// Each starting plan also founds a line that is never dropped. A line's newest plan is
// tuned against its own parent, so a different plan is not judged before it is tuned.
// Every fourth test asks whether a line now beats the current plan. Branches are extra
// lines a few mutations away from an existing plan. A branch is replaced only after it
// has been tuned `minimum` times and has then lost to the current plan.
//
// Only the alliance's score margin counts. Nothing here looks inside a plan.
const settings={perGeneration:4,trials:36,branches:1,minimum:8,
 // Standard errors the mean gain must reach on the first seeds and again on fresh ones.
 screen:1,confidence:1.64}
const recentLimit=100

const copy=value=>JSON.parse(JSON.stringify(value))
const sorted=(_,value)=>value&&typeof value==='object'&&!Array.isArray(value)?
 Object.fromEntries(Object.entries(value).sort(([a],[b])=>a<b?-1:1)):value
const text=plan=>JSON.stringify(plan,sorted)
const same=(a,b)=>text(a)===text(b)
const tally=()=>({trials:0,sum:0,squares:0})
const counts=()=>({tried:0,screened:0,accepted:0,rejected:0,screen:tally(),confirm:tally()})

function measure({trials,sum,squares}){
 if(!trials)return null
 const mean=sum/trials
 return {mean,se:Math.sqrt(Math.max(0,squares/trials-mean*mean)/Math.max(1,trials-1)),trials}
}
function pool(total,part){
 for(const key of ['trials','sum','squares'])total[key]+=part[key]
}
function merge(total,part){
 for(const key of ['tried','screened','accepted','rejected'])total[key]+=part[key]
 pool(total.screen,part.screen)
 pool(total.confirm,part.confirm)
}

function checked(spec,plan){
 if(!plan||typeof plan!=='object'||Array.isArray(plan)||!spec.valid(plan=copy(plan)))throw Error('Invalid alliance plan')
 return plan
}
const line=(id,source,plan,generation,parent=null)=>({id,parent,root:id,source,generation,plan,
 // This exact plan, changes tried on this line, and this line against the current plan.
 tests:counts(),tuning:counts(),challenges:counts(),tunedAt:-1,challengedAt:-1})

export function createPlans(game,robots){
 const spec=game.alliancePlans
 const {perGeneration=settings.perGeneration,trials=settings.trials,confirmTrials=2*trials,branches=settings.branches}=spec
 if([perGeneration,branches].some(n=>!Number.isSafeInteger(n)||n<0)||[trials,confirmTrials].some(n=>!Number.isSafeInteger(n)||n<2))
  throw Error('Invalid alliance plan budget')
 const found=[]
 function add(plan,source){
  plan=checked(spec,plan)
  let member=found.find(item=>same(item.plan,plan))
  if(!member)found.push(member=line(found.length,source,plan,0))
  return member
 }
 for(const plan of spec.starts())add(plan,'start')
 if(!found.length)throw Error('alliancePlans.starts must return at least one plan')
 // Keep the plans of robots saved from earlier training. The most common one starts as current.
 const votes=new Map()
 for(const robot of robots){
  const member=robot[spec.key]===undefined?found[0]:add(robot[spec.key],'carried')
  votes.set(member,(votes.get(member)??0)+1)
 }
 const current=[...votes].reduce((best,vote)=>vote[1]>best[1]?vote:best)[0]
 const plans={...settings,perGeneration,trials,confirmTrials,branches,standard:copy(found[0].plan),current:current.id,
  members:found,nextId:found.length,tested:0,done:0,extra:0,matches:0,stats:counts(),retired:counts(),
  recent:[],accepted:[],progress:null}
 addBranches(plans,spec,seededRandom(planSeed(plans,0)^0x35a1c7),0)
 return plans
}

const find=(plans,id)=>plans.members.find(member=>member.id===id)
const currentLine=plans=>find(plans,plans.current)
export const currentPlan=plans=>currentLine(plans).plan
export const otherPlan=(plans,seed)=>{
 const others=plans.members.filter(member=>member.id!==plans.current)
 return others.length?others[seed%others.length].plan:plans.standard
}
export const planMatches=plans=>plans?plans.perGeneration*2*plans.trials+plans.extra:0

// Number seeds by test and trial. Odd multipliers and xor shifts permute the numbers within
// the simulator's 31-bit range, so no two stages share a seed.
export function planSeed(plans,offset){
 const stride=1+plans.trials+2*plans.confirmTrials
 let seed=(plans.tested*stride+offset^0x2f6e2b1)&0x7fffffff
 seed=Math.imul(seed^seed>>>16,0x7feb352d)&0x7fffffff
 seed=Math.imul(seed^seed>>>15,0x846ca68b)&0x7fffffff
 return seed^seed>>>16
}

function mutate(spec,plan,donor,random){
 for(let attempt=0;attempt<8;attempt++){
  const proposal=spec.mutate(copy(plan),copy(donor),random)
  if(!proposal)continue
  const next=copy(proposal)
  if(spec.valid(next)&&!same(next,plan))return next
 }
 return null
}

// A valid plan that is `steps` mutations away and not already in the population.
function vary(plans,spec,member,steps,random,donors=[]){
 const others=[...plans.members.filter(item=>item!==member).map(item=>item.plan),...donors]
 for(let attempt=0;attempt<20;attempt++){
  let plan=member.plan
  for(let step=0;plan&&step<steps;step++){
   plan=mutate(spec,plan,others.length?others[Math.floor(random()*others.length)]:member.plan,random)
  }
  if(plan&&!plans.members.some(item=>same(item.plan,plan)))return plan
 }
 return null
}

function addBranches(plans,spec,random,generation){
 while(plans.perGeneration&&plans.members.filter(({source,id})=>source==='branch'&&id!==plans.current).length<plans.branches){
  const parent=plans.members[Math.floor(random()*plans.members.length)]
  const plan=vary(plans,spec,parent,2+Math.floor(random()*3),random)
  // A game with very few possible plans can run out of new ones.
  if(!plan)return
  plans.members.push(line(plans.nextId++,'branch',plan,generation,parent.id))
 }
}

const longestAgo=(members,key)=>members.reduce((best,member)=>member[key]<best[key]?member:best)

export function startPlanTest(plans,spec,donors){
 const number=plans.tested,random=seededRandom(planSeed(plans,0))
 const current=currentLine(plans),rivals=plans.members.filter(member=>member!==current)
 let kind='tuning',member=current
 if(rivals.length){
  const turn=number%4,untuned=rivals.filter(({tuning})=>tuning.tried<plans.minimum)
  if(turn===0){
   kind='challenge'
   member=longestAgo(rivals,'challengedAt')
  }else if(turn===2)member=longestAgo(rivals,'tunedAt')
  else if(turn===3&&untuned.length)member=longestAgo(untuned,'tunedAt')
 }
 let plan
 if(kind==='tuning'){
  plan=vary(plans,spec,member,1,random,donors)
  if(!plan){
   if(!rivals.length)throw Error('alliancePlans.mutate returned no new valid plan')
   kind='challenge'
   member=longestAgo(rivals,'challengedAt')
  }
 }
 const against=kind==='challenge'?current:member
 const test={kind,line:member.id,id:kind==='challenge'?member.id:plans.nextId++,
  against:against.id,plans:[against.plan,plan??member.plan]}
 startStage(plans,test,'screen')
 return test
}

function startStage(plans,test,stage){
 const trials=stage==='screen'?plans.trials:plans.confirmTrials
 if(stage!=='screen')plans.extra+=2*trials
 Object.assign(test,{stage,trials,trial:0,arm:0,gain:tally()})
}

// Seeds of the three stages follow each other.
export const planTrialSeed=(plans,{stage},trial)=>planSeed(plans,
 1+trial+(stage==='screen'?0:plans.trials+(stage==='audit'?plans.confirmTrials:0)))

// Returns true when the whole test is finished.
export function recordPlanTrial(plans,spec,test,margin,generation){
 plans.matches++
 if(!test.arm){
  test.arm=1
  test.baseline=margin
  return false
 }
 const gain=margin-test.baseline
 test.gain.trials++
 test.gain.sum+=gain
 test.gain.squares+=gain*gain
 test.arm=0
 if(++test.trial<test.trials)return false
 return finishStage(plans,spec,test,generation)
}

function finishStage(plans,spec,test,generation){
 const {stage}=test,result=measure(test.gain)
 if(stage==='audit'){
  // Fresh seeds that decided nothing, so this is an unbiased total since the start.
  plans.progress={plan:plans.current,generation,...result}
  return finishTest(plans)
 }
 test[stage]=test.gain
 const passed=result.mean>0&&result.mean>=(stage==='screen'?plans.screen:plans.confidence)*result.se
 if(passed&&stage==='screen'){
  startStage(plans,test,'confirm')
  return false
 }
 const before=plans.current
 decide(plans,test,passed,generation)
 addBranches(plans,spec,seededRandom(planSeed(plans,0)^0x35a1c7),generation)
 if(plans.current===before)return finishTest(plans)
 plans.progress=null
 if(same(currentPlan(plans),plans.standard))return finishTest(plans)
 startStage(plans,test,'audit')
 test.plans=[plans.standard,currentPlan(plans)]
 return false
}

function finishTest(plans){
 // The count numbers the seeds, so it advances only after the last stage.
 plans.tested++
 plans.done++
 return true
}

function decide(plans,test,accepted,generation){
 const {kind,id,against,screen,confirm}=test,number=plans.tested
 const result=counts()
 result.tried=1
 result.screened=Number(!!confirm)
 result.accepted=Number(accepted)
 result.rejected=Number(!accepted)
 pool(result.screen,screen)
 if(confirm)pool(result.confirm,confirm)
 const member=find(plans,test.line)
 merge(member[kind==='tuning'?'tuning':'challenges'],result)
 member[kind==='tuning'?'tunedAt':'challengedAt']=number
 if(kind==='challenge'){
  merge(member.tests,result)
  if(accepted)plans.current=id
  else if(member.source==='branch'&&member.tuning.tried>=plans.minimum){
   merge(plans.retired,member.tuning)
   merge(plans.retired,member.challenges)
   plans.members.splice(plans.members.indexOf(member),1)
  }
 }else if(accepted){
  // The child takes over its parent's line and may challenge the current plan next.
  Object.assign(member,{id,parent:against,generation,plan:test.plans[1],tests:result,challengedAt:-1})
  if(plans.current===against)plans.current=id
 }
 merge(plans.stats,result)
 // Report the fresh-seed gain. The first-look estimate that chose this plan is only a screen.
 const record={generation,kind,id,against,line:member.root,accepted,screen:measure(screen),gain:confirm?measure(confirm):null}
 plans.recent.push(record)
 if(plans.recent.length>recentLimit)plans.recent.shift()
 if(accepted){
  plans.accepted.push({...record,plan:test.plans[1]})
  if(plans.accepted.length>recentLimit)plans.accepted.shift()
 }
}

// What a person needs to follow plan training. `gain` always comes from confirmation seeds.
// `screening` pools every first look, including the plans that failed it.
export function planSummary(plans,spec){
 const show=({tried,screened,accepted,rejected,screen,confirm})=>({tried,screened,accepted,rejected,
  gain:measure(confirm),screening:measure(screen)})
 return {perGeneration:plans.perGeneration,trials:plans.trials,confirmTrials:plans.confirmTrials,matches:plans.matches,
  current:{id:plans.current,description:spec.describe(currentPlan(plans))},
  // Current plan against the first starting plan on fresh seeds, null while they are the same.
  progress:plans.progress,stats:show(plans.stats),retired:show(plans.retired),
  plans:plans.members.map(({id,parent,root,source,generation,plan,tests,tuning,challenges})=>({
   id,parent,root,source,generation,current:id===plans.current,description:spec.describe(plan),plan,
   tests:show(tests),tuning:show(tuning),challenges:show(challenges)})),
  recent:plans.recent.slice(-20),
  accepted:plans.accepted.slice(-20).map(record=>({...record,description:spec.describe(record.plan)}))}
}
