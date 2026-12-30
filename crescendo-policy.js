// Contextual TELEOP policy: one row of feature weights per activity. The names are
// what drivers did in 2024 playoffs. See CRESCENDO.md for the evidence behind each.
export const crescendoActions=['Collect source','Clean up wing','Collect centre','Steal notes','Speaker','Amplified speaker','Amp','Ferry','Defend scorer','Defend source','Climb','Trap']
export const crescendoFeatures=['bias','homeX','homeY','timeLeft','lastSeconds','scoreMargin','ownBank','ownAmplified','otherAmplified','otherBank',
 'wingNotes','centreNotes','farNotes','nearestWingNote','nearestCentreNote','nearestFarNote','sourceNear','alliesLoaded','alliesStaged','alliesAmping',
 'alliesDefending','alliesFerrying','alliesReceiving','enemiesLoaded','enemiesStaged','nearestEnemy','shotRange','speakerNear','alliesClimbing','sameAction',
 'incomingPasses','freeReceivers','alliesCollectingWing','unclaimedWing','stealRisk','alliesShooting','alliesStealing','builtInChoice']
const width=crescendoFeatures.length,same=crescendoFeatures.indexOf('sameAction'),legacy=same+1
export const crescendoPolicySize=crescendoActions.length*width

export function validCrescendoPolicy(policy){
 if(policy?.version===2){
  const {adviser,interval}=policy
  if(adviser!==null&&adviser!=='default'&&!(Array.isArray(adviser)&&adviser.length===3&&adviser.every(v=>Number.isFinite(v)&&v>=0&&v<=1)))return false
  if(interval!==(adviser===null?2:.5))return false
 }else if(policy?.version!==1)return false
 return Number.isInteger(policy.episodes)&&policy.episodes>=0&&Array.isArray(policy.weights)&&
  policy.weights.length===crescendoActions.length*(policy.version===1?legacy:width)&&policy.weights.every(w=>Number.isFinite(w)&&Math.abs(w)<=20)
}

export function upgradePolicy(policy){
 if(policy.version===2)return structuredClone(policy)
 const weights=crescendoActions.flatMap((_,a)=>policy.weights.slice(a*legacy,(a+1)*legacy).concat(Array(width-legacy).fill(0)))
 return {...policy,version:2,interval:2,adviser:null,weights}
}

export function imitate(robot,tuning,random=()=>.5){
 // The adviser reads role and hardware from the robot in the match.
 const weights=Array.from({length:crescendoPolicySize},(_,i)=>i%width===width-1?1:(random()-.5)*.002)
 return {version:2,episodes:0,interval:.5,adviser:structuredClone(tuning),weights}
}

// A usable scoring cycle: fill the AMP, stage, shoot while amplified, then climb.
const cycle={
 'Collect source':{bias:.55,sourceNear:.35},
 'Clean up wing':{bias:.35,nearestWingNote:1.1,wingNotes:.3},
 'Collect centre':{bias:.1,nearestCentreNote:1.05,centreNotes:.35},
 'Steal notes':{bias:-.35,nearestFarNote:1,farNotes:.3},
 'Speaker':{bias:.3,ownAmplified:1.2,lastSeconds:.35},
 'Amplified speaker':{ownBank:1.4,ownAmplified:.9,alliesAmping:.6,lastSeconds:-.4},
 'Amp':{bias:1.15,ownBank:-.8,ownAmplified:-1.5,alliesAmping:-.45,lastSeconds:-.8},
 'Ferry':{bias:-.2,homeX:.6,alliesReceiving:.4,wingNotes:-.6},
 'Defend scorer':{bias:-.35,enemiesStaged:.3,otherAmplified:.5,nearestEnemy:.35},
 'Defend source':{bias:-.35},
 'Climb':{bias:-1.2,lastSeconds:4.6},
 'Trap':{bias:-1,lastSeconds:4.8}
}
export function newCrescendoPolicy(random=()=>.5,version=2){
 // Keep the original draw order, even when seeding a whole roster.
 const weights=Array.from({length:crescendoPolicySize},(_,i)=>i%width<legacy?(random()-.5)*.04:0)
 crescendoActions.forEach((action,a)=>{
  for(const [name,value] of Object.entries({sameAction:.3,...cycle[action]}))weights[a*width+crescendoFeatures.indexOf(name)]+=value
 })
 if(version===1)return {version:1,episodes:0,weights:weights.filter((_,i)=>i%width<legacy)}
 return {version:2,episodes:0,interval:2,adviser:null,weights}
}

// sameAction and builtInChoice are one-hot per action. Sum v1 terms in their original order.
export function crescendoChoice(policy,features,allowed,previous=-1,random,advised=-1){
 let action=-1,best=-Infinity
 const {weights}=policy,scores=random?[]:null,stride=policy.version===1?legacy:width
 for(let a=0;a<crescendoActions.length;a++){
  let score=-Infinity
  if(allowed[a]){
   const row=a*stride
   score=a===previous?weights[row+same]:0
   for(let k=0;k<same;k++)score+=features[k]*weights[row+k]
   if(policy.version===2){
    for(let k=legacy;k<width-1;k++)score+=features[k]*weights[row+k]
    if(a===advised)score+=weights[row+width-1]
   }
   if(score>best){best=score;action=a}
  }
  scores?.push(score)
 }
 if(random&&action>=0){
  const odds=scores.map(score=>Math.exp(score-best))
  let draw=random()*odds.reduce((sum,p)=>sum+p,0)
  action=odds.findIndex(p=>(draw-=p)<0)
  if(action<0)action=odds.findLastIndex(p=>p>0)
 }
 return {action}
}
