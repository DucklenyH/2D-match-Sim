import {display,internal} from './units.js'
import {choices,ranges,outpostPlans,shotLimit,fuelCapacity,effectiveCapacity} from './season.js'
import {draw} from './field.js'
import {replayFrame} from './motion.js'

const comparisonBatchSize=16

export function seasonStats(rows,baseline,metrics){
 const n=rows.length
 const avg=fn=>rows.reduce((sum,r,i)=>sum+fn(r,i),0)/n
 const delta=(r,i)=>r.score[0]-baseline[i].score[0]
 const mean=avg(delta)
 const err=Math.sqrt(avg((r,i)=>(delta(r,i)-mean)**2)/(n-1))
 const data={'Red FUEL':avg(r=>r.results[0].fuel).toFixed(1),'Red TOWER':avg(r=>r.results[0].tower).toFixed(1),'Foul cost':avg(r=>r.results[1].credit).toFixed(1),'Avg RP':avg(r=>r.results[0].rp).toFixed(2)}
 ;['Energized','Supercharged','Traversal'].forEach((name,j)=>data[name]=(100*avg(r=>+r.results[0].bonus[j])).toFixed(1)+'%')
 if(rows!==baseline){
  data['Paired change']=mean.toFixed(1)
  data['Change SE']=n>1?err.toFixed(2):'—'
 }
 return metrics(data)
}

const capabilities=[
 ['throughput','Shooting rate','shots/s'],
 ['accuracy','Shot accuracy','%'],
 ['speed','Drive speed','ft/s'],['acceleration','Acceleration','ft/s²'],
 ['dockTime','Climb time','s'],
 ['movingShotSpeed','Moving shot limit','ft/s']
]

const settings=[...capabilities,
 ['size','Bumper width','in'],['height','Stowed height','in'],['skill','Driver speed factor',''],
 ['preload','Preloaded FUEL','FUEL'],['failure','Failure probability',''],['recovery','Recovery time','s'],
 ['level','Climb level',''],['dockChance','Climb probability',''],['returnAt','TELEOP return lead','s'],['autoReturn','AUTO return lead','s']]
const limits={...ranges,movingShotSpeed:[0,3]}
const strategies={role:choices.role,route:choices.route,source:choices.source,autoClimb:[false,true],turret:[false,true],teleopTuning:[[.25,.25,.25],[.75,.25,.75],[.4,.85,.4],[.7,.6,.2],[.3,.35,.9]]}
const names=Object.fromEntries(settings.map(([key,name])=>[key,name]))
Object.assign(names,{role:'TELEOP strategy',route:'Crossing',source:'FUEL source',auto:'Runs AUTO',autoClimb:'AUTO climb',turret:'Rotating turret',teleopTuning:'Learned decisions'})
const round=(wins,total)=>(100*wins/total).toFixed(1)
const deltaText=(wins,total)=>(wins>0?'+':'')+round(wins,total)+'%'
const rateMeter=(wins,total)=>'<div class="rate-meter"><meter min="0" max="'+total+'" value="'+wins+'"></meter><b>'+round(wins,total)+'%</b></div>'
function winInterval(wins,total){
 const z=1.96,p=wins/total,z2=z*z,den=1+z2/total
 const center=(p+z2/(2*total))/den,spread=z*Math.sqrt((p*(1-p)+z2/(4*total))/total)/den
 return [Math.max(0,center-spread)*100,Math.min(1,center+spread)*100].map(value=>value.toFixed(1)+'%')
}
const searchRunKey='rebuilt.searchRuns.v1'
function savedSearchRuns(){try{const data=JSON.parse(localStorage.getItem(searchRunKey)??'[]');return Array.isArray(data)?data:[]}catch{return []}}
function savedRunPanel(runs){
 if(!runs.length)return '<p data-saved-empty>No saved search runs yet.</p>'
 return resultsTable(['Saved run','Matches · opponent lineups','Win rate · 95% range','Avg. margin','Human-player plan','Best alliance','Replay / remove'],runs.map(run=>[
  escapeText(new Date(run.created).toLocaleString()),run.matches+' · '+run.opponents,run.winRate+'% · '+run.interval[0]+'–'+run.interval[1],run.margin+' pts',
  escapeText(run.plan),escapeText(run.robots.map(robot=>robot.name).join(' · ')),
  '<button type="button" data-run-replay="'+escapeText(run.id)+'">Replay</button> <button type="button" data-run-delete="'+escapeText(run.id)+'" aria-label="Delete saved search run">Delete</button>'
 ]))
}
const rank=(a,b)=>b.wins-a.wins||b.ties-a.ties||b.margin-a.margin
const escapeText=value=>String(value).replace(/[&<>]/g,char=>({'&':'&amp;','<':'&lt;','>':'&gt;'}[char]))
const publicValue=(key,value)=>key==='accuracy'?Number((value*100).toFixed(3)):display(key,value)
function format(key,value){
 if(key==='capacity')return value+' FUEL · size-derived'
 if(key==='teleopTuning')return value?'Tempo '+Math.round(value[0]*100)+'% · defense '+Math.round(value[1]*100)+'% · raid '+Math.round(value[2]*100)+'%':'Default'
 if(key==='turret'&&value===undefined)return 'Off'
 if(typeof value==='boolean')return value?'On':'Off'
 if(key==='movingShotSpeed'&&value===0)return 'Off'
 const unit=settings.find(setting=>setting[0]===key)?.[2]
 return typeof value==='number'?publicValue(key,value)+(unit?' '+unit:''):escapeText(value)
}
function resultsTable(headers,rows){
 return '<div class="result-table"><table><thead><tr>'+headers.map(h=>'<th>'+h+'</th>').join('')+'</tr></thead><tbody>'+rows.map(row=>'<tr>'+row.map(value=>'<td>'+value+'</td>').join('')+'</tr>').join('')+'</tbody></table></div>'
}

