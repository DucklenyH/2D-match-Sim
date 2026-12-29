// Small, inspectable contextual policies. Training uses this simulator's outcomes only.
// Version 1 is the original six-action policy. Version 2 adds explicit CORAL levels,
// supply choices, opponent-side ALGAE and defensive jobs. Both keep working.
export const reefActions=['CORAL cycle','ALGAE collection','PROCESSOR','NET','Defense','Cage return']
export const reefFeatureCount=11
export const reefPlayActions=['Score L4','Score L2 / L3','Score L1','Station CORAL','Floor CORAL','Clear own ALGAE',
 'Loose ALGAE','Raid ALGAE','NET','PROCESSOR','Defend scorer','Block station','Climb']
export const reefPlayFeatures=['bias','timeLeft','lateGame','climbDue','climbOverdue','coral','algae','openL4','openMid',
 'ownAlgae','looseAlgae','rivalAlgae','floorCoral','supply','lead','partnersCoral','partnersAlgae','partnerRaiding',
 'rivalCarriers','targetNear','fieldX']
const shapes={1:[reefActions.length,reefFeatureCount],2:[reefPlayActions.length,reefPlayFeatures.length]}
export function newReefPolicy(role='Balanced'){
 const weights=Array(reefActions.length*reefFeatureCount).fill(0)
 weights[0]=role==='Coral specialist'?2:1
 weights[reefFeatureCount]=role==='Algae specialist'?2:.6
 weights[2*reefFeatureCount]=.5
 weights[4*reefFeatureCount]=role==='Defense'?1.5:-.5
 weights[5*reefFeatureCount]=-.5
 weights[5*reefFeatureCount+7]=1.5
 return {version:1,episodes:0,weights}
}
// Hand-set starting weights that already play a sensible scoring cycle. `targetNear` is
// different for every action: 1 when that action's target is beside the robot, 0 far away.
const start={
 'Score L4':{bias:3,targetNear:.5},
 'Score L2 / L3':{bias:2.6,targetNear:.5},
 'Score L1':{bias:1.6,targetNear:.6,openMid:-.6},
 'Station CORAL':{bias:1.1,targetNear:.7,partnersAlgae:.2},
 'Floor CORAL':{bias:1.3,targetNear:1,partnersAlgae:.2},
 'Clear own ALGAE':{bias:.9,targetNear:1.2,ownAlgae:.5,openMid:.3,partnersAlgae:-.9,coral:-1.5},
 'Loose ALGAE':{bias:.6,targetNear:1.4,partnersAlgae:-.6,coral:-1.5},
 'Raid ALGAE':{bias:-.2,targetNear:.8,rivalAlgae:.6,ownAlgae:-1,openMid:-.6,partnerRaiding:-1,coral:-2},
 'NET':{bias:3.2,targetNear:.6},
 'PROCESSOR':{bias:1.2,targetNear:.8},
 'Defend scorer':{bias:-.8,rivalCarriers:.4,lead:.3,openMid:-.3},
 'Block station':{bias:-1.2,lead:.3},
 'Climb':{bias:-4,climbDue:4,climbOverdue:7}
}
export function newReefPlayPolicy(random=()=>.5){
 const width=reefPlayFeatures.length
 const weights=Array.from({length:reefPlayActions.length*width},()=>(random()+random()-1)*.06)
 for(const [action,values] of Object.entries(start))for(const [name,value] of Object.entries(values))
  weights[reefPlayActions.indexOf(action)*width+reefPlayFeatures.indexOf(name)]+=value
 return {version:2,episodes:0,weights}
}
// Carries a version 1 policy's action preferences into the richer action set. The old
// features do not all exist any more, so this is a starting point, not an exact copy.
export function upgradeReefPolicy(policy){
 if(policy.version===2)return structuredClone(policy)
 const next=newReefPlayPolicy(),width=reefPlayFeatures.length,from=newReefPolicy()
 const shared=[[0,'bias'],[1,'timeLeft',-1],[2,'lead'],[3,'ownAlgae'],[5,'coral'],[6,'algae'],[7,'lateGame'],[8,'partnersAlgae'],[9,'partnersCoral'],[10,'fieldX']]
 const groups=[['Station CORAL','Floor CORAL'],['Clear own ALGAE','Loose ALGAE'],['PROCESSOR'],['NET'],['Defend scorer'],['Climb']]
 groups.forEach((names,a)=>{for(const name of names)for(const [k,feature,sign=1] of shared){
  const j=reefPlayActions.indexOf(name)*width+reefPlayFeatures.indexOf(feature)
  next.weights[j]=Math.max(-12,Math.min(12,next.weights[j]+sign*(policy.weights[a*reefFeatureCount+k]-from.weights[a*reefFeatureCount+k])))
 }})
 return {...next,episodes:policy.episodes}
}
export function validReefPolicy(policy){
 const shape=shapes[policy?.version],limit=policy?.version===2?20:12
 return !!shape&&Number.isInteger(policy.episodes)&&policy.episodes>=0&&Array.isArray(policy.weights)&&
  policy.weights.length===shape[0]*shape[1]&&policy.weights.every(w=>Number.isFinite(w)&&Math.abs(w)<=limit)
}
// `near` optionally replaces the version 2 `targetNear` feature with a value per action.
export function reefChoice(policy,features,mask,random,near,actionOnly=false){
 const [actions,width]=shapes[policy.version],slot=near?reefPlayFeatures.indexOf('targetNear'):-1,scores=Array(actions)
 let max=-Infinity,action=-1
 for(let a=0;a<actions;a++){
  if(!mask[a]){scores[a]=-Infinity;continue}
  let n=0
  for(let k=0;k<width;k++)n+=(k===slot?near[a]:features[k])*policy.weights[a*width+k]
  scores[a]=n
  if(n>max){max=n;action=a}
 }
 if(!Number.isFinite(max))return null
 if(actionOnly&&!random)return {action}
 let sum=0
 const probabilities=scores.map(s=>{const e=Number.isFinite(s)?Math.exp(s-max):0;sum+=e;return e}).map(n=>n/sum)
 if(random){let draw=random();for(let i=0;i<actions;i++){draw-=probabilities[i];if(draw<=0){action=i;break}}}
 return {action,features:[...features],probabilities,...(near?{near:[...near]}:{})}
}
export function updateReefPolicy(policy,traces,reward,baseline){
 const [actions,width]=shapes[policy.version],slot=reefPlayFeatures.indexOf('targetNear'),limit=policy.version===2?20:12
 const scale=.08*(reward-baseline)/Math.sqrt(Math.max(1,traces.length))
 for(const trace of traces)for(let a=0;a<actions;a++)for(let k=0;k<width;k++){
  const x=trace.near&&k===slot?trace.near[a]:trace.features[k]
  const j=a*width+k,gradient=((a===trace.action?1:0)-trace.probabilities[a])*x
  policy.weights[j]=Math.max(-limit,Math.min(limit,policy.weights[j]+scale*gradient))
 }
 policy.episodes++
}
export async function trainReefTeam(base,team,count,play,onProgress,stopped){
 const learner=structuredClone(team),archive=[structuredClone(team)],original=JSON.stringify(base)
 learner.forEach(r=>r.learnedReefPolicy=validReefPolicy(r.learnedReefPolicy)?r.learnedReefPolicy:newReefPolicy(r.role))
 let seed=(base.seed+7717)>>>0,baseline=0
 const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
 for(let episode=0;episode<count;episode++){
  if(stopped())throw Error('Stopped. Incomplete learning results are not ranked.')
  const side=episode%2,foe=episode%3===0?base.robots.slice(3):archive[Math.floor(random()*archive.length)],traces=Array.from({length:3},()=>[])
  const p={...structuredClone(base),seed:(base.seed+300000+episode)%2147483648,robots:side?[...structuredClone(foe),...structuredClone(learner)]:[...structuredClone(learner),...structuredClone(foe)]}
  const result=play(p,false,false,{side,random,onDecision:(i,trace)=>{if(Math.floor(i/3)===side)traces[i%3].push(trace)}})
  const margin=result.score[side]-result.score[1-side],reward=.8*Math.sign(margin)+.2*Math.tanh(margin/40)
  learner.forEach((r,i)=>updateReefPolicy(r.learnedReefPolicy,traces[i],reward,baseline));baseline=.9*baseline+.1*reward
  if((episode+1)%8===0){archive.push(structuredClone(learner));if(archive.length>5)archive.splice(1,1)}
  onProgress(episode+1,count)
  // Yield so navigation, rendering and cancellation remain responsive.
  await new Promise(resolve=>setTimeout(resolve,0))
 }
 if(JSON.stringify(base)!==original)throw Error('Training changed its source project.')
 return learner
}
