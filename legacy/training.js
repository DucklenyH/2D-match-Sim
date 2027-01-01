import {display,imperialCopy} from '../units.js'
const labels=['Original','Learned standard','Learned mixed']
const rate=r=>(100*r.wins/r.n).toFixed(1)+'%'
function table(title,names,rows){
 return '<h2>'+title+'</h2><table><tr><th>Alliance</th><th>W / T / L</th><th>Win rate</th><th>Score</th><th>Margin</th><th>RP</th></tr>'+
 rows.map((r,i)=>'<tr><td>'+names[i]+'</td><td>'+r.wins+' / '+r.ties+' / '+(r.n-r.ties-r.wins)+'</td><td><b>'+rate(r)+'</b><meter min="0" max="1" value="'+r.wins/r.n+'"></meter></td><td>'+r.points.toFixed(1)+'</td><td>'+(r.points-r.against).toFixed(1)+'</td><td>'+r.rp.toFixed(2)+'</td></tr>').join('')+'</table>'
}
export async function renderTraining(main,load,season){
 const container=document.createElement('section')
 container.className='pad training'
 main.append(container)
 container.textContent='Reading the saved tournament…'
 try{
  const data=await (await fetch('/selfplay.json')).json()
  const {results,duel,stress}=data
  const panels=[{names:labels,rows:results,foes:data.held,seed:94000},{names:['Learned mixed'],rows:[duel],foes:[results[1].team],seed:97000}]
  if(stress)panels.push({...stress,foes:stress.opponents,seed:110000})
  const final=data.finals?.rows[0]
  const winner=final?.team.map(b=>b.name).join(' / ')
  if(final)panels.push({names:[winner],rows:data.finals.rows,foes:data.finals.opponents,seed:data.seeds.finals})
  container.innerHTML='<h2>Evolutionary self-play · '+data.total.toLocaleString('en-US')+' matches</h2>'+
   '<p>Two populations learned how to play in teams of three. Standard kept the original hardware. Mixed could also change designs. The training objective favored wins, then score margin and ranking points. Odd replays put the selected team on red, even replays on blue. All performance estimates are hypothetical.</p>'+
   (final?'<h3>Hardware finalist · '+winner+'</h3><p>Across '+final.n+' fresh matches against the two learned finalists, this team recorded '+final.wins+' wins, '+final.ties+' ties and '+(final.n-final.wins-final.ties)+' losses.</p>':'')+
   '<div class="row"><label>Test set<select id="panel"><option>Held-out opponents</option><option>Mixed vs. standard</option>'+(stress?'<option>Hardware stress test</option><option>Final head-to-head</option>':'')+'</select></label><label>Alliance<select id="winner"></select></label><label>Match<input type="number" id="trial" min="1" value="1"></label><button class="primary" id="watch">Open replay</button><button id="applyTeam">Use as red vs. original</button></div>'+
   '<div id="details"></div>'+table('Held-out opponents',labels,results)+
   '<p>80 paired scenarios per alliance, mirrored across colors. The set includes 16 original lineups and 64 randomized lineups on unseen seeds. Win rates count only outright wins. The mixed team won '+duel.wins+' of '+duel.n+' directly against learned standard, with '+duel.ties+' tie. Opponent choice changes the ranking.</p>'+
   (stress?table('Hardware stress test',stress.names,stress.rows)+'<p>140 matches per row against the same 14 reference teams. The last six rows use the learned mixed policy with three identical chassis profiles. Tall designs must use the BUMP. These comparisons do not estimate manufacturing cost.</p>':'')+
   '<details><summary>Training history and search settings</summary><p>8 generations per track, 12 candidates per generation. Each faced 6 opponents on both colors. The best two survived, and the top four supplied station policies for crossover and mutation. Separate validation selected one finalist from each track. Different opponents make generation scores variable.</p>'+
   '<table><tr><th>Track</th><th>Generation</th><th>Leader wins</th><th>Mean margin</th></tr>'+data.history.map(r=>'<tr><td>'+r.track+'</td><td>'+r.generation+'</td><td>'+r.wins+'/'+r.n+'</td><td>'+r.margin.toFixed(1)+'</td></tr>').join('')+'</table></details><p><a id="downloadRun" href="#" download="selfplay-imperial.json">Download policies, seeds metadata and match scores</a></p>'
  const q=id=>container.querySelector('#'+id)
  q('downloadRun').onclick=e=>{
   const blob=new Blob([JSON.stringify(imperialCopy(data))],{type:'application/json'})
   const url=URL.createObjectURL(blob)
   e.currentTarget.href=url
   setTimeout(()=>URL.revokeObjectURL(url),2000)
  }
  const panel=()=>panels[q('panel').selectedIndex]
  const current=()=>panel().rows[q('winner').selectedIndex]
  function show(){
   const r=current()
   q('trial').max=r.n
   q('details').innerHTML='<h3>Selected lineup · '+rate(r)+' wins in '+r.n+' matches</h3><table><tr><th>Station</th><th>Speed (ft/s)</th><th>Height (in)</th><th>Capacity</th><th>Shots/s</th><th>Accuracy</th><th>Cycles/s</th><th>Route</th><th>Return</th><th>Level</th></tr>'+
    r.team.map(b=>'<tr><td>'+b.name+'</td><td>'+display('speed',b.speed)+'</td><td>'+display('height',b.height)+'</td><td>'+b.capacity+'</td><td>'+b.throughput+'</td><td>'+Math.round(b.accuracy*100)+'%</td><td>'+(1/b.intake).toFixed(1)+'</td><td>'+b.route+'</td><td>'+b.returnAt+' s</td><td>'+b.level+'</td></tr>').join('')+
    '</table><table><tr><th>Station</th><th>AUTO</th><th>Active</th><th>Active, behind</th><th>Inactive</th><th>Inactive, behind</th></tr>'+
    r.team.map(b=>'<tr><td>'+b.name+'</td><td>Station path'+(b.autoClimb?' + L1':'')+'</td>'+(b.policy||Array(4).fill(b.role)).map(k=>'<td>'+k+'</td>').join('')+'</tr>').join('')+'</table>'
  }
  q('panel').onchange=()=>{
   q('winner').innerHTML=panel().names.map(n=>'<option>'+n+'</option>').join('')
   q('winner').selectedIndex=Math.min(2,panel().rows.length-1)
   q('trial').value=1
   show()
  }
  q('winner').onchange=show
  if(data.finals)q('panel').selectedIndex=3
  q('panel').onchange()
  q('applyTeam').onclick=()=>load({...season,robots:[...current().team,...season.robots.slice(3)]})
  q('watch').onclick=async()=>{
   const j=q('trial').valueAsNumber-1
   if(!Number.isInteger(j)||j<0||j>=current().n){q('trial').reportValidity();return}
   const pair=Math.floor(j/2),a=current().team,b=panel().foes[pair%panel().foes.length]
   await load({...season,seed:panel().seed+pair,robots:j%2?[...b,...a]:[...a,...b]})
  }
 }catch(error){container.textContent='Could not load the saved training run. '+error.message}
}
