// Alliance plans for CRYSTAL CAVERNS: how three partners divide the work, and what they agree during a match.
//
// A plan is plain JSON that all three robots carry in robot.alliancePlan:
//  jobs   three jobs, in any order. The engine finds out which robot does which one best.
//  after  what the feeder does once the midfield CRYSTALS are gone
//  race   how the alliance treats the CLASSIFIER lead, which is judged only at ENDGAME:
//         lead     stop racing when this many CRYSTALS ahead
//         giveUp   stop racing when this many behind
//         helpers  partners that join the race when it is still open at `from`
//         from     match second at which they join
//  lost   'climb' or 'guard' the JEWELRY after losing the race, or 'own' for each robot's own setting
// Nothing here gives points. A plan only shifts what robots prefer.
//
// Everything updateAlliance reads is on the field or can be said over the driver station:
// the clock, both CLASSIFIER counts, CRYSTALS left in midfield and what partners hold and do.

export const crystalJobs=['flex','cave','race','feed','defend']
const afterJobs=['flex','cave','race','defend'],lostChoices=['own','climb','guard']
const limits={lead:[1,12],giveUp:[2,20],helpers:[0,2],from:[30,130]}
const plan=(jobs,race={},rest={})=>({version:1,jobs,after:'cave',race:{lead:4,giveUp:10,helpers:0,from:100,...race},lost:'own',...rest})

export const crystalPlans=()=>[
 plan(['flex','flex','flex']),
 // One robot owns the race, two fill the CAVE.
 plan(['cave','cave','race'],{lead:3},{lost:'guard'}),
 // Win the GEMSTONE early and hold the lead.
 plan(['race','race','cave'],{lead:6,giveUp:14}),
 // Only the lead at 138 s counts, so fill the CAVE first and sprint at the end.
 plan(['cave','cave','cave'],{helpers:2,from:95,lead:3},{lost:'guard'}),
 // Leave the race to the opponents and spend one climb on stopping their GEMSTONE.
 plan(['cave','cave','cave'],{giveUp:2,lead:1},{lost:'guard'}),
 plan(['cave','race','defend'],{lead:3},{lost:'guard'}),
 plan(['cave','race','feed'],{lead:3},{after:'cave'})
]

export function validPlan(p){
 if(!p||typeof p!=='object'||p.version!==1||!Array.isArray(p.jobs)||p.jobs.length!==3||!p.jobs.every(j=>crystalJobs.includes(j)))return false
 if(!afterJobs.includes(p.after)||!lostChoices.includes(p.lost)||!p.race||typeof p.race!=='object')return false
 return Object.entries(limits).every(([key,[low,high]])=>Number.isInteger(p.race[key])&&p.race[key]>=low&&p.race[key]<=high)
}

export function mutatePlan(old,donor,random){
 const next=structuredClone(old),pick=list=>list[Math.floor(random()*list.length)],part=random()
 if(donor&&random()<.25){
  const key=pick(['jobs','race','lost'])
  next[key]=structuredClone(donor[key])
  if(JSON.stringify(next)!==JSON.stringify(old))return next
 }
 if(part<.45)next.jobs[Math.floor(random()*3)]=pick(crystalJobs)
 else if(part<.9){
  const key=pick(Object.keys(limits)),[low,high]=limits[key]
  const step=key==='from'?Math.round((random()-.5)*50):key==='helpers'?pick([-1,1]):pick([-3,-2,-1,1,2,3])
  next.race[key]=Math.max(low,Math.min(high,next.race[key]+step))
 }else if(random()<.6)next.lost=pick(lostChoices)
 else next.after=pick(afterJobs)
 return next
}

const jobText={flex:'flexible',cave:'CAVE',race:'CLASSIFIER',feed:'feeds from midfield',defend:'defends'}
export function describePlan({jobs,after,race,lost}){
 const active=jobs.some(j=>j!=='cave')||race.helpers
 return jobs.map(j=>jobText[j]).join(' + ')+(jobs.includes('feed')?' (then '+jobText[after]+')':'')+
  (active?' · race to +'+race.lead+', give up at -'+race.giveUp:' · no race')+
  (race.helpers?' · '+race.helpers+' more from '+race.from+' s':'')+
  (lost==='guard'?' · guard JEWELRY if lost':lost==='climb'?' · climb if lost':'')
}

