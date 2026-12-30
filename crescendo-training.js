import {crescendo,checkCrescendo,simulateCrescendo} from './crescendo.js'
import {crescendoActions,crescendoFeatures,imitate,newCrescendoPolicy,upgradePolicy,validCrescendoPolicy} from './crescendo-policy.js'
import {crescendoRobots} from './crescendo-robots.js'
import {crescendoBoundaries,crescendoClock,crescendoPhase} from './crescendo-ui.js'
import {crescendoReplay} from './crescendo-view.js'

// A single partner contributes .5. A strong proposal can override the adviser's
// one-point lead, but loses that advantage as the partner changes activities.
const ferry={Ferry:{freeReceivers:2,alliesCollectingWing:1,alliesShooting:1,unclaimedWing:-2,incomingPasses:-2,stealRisk:-3,lastSeconds:-3}}
const relay={Ferry:{...ferry.Ferry,alliesFerrying:1.5}}
const guarded={Ferry:{...ferry.Ferry,alliesDefending:1}}
const clear={
 'Clean up wing':{alliesFerrying:2,incomingPasses:2,unclaimedWing:1.5,stealRisk:1,lastSeconds:-3},
 Speaker:{alliesFerrying:1.5,incomingPasses:2,unclaimedWing:1,lastSeconds:-2}
}
const guard={'Defend source':{alliesFerrying:1.5,incomingPasses:2,stealRisk:1,lastSeconds:-3}}
const fill={Amp:{alliesShooting:2,alliesStaged:1,ownBank:-1.5,ownAmplified:-3,lastSeconds:-2}}
const burst={'Amplified speaker':{alliesAmping:1.5,ownBank:1,ownAmplified:1,lastSeconds:-2}}
const block={'Defend scorer':{alliesShooting:2,alliesAmping:1.5,alliesDefending:-2,lastSeconds:-3}}
const score={Speaker:{alliesDefending:2,alliesStealing:2,lastSeconds:-2}}
const steal={'Steal notes':{alliesShooting:2,alliesAmping:1.5,alliesStealing:-2,lastSeconds:-3}}
const plans=[[ferry,clear,clear],[relay,relay,clear],[guarded,guard,clear],[fill,burst,burst],[block,score,score],[steal,score,score]]

function capability(role,r){
 if(role.Ferry)return r.passAccuracy**2
 if(role===fill)return r.ampTime?r.ampAccuracy/(1+r.ampTime):0
 if(role===block||role===guard||role===steal)return r.speed*r.acceleration
 return r.shotRange*r.accuracy
}

function groupProposal(members,random){
 if(members.length<2||members.length>3)return null
 const plan=plans[Math.floor(random()*plans.length)],strength=.8+random()*1.2
 const pool=members.map((_,i)=>i),strategies=[]
 for(const role of plan.slice(0,members.length)){
  const odds=pool.map(i=>capability(role,members[i].robot))
  const total=odds.reduce((a,b)=>a+b,0)
  if(!total)return null
  let draw=random()*total
  const [i]=pool.splice(odds.findIndex(p=>(draw-=p)<0),1)
  const {robot,strategy}=members[i]
  const policy=strategy.policy?upgradePolicy(strategy.policy):imitate(robot,strategy.tuning,random)
  let changed=false
  for(const [action,deltas] of Object.entries(role)){
   const row=crescendoActions.indexOf(action)*crescendoFeatures.length
   for(const [feature,delta] of Object.entries(deltas)){
    const k=row+crescendoFeatures.indexOf(feature),before=policy.weights[k]
    policy.weights[k]=Math.max(-20,Math.min(20,before+strength*delta))
    if(policy.weights[k]!==before)changed=true
   }
  }
  if(!changed)return null
  strategies[i]={policy}
 }
 return strategies
}

export const crescendoTraining={
 version:2024,name:'CRESCENDO',project:crescendo,trials:36,confidence:1,mutation:8,hallRounds:60,hallWinRate:.55,
 actions:crescendoActions,featureCount:crescendoFeatures.length,savedFeatureCount:30,
 policyKey:'learnedCrescendoPolicy',initialPolicy:newCrescendoPolicy,validPolicy:validCrescendoPolicy,upgradePolicy,imitate,
 groups:{perGeneration:4,trioShare:.25,complementary:.5},groupProposal,
 tuningKey:'crescendoTuning',tuningNames:['Amp focus','Defense','Ferry'],defaultTuning:[.5,.35,.5],
 prepareRobot(robot){
  const copy=structuredClone(robot)
  checkCrescendo({...crescendo,robots:Array(6).fill(copy)})
  return copy
 },
 simulate:simulateCrescendo,
 presets:()=>structuredClone(crescendoRobots),
 describe:robot=>robot.role+' · '+(robot.speed/.3048).toFixed(1)+' ft/s · '+(robot.shotRange/.3048).toFixed(1)+' ft shots'+
  (robot.movingShot?' · Moving shots':'')+(robot.trapChance>=.5?' · Trap':''),
 // [title, points, [[label, count, points], ...]] for the results overview.
 resultSections({results},s){
  const r=results[s],n=r.notes
  return [
   ['AUTO',r.leave+r.autoNotes,[['LEAVE',r.leave/2,r.leave],['SPEAKER notes',n.autoSpeaker,n.autoSpeaker*5],['AMP notes',n.autoAmp,n.autoAmp*2]]],
   ['TELEOP',r.teleopNotes,[['Amplified SPEAKER notes',n.amplified,n.amplified*5],['Normal SPEAKER notes',n.speaker,n.speaker*2],['AMP notes',n.amp,n.amp],['Amplification cycles',r.amplifications]]],
   ['STAGE',r.stage,[['ONSTAGE',r.onstage],['HARMONY',r.harmonyCount],['TRAP',n.trap]]],
   ['Opponent fouls',r.credit,[]]
  ]
 },
 boundaries:crescendoBoundaries,teleopTick:181,
 phase:(_,tick)=>crescendoPhase(tick),
 clock:crescendoClock,
 replay:crescendoReplay
}
