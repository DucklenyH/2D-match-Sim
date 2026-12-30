// Contextual TELEOP policy for CRYSTAL CAVERNS (2027): one row of feature weights per activity.
export const crystalActions=[
 'Collect mine','Collect wing','Collect midline','Steal crystal',
 'Cave L2','Cave L1','Classifier','Ferry',
 'Defend scorer','Defend mine','Score gemstone','Defend jewelry','Climb'
]
export const crystalFeatures=[
 'bias','homeX','homeY','timeLeft','beforeEndgame','lastSeconds','inEndgame','scoreMargin',
 'ownClassifier','otherClassifier','classifierDiff','gemstoneAccess','enemyGemstoneThreat',
 'caveL2Open','caveL1Open','matchL2Avail','matchL1Avail',
 'wingCrystals','midCrystals','farCrystals','nearestWing','nearestMid','nearestFar','mineNear',
 'alliesLoaded','alliesClassifier','alliesCave','alliesDefending','alliesFerrying','alliesClimbing','alliesGemstone',
 'incomingPasses','freeReceivers','stealRisk','enemiesLoaded','nearestEnemy','canL2','canGemstone',
 'sameAction','builtInChoice'
]
const width=crystalFeatures.length,same=crystalFeatures.indexOf('sameAction'),builtIn=crystalFeatures.indexOf('builtInChoice')
export const crystalPolicySize=crystalActions.length*width

export function validCrystalPolicy(policy){
 if(policy?.version!==1)return false
 const {adviser,interval}=policy
 if(adviser!==null&&adviser!=='default'&&!(Array.isArray(adviser)&&adviser.length===3&&adviser.every(v=>Number.isFinite(v)&&v>=0&&v<=1)))return false
 if(interval!==(adviser===null?2:.5))return false
 return Number.isInteger(policy.episodes)&&policy.episodes>=0&&Array.isArray(policy.weights)&&
  policy.weights.length===crystalPolicySize&&policy.weights.every(w=>Number.isFinite(w)&&Math.abs(w)<=20)
}

export function upgradeCrystalPolicy(policy){
 return structuredClone(policy)
}

export function imitateCrystal(robot,tuning,random=()=>.5){
 const weights=Array.from({length:crystalPolicySize},(_,i)=>i%width===builtIn?1:(random()-.5)*.002)
 return {version:1,episodes:0,interval:.5,adviser:structuredClone(tuning),weights}
}

const cycle={
 'Collect mine':{bias:.55,mineNear:.35},
 'Collect wing':{bias:.4,nearestWing:1.1,wingCrystals:.3,incomingPasses:.5},
 'Collect midline':{bias:.15,nearestMid:1.05,midCrystals:.35,beforeEndgame:.2},
 'Steal crystal':{bias:-.35,nearestFar:1,farCrystals:.3,beforeEndgame:.2},
 'Cave L2':{bias:.75,canL2:1.2,caveL2Open:.6,matchL2Avail:.5,lastSeconds:-.3},
 'Cave L1':{bias:.45,caveL1Open:.4,matchL1Avail:.4,lastSeconds:.2},
 'Classifier':{bias:.35,classifierDiff:-.7,otherClassifier:.5,beforeEndgame:.5,lastSeconds:-.5},
 'Ferry':{bias:-.25,homeX:.6,freeReceivers:.5,wingCrystals:-.5,beforeEndgame:.3},
 'Defend scorer':{bias:-.35,enemiesLoaded:.3,nearestEnemy:.3,classifierDiff:.3},
 'Defend mine':{bias:-.4,beforeEndgame:.3},
 'Score gemstone':{bias:-1.5,gemstoneAccess:6.5,canGemstone:2,inEndgame:2},
 'Defend jewelry':{bias:-1.6,enemyGemstoneThreat:3.5,inEndgame:1.5},
 'Climb':{bias:-1.8,lastSeconds:5.2,inEndgame:3.0}
}

export function newCrystalPolicy(random=()=>.5){
 const weights=Array.from({length:crystalPolicySize},(_,i)=>i%width<builtIn?(random()-.5)*.04:0)
 crystalActions.forEach((action,a)=>{
  for(const [name,value] of Object.entries({sameAction:.3,...cycle[action]})){
   weights[a*width+crystalFeatures.indexOf(name)]+=value
  }
 })
 return {version:1,episodes:0,interval:2,adviser:null,weights}
}

export function crystalChoice(policy,features,allowed,previous=-1,random,advised=-1){
 let action=-1,best=-Infinity
 const {weights}=policy,scores=random?[]:null
 for(let a=0;a<crystalActions.length;a++){
  let score=-Infinity
  if(allowed[a]){
   const row=a*width
   score=a===previous?weights[row+same]:0
   for(let k=0;k<same;k++)score+=features[k]*weights[row+k]
   if(a===advised)score+=weights[row+builtIn]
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
