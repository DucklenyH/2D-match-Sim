import {simulate,validate,type Project} from './engine.ts'
export function batch(p:Project,n:number){
  validate(p)
  if(!Number.isInteger(n)||n<1||n>100)throw Error('Request 1–100 matches per chunk')
  return Array.from({length:n},(_,k)=>{
    const seed=(p.seed+k)%2147483648
    const match=simulate({...p,seed},false)
    const {score,bonus,bots,results}=match
    return {seed,score,bonus,results,...('humanPlayers' in match?{humanPlayers:match.humanPlayers}:{}),stats:bots.map(({points,scored,collected,auto,docked,fouls,missed,time})=>({points,scored,collected,auto,docked,fouls,missed,time}))}
  })
}
export function summarize(rows:ReturnType<typeof batch>){
  const n=rows.length, scores=rows.map(r=>r.score[0]).sort((a,b)=>a-b)
  const mean=scores.reduce((a,b)=>a+b,0)/n
  return {n,mean,median:(scores[Math.floor(n/2)]+scores[Math.floor((n-1)/2)])/2,
    sd:n>1?Math.sqrt(scores.reduce((a,b)=>a+(b-mean)**2,0)/(n-1)):null,
    wins:rows.filter(r=>r.score[0]>r.score[1]).length/n,
    // CHARGED UP keeps [Sustainability, Activation, win] on each side.
    bonus:rows.filter(r=>{
      const red=r.bonus[0]
      return Array.isArray(red)?red[0]||red[1]:red
    }).length/n}
}
