// Contextual TELEOP policy: one row of feature weights per activity. The names are
// what drivers did in 2024 playoffs. See CRESCENDO.md for the evidence behind each.
export const crescendoActions=['Collect source','Clean up wing','Collect centre','Steal notes','Speaker','Amplified speaker','Amp','Ferry','Defend scorer','Defend source','Climb','Trap']
export const crescendoFeatures=['bias','homeX','homeY','timeLeft','lastSeconds','scoreMargin','ownBank','ownAmplified','otherAmplified','otherBank',
 'wingNotes','centreNotes','farNotes','nearestWingNote','nearestCentreNote','nearestFarNote','sourceNear','alliesLoaded','alliesStaged','alliesAmping',
 'alliesDefending','alliesFerrying','alliesReceiving','enemiesLoaded','enemiesStaged','nearestEnemy','shotRange','speakerNear','alliesClimbing','sameAction']
const width=crescendoFeatures.length
export const crescendoPolicySize=crescendoActions.length*width

export function validCrescendoPolicy(policy){
 return policy?.version===1&&Number.isInteger(policy.episodes)&&policy.episodes>=0&&Array.isArray(policy.weights)&&
  policy.weights.length===crescendoPolicySize&&policy.weights.every(w=>Number.isFinite(w)&&Math.abs(w)<=20)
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
export function newCrescendoPolicy(random=()=>.5){
 const weights=Array.from({length:crescendoPolicySize},()=>(random()-.5)*.04)
 crescendoActions.forEach((action,a)=>{
  for(const [name,value] of Object.entries({sameAction:.3,...cycle[action]}))weights[a*width+crescendoFeatures.indexOf(name)]+=value
 })
 return {version:1,episodes:0,weights}
}

// features holds every value except the last one, which depends on the action itself.
export function crescendoChoice(policy,features,allowed,previous=-1,random){
 let action=-1,best=-Infinity
 const {weights}=policy,scores=random?[]:null
 for(let a=0;a<crescendoActions.length;a++){
  let score=-Infinity
  if(allowed[a]){
   const row=a*width
   score=a===previous?weights[row+width-1]:0
   for(let k=0;k<width-1;k++)score+=features[k]*weights[row+k]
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
