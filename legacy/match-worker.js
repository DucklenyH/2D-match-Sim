import {simulateSeason} from '../match2026.js'
self.onmessage=({data})=>{
 try{
  const {score,results,remaining,bots}=simulateSeason(data,false)
  if(remaining+bots.reduce((n,b)=>n+b.load,0)!==504)throw Error('FUEL balance failed')
  self.postMessage([...score,...results.map(r=>r.rp),results[1].credit,results[0].credit])
 }catch(err){self.postMessage({error:err.message})}
}