export function setupCombinationSearch(section,project,api,getLibrary,saveBuild,saveAlliance,onReplay=()=>{}){
 const presets=[['Quick',24,1,3,64],['Normal',96,2,8,512],['Massive',1200,5,24,4096]]
 section.className='build-search'
 const rangeRows=settings.map(([key,label,unit])=>{
  const [low,high,integer]=limits[key],min=publicValue(key,low),max=publicValue(key,high)
  return '<tr data-axis="'+key+'"><td><input type="checkbox" checked aria-label="Test '+label+'"></td><th>'+label+(unit?' ('+unit+')':'')+'</th>'+[min,max].map((value,i)=>'<td><input type="number" required aria-label="'+label+(i?' maximum':' minimum')+'" min="'+min+'" max="'+max+'" step="'+(integer?'1':'any')+'" value="'+value+'"></td>').join('')+'</tr>'
 }).join('')
 section.innerHTML='<h3>Automatic build search</h3><p>Search coordinated upgrades across all three robots, tune finalist AUTO routes, then train when to collect from home, midfield, or the far side, shoot, defend a scoring robot or nearby opponent, and ferry FUEL. Candidates use paired seeds against a fixed benchmark set; the winner gets a separate check against fresh lineups. Results include confidence, learning progress, strategy diversity, and replayable decision reasons. FUEL capacity is estimated from bumper width and stowed height, so the search varies robot size instead of an independent capacity number.</p>'+
 '<div class="search-presets">'+presets.map(([name])=>'<button type="button"><b>'+name+'</b><span></span></button>').join('')+'<button type="button" data-custom><b>Custom</b><span>Choose your match counts</span></button></div>'+
 '<details><summary>Upgrade ranges</summary><p>Uncheck a setting to keep its current value.</p><table><tr><th>Test</th><th>Capability</th><th>Minimum</th><th>Maximum</th></tr>'+rangeRows+'</table></details>'+
 '<div class="grid" data-custom-settings hidden><label>Build budget<input type="number" required min="1" max="5000" value="96" data-budget></label><label>Search seeds per opponent<input type="number" required min="1" max="100" value="2" data-screen></label><label>Validation seeds per opponent<input type="number" required min="1" max="250" value="8" data-seeds></label><label>Self-play matches per finalist<input type="number" required min="4" max="20000" value="512" data-learning></label></div>'+
 '<p data-estimate></p><div class="row"><button type="button" class="primary" data-search>Search builds</button><button type="button" data-stop hidden>Stop search</button><span role="status"></span></div><div data-ranking></div>'
 const find=s=>section.querySelector(s),fields=['budget','screen','seeds','learning'].map(key=>find('[data-'+key+']'))
 const presetButtons=[...section.querySelectorAll('.search-presets button:not([data-custom])')]
 const custom=find('[data-custom]'),customSettings=find('[data-custom-settings]')
 let selectedPreset=1,customValues=fields.map(el=>el.value)
 const active=()=>[...section.querySelectorAll('[data-axis]')].filter(row=>row.querySelector('input').checked)
 function counts([budget,screen,n,learning]){
  const axes=active()
  const finalists=Math.min(2,Math.max(0,budget-1))
  const validation=Math.min(250,Math.max(n,screen*4,12))
  const screening=2*budget*screen
  const trained=finalists+1,policyValidation=Math.min(100,n)
  return screening+trained*(learning+72*policyValidation)+8*screen*trained+3*validation*(4+trained*(3*(axes.length+Object.keys(strategies).length)+4))+24*validation
 }
 function estimate(){
  const values=fields.map(el=>+el.value)
  presetButtons.forEach((button,i)=>{
   const preset=presets[i].slice(1)
   button.setAttribute('aria-pressed',String(i===selectedPreset))
   button.querySelector('span').textContent=(preset[0]*preset[1]*2).toLocaleString()+' screening · up to '+counts(preset).toLocaleString()+' total'
  })
  const finalists=Math.min(2,Math.max(0,values[0]-1))
  const autoMax=finalists?19*(finalists+3)*Math.min(4,Math.max(2,values[1])):0
  find('[data-estimate]').textContent=values.every(value=>Number.isInteger(value)&&value>=1)?
   'Up to '+counts(values).toLocaleString()+' full matches and '+autoMax.toLocaleString()+' AUTO previews, including '+values[3].toLocaleString()+' self-play training matches for each of '+(finalists+1)+' finalists.':
   'Enter valid match settings to calculate the estimate.'
 }
 presetButtons.forEach((button,i)=>button.onclick=()=>{
  if(selectedPreset===-1)customValues=fields.map(el=>el.value)
  selectedPreset=i;customSettings.hidden=true;custom.setAttribute('aria-pressed','false')
  fields.forEach((el,j)=>el.value=presets[i][j+1]);estimate()
 })
 custom.setAttribute('aria-pressed','false')
 custom.onclick=()=>{
  if(selectedPreset===-1)return
  selectedPreset=-1;customSettings.hidden=false;custom.setAttribute('aria-pressed','true')
  fields.forEach((el,j)=>el.value=customValues[j]);estimate()
 }
 section.addEventListener('input',estimate)
 estimate()
 const start=find('[data-search]'),stop=find('[data-stop]'),status=find('[role=status]'),output=find('[data-ranking]')
 let cancelled=false,stopTuning
 stop.onclick=()=>{cancelled=true;stopTuning?.();stop.disabled=true;status.textContent='Stopping after the current batch…'}
 start.onclick=async()=>{
  const axes=active(),inputs=[...fields,...axes.flatMap(row=>[...row.querySelectorAll('input[type=number]')])]
  const invalid=inputs.find(el=>!el.validity.valid)
  if(invalid){if(invalid.closest('details'))invalid.closest('details').open=true;invalid.reportValidity();return}
  const [budget,screen,n,learningMatches]=fields.map(el=>+el.value)
  const normalize=robot=>{
   const normalized={...robot}
   if(normalized.storageLimit!==undefined)normalized.storageLimit=Math.min(normalized.storageLimit,fuelCapacity(normalized))
   normalized.capacity=effectiveCapacity(normalized)
   normalized.preload=Math.min(normalized.preload,normalized.capacity)
   return normalized
  }
  const bases=project.robots.slice(0,3).map(r=>normalize({...r,movingShotSpeed:r.movingShotSpeed??0,throughput:Math.min(r.throughput,shotLimit(r))}))
  const levels={}
  for(const row of axes){
   const key=row.dataset.axis,[min,max,integer]=limits[key]
   const [low,high]=[...row.querySelectorAll('input[type=number]')].map(el=>+el.value)
   if(low>high){status.textContent=names[key]+' minimum must be at most its maximum.';return}
   const convert=v=>v===publicValue(key,min)?min:v===publicValue(key,max)?max:key==='accuracy'?v/100:internal(key,v)
   const lo=convert(low),hi=convert(high)
   levels[key]=[...new Set([0,.25,.5,.75,1].map(f=>integer?Math.round(lo+(hi-lo)*f):lo+(hi-lo)*f))]
  }
  const keys=[...Object.keys(levels),...Object.keys(strategies)]
  const configKey=robot=>JSON.stringify([...keys.map(key=>robot[key]),robot.policy??null,robot.learnedPolicy??null])
  const id=({team})=>JSON.stringify(team.map(configKey))
  const compatible=r=>r.capacity===effectiveCapacity(r)&&r.throughput<=shotLimit(r)&&r.preload<=r.capacity&&(r.height<=.5652||r.route!=='Trench')
  const pool=new Map()
  const current={team:bases}
  const firstPass=Math.min(budget,Math.max(1,budget-Math.floor(budget/4)))
  function add(team,limit){
   const candidate={team},key=id(candidate)
   if(pool.size<limit&&team.every(compatible)&&!pool.has(key))pool.set(key,candidate)
  }
  add(bases,firstPass)
  let seed=project.seed
  function pick(values){
   seed=(Math.imul(seed,1664525)+1013904223)>>>0
   return values[Math.floor(seed/4294967296*values.length)]
  }
  const hardware=Object.entries(levels)
  const dimensions=[...hardware,...Object.entries(strategies)]
  function varyTeam(team,dense){
   return team.map(robot=>{
    const next={...robot}
    const selected=dense?dimensions:dimensions.filter(()=>pick([true,false,false,false]))
    if(!dense&&hardware.length&&!selected.some(([key])=>key in levels))selected.push(pick(hardware))
    for(const [key,values] of selected){
     if(robot.learnedPolicy&&['role','teleopTuning'].includes(key))continue
     next[key]=pick(values)
     if(key==='teleopTuning'){
      const parent=robot.teleopTuning??next.teleopTuning
      next.teleopTuning=parent.map((value,i)=>pick([value,next.teleopTuning[i],.2,.5,.8]))
      delete next.policy
     }
    }
    if(next.throughput>shotLimit(next)){
     const rates=levels.throughput?.filter(value=>value<=shotLimit(next))
     if(rates?.length)next.throughput=pick(rates)
     else if(!levels.throughput)next.turret=robot.turret
    }
    if(next.height>.5652&&next.route==='Trench')next.route='Bump'
    const sized=normalize(next)
    if(levels.preload)sized.preload=Math.min(sized.capacity,next.preload)
    return sized
   })
  }
  // Start with coordinated reactive policies, then mix and refine hardware and priorities.
  add(bases.map((robot,i)=>normalize(robot.learnedPolicy?robot:{...robot,teleopTuning:strategies.teleopTuning[i],policy:undefined})),firstPass)
  // Cover meaningful team-level combinations before spending budget on local refinement.
  // Each coordinate sweep changes one robot's hardware at a time so effects stay attributable;
  // joint mutations then test synergies across all three robots.
  for(const robotIndex of [0,1,2])for(const [key,values] of hardware){
   if(pool.size>=firstPass)break
   for(const value of values){
    const team=bases.map((robot,i)=>i===robotIndex?normalize({...robot,[key]:value}):robot)
    if(key==='size'||key==='height')team[robotIndex].preload=Math.min(team[robotIndex].capacity,team[robotIndex].preload)
    if(team[robotIndex].height>.5652&&team[robotIndex].route==='Trench')team[robotIndex].route='Bump'
    if(team.every(compatible))add(team,firstPass)
    if(pool.size>=firstPass)break
   }
  }
  for(let i=0;i<budget*60&&pool.size<firstPass;i++)add(varyTeam(bases,i%2===0),firstPass)
  const blue=project.robots.slice(3),library=getLibrary(),roster=library.length?library:blue
  const lineup=(roles,shift,robots=blue)=>roles.map((role,i)=>{
   const robot={...robots[(i+shift)%robots.length],role}
   delete robot.policy
   delete robot.orders
   return robot
  })
  const training=[blue,lineup(['Rapid','Cycle','Rapid'],0)]
  const trainingLeague=[...training,lineup(['Rapid','Defense','Stockpile'],1,roster),lineup(['Overrun','Cycle','Relay'],2,roster)]
  const opponentDesigns=[lineup(['Defense','Hybrid','Cycle'],1),lineup(['Stockpile','Overrun','Raid'],2,roster),lineup(['Cycle','Hybrid','Relay'],0,roster)]
  const baseOutpost=project.outpost??[outpostPlans[0],outpostPlans[0]]
  let played=0,autoTrials=0
  async function tuneTeam(red,blue,side,offset,stage){
   if(cancelled)throw Error('Search stopped.')
   status.textContent=stage+' · '+autoTrials.toLocaleString()+' AUTO previews'
   const worker=new Worker('/auto-worker.js',{type:'module'})
   try{
    const tuned=await new Promise((resolve,reject)=>{
     stopTuning=()=>reject(Error('Search stopped.'))
     worker.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data)
     worker.onerror=event=>reject(Error(event.message||'AUTO tuning failed.'))
     worker.postMessage({task:'lineup',project:{...project,seed:(project.seed+offset)%2147483648,robots:[...red,...blue]},side,seeds:Math.min(4,Math.max(2,screen))})
    })
    autoTrials+=tuned.trials
    return tuned
   }finally{stopTuning=null;worker.terminate()}
  }
  async function evaluate(candidate,foes,count,offset,stage,plan=candidate.plan??baseOutpost[0]){
   const result={...candidate,plan,wins:0,ties:0,margin:0,by:[],outcomes:[],human:{released:0,thrown:0,scored:0}}
   for(const [i,opponent] of foes.entries()){
    let wins=0
    for(let j=0;j<count;j+=comparisonBatchSize){
     if(cancelled)throw Error('Search stopped.')
     status.textContent=stage+' · '+played.toLocaleString()+' matches'
     const seed=(project.seed+offset+i*10000+j)%2147483648
     const {rows}=await api('batch',{...project,seed,robots:[...candidate.team,...opponent],outpost:[plan,baseOutpost[1]]},Math.min(comparisonBatchSize,count-j))
     played+=rows.length
     for(const row of rows){
      const {score,humanPlayers}=row
      const human=humanPlayers?.[0]
      if(human)for(const key of Object.keys(result.human))result.human[key]+=human[key]
      const margin=score[0]-score[1]
      wins+=Number(margin>0);result.ties+=Number(margin===0);result.margin+=margin
      result.outcomes.push({opponent:i,seed:row.seed,win:margin>0})
     }
    }
    result.by.push(wins);result.wins+=wins
   }
   if(cancelled)throw Error('Search stopped.')
   return result
  }
  async function learnTeam(team,index,foes,heldouts){
   if(cancelled)throw Error('Search stopped.')
   const worker=new Worker('/learn-worker.js',{type:'module'})
   const previous=played
   try{
    return await new Promise((resolve,reject)=>{
     stopTuning=()=>reject(Error('Search stopped.'))
     worker.onerror=event=>reject(Error(event.message||'Self-play failed.'))
     worker.onmessage=({data})=>{
      if(data.progress){
       played=previous+data.progress.completed
       status.textContent='Learning finalist '+(index+1)+' strategies · '+data.progress.stage+' · '+played.toLocaleString()+' matches'
      }else if(data.error)reject(Error(data.error))
      else{played=previous+data.result.matches;resolve(data.result)}
     }
     worker.postMessage({project:{...project,seed:(project.seed+700000)%2147483648,robots:[...team,...training[1]]},
      settings:{matches:learningMatches,validation:Math.min(100,n),opponents:foes,validationOpponents:heldouts}})
    })
   }finally{stopTuning=null;worker.terminate()}
  }
  cancelled=false;start.disabled=true;stop.hidden=false;stop.disabled=false;output.replaceChildren()
  try{
   const screened=[]
   async function screenPool(){
    for(const candidate of [...pool.values()].slice(screened.length)){
     screened.push(await evaluate(candidate,training,screen,0,'Screening '+(screened.length+1)+' / '+budget))
    }
   }
   await screenPool()
   const leaders=[...screened].sort(rank).slice(0,4)
   // Refine the strongest complete alliances first, retaining both one-robot and
   // coordinated three-robot mutations so team synergies are actually explored.
   for(let i=0;i<budget*60&&pool.size<budget;i++){
    const parent=leaders[i%leaders.length].team
    const candidate=varyTeam(parent,i%3===2)
    if(i%3===0){
     const station=Math.floor(i/3)%3
     candidate[station]={...parent[station],...candidate[station]}
     for(let j=0;j<3;j++)if(j!==station)candidate[j]=parent[j]
    }
    add(candidate,budget)
   }
   await screenPool()
   screened.sort(rank)
   const selected=screened.filter(result=>id(result)!==id(current)).slice(0,2)
   // Keep these deterministic benchmark lineups identical for each search using the same saved robot library.
   const opponents=opponentDesigns
   const validationSeeds=Math.min(250,Math.max(n,screen*4,12))
   const cached=new Map(),total=3*validationSeeds
   async function validate(candidate,stage,plan=candidate.plan??baseOutpost[0]){
    const key=JSON.stringify([candidate.routeGroup??null,id(candidate),plan])
    if(!cached.has(key))cached.set(key,await evaluate(candidate,opponents,validationSeeds,1000000,stage,plan))
    return cached.get(key)
   }
   async function humanResults(candidate){
    const trials=[]
    for(const plan of outpostPlans)trials.push(await validate(candidate,'Validating '+plan,plan))
    return trials
   }
   const baseTrials=await humanResults(current)
   const reference={...baseTrials.find(r=>r.plan===baseOutpost[0]),humanTrials:baseTrials}
   const finalists=[reference]
   for(const [i,candidate] of [current,...selected].entries()){
    const tuned=i===0?{team:current.team,routes:current.team.map(()=>({status:'Kept'}))}:
     await tuneTeam(candidate.team,training[1],0,500000,'Tuning finalist '+(i+1)+' AUTO')
    const learned=await learnTeam(tuned.team,i,trainingLeague,opponentDesigns)
    const built={team:learned.team,routeGroup:i+1,tuned,trainingMatches:learningMatches,learning:{before:learned.before,after:learned.after,actions:learned.actions,robotActions:learned.robotActions,history:learned.history,algorithm:learned.algorithm},originalHardware:i===0}
    const trial=[]
    for(const plan of outpostPlans)trial.push(await evaluate(built,opponents,screen,600000,'Choosing human-player plan',plan))
    const recommended=trial.sort(rank)[0].plan
    const humanTrials=await humanResults(built)
    finalists.push({...humanTrials.find(result=>result.plan===recommended),humanTrials})
   }
   finalists.sort(rank)
   const changed=(robot,base,key)=>JSON.stringify(robot[key])!==JSON.stringify(base[key])||key==='teleopTuning'&&Boolean(robot.policy)!==Boolean(base.policy)
   const effects=[]
   for(const [i,result] of finalists.entries()){
    result.name=result===reference?'Current lineup':result.originalHardware?'Current hardware + self-play':'Alliance '+(i+1)
    for(const [station,robot] of result.team.entries()){
     const base=bases[station]
     for(const key of keys.filter(key=>changed(robot,base,key)&&(!robot.learnedPolicy||!['role','teleopTuning'].includes(key)))){
      const reverted={...robot,[key]:base[key]}
      if(key==='teleopTuning')reverted.policy=base.policy
      const team=result.team.slice()
      team[station]=reverted
      const without=compatible(reverted)?await validate({...result,team},'Measuring setting effects'):null
      effects.push({name:result.name,station,key,before:base[key],value:robot[key],
       delta:without?result.wins-without.wins:null,margin:without?(result.margin-without.margin)/total:null})
     }
    }
   }
   effects.sort((a,b)=>Math.abs(b.delta??0)-Math.abs(a.delta??0)||Math.abs(b.margin??0)-Math.abs(a.margin??0))
   const best=finalists[0]
   const pairedChange=(candidate,baseline)=>{
    const base=new Map(baseline.outcomes.map(row=>[row.opponent+':'+row.seed,row.win?1:0]))
    const deltas=candidate.outcomes.flatMap(row=>{const prior=base.get(row.opponent+':'+row.seed);return prior===undefined?[]:[Number(row.win)-prior]})
    const mean=deltas.reduce((sum,value)=>sum+value,0)/Math.max(1,deltas.length)
    const variance=deltas.length>1?deltas.reduce((sum,value)=>sum+(value-mean)**2,0)/(deltas.length-1):0
    const error=1.96*Math.sqrt(variance/Math.max(1,deltas.length))*100
    return {n:deltas.length,net:deltas.reduce((sum,value)=>sum+value,0),gained:deltas.filter(value=>value>0).length,lost:deltas.filter(value=>value<0).length,
     mean:mean*100,low:Math.max(-100,mean*100-error),high:Math.min(100,mean*100+error)}
   }
   const paired=pairedChange(best,reference)
   // Hold back a second, independently composed lineup set for a final generalization check.
   const freshOpponents=[lineup(['Relay','Raid','Defense'],0,roster),lineup(['Overrun','Hybrid','Stockpile'],1,roster),lineup(['Rapid','Cycle','Hybrid'],2,roster)]
   const freshBest=await evaluate(best,freshOpponents,validationSeeds,3000000,'Fresh-opponent check',best.plan)
   const freshCurrent=await evaluate(reference,freshOpponents,validationSeeds,3000000,'Fresh-opponent check',reference.plan)
   const freshPaired=pairedChange(freshBest,freshCurrent)
   const stressCases=[
    {name:'Accuracy −8 points',apply:team=>team.map(robot=>({...robot,accuracy:Math.max(.05,robot.accuracy-.08)}))},
    {name:'Drive speed and acceleration −10%',apply:team=>team.map(robot=>({...robot,speed:robot.speed*.9,acceleration:robot.acceleration*.9}))},
    {name:'Faster, more accurate opponents',apply:team=>team.map(robot=>({...robot,speed:robot.speed+.7,accuracy:Math.min(.98,robot.accuracy+.05)})),opponentsOnly:true}
   ]
   const robustness=[]
   for(const [index,scenario] of stressCases.entries()){
    const stressFoes=scenario.opponentsOnly?opponents.map(scenario.apply):opponents
    const stressBest={...best,team:scenario.opponentsOnly?best.team:scenario.apply(best.team)}
    const stressCurrent={...reference,team:scenario.opponentsOnly?reference.team:scenario.apply(reference.team)}
    const offset=4000000+index*100000
    const bestRun=await evaluate(stressBest,stressFoes,validationSeeds,offset,'Robustness · '+scenario.name,best.plan)
    const currentRun=await evaluate(stressCurrent,stressFoes,validationSeeds,offset,'Robustness · '+scenario.name,reference.plan)
    robustness.push({name:scenario.name,best:bestRun,current:currentRun,paired:pairedChange(bestRun,currentRun)})
   }
   const confidenceLabel=paired.low>0?'Likely improvement':paired.high<0?'Likely worse':'Unclear · more matches needed'
   const signed=value=>(value>0?'+':'')+value.toFixed(1)
   const record=r=>r.wins+' / '+r.ties+' / '+(total-r.wins-r.ties)
   let html='<h3>Best tested alliance · '+best.name+'</h3><div class="search-findings">'+[
    ['Win rate',round(best.wins,total)+'% · '+record(best)+' W / T / L'],
   ['Average score margin',signed(best.margin/total)+' points'],
   ['Win-rate uncertainty',winInterval(best.wins,total).join('–')+' · 95% Wilson interval'],
   ['Fixed benchmark set',opponents.length+' lineups × '+validationSeeds+' paired seeds · '+total.toLocaleString()+' matches'],
   ['Paired vs. current',signed(paired.mean)+' pp · '+paired.gained+' gained / '+paired.lost+' lost · 95% '+signed(paired.low)+' to '+signed(paired.high)+' pp'],
   ['Confidence',confidenceLabel],
   ['Fresh opponents',signed(freshPaired.mean)+' pp vs current · 95% '+signed(freshPaired.low)+' to '+signed(freshPaired.high)+' pp'],
    ['Compared with current lineup',deltaText(best.wins-reference.wins,total)+' win rate · '+signed((best.margin-reference.margin)/total)+' points']
   ].map(([caption,value])=>'<article><span>'+caption+'</span><b>'+value+'</b></article>').join('')+'</div>'
   html+='<p>'+played.toLocaleString()+' full matches completed. '+(best===reference?'No trained finalist beat the current lineup in this test.':'This finalist combines tested attributes with learned TELEOP decisions.')+' The fixed benchmark set is used to compare every candidate on paired seeds. The fresh-opponent check uses a separate lineup mix. If the paired range crosses zero, treat the result as uncertain.</p>'
   html+='<h3>Robustness check</h3><p>Current lineup and best candidate are paired again under small performance shifts and tougher opponents. These checks show whether the lead survives less favorable conditions; they are stress scenarios, not predictions of a specific event.</p>'+resultsTable(['Scenario','Best win rate','Current win rate','Paired difference · 95% range'],robustness.map(row=>[
    row.name,round(row.best.wins,row.best.n)+'%',round(row.current.wins,row.current.n)+'%',signed(row.paired.mean)+' pp · '+signed(row.paired.low)+' to '+signed(row.paired.high)+' pp'
   ]))
   const strategyOnly=finalists.find(r=>r.originalHardware)?.humanTrials.find(r=>r.plan===baseOutpost[0])
   if(strategyOnly)html+='<p><b>Learning alone with current hardware:</b> '+deltaText(strategyOnly.wins-reference.wins,total)+' win rate, with the original AUTO paths and human-player plan unchanged.</p>'
   const policyRows=finalists.filter(result=>result.learning)
   if(policyRows.length)html+='<h3>What self-play learned</h3><p>Policy-only lift compares the same hardware, AUTO routes, opponents, colors, and seeds before and after training. Decision shares describe how often the learned team chose each job while training. Strategy diversity estimates the effective number of jobs used; a low value can signal that the alliance is over-specialized.</p>'+resultsTable(['Finalist','Policy-only win-rate change','Decision mix','Strategy diversity'],policyRows.map(result=>{
    const learning=result.learning,change=100*(learning.after.wins-learning.before.wins)/learning.after.n
    const actions=learning.actions.map(action=>[action.name,action.count]).sort((a,b)=>b[1]-a[1])
    const totalDecisions=actions.reduce((sum,action)=>sum+action[1],0)||1
    const entropy=actions.reduce((sum,[,count])=>{const share=count/totalDecisions;return share?sum-share*Math.log(share):sum},0)
    const effective=Math.exp(entropy),dominant=actions[0]?.[1]/totalDecisions||0
    return [result.name,signed(change)+' pp · '+learning.before.wins+' → '+learning.after.wins+' wins',actions.map(([name,count])=>escapeText(name)+' '+Math.round(100*count/totalDecisions)+'%').join(' · '),effective.toFixed(1)+' effective jobs · top job '+Math.round(dominant*100)+'%']
   }))
   const jobGroups=[['Collect',['Collect home','Collect center','Collect far']],['Shoot',['Shoot']],['Defend',['Defend scorer','Defend nearest']],['Ferry',['Ferry']]]
   const assignments=policyRows.flatMap(result=>result.team.map((robot,index)=>{
    const counts=result.learning.robotActions?.[index]??[],groupCounts=jobGroups.map(([name,actions])=>[name,counts.filter(action=>actions.includes(action.name)).reduce((sum,action)=>sum+action.count,0)])
    const totalJobs=groupCounts.reduce((sum,[,count])=>sum+count,0)||1,[job,count]=groupCounts.sort((a,b)=>b[1]-a[1])[0]
    const fit={Collect:.4*Math.min(1,robot.capacity/30)+.3*Math.min(1,robot.speed/4)+.3*Math.min(1,.5/Math.max(.05,robot.intake)),
     Shoot:.5*Math.min(1,Math.min(robot.throughput,shotLimit(robot))/12)+.5*robot.accuracy,
     Defend:.65*Math.min(1,robot.speed/4)+.35*Math.min(1,robot.acceleration/6),
     Ferry:.5*Math.min(1,robot.speed/4)+.3*Math.min(1,robot.capacity/30)+.2*Math.min(1,.5/Math.max(.05,robot.intake))}
    return [result.name,'R'+(index+1)+' · '+escapeText(robot.name),job,count+' decisions · '+Math.round(100*count/totalJobs)+'% of choices',Math.round(100*fit[job])+'%']
   }))
   if(assignments.length)html+='<h4>Robot job assignment and hardware fit</h4><p>The assigned job is each robot’s most frequent learned job. Decision counts show training evidence; hardware fit is a rough capability estimate from size-derived capacity, speed, intake, shooting rate, accuracy, and acceleration.</p>'+resultsTable(['Finalist','Robot','Primary job','Training evidence','Hardware fit'],assignments)
   const progressRows=policyRows.flatMap(result=>(result.learning.history??[]).map(point=>[result.name,point.matches,point.rewardAverage.toFixed(3),signed(point.scoreMargin)+' pts',point.won?'Win':'Loss']))
   if(progressRows.length)html+='<details><summary>Self-play progress by checkpoint</summary><p>Reward trend shows whether training is improving; individual match outcomes can still swing. Compare checkpoints across finalists before trusting a late spike.</p>'+resultsTable(['Finalist','Training matches','Average reward','Latest margin','Latest match'],progressRows)+'</details>'
   const attributes=[...settings.map(([key])=>key),'capacity','turret','route','source','auto','autoClimb']
   html+='<details><summary>Winning robot attributes</summary>'+resultsTable(['Robot attribute',...best.team.map((robot,i)=>'R'+(i+1)+' · '+escapeText(robot.name))],
    attributes.map(key=>[names[key],...best.team.map(robot=>format(key,key==='throughput'?Math.min(robot.throughput,shotLimit(robot)):robot[key]??(key==='movingShotSpeed'?0:undefined)))]))+'</details>'
   const helpful=effects.filter(r=>r.name===best.name&&r.delta>0).sort((a,b)=>b.delta-a.delta||b.margin-a.margin).slice(0,3)
   html+='<h3>Most helpful changes in the best alliance</h3>'+(helpful.length?
    resultsTable(['Robot','Attribute','Original → tested','Win rate benefit'],helpful.map(r=>['R'+(r.station+1),names[r.key],format(r.key,r.before)+' → '+format(r.key,r.value),deltaText(r.delta,total)])):
    '<p>No positive attribute changes were measured for the winning lineup on this test set.</p>')
   html+='<h3>Which robot attributes mattered most?</h3><p>Each row reverts one setting while keeping the learned policies, AUTO paths, teammates, and human-player plan fixed, on identical opponents and seeds. These are effects under the tested strategy, not results after retraining for each change. Positive points mean the setting improved the alliance’s score margin.</p>'+
    resultsTable(['Alliance','Station','Attribute','Original','Tested','Net wins','Win rate change','Margin change'],effects.map(r=>[
     r.name,'R'+(r.station+1),names[r.key],format(r.key,r.before),format(r.key,r.value),
     r.delta===null?'—':(r.delta>0?'+':'')+r.delta,r.delta===null?'—':deltaText(r.delta,total),r.margin===null?'—':signed(r.margin)+' pts'
    ]))
   html+='<p>Replay a match and click a robot strategy timeline segment to inspect its decision and the reason shown in the robot panel.</p><div class="row"><button type="button" data-replay-best>Open winner in Field Simulator</button><button type="button" class="primary" data-replay-pair>Compare current vs best replays</button><button type="button" data-save-search-run>Save this search run</button><span data-run-status role="status"></span></div><section class="side-replay" data-side-replay hidden><h3>Same-seed replay comparison</h3><p data-side-summary></p><div class="side-replay-grid"><article><h4>Current lineup</h4><canvas aria-label="Current lineup match replay" data-side-current></canvas></article><article><h4>Best candidate</h4><canvas aria-label="Best candidate match replay" data-side-best></canvas></article></div><label class="side-replay-seek">Match time <input type="range" min="0" max="1659" value="0" data-side-seek><output data-side-time>0:00</output></label><div class="row"><button type="button" data-side-play>Play both</button><button type="button" data-side-pause hidden>Pause</button></div></section>'
   html+='<h3>Top candidates to save</h3><p>Showing at most two trained finalists, plus the current lineup as the benchmark.</p><div class="finalist-stack">'+finalists.filter(r=>r!==reference).map(r=>{
    const i=finalists.indexOf(r),plan=r.plan
    const route=r.tuned.routes.map((entry,j)=>'R'+(j+1)+' '+entry.status.toLowerCase()).join(' · ')
    return '<article class="finalist-content finalist-card"><h4>'+r.name+' · '+round(r.wins,total)+'% wins · '+signed(r.margin/total)+' pts margin</h4><p>AUTO · '+escapeText(route)+'<br>Self-play policies included · '+r.trainingMatches+' training matches<br>Saved human-player plan · '+escapeText(plan)+'</p><div class="row finalist-actions"><button type="button" class="primary" data-save-alliance="'+i+'">Save alliance</button>'+r.team.map((robot,j)=>'<button type="button" data-save-route="'+i+':'+j+'">Save R'+(j+1)+' robot</button>').join('')+'</div></article>'
   }).join('')+'</div>'
   const previousRuns=savedSearchRuns()
   html+='<details class="saved-search-runs"><summary>Saved search runs ('+previousRuns.length+')</summary><div data-saved-runs>'+savedRunPanel(previousRuns)+'</div></details>'
   output.innerHTML=html
   const runStatus=output.querySelector('[data-run-status]')
   const replayProject=(team,opponent,runSeed,plan)=>({...project,seed:runSeed,robots:[...team,...opponent],outpost:[plan,baseOutpost[1]]})
   const pairButton=output.querySelector('[data-replay-pair]'),pairPanel=output.querySelector('[data-side-replay]'),pairSeek=output.querySelector('[data-side-seek]')
   let pairMatches=null,pairPlaying=null
   const drawPair=()=>{
    if(!pairMatches)return
    const frameIndex=Number(pairSeek.value)
    for(const [key,matchData,team] of [['current',pairMatches.current,reference.team],['best',pairMatches.best,best.team]]){
     const canvas=pairPanel.querySelector('[data-side-'+key+']')
     const frame=matchData.frames[frameIndex]
     draw(canvas,project.game,replayFrame(matchData.frames,frameIndex,0,0),[...team,...opponents[0]],true)
     canvas.closest('article').querySelector('h4').textContent=(key==='current'?'Current lineup':'Best candidate')+' · '+frame.score[0]+'–'+frame.score[1]
    }
    pairPanel.querySelector('[data-side-time]').textContent=Math.floor(frameIndex/600)+':'+String(Math.floor(frameIndex/10)%60).padStart(2,'0')
   }
   pairButton.onclick=async()=>{
    pairButton.disabled=true;runStatus.textContent='Running both lineups on the same seed…'
    const runSeed=(project.seed+1000000)%2147483648
    try{
     const [currentMatch,bestMatch]=await Promise.all([
      api('match',replayProject(reference.team,opponents[0],runSeed,reference.plan)),
      api('match',replayProject(best.team,opponents[0],runSeed,best.plan))
     ])
     pairMatches={current:currentMatch,best:bestMatch};pairSeek.max=Math.min(currentMatch.frames.length,bestMatch.frames.length)-1;pairSeek.value='0';pairPanel.hidden=false
     pairPanel.querySelector('[data-side-summary]').textContent='Same seed '+runSeed+' · same opponent lineup · current human-player plan: '+reference.plan+' · best plan: '+best.plan+'. Current score '+currentMatch.score[0]+'–'+currentMatch.score[1]+'; best score '+bestMatch.score[0]+'–'+bestMatch.score[1]+'.'
     drawPair();runStatus.textContent='Side-by-side replays are ready.'
    }catch(error){runStatus.textContent='Could not run the paired replay: '+error.message}
    finally{pairButton.disabled=false}
   }
   pairSeek.oninput=drawPair
   pairPanel.querySelector('[data-side-play]').onclick=()=>{
    pairPanel.querySelector('[data-side-play]').hidden=true;pairPanel.querySelector('[data-side-pause]').hidden=false
    clearInterval(pairPlaying);pairPlaying=setInterval(()=>{if(+pairSeek.value>=+pairSeek.max){clearInterval(pairPlaying);pairPanel.querySelector('[data-side-play]').hidden=false;pairPanel.querySelector('[data-side-pause]').hidden=true;return}pairSeek.value=String(+pairSeek.value+1);drawPair()},100)
   }
   pairPanel.querySelector('[data-side-pause]').onclick=()=>{clearInterval(pairPlaying);pairPanel.querySelector('[data-side-play]').hidden=false;pairPanel.querySelector('[data-side-pause]').hidden=true}
   output.querySelector('[data-replay-best]').onclick=async button=>{
    const control=button.currentTarget;control.disabled=true
    try{await onReplay(replayProject(best.team,opponents[0],(project.seed+1000000)%2147483648,best.plan));runStatus.textContent='Opened validation match in Field Simulator.'}
    catch(error){runStatus.textContent='Could not open replay: '+error.message}
    finally{control.disabled=false}
   }
   output.querySelector('[data-save-search-run]').onclick=()=>{
    try{
     const interval=winInterval(best.wins,total),entry={id:Date.now().toString(36)+'-'+Math.random().toString(36).slice(2,7),created:new Date().toISOString(),matches:total,opponents:opponents.length,
      wins:best.wins,ties:best.ties,winRate:round(best.wins,total),interval,margin:signed(best.margin/total),plan:best.plan,
      robots:best.team.map(robot=>({name:robot.name,size:robot.size,height:robot.height,capacity:robot.capacity,speed:robot.speed,throughput:Math.min(robot.throughput,shotLimit(robot)),accuracy:robot.accuracy,route:robot.route,role:robot.role,turret:robot.turret??false})),
      team:best.team,opponent:opponents[0],seed:(project.seed+1000000)%2147483648}
     const runs=[entry,...savedSearchRuns()].slice(0,8)
     localStorage.setItem(searchRunKey,JSON.stringify(runs))
     output.querySelector('[data-saved-runs]').innerHTML=savedRunPanel(runs)
     runStatus.textContent='Saved. Kept the eight most recent runs.'
    }catch(error){runStatus.textContent='Could not save run: '+error.message}
   }
   output.addEventListener('click',async event=>{
    const replay=event.target.closest('[data-run-replay]'),remove=event.target.closest('[data-run-delete]')
    if(replay){
     const saved=savedSearchRuns().find(run=>run.id===replay.dataset.runReplay)
     if(!saved)return
     replay.disabled=true
     try{await onReplay(replayProject(saved.team,saved.opponent,saved.seed,saved.plan));runStatus.textContent='Opened saved validation match in Field Simulator.'}
     catch(error){runStatus.textContent='Could not open replay: '+error.message}
     finally{replay.disabled=false}
    }
    if(remove){
     const runs=savedSearchRuns().filter(run=>run.id!==remove.dataset.runDelete)
     localStorage.setItem(searchRunKey,JSON.stringify(runs))
     output.querySelector('[data-saved-runs]').innerHTML=savedRunPanel(runs)
    }
   })
   for(const button of output.querySelectorAll('[data-save-alliance]')){
    button.onclick=()=>{
     try{
      const result=finalists[Number(button.dataset.saveAlliance)]
      const name=saveAlliance(result.team,result.plan)
      button.textContent='Saved as '+name
      button.disabled=true
     }catch(error){status.textContent='Could not save alliance. '+error.message}
    }
   }
   for(const button of output.querySelectorAll('[data-save-route]')){
    button.onclick=()=>{
     try{
      const [build,station]=button.dataset.saveRoute.split(':').map(Number)
      const name=saveBuild(finalists[build].team[station])
      button.textContent='Saved as '+name
      button.disabled=true
     }catch(error){
      status.textContent='Could not save build. '+error.message
     }
    }
   }
   status.textContent='Finished '+played.toLocaleString()+' matches · '+autoTrials.toLocaleString()+' AUTO previews.'
  }catch(error){status.textContent=error.message}
  finally{start.disabled=false;stop.hidden=true}
 }
}

