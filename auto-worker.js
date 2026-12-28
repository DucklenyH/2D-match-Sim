import {simulateSeason} from './match2026.js'
import {routine,varyPath} from './auto.js'

self.onmessage=({data:{project,index,side:tuneSide,seeds,task}})=>{
 try{
  if(task==='lineup'){
   postMessage(tuneLineup(project,tuneSide,seeds))
   return
  }
  const robot=project.robots[index],side=Number(index>=3),seed=project.seed
  let state=seed
  const random=()=>((state=(Math.imul(state,1664525)+1013904223)>>>0)/4294967296)
  const original=robot.autoPath??routine(robot,index)
  function evaluate(path,start,n){
   robot.autoPath=path
   let score=0
   for(let j=0;j<n;j++){
    project.seed=(seed+start+j)%2147483648
    score+=simulateSeason(project,false,true).score[side]
   }
   return score/n
  }
  let best=original,value=evaluate(best,0,4)
  for(let round=0;round<4;round++){
   const parent=best
   for(let i=0;i<6;i++){
    const path=varyPath(parent,random),v=evaluate(path,0,4)
    if(v>value){best=path;value=v}
   }
   postMessage({progress:round+1})
  }
  const before=evaluate(original,100,10),after=evaluate(best,100,10)
  postMessage({before,after,path:after>before?best:null})
 }catch(e){postMessage({error:e.message})}
}

function tuneLineup(project,side,seeds){
 const first=side*3,initial=project.seed
 let state=(initial^Math.imul(side+1,0x6f4a26db))>>>0
 let trials=0
 const random=()=>((state=(Math.imul(state,1664525)+1013904223)>>>0)/4294967296)
 function evaluate(){
  let points=0,margin=0
  for(let j=0;j<seeds;j++){
   const seed=(initial+j)%2147483648
   const {score}=simulateSeason({...project,seed},false,true)
   points+=score[side]
   margin+=score[side]-score[1-side]
   trials++
  }
  return {points:points/seeds,margin:margin/seeds}
 }
 const original=evaluate(),routes=[]
 let best=original
 for(let i=first;i<first+3;i++){
  const robot=project.robots[i],before=best
  const savedPath=robot.autoPath
  const originalPath=savedPath??routine(robot,i)
  let path=originalPath
  if(!robot.auto||robot.orders?.some(order=>order.t===0)){
   routes.push({status:!robot.auto?'AUTO off':'Kickoff override',points:0,margin:0})
   continue
  }
  for(let attempt=0;attempt<6;attempt++){
   const candidate=attempt===0?routine(robot,i):varyPath(path.length?path:routine(robot,i),random)
   if(JSON.stringify(candidate)===JSON.stringify(path))continue
   robot.autoPath=candidate
   const result=evaluate()
   if(result.margin>best.margin||(result.margin===best.margin&&result.points>best.points)){
    best=result
    path=candidate
   }
  }
  if(path!==originalPath)robot.autoPath=path
  else if(savedPath===undefined)delete robot.autoPath
  else robot.autoPath=savedPath
  routes.push({status:path!==originalPath?'Tuned':'Kept',points:best.points-before.points,margin:best.margin-before.margin})
 }
 return {team:project.robots.slice(first,first+3),routes,before:original,after:best,trials}
}