// Rough points per second a robot would add in a job, from its hardware. Only the order of robots matters.
export function jobValue(r,job){
 const speed=Math.max(.3,r.speed*r.skill),trip=22/speed+r.mineTime+r.alignment
 const place=(r.maxCaveLevel>=2?3.6:2.7)*r.placeAccuracy/(trip+r.placeTime)
 if(job==='cave')return place
 if(job==='race')return r.shotRange>=2.2?2.6*r.accuracy/(trip+1/r.throughput-3/speed):2.6*r.placeAccuracy/(trip+r.placeTime*.7)
 if(job==='feed')return 1.6*r.passAccuracy/(12/speed+r.intake+r.alignment)
 // A defender gives up its own scoring, so the weakest scorer defends.
 if(job==='defend')return .45-place*.5+.02*speed
 return .3
}

const orders=[[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]]
function bestOrder(robots,jobs,now){
 let best=-Infinity,out=now
 for(const order of orders){
  const next=order.map(k=>jobs[k])
  // Changing jobs costs time, so a new split must be clearly better.
  const value=robots.reduce((sum,r,i)=>sum+jobValue(r,next[i])+(now?.[i]===next[i]?.08:0),0)
  if(value>best+1e-9){best=value;out=next}
 }
 return out
}

export function createAlliance(plan,robots){
 const jobs=bestOrder(robots,plan.jobs,null),best=(list,value)=>list.reduce((a,i)=>value(i)>value(a)?i:a,list[0])
 const all=[0,1,2],runners=all.filter(i=>robots[i].gemstoneTime>0&&robots[i].gemstoneChance>0)
 return {plan,base:jobs,jobs:[...jobs],since:[-99,-99,-99],racing:true,
  runner:runners.length?best(runners,i=>robots[i].gemstoneChance-.03*robots[i].gemstoneTime):-1,
  // The robot with the least to lose from not climbing guards.
  guard:best(all,i=>-robots[i].dockChance)}
}

// Seconds a robot keeps a job before it may change again.
export const jobHold=6
export function updateAlliance(team,robots,{t,own,other,midfield,members}){
 const {plan}=team,{lead,giveUp,helpers,from}=plan.race,ahead=own-other
 // Stop at the target and start again only when the lead has shrunk by two.
 if(team.racing?ahead>=lead:ahead>=lead-2)team.racing=false
 else team.racing=ahead>-giveUp
 const want=team.base.map(j=>j==='feed'&&!midfield?plan.after:j)
 if(helpers&&t>=from&&team.racing){
  const free=[0,1,2].filter(i=>want[i]!=='race').sort((a,b)=>jobValue(robots[b],'race')-jobValue(robots[a],'race')||a-b)
  for(const i of free.slice(0,helpers))want[i]='race'
 }
 for(let i=0;i<3;i++){
  const m=members[i]
  if(want[i]===team.jobs[i]||t-team.since[i]<jobHold)continue
  // Finish the trip in hand first: a loaded robot changes only to or from racing.
  if(m.load&&want[i]!=='race'&&team.jobs[i]!=='race')continue
  team.jobs[i]=want[i];team.since[i]=t
 }
 return team
}

// How much each job likes each kind of work. A racer with a safe lead works like a CAVE robot.
const weights={
 cave:{cave:1.35,classifier:.45,ferry:0,midfield:1,mine:1,defend:0},
 race:{cave:.75,classifier:1.3,ferry:0,midfield:1,mine:1,defend:0},
 feed:{cave:.8,classifier:.8,ferry:6,midfield:2.2,mine:.6,defend:0},
 defend:{cave:1,classifier:1,ferry:0,midfield:.3,mine:.3,defend:9}
}
export function jobWeights(team,i){
 const job=team.jobs[i]
 return job==='flex'?null:weights[job==='race'&&!team.racing?'cave':job]
}
