export function chargedLab(root,project,api,library,save,use){
 const base=structuredClone(project),q=s=>root.querySelector(s)
 root.innerHTML='<section class="pad"><h2>Automatic alliance search · CHARGED UP</h2><p>Search three saved robot designs together, including drive, intake, placement, AUTO commands, GRID preference, and Charge Station timing. Finalists face three opponent lineups on fresh seeds.</p><label>Run size<select id="preset"><option value="8">Quick · 8 candidates</option><option value="24">Normal · 24 candidates</option><option value="80">Massive · 80 candidates</option></select></label><p id="estimate"></p><button id="start" class="primary">Optimize alliance</button><button id="stop" hidden>Stop</button><p id="progress" role="status"></p><div id="results"></div></section>'
 let stop=false,running=false
 const estimate=()=>q('#estimate').textContent=(Number(q('#preset').value)*6+4*18)+' matches: candidate screening plus baseline and three finalists on fresh validation seeds.'
 q('#preset').onchange=estimate;estimate();q('#stop').onclick=()=>{stop=true}
 q('#start').onclick=async()=>{
  if(running)return;running=true;stop=false;q('#start').disabled=true;q('#stop').hidden=false;q('#results').replaceChildren()
  const pool=library();if(!pool.length)pool.push(...base.robots.slice(0,3))
  const opponents=[base.robots.slice(3),base.robots.slice(3).map(r=>({...r,nodePreference:'Top'})),base.robots.slice(3).map(r=>({...r,nodePreference:'Bottom',dock:true,returnAt:20}))]
  const evaluate=async(team,seeds,start)=>{let wins=0,margin=0,n=0;for(let o=0;o<3;o++){
   if(stop)throw Error('Stopped. Incomplete results are not ranked.')
   const p=structuredClone(base);p.robots=[...structuredClone(team),...structuredClone(opponents[o])];p.seed=start+o*100
   const {rows}=await api('batch',p,seeds);for(const r of rows){wins+=r.score[0]>r.score[1]?1:r.score[0]===r.score[1]?.5:0;margin+=r.score[0]-r.score[1];n++}
  }return {rate:100*wins/n,margin:margin/n,n}}
  try{
   let seed=base.seed;const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
   const candidates=[];const count=Number(q('#preset').value)
   for(let k=0;k<count;k++){
    let team=k===0?structuredClone(base.robots.slice(0,3)):Array.from({length:3},()=>({...structuredClone(pool[Math.floor(random()*pool.length)]),nodePreference:['Bottom','Middle','Top'][Math.floor(random()*3)],dock:random()<.75,returnAt:[8,14,20,26][Math.floor(random()*4)]}))
    if(k>0)team.forEach((robot,slot)=>{
     for(const [key,min,max] of [['speed',.5,6],['acceleration',.5,8],['intake',.05,2],['throughput',.2,10],['accuracy',.05,1]]){
      robot[key]=Math.max(min,Math.min(max,robot[key]*(.75+random()*.5)))
     }
     const row=['Bottom','Middle','Top'].indexOf(robot.nodePreference),node=robot.preloadType==='Cube'?[0,4,8][slot]:[1,3,7][slot]
     const pickup=slot===0?0:slot===2?3:random()<.5?1:2
     const secondNode=pickup%2?[0,4,8].filter(n=>n!==node)[slot%2]:[1,2,3,5,6,7].filter(n=>n!==node)[slot]
     const task=random()
     robot.autoPath=[{action:'score',row,node},...(task<.3&&robot.dock?[{action:'dock'}]:task<.45?[]:[{action:'pickup',slot:pickup},{action:'score',row,node:secondNode}])]

    })
    if(k>0){
     if(k>Math.floor(count/3)&&candidates.length){const elites=[...candidates].sort((a,b)=>b.rate-a.rate||b.margin-a.margin).slice(0,3);team=structuredClone(elites[Math.floor(random()*elites.length)].team)}
     const used=new Set(),feed=random()<.5?'Hold for handoff':'Single station feed'
     team.forEach((robot,slot)=>{
      robot.feedPlan=feed
      const path=robot.autoPath
      for(const c of path){
       if(c.action==='pickup'){let pick=Math.floor(random()*4);while(used.has(pick))pick=(pick+1)%4;used.add(pick);c.slot=pick}
       if(c.action==='move'){c.x=Math.max(1.9,Math.min(8,c.x+(random()-.5)*.8));c.y=Math.max(.6,Math.min(7.4,c.y+(random()-.5)*.6))}
      }
      let type=robot.preloadType;const scored=new Set()
      for(const c of path){if(c.action==='pickup')type=c.slot%2?'Cube':'Cone';if(c.action==='score'){const options=type==='Cube'?[0,4,8]:[1,2,3,5,6,7];if(c.row!==0&&(!options.includes(c.node)||scored.has(c.node)))c.node=options.find(n=>!scored.has(n))??options[0];scored.add(c.node)}}
      if(path.length<10&&random()<.55){const at=path.findIndex(c=>c.action==='pickup');if(at>=0)path.splice(at,0,{action:'move',x:4.9+random()*1.2,y:slot===0?3.2+random()*.3:6.95+random()*.35})}
      else{const at=path.findIndex(c=>c.action==='move');if(at>=0&&random()<.5)path.splice(at,1)}
     })
    }
    q('#progress').textContent='Screening alliance '+(k+1)+' of '+count
    candidates.push({team,...await evaluate(team,2,1000)})
   }
   candidates.sort((a,b)=>b.rate-a.rate||b.margin-a.margin)
   q('#progress').textContent='Validating finalists on fresh matches…'
   const baseline=await evaluate(base.robots.slice(0,3),6,10000),finalists=[]
   for(const candidate of candidates.slice(0,3))finalists.push({...candidate,...await evaluate(candidate.team,6,10000)})
   finalists.sort((a,b)=>b.rate-a.rate||b.margin-a.margin)
   for(const [i,result] of finalists.entries()){
    const article=document.createElement('section');article.className='pad';const h=document.createElement('h3');h.textContent='Alliance '+(i+1)+' · '+result.rate.toFixed(1)+'% · '+(result.rate-baseline.rate).toFixed(1)+' percentage points vs current';article.append(h)
    const detail=document.createElement('p');detail.textContent='Human player: '+result.team[0].feedPlan+'. Average score margin: '+result.margin.toFixed(1)+'. '+result.n+' validation matches; small samples can change rank.';article.append(detail)
    for(const robot of result.team){const p=document.createElement('p');p.textContent=robot.name+' · '+(robot.speed*3.28084).toFixed(1)+' ft/s · '+Math.round(robot.accuracy*100)+'% placement accuracy · '+robot.intake+' s intake · '+robot.nodePreference+' row · '+(robot.dock?'Return '+robot.returnAt+' s before end':'Keep scoring');article.append(p)}
    const button=document.createElement('button');button.textContent='Save all three robots';button.onclick=()=>{result.team.forEach(save);button.disabled=true;button.textContent='Saved to Robot Builder'};article.append(button)
    const play=document.createElement('button');play.textContent='Use this alliance';play.onclick=()=>use({...structuredClone(base),robots:[...structuredClone(result.team),...structuredClone(base.robots.slice(3))]});article.append(play);q('#results').append(article)
   }
   q('#progress').textContent='Complete. Rankings describe this model and these opponents; they are not a guarantee of real match performance.'
  }catch(e){q('#progress').textContent=e.message}finally{running=false;q('#start').disabled=false;q('#stop').hidden=true}
 }
}
