import {seededRandom} from './random.js'

// A tiny made-up game for the trainer tests. Robots work alone, feed or finish. A feeder and
// a finisher on the same alliance score well together and badly apart. A plan can give out
// those jobs, and so can each robot's own settings, so both kinds of training can reach them.
export const jobs=['alone','feed','finish','block']
export const alone={jobs:['alone','alone','alone'],timing:0}
const hash=text=>{
 let value=2166136261
 for(let i=0;i<text.length;i++)value=Math.imul(value^text.charCodeAt(i),16777619)
 return value>>>0
}
const own=tuning=>tuning?.[0]>.8?'feed':tuning?.[1]>.8?'finish':'alone'

export const pairGame=({feed,finish,block})=>(feed&&finish?25:-10*(feed+finish))-5*block

export function installToy(game,{value=pairGame,noise=12,salt=0,...plans}={},changes={}){
 const {tuningKey}=game,key='alliancePlan'
 return Object.assign(game,{
  trials:36,confidence:1,groups:undefined,allianceAllowed:undefined,imitate:undefined,actions:['only'],featureCount:1,defaultTuning:[.5,.5,.5],
  initialPolicy:random=>({episodes:0,weights:[random()]}),
  validPolicy:()=>true,upgradePolicy:policy=>policy,prepareRobot:robot=>structuredClone(robot),
  simulate({robots,seed},record,auto,learning){
   learning?.onDecision(0,{action:0})
   const team=side=>{
    const bots=robots.slice(side,side+3),plan=bots[0][key]??alone
    if(bots.some(bot=>JSON.stringify(bot[key]??alone)!==JSON.stringify(plan)))throw Error('An alliance split its plan')
    const work=bots.map((bot,i)=>plan.jobs[i]==='alone'?own(bot[tuningKey]):plan.jobs[i])
    const count=Object.fromEntries(jobs.map(job=>[job,work.filter(name=>name===job).length]))
    return {score:40+value(count,plan),text:work.join()+plan.timing}
   }
   const teams=[team(0),team(3)]
   // Any change alters the course of the match, as it does in a real simulator.
   const random=seededRandom(hash([salt,seed,teams[0].text,teams[1].text].join()))
   random()
   return {score:teams.map(({score})=>score+(random()+random()+random()-1.5)*2*noise)}
  },
  alliancePlans:{
   key,starts:()=>[alone],
   valid:plan=>plan.jobs?.length===3&&plan.jobs.every(job=>jobs.includes(job))&&plan.timing>=0&&plan.timing<=1,
   mutate(plan,donor,random){
    plan.jobs[Math.floor(random()*3)]=jobs[Math.floor(random()*jobs.length)]
    return plan
   },
   describe:plan=>plan.jobs.join(' / ')+' at '+plan.timing.toFixed(2),...plans
  },...changes})
}