export function setupRobotMatchup(section,project,api,getLibrary,getAlliances){
 section.className='matchup-panel'
 const settingOptions=settings.map(([key,name,unit])=>'<option value="'+key+'">'+name+(unit?' ('+unit+')':'')+'</option>').join('')
 section.innerHTML='<h2>3-on-3 robot matchup</h2><p>Choose a saved alliance or build one from individual saved robots. Choose one station per alliance to vary, or compare the saved lineups as they are. Alliances swap colors on every seed.</p><p data-empty hidden>Save a robot in Robot Builder or an alliance from Automatic build search to set up a matchup.</p>'+
 '<form data-matchup-form><div class="matchup-robots">'+['A','B'].map(side=>'<fieldset data-side="'+side+'"><legend>Alliance '+side+'</legend><label data-alliance-picker hidden>Saved alliance '+side+'<select data-alliance aria-label="Saved alliance '+side+'"><option value="">Choose a saved alliance</option></select></label>'+[0,1,2].map(i=>'<label>'+side+(i+1)+' saved robot<select data-robot required></select></label>').join('')+'<label>Human player strategy<select data-human>'+outpostPlans.map(plan=>'<option '+(plan===(project.outpost?.[side==='A'?0:1]??outpostPlans[0])?'selected':'')+'>'+plan+'</option>').join('')+'</select></label><label>Station to vary<select data-slot><option value="0">'+side+'1</option><option value="1">'+side+'2</option><option value="2">'+side+'3</option></select></label><label>Setting to vary<select data-setting><option value="">Use saved settings</option>'+settingOptions+'</select></label><div data-variation hidden><label>Values to test<input type="text" data-values placeholder="Enter up to 3 values, separated by commas"></label><p data-range></p></div></fieldset>').join('')+'</div>'+
 '<div class="row matchup-actions"><label>Seed pairs per matchup<input type="number" min="1" max="100" step="1" value="6" required data-pairs></label><button type="submit" class="primary">Run matchup</button><button type="button" data-stop-matchup hidden>Stop matchup</button></div><p data-plan></p><p role="status"></p></form><div data-matchup-results></div>'
 const find=selector=>section.querySelector(selector)
 const sides=[...section.querySelectorAll('[data-side]')]
 const form=find('form'),start=form.querySelector('[type=submit]'),stop=find('[data-stop-matchup]')
 const status=find('[role=status]'),output=find('[data-matchup-results]')
 let catalog=new Map(),alliances=[],running=false,cancelled=false

 function variations(side,robot){
  const key=side.querySelector('[data-setting]').value
  const raw=side.querySelector('[data-values]').value.trim()
  const original={robot,description:'Saved build'}
  if(!key||!raw)return [original]
  const [min,max,integer]=limits[key]
  const entries=raw.split(',').map(value=>value.trim())
  if(entries.length>3||entries.some(value=>!value||!Number.isFinite(Number(value))))
   throw Error('Enter one to three numeric values per robot, separated by commas.')
  const values=new Set()
  for(const entry of entries){
   const value=Number(entry)
   if(value<publicValue(key,min)||value>publicValue(key,max)||integer&&!Number.isInteger(value))
    throw Error(names[key]+' must be between '+format(key,min)+' and '+format(key,max)+'.')
   const adjusted=value===publicValue(key,min)?min:value===publicValue(key,max)?max:key==='accuracy'?value/100:internal(key,value)
   if(value!==publicValue(key,robot[key]??0))values.add(adjusted)
  }
  const changed=[...values].map(value=>{
   const candidate={...robot,[key]:value,...(key==='movingShotSpeed'&&value>0?{turret:true}:{})}
   if(candidate.throughput>shotLimit(candidate))throw Error('Turret robots are limited to 12 FUEL per second.')
   if(candidate.preload>candidate.capacity)throw Error('FUEL capacity must cover preloaded FUEL.')
   if(candidate.height>.5652&&candidate.route==='Trench')throw Error('This height exceeds TRENCH clearance. Change the saved robot’s crossing to Bump in Robot Builder first.')
   return {robot:candidate,description:names[key]+' '+format(key,value)}
  })
  return [original,...changed]
 }
 function configuration(){
  return sides.map(side=>{
   const lineup=[...side.querySelectorAll('[data-robot]')].map(select=>catalog.get(select.value))
   const slot=Number(side.querySelector('[data-slot]').value)
   return variations(side,lineup[slot]).map(({robot,description})=>{
    const team=lineup.slice()
    team[slot]=robot
    return {team,description:description==='Saved build'?'Saved lineup':side.dataset.side+(slot+1)+' · '+description}
   })
  })
 }
 function update(){
  for(const side of sides){
   const key=side.querySelector('[data-setting]').value
   side.querySelector('[data-variation]').hidden=!key
   const robot=catalog.get(side.querySelectorAll('[data-robot]')[Number(side.querySelector('[data-slot]').value)].value)
   if(key&&robot){
    const [min,max,integer]=limits[key]
    side.querySelector('[data-range]').textContent='Saved value '+format(key,robot[key]??0)+' · Allowed '+format(key,min)+' to '+format(key,max)+(integer?' · Whole numbers':'')+'.'
   }
  }
  if(!catalog.size)return
  try{
   const [a,b]=configuration(),pairs=+find('[data-pairs]').value
   const count=a.length*b.length
   find('[data-plan]').textContent=count+' build matchup'+(count===1?'':'s')+' · '+(count*pairs*2).toLocaleString()+' matches, including the saved builds.'
  }catch(error){find('[data-plan]').textContent=error.message}
 }
 const allianceRobot=(id,slot)=>'alliance:'+id+':'+slot
 function refresh(){
  if(running)return
  const library=getLibrary()
  alliances=getAlliances()
  catalog=new Map(library.map(robot=>['robot:'+robot.name,robot]))
  alliances.forEach(alliance=>alliance.robots.forEach((robot,slot)=>catalog.set(allianceRobot(alliance.id,slot),robot)))
  form.hidden=!catalog.size
  find('[data-empty]').hidden=Boolean(catalog.size)
  sides.forEach((side,i)=>{
   const picker=side.querySelector('[data-alliance]')
   const selected=picker.value
   picker.replaceChildren(new Option('Choose a saved alliance',''),...alliances.map(alliance=>new Option(alliance.name,alliance.id)))
   const stillSaved=alliances.some(alliance=>alliance.id===selected)
   picker.value=stillSaved?selected:''
   if(selected&&!stillSaved)side.querySelector('[data-human]').value=project.outpost?.[i]??outpostPlans[0]
   side.querySelector('[data-alliance-picker]').hidden=!alliances.length
   side.querySelectorAll('[data-robot]').forEach((select,slot)=>{
    const previous=select.value
    const options=library.map(robot=>new Option(robot.name,'robot:'+robot.name))
    if(alliances.length){
     const group=document.createElement('optgroup')
     group.label='Robots from saved alliances'
     alliances.forEach(alliance=>group.append(new Option(alliance.robots[slot].name+' · '+alliance.name,allianceRobot(alliance.id,slot))))
     options.push(group)
    }
    select.replaceChildren(...options)
    const fallback=library.length?'robot:'+library[(i*3+slot)%library.length].name:alliances.length?allianceRobot(alliances[i%alliances.length].id,slot):''
    select.value=[...select.options].some(option=>option.value===previous)?previous:fallback
   })
  })
  update()
 }
 form.addEventListener('input',update)
 for(const side of sides){
  const picker=side.querySelector('[data-alliance]')
  side.addEventListener('change',event=>{
   if(event.target===picker&&picker.value!==''){
    const alliance=alliances.find(entry=>entry.id===picker.value)
    side.querySelectorAll('[data-robot]').forEach((select,slot)=>select.value=allianceRobot(alliance.id,slot))
    side.querySelector('[data-human]').value=alliance.plan
   }else if(event.target.matches('[data-robot],[data-human]'))picker.value=''
   update()
  })
 }
 stop.onclick=()=>{cancelled=true;stop.disabled=true;status.textContent='Stopping after the current batch…'}
 form.onsubmit=async e=>{
  e.preventDefault()
  if(running)return
  let variants
  try{
   variants=configuration()
  }catch(error){status.textContent=error.message;return}
  const [a,b]=variants,pairs=+find('[data-pairs]').value,total=2*pairs
  const humanPlans=sides.map(side=>side.querySelector('[data-human]').value)
  const results=[]
  running=true;cancelled=false;stop.hidden=false;stop.disabled=false
  for(const control of form.querySelectorAll('input,select,[type=submit]'))control.disabled=true
  output.replaceChildren()
  try{
   let played=0
   const planned=a.length*b.length*total
   for(const first of a)for(const second of b){
    const teamA=first.team.map(({orders,...robot})=>robot)
    const teamB=second.team.map(({orders,...robot})=>robot)
    const matchup={first,second,wins:0,ties:0,margin:0,fuel:[0,0]}
    for(const swap of [false,true]){
     const lineup=swap?[...teamB,...teamA]:[...teamA,...teamB]
     for(let j=0;j<pairs;j+=comparisonBatchSize){
      if(cancelled)throw Error('Matchup stopped.')
      status.textContent=played.toLocaleString()+' / '+planned.toLocaleString()+' matches complete'
      const {rows}=await api('batch',{...project,robots:lineup,outpost:swap?[humanPlans[1],humanPlans[0]]:humanPlans,seed:(project.seed+j)%2147483648},Math.min(comparisonBatchSize,pairs-j))
      if(cancelled)throw Error('Matchup stopped.')
      for(const {score,results:scoring} of rows){
       const side=Number(swap),margin=score[side]-score[1-side]
       matchup.wins+=Number(margin>0)
       matchup.ties+=Number(margin===0)
       matchup.margin+=margin
       matchup.fuel[0]+=scoring[side].fuel
       matchup.fuel[1]+=scoring[1-side].fuel
       played++
      }
     }
    }
    results.push(matchup)
    renderResults()
   }
   status.textContent='Finished '+played.toLocaleString()+' matches.'
  }catch(error){status.textContent=error.message}
  finally{
   running=false;stop.hidden=true
   for(const control of form.querySelectorAll('input,select,[type=submit]'))control.disabled=false
  }

  function renderResults(){
   const baseline=results[0]
   const ranked=[...results].sort(rank)
   const winner=baseline.wins>total-baseline.wins-baseline.ties?'Alliance A':
    baseline.wins<total-baseline.wins-baseline.ties?'Alliance B':null
   const heading=winner?escapeText(winner)+' won more often with the saved lineup.':'The saved lineups had an equal number of wins.'
   output.innerHTML='<h3>Matchup results</h3><p>A · '+a[0].team.map(robot=>escapeText(robot.name)).join(' · ')+'</p><p>B · '+b[0].team.map(robot=>escapeText(robot.name)).join(' · ')+'</p><p>'+heading+' Each row covers '+total+' matches. Changes are shown from Alliance A’s perspective.</p>'+
    resultsTable(['Alliance A settings','Alliance B settings','A wins','B wins','Ties','A win rate','Change vs. saved','Avg. margin for A','Avg. FUEL scored A / B'],
     ranked.map(r=>[r.first.description,r.second.description,r.wins,total-r.wins-r.ties,r.ties,round(r.wins,total)+'%',deltaText(r.wins-baseline.wins,total),(r.margin/total).toFixed(1),r.fuel.map(value=>(value/total).toFixed(1)).join(' / ')]))
  }
 }
 refresh()
 return refresh
}
