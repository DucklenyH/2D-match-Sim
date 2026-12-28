// Small, inspectable contextual policy. Training uses this simulator's outcomes only.
export const reefActions=['CORAL cycle','ALGAE collection','PROCESSOR','NET','Defense','Cage return']
export const reefFeatureCount=11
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
export function validReefPolicy(policy){return policy?.version===1&&Number.isInteger(policy.episodes)&&policy.episodes>=0&&Array.isArray(policy.weights)&&policy.weights.length===reefActions.length*reefFeatureCount&&policy.weights.every(w=>Number.isFinite(w)&&Math.abs(w)<=12)}
export function reefChoice(policy,features,mask,random){
 const scores=reefActions.map((_,a)=>mask[a]?features.reduce((n,x,k)=>n+x*policy.weights[a*reefFeatureCount+k],0):-Infinity),max=Math.max(...scores)
 if(!Number.isFinite(max))return null
 const exp=scores.map(s=>Number.isFinite(s)?Math.exp(s-max):0),sum=exp.reduce((a,b)=>a+b,0),probabilities=exp.map(n=>n/sum)
 let action=scores.indexOf(max)
 if(random){let draw=random();for(let i=0;i<probabilities.length;i++){draw-=probabilities[i];if(draw<=0){action=i;break}}}
 return {action,features:[...features],probabilities}
}
export function updateReefPolicy(policy,traces,reward,baseline){
 const scale=.08*(reward-baseline)/Math.sqrt(Math.max(1,traces.length))
 for(const trace of traces)for(let a=0;a<reefActions.length;a++)for(let k=0;k<reefFeatureCount;k++){
  const j=a*reefFeatureCount+k,gradient=((a===trace.action?1:0)-trace.probabilities[a])*trace.features[k]
  policy.weights[j]=Math.max(-12,Math.min(12,policy.weights[j]+scale*gradient))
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
