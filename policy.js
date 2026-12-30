// Hierarchical actor: collect in one of three field regions, shoot, defend, or ferry.
export const policyActions=['Collect home','Shoot','Defend scorer','Defend nearest','Ferry','Collect center','Collect far']
export const policyFeatures=['bias','load','ownHub','otherHub','windowLeft','matchLeft','scoreMargin','homeX','homeY','speed','homeFuel','neutralFuel','farFuel','alliesShooting','enemiesShooting','alliesCollecting','alliesDefending','alliesFerrying','allyLoad','nearestEnemy','turret','capacity','shootRate','loadWhileActive','loadWhileInactive','homeFuelWhileActive','neutralFuelWhileInactive','station','previousCollectHome','previousShoot','previousDefendScorer','previousDefendNearest','previousFerry','previousCollectCenter','previousCollectFar','nearestHomeFuel','nearestCenterFuel','nearestFarFuel']
const legacyActions=['Collect','Shoot','Defend','Ferry']
const legacyFeatures=['bias','load','ownHub','otherHub','windowLeft','matchLeft','scoreMargin','homeX','homeY','speed','homeFuel','neutralFuel','farFuel','alliesShooting','enemiesShooting','alliesCollecting','alliesDefending','alliesFerrying','allyLoad','nearestEnemy','turret','capacity','shootRate','loadWhileActive','loadWhileInactive','homeFuelWhileActive','neutralFuelWhileInactive','station','previousCollect','previousShoot','previousDefend','previousFerry']
const version2Actions=['Collect home','Collect center','Collect far','Shoot','Defend','Ferry']
const version2Features=['bias','load','ownHub','otherHub','windowLeft','matchLeft','scoreMargin','homeX','homeY','speed','homeFuel','neutralFuel','farFuel','alliesShooting','enemiesShooting','alliesCollecting','alliesDefending','alliesFerrying','allyLoad','nearestEnemy','turret','capacity','shootRate','loadWhileActive','loadWhileInactive','homeFuelWhileActive','neutralFuelWhileInactive','station','previousCollectHome','previousCollectCenter','previousCollectFar','previousShoot','previousDefend','previousFerry','nearestHomeFuel','nearestCenterFuel','nearestFarFuel']
export const policySize=policyActions.length*policyFeatures.length
export function validPolicy(p){
 const size=p?.version===1?legacyActions.length*legacyFeatures.length:p?.version===2?version2Actions.length*version2Features.length:p?.version===3?policySize:0
 return size>0&&Number.isInteger(p.episodes)&&p.episodes>=0&&
  Array.isArray(p.weights)&&p.weights.length===size&&p.weights.every(v=>Number.isFinite(v)&&Math.abs(v)<=20)
}
export function newPolicy(random=()=>.5){
 return {version:3,episodes:0,weights:Array.from({length:policySize},()=> (random()-.5)*.04)}
}
export function upgradePolicy(policy){
 if(policy?.version===3)return policy
 const upgraded=newPolicy(()=>.5)
 const sourceActions=policy?.version===1?legacyActions:policy?.version===2?version2Actions:null
 const sourceFeatures=policy?.version===1?legacyFeatures:policy?.version===2?version2Features:null
 if(!sourceActions||policy.weights?.length!==sourceActions.length*sourceFeatures.length)return upgraded
 for(let action=0;action<policyActions.length;action++){
  const legacyName=policyActions[action]
  const sourceActionName=policy.version===1?legacyName.startsWith('Collect')?'Collect':legacyName.startsWith('Defend')?'Defend':legacyName:legacyName==='Defend scorer'||legacyName==='Defend nearest'?'Defend':legacyName
  const legacyAction=sourceActions.indexOf(sourceActionName)
  if(legacyAction<0)continue
  for(let feature=0;feature<policyFeatures.length;feature++){
   const name=policyFeatures[feature]
   const sourceName=policy.version===1&&name.startsWith('previousCollect')?'previousCollect':
    policy.version===1&&name.startsWith('previousDefend')?'previousDefend':
    policy.version===2&&name.startsWith('previousDefend')?'previousDefend':name
   const legacyFeature=sourceFeatures.indexOf(sourceName)
   if(legacyFeature>=0)upgraded.weights[action*policyFeatures.length+feature]=policy.weights[legacyAction*sourceFeatures.length+legacyFeature]
  }
 }
 upgraded.episodes=policy.episodes
 return upgraded
}
export function policyChoice(policy,features,allowed,random,actionOnly=false){
 policy=upgradePolicy(policy)
 const n=policyFeatures.length
 const logits=policyActions.map((_,a)=>allowed[a]?features.reduce((s,x,j)=>s+x*policy.weights[a*n+j],0):-Infinity)
 const high=Math.max(...logits)
 if(actionOnly&&!random&&Number.isFinite(high))return {action:logits.indexOf(high)}
 const probs=logits.map(v=>Number.isFinite(v)?Math.exp(v-high):0),total=probs.reduce((s,p)=>s+p,0)
 if(!total)throw Error('Policy has no available action')
 probs.forEach((_,i)=>probs[i]/=total)
 let action=logits.indexOf(high)
 if(random){let draw=random();action=probs.findIndex(p=>(draw-=p)<0);if(action<0)action=probs.findLastIndex(p=>p>0)}
 return {action,probs}
}
export function reinforce(policy,trace,reward,baseline=0,rate=.06){
 policy=upgradePolicy(policy)
 if(!trace.length)return
 const n=policyFeatures.length,scale=rate*(reward-baseline)/Math.sqrt(trace.length)
 const gradient=Array(policySize).fill(0)
 for(const {features,action,probs} of trace)for(let a=0;a<policyActions.length;a++)for(let j=0;j<n;j++)
  gradient[a*n+j]+=((a===action?1:0)-probs[a])*features[j]
 for(let k=0;k<gradient.length;k++)policy.weights[k]=Math.max(-20,Math.min(20,policy.weights[k]+scale*gradient[k]))
 policy.episodes++
}
