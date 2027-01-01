import {evolve,replayProject} from './evolve.js'
import {renderTraining} from './training.js'
import {choices} from '../season.js'

const key='drivebase.selfplay.2026.paths'
let last=null,running=null
const percent=(v,n)=>(100*v/n).toFixed(1)+'%'
function start(options){
 const workers=[],abort=new AbortController()
 const job={options,progress:{stage:'Starting',completed:0,total:0},cancel:()=>abort.abort()}
 running=job
 async function pool(jobs,tick){
  const rows=[]
  let next=0
  await Promise.all(workers.map(async worker=>{
   while(next<jobs.length){
    const j=next++
    rows[j]=await new Promise((resolve,reject)=>{
     if(abort.signal.aborted)return reject(Error('Cancelled'))
     worker.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data)
     worker.onerror=e=>reject(Error(e.message||'Simulation worker failed'))
     worker.postMessage(jobs[j])
    })
    tick()
   }
  }))
  return rows
 }
 async function execute(){
  try{
   for(let i=0;i<Math.min(4,Math.max(1,(navigator.hardwareConcurrency||4)-1));i++)
    workers.push(new Worker('/match-worker.js',{type:'module'}))
   const cancelled=new Promise((_,reject)=>abort.signal.addEventListener('abort',()=>reject(Error('Cancelled')),{once:true}))
   last=await Promise.race([evolve(options,pool,x=>{job.progress=x}),cancelled])
   try{localStorage.setItem(key,JSON.stringify(last))}catch{job.message='Results available until refresh. Browser storage is full.'}
   job.message ||= 'Finished '+last.completed.toLocaleString()+' matches.'
  }catch(err){job.message=err.message}
  finally{
   workers.forEach(w=>w.terminate())
   running=null
  }
 }
 job.done=execute()
 return job
}
export function renderSearch({main,load,season,list,project,esc,alertText,saveWinners}){
 const root=document.createElement('div')
 main.append(root)
 const q=id=>root.querySelector('#'+id)
 if(!last)last=JSON.parse(localStorage.getItem(key)||'null')
 const game=project.game.version===2026?project.game:season.game
 root.innerHTML='<section class="pad league"><h2>Train with saved robots</h2><p>Self-play varies AUTO targets and timings alongside TELEOP decisions. Save the winning copies to inspect their routes in Robot Builder.</p>'+
 '<p>Search three-station lineups and adaptive strategies. Both alliances use only the robots you select. Hardware stays fixed. Each pairing plays on both colors.</p>'+
 '<form id="searchForm"><fieldset id="parameters"><div class="roster">'+list.map((r,i)=>'<label><input type="checkbox" name="robot" value="'+i+'" checked><b>'+esc(r.name)+'</b><span>'+esc(r.role)+' · '+r.capacity+' FUEL</span></label>').join('')+'</div>'+
 (!list.length?'<p>Save at least one REBUILT robot to begin.</p>':'')+
 '<label class="adaptive"><input type="checkbox" name="repeat" '+(list.length<3?'checked':'')+'>Allow multiple copies of one robot on the same alliance</label>'+
 '<div class="grid"><label>Objective<select name="objective"><option value="wins">Match wins</option><option value="rp">Qualification RP</option></select></label>'+
 '<label>Event<select name="event">'+choices.event.map(x=>'<option '+(game.event===x?'selected':'')+'>'+x+'</option>').join('')+'</select></label>'+
 '<label>Population<input required name="population" type="number" min="4" max="40" value="8"></label>'+
 '<label>Generations<input required name="generations" type="number" min="1" max="50" value="4"></label>'+
 '<label>Opponents per generation<input required name="pairs" type="number" min="1" max="20" value="3"></label>'+
 '<label>Seed<input required name="seed" type="number" min="0" max="2147483647" value="'+project.seed+'"></label></div>'+
 '<p id="budget"></p></fieldset><div class="row"><button id="startSearch" class="primary">Run self-play</button><button type="button" id="stopSearch" hidden>Cancel</button><button type="button" data-a="go:Robot Builder">Robot Builder</button></div>'+
 '<progress id="trainingProgress" hidden></progress><p role="status" id="status"></p></form></section>'+
 '<section class="pad" id="ranking" hidden></section><details class="archive"><summary>Example tournament · 4,508 matches with preset robots</summary><div id="demo"></div></details>'
 const form=q('searchForm'),f=form.elements
 const picks=()=>Array.from(form.querySelectorAll('[name=robot]:checked'),el=>list[+el.value])
 function budget(){
  const count=picks().length,width=Math.max(+f.population.value,Math.ceil(count/3))
  const train=width*(+f.generations.value)*2*(+f.pairs.value)
  const invalid=count<(f.repeat.checked?1:3)
  q('startSearch').disabled=invalid||!!running
  q('budget').textContent=invalid?'Select at least three robots or enable repeats and select at least one.':count+' selected · '+train.toLocaleString()+' training matches plus a final comparison. Keep this tab open. The latest completed run is saved in this browser.'
 }
 form.oninput=budget
 budget()
 function results(){
  if(!last)return
  const run=last,rows=run.results,ranking=q('ranking')
  ranking.hidden=false
  ranking.innerHTML='<h2>Best tested lineups</h2>'+(run.motionVersion===2?'':'<p>These results used earlier drivetrain physics. Replays use the current physics and may score differently. Run self-play again to update the ranking.</p>')+'<p>'+run.completed.toLocaleString()+' matches · '+esc(run.game.event)+' · Seed '+run.seed+' · '+(run.objective==='rp'?'Ranking points':'Wins, with half credit for ties')+' · '+(run.repeat?'Repeats allowed':'Distinct robots')+'</p>'+
   '<p>Selected robots · '+run.selected.map(esc).join(', ')+'</p>'+
   '<table><tr><th>Rank</th><th>Stations 1 / 2 / 3</th><th>W / T / L</th><th>Win rate</th><th>Margin</th><th>RP</th><th>Foul cost</th></tr>'+
   rows.map((r,i)=>'<tr><td>'+(i+1)+'</td><td><button data-rank="'+i+'">'+r.team.map(b=>esc(b.name)).join(' / ')+'</button></td><td>'+r.wins+' / '+r.ties+' / '+(r.n-r.wins-r.ties)+'</td><td>'+percent(r.wins,r.n)+'</td><td>'+r.margin.toFixed(1)+'</td><td>'+r.rp.toFixed(2)+'</td><td>'+r.fouls.toFixed(1)+'</td></tr>').join('')+'</table>'+
   '<p>Up to four station orders tested on the same fresh seeds. Results are estimates. Increase the opponent count and try other seeds before choosing a lineup.</p><div id="selection"></div>'
  function detail(i){
   const r=rows[i],base=r.baseline
   for(const button of ranking.querySelectorAll('[data-rank]'))button.classList.toggle('active',+button.dataset.rank===i)
   q('selection').innerHTML='<h3>Rank '+(i+1)+' · '+(r.changed?'Learned strategy':'Saved strategy retained')+'</h3>'+
    '<p>With saved strategies this lineup won '+base.wins+' of '+base.n+' and averaged '+base.rp.toFixed(2)+' RP. Selected settings won '+r.wins+' of '+r.n+' and averaged '+r.rp.toFixed(2)+' RP.</p>'+
    '<table><tr><th>Robot</th><th>AUTO</th><th>Route / supply</th><th>Active<br>ahead / behind</th><th>Inactive<br>ahead / behind</th><th>End game</th></tr>'+
    r.team.map(b=>{
     const modes=b.policy||Array(4).fill(b.role)
     return '<tr><td>'+esc(b.name)+'</td><td>'+(b.auto?(b.autoPath?b.autoPath.length+" steps":"Station path")+(b.autoClimb?' · L1 at '+b.autoReturn+' s':''):'Off')+'</td><td>'+esc(b.route)+' / '+esc(b.source)+'</td><td>'+modes.slice(0,2).map(esc).join(' / ')+'</td><td>'+modes.slice(2).map(esc).join(' / ')+'</td><td>'+(b.level?'L'+b.level+' · '+b.returnAt+' s':'Off')+'</td></tr>'
    }).join('')+'</table><p>Ties use the ahead action. Odd matches put this lineup on red, even matches on blue.</p>'+
    '<div class="row"><button id="useTeam" class="primary">Use as red alliance</button><button id="saveTeam">Save three robot copies</button><label>Match (1–'+r.n+')<input id="whichTrial" type="number" min="1" max="'+r.n+'" required value="1"></label><button id="replayTrial">Replay</button></div>'
   q('useTeam').onclick=()=>load({...season,game:run.game,seed:run.seed,robots:[...r.team,...(project.game.version===2026?project:season).robots.slice(3)]}).catch(e=>alertText(e.message))
   q('saveTeam').onclick=()=>{try{saveWinners(r.team);q('saveTeam').disabled=true}catch(e){alertText(e.message)}}
   q('replayTrial').onclick=()=>{
    if(q('whichTrial').reportValidity())load(replayProject(run.game,r.team,run.opponents,run.start,+q('whichTrial').value-1)).catch(e=>alertText(e.message))
   }
  }
  for(const button of ranking.querySelectorAll('[data-rank]'))button.onclick=()=>detail(+button.dataset.rank)
  detail(0)
 }
 function monitor(job){
  q('parameters').disabled=true;q('startSearch').disabled=true
  q('stopSearch').hidden=false;q('trainingProgress').hidden=false
  q('stopSearch').onclick=()=>job.cancel()
  const timer=setInterval(()=>{
   if(!root.isConnected){clearInterval(timer);return}
   const {stage,completed,total}=job.progress
   q('trainingProgress').max=total||1;q('trainingProgress').value=completed
   q('status').textContent=stage+' · '+completed+' / '+total+' matches'
  },200)
  job.done.then(()=>{
   clearInterval(timer)
   if(!root.isConnected)return
   q('parameters').disabled=false;q('stopSearch').hidden=true;q('trainingProgress').hidden=true
   q('status').textContent=job.message
   budget();results()
  })
 }
 form.onsubmit=e=>{
  e.preventDefault()
  if(running)return
  const options={robots:picks(),game:{...game,event:f.event.value},seed:+f.seed.value,objective:f.objective.value,repeat:f.repeat.checked,
   population:+f.population.value,generations:+f.generations.value,pairs:+f.pairs.value}
  monitor(start(options))
 }
 if(running)monitor(running)
 results()
 root.querySelector('.archive').ontoggle=e=>{
  if(e.target.open&&!q('demo').children.length)renderTraining(q('demo'),load,season)
 }
}
