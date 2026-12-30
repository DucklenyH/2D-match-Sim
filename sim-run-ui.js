import {assignDesign} from './robots.js'
import {effectiveCapacity} from './season.js'

const LAST_RUN_KEY='drivebase.simRuns.lastSelected'
const DEFAULT_MATCH_COUNT=1000
const MAX_MATCH_COUNT=100000
const MAX_LABEL_LENGTH=80
const MAX_NAME_LENGTH=80
const TERMINAL_STATUSES=new Set(['completed','failed','interrupted'])
const KNOWN_STATUSES=new Set(['queued','running','completed','failed','interrupted'])
const MATCH_PRESETS=[500,1000,2500,5000,10000]

const esc=v=>String(v??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')

export function isTerminalStatus(status){
 return TERMINAL_STATUSES.has(status)
}

export function formatRunStatus(status){
 const key=KNOWN_STATUSES.has(status)?status:'queued'
 return key[0].toUpperCase()+key.slice(1)
}

export function normalizeRunsList(data){
 const list=Array.isArray(data)?data:Array.isArray(data?.runs)?data.runs:null
 if(!list)throw Error('Unexpected saved runs response format.')
 return list.slice().sort((a,b)=>{
  const ta=Date.parse(a?.updatedAt??a?.createdAt??'')||0
  const tb=Date.parse(b?.updatedAt??b?.createdAt??'')||0
  return tb-ta
 })
}

export function parseMatchCount(value){
 const raw=typeof value==='string'?value.trim():value
 if(raw===''||raw===null||raw===undefined)return null
 const num=Number(raw)
 if(!Number.isInteger(num)||num<1||num>MAX_MATCH_COUNT)return null
 return num
}

export function validateRunEntry(entry){
 const label=String(entry?.label??'').trim()
 if(!label)return 'Each queued entry needs a label.'
 if(label.length>MAX_LABEL_LENGTH)return 'Entry labels must be '+MAX_LABEL_LENGTH+' characters or fewer.'
 if(parseMatchCount(entry?.count)===null)return 'Matches per entry must be a whole number from 1 to '+MAX_MATCH_COUNT.toLocaleString()+'.'
 if(!entry?.project||typeof entry.project!=='object'||!Array.isArray(entry.project.robots)||entry.project.robots.length!==6){
  return 'Entry "'+label+'" is missing a valid 6-robot project snapshot.'
 }
 return null
}

export function buildRunPayload(entries,name=''){
 if(!Array.isArray(entries)||!entries.length)throw Error('Add at least one architecture snapshot to the queue.')
 const normalizedEntries=entries.map(entry=>{
  const error=validateRunEntry(entry)
  if(error)throw Error(error)
  return {
   label:entry.label.trim(),
   project:structuredClone(entry.project),
   count:parseMatchCount(entry.count)
  }
 })
 const payload={entries:normalizedEntries}
 const trimmedName=String(name??'').trim()
 if(trimmedName){
  if(trimmedName.length>MAX_NAME_LENGTH)throw Error('Run name must be '+MAX_NAME_LENGTH+' characters or fewer.')
  payload.name=trimmedName
 }
 return payload
}

export function buildSnapshotProject(baseProject,{redAlliance=null,blueAlliance=null,stationOverrides=null}={}){
 const next=structuredClone(baseProject)
 const version=next.game?.version
 const changes=[]
 const applyAlliance=(side,alliance)=>{
  if(!alliance)return
  if(version===2026){
   if(!Array.isArray(next.outpost))next.outpost=['','']
   next.outpost[side]=alliance.plan
  }
  for(let slot=0;slot<3;slot++){
   const index=side*3+slot
   const {robot,changes:robotChanges}=assignDesign(next.robots[index],alliance.robots[slot],version)
   delete robot.orders
   if(version===2025)robot.humanPlan=alliance.plan
   next.robots[index]=robot
   for(const msg of robotChanges)changes.push((side?'B':'R')+(slot+1)+': '+msg)
  }
 }
 applyAlliance(0,redAlliance)
 applyAlliance(1,blueAlliance)
 if(Array.isArray(stationOverrides)){
  for(let i=0;i<6;i++){
   const design=stationOverrides[i]
   if(!design)continue
   const {robot,changes:robotChanges}=assignDesign(next.robots[i],design,version)
   delete robot.orders
   next.robots[i]=robot
   for(const msg of robotChanges)changes.push((i<3?'R':'B')+(i%3+1)+': '+msg)
  }
 }
 if(version===2026){
  for(const robot of next.robots){
   robot.capacity=effectiveCapacity(robot)
   robot.alignment=.1
   robot.intake=.05
   robot.returnAt=Math.min(8,robot.returnAt)
   robot.preload=Math.min(robot.preload,robot.capacity)
  }
 }
 return {project:next,changes}
}

export function summarizeProject(project){
 if(!project||!Array.isArray(project.robots)||project.robots.length<6)return null
 const red=project.robots.slice(0,3).map(r=>r?.name||'Robot')
 const blue=project.robots.slice(3,6).map(r=>r?.name||'Robot')
 const version=project.game?.version
 const planNote=version===2026&&Array.isArray(project.outpost)
  ?'Plans: '+project.outpost[0]+' / '+project.outpost[1]
  :version===2025&&project.robots[0]?.humanPlan
   ?'Human plan: '+project.robots[0].humanPlan
   :''
 return {
  version,
  seed:project.seed,
  redText:red.join(', '),
  blueText:blue.join(', '),
  rolesText:project.robots.slice(0,3).map(r=>r?.role||'—').join(' · '),
  planNote
 }
}

function formatTimestamp(value){
 if(!value)return '—'
 const parsed=new Date(value)
 return Number.isNaN(parsed.getTime())?String(value):parsed.toLocaleString()
}

function formatPercent(completed,total){
 if(!total||total<=0)return '0.0%'
 return (Math.min(100,Math.max(0,(Number(completed)||0)/total*100))).toFixed(1)+'%'
}

function shortId(id){
 const text=String(id??'')
 return text.length>12?text.slice(0,8)+'…':text
}

function defaultEntryLabel(project,index,redAlliance,blueAlliance){
 const parts=[]
 if(redAlliance?.name)parts.push(redAlliance.name)
 else if(project?.robots?.[0]?.name)parts.push(project.robots.slice(0,3).map(r=>r.name).join(' / '))
 if(blueAlliance?.name)parts.push('vs '+blueAlliance.name)
 const base=parts.join(' ').trim()||('Architecture '+(index+1))
 return base.slice(0,MAX_LABEL_LENGTH)
}

function statusPill(status){
 const safe=KNOWN_STATUSES.has(status)?status:'queued'
 return '<span class="sim-status sim-status-'+safe+'">'+esc(formatRunStatus(safe))+'</span>'
}

export function createSimRunPanel({
 getCurrentProject,
 getLibrary,
 getAlliances,
 onOpenProject=null,
 onNotify=null,
 fetchImpl=(...args)=>globalThis.fetch(...args),
 storage=globalThis.localStorage,
 pollIntervalMs=1000
}){
 const root=document.createElement('section')
 root.className='pad sim-runs-panel'
 root.id='simRunsPanel'
 root.setAttribute('aria-labelledby','simRunsTitle')

 root.innerHTML=
  '<div class="sim-runs-head">'+
   '<div>'+
    '<h2 id="simRunsTitle">Large architecture simulation runs</h2>'+
    '<p>Queue labeled snapshots of distinct robot architectures, run thousands of matches per entry on the local server, reopen saved runs across reloads or restarts, and download per-match NDJSON.</p>'+
   '</div>'+
   '<div class="row sim-runs-head-actions">'+
    '<button type="button" data-refresh-runs>Refresh saved runs</button>'+
   '</div>'+
  '</div>'+

  '<section class="sim-subcard" aria-label="Queue architecture snapshot">'+
   '<h3>1. Queue architecture snapshot</h3>'+
   '<p data-source-summary></p>'+
   '<div class="grid sim-builder-grid">'+
    '<label>Entry label<input type="text" maxlength="'+MAX_LABEL_LENGTH+'" data-entry-label placeholder="e.g. Fast turret trio vs defense"></label>'+
    '<label>Matches<input type="number" min="1" max="'+MAX_MATCH_COUNT+'" step="1" value="'+DEFAULT_MATCH_COUNT+'" data-entry-count></label>'+
    '<label data-red-alliance-wrap>Red alliance snapshot<select data-red-alliance></select></label>'+
    '<label data-blue-alliance-wrap>Blue alliance snapshot<select data-blue-alliance></select></label>'+
   '</div>'+
   '<div class="row sim-preset-row">'+
    '<span>Quick matches:</span>'+
    MATCH_PRESETS.map(n=>'<button type="button" class="sim-chip" data-match-preset="'+n+'">'+n.toLocaleString()+'</button>').join('')+
   '</div>'+
   '<details class="sim-station-overrides" data-station-details>'+
    '<summary>Override individual stations from saved robots</summary>'+
    '<div class="grid sim-station-grid" data-station-grid></div>'+
   '</details>'+
   '<div class="row sim-builder-actions">'+
    '<button type="button" class="primary" data-add-entry>Add snapshot to queue</button>'+
    '<button type="button" data-quick-add-current>Quick add current lineup</button>'+
    '<span role="status" data-builder-status></span>'+
   '</div>'+
  '</section>'+

  '<section class="sim-subcard" aria-label="Queued simulation entries">'+
   '<div class="sim-subcard-head">'+
    '<h3>2. Queued entries</h3>'+
    '<span data-queue-summary>0 snapshots · 0 total matches</span>'+
   '</div>'+
   '<div data-queue-container></div>'+
   '<div class="row sim-launch-row">'+
    '<label class="sim-run-name-label">Run name (optional)<input type="text" maxlength="'+MAX_NAME_LENGTH+'" data-run-name placeholder="e.g. Weekend architecture sweep"></label>'+
    '<button type="button" class="primary" data-launch-run disabled>Launch saved run</button>'+
    '<button type="button" data-clear-queue disabled>Clear queue</button>'+
   '</div>'+
   '<p role="status" data-launch-status></p>'+
  '</section>'+

  '<section class="sim-subcard" aria-label="Active run progress and details" data-run-detail-card hidden>'+
   '<div class="sim-subcard-head">'+
    '<div>'+
     '<h3 data-detail-title>Saved run</h3>'+
     '<p class="sim-detail-meta" data-detail-meta></p>'+
    '</div>'+
    '<div class="row sim-detail-actions">'+
     '<span data-detail-status></span>'+
     '<button type="button" data-detail-refresh>Refresh</button>'+
     '<button type="button" data-detail-requeue>Load into queue</button>'+
     '<button type="button" class="primary" data-detail-download>Download NDJSON</button>'+
     '<button type="button" data-detail-close>Close</button>'+
    '</div>'+
   '</div>'+
   '<div class="sim-progress-block">'+
    '<div class="sim-progress-text"><strong data-detail-progress-label>0 / 0 matches</strong><span data-detail-percent>0.0%</span></div>'+
    '<progress max="1" value="0" aria-label="Simulation run progress" data-detail-progress></progress>'+
   '</div>'+
   '<p class="sim-error-banner" role="alert" data-detail-error hidden></p>'+
   '<div data-detail-entries></div>'+
  '</section>'+

  '<section class="sim-subcard" aria-label="Saved simulation runs">'+
   '<div class="sim-subcard-head">'+
    '<h3>3. Saved runs</h3>'+
    '<span data-runs-summary>Not loaded yet</span>'+
   '</div>'+
   '<p role="status" data-runs-status></p>'+
   '<div data-runs-list></div>'+
  '</section>'

 const q=s=>root.querySelector(s)
 const queue=[]
 let nextQueueId=1
 let savedRuns=[]
 let selectedRun=null
 let selectedRunId=null
 let pollTimer=null
 let detailRequestId=0
 let listRequestId=0
 let destroyed=false
 let launching=false
 let lastBuilderVersion=null

 function readLastRunId(){
  try{return storage?.getItem?.(LAST_RUN_KEY)||null}catch{return null}
 }
 function writeLastRunId(id){
  try{
   if(id)storage?.setItem?.(LAST_RUN_KEY,id)
   else storage?.removeItem?.(LAST_RUN_KEY)
  }catch{}
 }

 function notify(msg){
  if(onNotify)onNotify(msg)
 }

 async function requestJson(path,options={}){
  const res=await fetchImpl(path,options)
  const data=await res.json().catch(()=>null)
  if(!res.ok){
   const message=data?.error??('Server returned HTTP '+res.status+' for '+path+'.')
   const err=Error(message)
   err.status=res.status
   throw err
  }
  if(data===null)throw Error('Server returned an unreadable response for '+path+'.')
  return data
 }

 function currentVersion(){
  return getCurrentProject()?.game?.version
 }

 function refreshBuilderOptions(){
  const project=getCurrentProject()
  if(!project)return
  const version=project.game?.version
  const alliances=getAlliances(version)||[]
  const robots=getLibrary(version)||[]
  const summary=summarizeProject(project)

  q('[data-source-summary]').textContent=summary
   ?'Current '+summary.version+' lineup · Red: '+summary.redText+' · Blue: '+summary.blueText+(summary.planNote?' · '+summary.planNote:'')
   :'Current lineup ready to snapshot.'

  const redSelect=q('[data-red-alliance]')
  const blueSelect=q('[data-blue-alliance]')
  const redPrev=redSelect.value
  const bluePrev=blueSelect.value

  const buildAllianceOptions=(select,sideLabel,prev)=>{
   const options=[new Option('Keep current '+sideLabel,'')]
   alliances.forEach((alliance,idx)=>{
    const planLabel=alliance.plan?' · '+alliance.plan:''
    options.push(new Option(alliance.name+planLabel,String(idx)))
   })
   select.replaceChildren(...options)
   if(version===lastBuilderVersion&&[...select.options].some(o=>o.value===prev))select.value=prev
   else select.value=''
  }

  buildAllianceOptions(redSelect,'Red',redPrev)
  buildAllianceOptions(blueSelect,'Blue',bluePrev)
  const hasAlliances=alliances.length>0
  q('[data-red-alliance-wrap]').hidden=!hasAlliances
  q('[data-blue-alliance-wrap]').hidden=!hasAlliances

  const stationGrid=q('[data-station-grid]')
  const prevStations=[...stationGrid.querySelectorAll('select')].map(s=>s.value)
  stationGrid.innerHTML=project.robots.map((r,i)=>{
   const slot=(i<3?'R':'B')+(i%3+1)
   return '<label>'+slot+' override<select data-station-override="'+i+'">'+
    '<option value="">Use alliance / current ('+esc(r.name)+')</option>'+
    robots.map((design,j)=>'<option value="'+j+'">'+esc(design.name)+'</option>').join('')+
    '</select></label>'
  }).join('')
  if(version===lastBuilderVersion){
   stationGrid.querySelectorAll('select').forEach((sel,i)=>{
    const prev=prevStations[i]
    if(prev&&[...sel.options].some(o=>o.value===prev))sel.value=prev
   })
  }
  q('[data-station-details]').hidden=robots.length===0
  lastBuilderVersion=version
 }

 function renderQueue(){
  const total=queue.reduce((sum,e)=>sum+(parseMatchCount(e.count)||0),0)
  q('[data-queue-summary]').textContent=queue.length+(queue.length===1?' snapshot':' snapshots')+' · '+total.toLocaleString()+' total matches'
  q('[data-launch-run]').disabled=launching||queue.length===0
  q('[data-clear-queue]').disabled=launching||queue.length===0

  const container=q('[data-queue-container]')
  if(!queue.length){
   container.innerHTML='<p class="sim-empty">No snapshots queued yet. Add your current lineup or pick saved alliances above.</p>'
   return
  }

  container.innerHTML='<div class="result-table"><table><thead><tr>'+
   '<th>#</th><th>Label</th><th>Architecture snapshot</th><th>Game</th><th>Matches</th><th>Actions</th>'+
   '</tr></thead><tbody>'+
   queue.map((entry,idx)=>{
    const summary=summarizeProject(entry.project)
    const arch=summary
     ?'<div class="sim-arch-cell"><span><b>Red:</b> '+esc(summary.redText)+'</span><span><b>Blue:</b> '+esc(summary.blueText)+'</span>'+(summary.planNote?'<small class="sim-arch-note">'+esc(summary.planNote)+'</small>':'')+'</div>'
     :'—'
    return '<tr data-queue-row="'+entry.id+'">'+
     '<td>'+(idx+1)+'</td>'+
     '<td><input type="text" class="sim-inline-label" maxlength="'+MAX_LABEL_LENGTH+'" aria-label="Label for queued entry '+(idx+1)+'" data-edit-label="'+entry.id+'" value="'+esc(entry.label)+'"></td>'+
     '<td>'+arch+'</td>'+
     '<td>'+esc(summary?.version??'—')+'</td>'+
     '<td><input type="number" class="sim-inline-count" min="1" max="'+MAX_MATCH_COUNT+'" step="1" aria-label="Matches for '+esc(entry.label)+'" data-edit-count="'+entry.id+'" value="'+esc(entry.count)+'"></td>'+
     '<td class="sim-row-actions">'+
      '<button type="button" data-duplicate-entry="'+entry.id+'" title="Duplicate snapshot">Duplicate</button> '+
      '<button type="button" data-remove-entry="'+entry.id+'" aria-label="Remove '+esc(entry.label)+'">Remove</button>'+
     '</td>'+
    '</tr>'
   }).join('')+
   '</tbody></table></div>'
 }

 function addSnapshot({quick=false}={}){
  const statusEl=q('[data-builder-status]')
  try{
   const baseProject=getCurrentProject()
   const version=baseProject.game?.version
   const alliances=getAlliances(version)||[]
   const robots=getLibrary(version)||[]

   const redVal=quick?'':q('[data-red-alliance]').value
   const blueVal=quick?'':q('[data-blue-alliance]').value
   const redAlliance=redVal!==''?alliances[Number(redVal)]:null
   const blueAlliance=blueVal!==''?alliances[Number(blueVal)]:null

   const stationOverrides=quick?null:[...q('[data-station-grid]').querySelectorAll('select')].map(sel=>sel.value!==''?robots[Number(sel.value)]:null)
   const countRaw=q('[data-entry-count]').value
   const count=parseMatchCount(countRaw)
   if(count===null)throw Error('Matches must be a whole number from 1 to '+MAX_MATCH_COUNT.toLocaleString()+'.')

   const labelInput=q('[data-entry-label]')
   const label=(quick?'':labelInput.value.trim())||defaultEntryLabel(baseProject,queue.length,redAlliance,blueAlliance)
   if(label.length>MAX_LABEL_LENGTH)throw Error('Entry label must be '+MAX_LABEL_LENGTH+' characters or fewer.')

   const {project,changes}=buildSnapshotProject(baseProject,{redAlliance,blueAlliance,stationOverrides})
   queue.push({id:nextQueueId++,label,count,project})
   if(!quick)labelInput.value=''
   renderQueue()
   const note=changes.length?' Adjustments: '+changes.join(' '):''
   statusEl.textContent='Queued "'+label+'" ('+count.toLocaleString()+' matches).'+note
  }catch(error){
   statusEl.textContent=error.message
  }
 }

 function renderRunDetail(){
  const card=q('[data-run-detail-card]')
  if(!selectedRun){
   card.hidden=true
   return
  }
  card.hidden=false
  const run=selectedRun
  const completed=Number(run.completed)||0
  const total=Number(run.total)||0
  const pct=formatPercent(completed,total)
  const isDone=isTerminalStatus(run.status)
  const canDownload=completed>0||run.status==='completed'

  q('[data-detail-title]').textContent=run.name||'Run '+shortId(run.id)
  q('[data-detail-meta]').textContent='ID: '+run.id+' · Created '+formatTimestamp(run.createdAt)+' · Updated '+formatTimestamp(run.updatedAt)
  q('[data-detail-status]').innerHTML=statusPill(run.status)
  q('[data-detail-progress-label]').textContent=completed.toLocaleString()+' / '+total.toLocaleString()+' matches'
  q('[data-detail-percent]').textContent=pct

  const progress=q('[data-detail-progress]')
  progress.max=Math.max(1,total)
  progress.value=Math.min(Math.max(0,completed),Math.max(1,total))

  const errEl=q('[data-detail-error]')
  if(run.error){
   errEl.hidden=false
   errEl.textContent=String(run.error)
  }else{
   errEl.hidden=true
   errEl.textContent=''
  }

  const dlBtn=q('[data-detail-download]')
  dlBtn.disabled=!canDownload
  dlBtn.textContent=isDone&&run.status==='completed'?'Download NDJSON':'Download partial NDJSON'
  dlBtn.title=canDownload?'Download per-match NDJSON results':'No committed match results are available yet'

  const entries=Array.isArray(run.entries)?run.entries:[]
  q('[data-detail-requeue]').disabled=!entries.some(entry=>entry?.project)

  const entriesEl=q('[data-detail-entries]')
  if(!entries.length){
   entriesEl.innerHTML='<p class="sim-empty">No entry details reported for this run.</p>'
   return
  }

  entriesEl.innerHTML='<div class="result-table"><table><thead><tr>'+
   '<th>#</th><th>Label</th><th>Architecture</th><th>Game / Seed</th><th>Progress</th><th>Actions</th>'+
   '</tr></thead><tbody>'+
   entries.map((entry,idx)=>{
    const count=Number(entry.count)||0
    const done=Number(entry.completed)||0
    const summary=summarizeProject(entry.project)
    const arch=summary
     ?'<div class="sim-arch-cell"><span><b>Red:</b> '+esc(summary.redText)+'</span><span><b>Blue:</b> '+esc(summary.blueText)+'</span>'+(summary.planNote?'<small class="sim-arch-note">'+esc(summary.planNote)+'</small>':'')+'</div>'
     :'<span class="sim-arch-note">Project omitted</span>'
    const entryIndex=entry.entryIndex??idx
    const hasProject=Boolean(entry.project)
    return '<tr>'+
     '<td>'+(entryIndex+1)+'</td>'+
     '<td><b>'+esc(entry.label)+'</b></td>'+
     '<td>'+arch+'</td>'+
     '<td>'+esc(entry.gameVersion??summary?.version??'—')+'<br><small class="sim-arch-note">Seed '+esc(entry.seed??summary?.seed??'—')+'</small></td>'+
     '<td><div class="sim-entry-progress"><meter min="0" max="'+Math.max(1,count)+'" value="'+Math.min(done,count)+'"></meter><span>'+done.toLocaleString()+' / '+count.toLocaleString()+' ('+formatPercent(done,count)+')</span></div></td>'+
     '<td class="sim-row-actions">'+
      (hasProject&&onOpenProject?'<button type="button" data-open-entry-project="'+idx+'">Simulate</button> ':'')+
      (hasProject?'<button type="button" data-requeue-entry="'+idx+'">Copy to queue</button>':'—')+
     '</td>'+
    '</tr>'
   }).join('')+
   '</tbody></table></div>'
 }

 function renderRunsList(){
  const summaryEl=q('[data-runs-summary]')
  const listEl=q('[data-runs-list]')
  summaryEl.textContent=savedRuns.length+(savedRuns.length===1?' saved run':' saved runs')

  if(!savedRuns.length){
   listEl.innerHTML='<p class="sim-empty">No saved simulation runs yet. Launch a queued run above to persist it locally.</p>'
   return
  }

  listEl.innerHTML='<div class="result-table"><table><thead><tr>'+
   '<th>Run</th><th>Status</th><th>Entries</th><th>Progress</th><th>Updated</th><th>Actions</th>'+
   '</tr></thead><tbody>'+
   savedRuns.map(run=>{
    const completed=Number(run.completed)||0
    const total=Number(run.total)||0
    const entryCount=Array.isArray(run.entries)?run.entries.length:'—'
    const canDownload=completed>0||run.status==='completed'
    const isSelected=selectedRunId===run.id
    const dlLabel=run.status==='completed'?'NDJSON':'Partial NDJSON'
    return '<tr class="'+(isSelected?'sim-run-selected':'')+'">'+
     '<td><b>'+esc(run.name||'Run '+shortId(run.id))+'</b><br><small class="sim-arch-note">'+esc(shortId(run.id))+'</small></td>'+
     '<td>'+statusPill(run.status)+'</td>'+
     '<td>'+esc(entryCount)+'</td>'+
     '<td><div class="sim-entry-progress"><meter min="0" max="'+Math.max(1,total)+'" value="'+Math.min(completed,total)+'"></meter><span>'+completed.toLocaleString()+' / '+total.toLocaleString()+' ('+formatPercent(completed,total)+')</span></div></td>'+
     '<td>'+esc(formatTimestamp(run.updatedAt??run.createdAt))+'</td>'+
     '<td class="sim-row-actions">'+
      '<button type="button" data-open-run="'+esc(run.id)+'">'+(isSelected?'Viewing':'Open')+'</button> '+
      '<button type="button" data-download-run="'+esc(run.id)+'" '+(canDownload?'':'disabled')+'>'+dlLabel+'</button>'+
     '</td>'+
    '</tr>'
   }).join('')+
   '</tbody></table></div>'
 }

 function stopPolling(){
  if(pollTimer!==null){
   clearTimeout(pollTimer)
   pollTimer=null
  }
 }

 function schedulePolling(){
  stopPolling()
  if(destroyed||!root.isConnected)return
  const detailActive=selectedRun&&!isTerminalStatus(selectedRun.status)
  const listHasActive=savedRuns.some(run=>!isTerminalStatus(run.status))
  if(!detailActive&&!listHasActive)return
  const delay=detailActive?pollIntervalMs:Math.max(2500,pollIntervalMs*2)
  pollTimer=setTimeout(async()=>{
   pollTimer=null
   if(destroyed||!root.isConnected)return
   if(detailActive&&selectedRunId){
    await fetchRunDetail(selectedRunId,{quiet:true})
   }else{
    await fetchRunsList({quiet:true,autoOpenLast:false})
   }
  },delay)
 }

 async function fetchRunsList({quiet=false,autoOpenLast=false}={}){
  const reqId=++listRequestId
  const statusEl=q('[data-runs-status]')
  if(!quiet)statusEl.textContent='Loading saved runs…'
  try{
   const data=await requestJson('/simulation-runs')
   if(destroyed||reqId!==listRequestId)return
   savedRuns=normalizeRunsList(data)
   statusEl.textContent=''
   renderRunsList()

   if(autoOpenLast&&!selectedRunId){
    const lastId=readLastRunId()
    if(lastId&&savedRuns.some(r=>r.id===lastId)){
     await fetchRunDetail(lastId,{quiet:true})
     return
    }
    if(lastId)writeLastRunId(null)
   }
   schedulePolling()
  }catch(error){
   if(destroyed||reqId!==listRequestId)return
   statusEl.textContent=error.status===404
    ?'Saved simulation runs endpoint is unavailable (HTTP 404). Restart the server once the backend update is active.'
    :'Could not load saved runs: '+error.message
   renderRunsList()
  }
 }

 async function fetchRunDetail(id,{quiet=false}={}){
  stopPolling()
  const reqId=++detailRequestId
  const previousStatus=selectedRun?.id===id?selectedRun.status:null
  selectedRunId=id
  writeLastRunId(id)
  if(!quiet)q('[data-runs-status]').textContent='Opening saved run…'
  try{
   const run=await requestJson('/simulation-runs/'+encodeURIComponent(id))
   if(destroyed||reqId!==detailRequestId)return
   selectedRun=run
   if(!quiet)q('[data-runs-status]').textContent=''

   const listIndex=savedRuns.findIndex(item=>item.id===run.id)
   const listSummary={...run,entries:Array.isArray(run.entries)?run.entries.map(({project,...meta})=>meta):[]}
   if(listIndex>=0)savedRuns[listIndex]=listSummary
   else savedRuns.unshift(listSummary)

   renderRunDetail()
   renderRunsList()

   if(previousStatus&&previousStatus!==run.status&&isTerminalStatus(run.status)){
    notify('Simulation run "'+(run.name||shortId(run.id))+'" '+run.status+'.')
    fetchRunsList({quiet:true,autoOpenLast:false})
    return
   }
   schedulePolling()
  }catch(error){
   if(destroyed||reqId!==detailRequestId)return
   if(error.status===404&&readLastRunId()===id)writeLastRunId(null)
   q('[data-runs-status]').textContent='Could not open run: '+error.message
  }
 }

 function downloadRunResults(run){
  const link=document.createElement('a')
  link.href='/simulation-runs/'+encodeURIComponent(run.id)+'/results'
  link.download=''
  document.body.append(link)
  link.click()
  link.remove()
 }

 async function launchQueue(){
  if(launching)return
  const launchStatus=q('[data-launch-status]')
  let payload
  try{
   payload=buildRunPayload(queue,q('[data-run-name]').value)
  }catch(error){
   launchStatus.textContent=error.message
   return
  }
  launching=true
  q('[data-launch-run]').disabled=true
  q('[data-clear-queue]').disabled=true
  launchStatus.textContent='Submitting run to local engine…'
  try{
   const created=await requestJson('/simulation-runs',{
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body:JSON.stringify(payload)
   })
   if(destroyed)return
   queue.length=0
   q('[data-run-name]').value=''
   renderQueue()
   launchStatus.textContent='Launched "'+(created.name||shortId(created.id))+'" ('+formatRunStatus(created.status)+').'
   notify('Simulation run launched.')
   if(created.id){
    selectedRun=created
    selectedRunId=created.id
    writeLastRunId(created.id)
    renderRunDetail()
   }
   await fetchRunsList({quiet:true,autoOpenLast:false})
   if(created.id)await fetchRunDetail(created.id,{quiet:true})
  }catch(error){
   if(!destroyed)launchStatus.textContent='Could not launch run: '+error.message
  }finally{
   launching=false
   if(!destroyed){
    q('[data-launch-run]').disabled=queue.length===0
    q('[data-clear-queue]').disabled=queue.length===0
   }
  }
 }

 // Event wiring
 root.addEventListener('click',async event=>{
  const presetBtn=event.target.closest('[data-match-preset]')
  if(presetBtn){
   q('[data-entry-count]').value=presetBtn.dataset.matchPreset
   return
  }
  if(event.target.closest('[data-add-entry]')){
   addSnapshot({quick:false})
   return
  }
  if(event.target.closest('[data-quick-add-current]')){
   addSnapshot({quick:true})
   return
  }
  if(event.target.closest('[data-clear-queue]')){
   queue.length=0
   renderQueue()
   q('[data-launch-status]').textContent=''
   return
  }
  if(event.target.closest('[data-launch-run]')){
   await launchQueue()
   return
  }
  if(event.target.closest('[data-refresh-runs]')){
   await fetchRunsList({quiet:false,autoOpenLast:false})
   return
  }
  const dupBtn=event.target.closest('[data-duplicate-entry]')
  if(dupBtn){
   const id=Number(dupBtn.dataset.duplicateEntry)
   const source=queue.find(entry=>entry.id===id)
   if(source){
    const copyLabel=(source.label.slice(0,MAX_LABEL_LENGTH-5)+' copy').trim()
    queue.push({id:nextQueueId++,label:copyLabel,count:source.count,project:structuredClone(source.project)})
    renderQueue()
   }
   return
  }
  const remBtn=event.target.closest('[data-remove-entry]')
  if(remBtn){
   const id=Number(remBtn.dataset.removeEntry)
   const idx=queue.findIndex(entry=>entry.id===id)
   if(idx>=0){queue.splice(idx,1);renderQueue()}
   return
  }
  const openRunBtn=event.target.closest('[data-open-run]')
  if(openRunBtn){
   await fetchRunDetail(openRunBtn.dataset.openRun,{quiet:false})
   return
  }
  const dlRunBtn=event.target.closest('[data-download-run]')
  if(dlRunBtn){
   const runId=dlRunBtn.dataset.downloadRun
   const run=selectedRun?.id===runId?selectedRun:savedRuns.find(r=>r.id===runId)
   if(run)downloadRunResults(run)
   return
  }
  if(event.target.closest('[data-detail-refresh]')){
   if(selectedRunId)await fetchRunDetail(selectedRunId,{quiet:false})
   return
  }
  if(event.target.closest('[data-detail-close]')){
   stopPolling()
   selectedRun=null
   selectedRunId=null
   writeLastRunId(null)
   renderRunDetail()
   renderRunsList()
   schedulePolling()
   return
  }
  if(event.target.closest('[data-detail-download]')){
   if(selectedRun)downloadRunResults(selectedRun)
   return
  }
  if(event.target.closest('[data-detail-requeue]')){
   if(!selectedRun?.entries)return
   let added=0
   for(const entry of selectedRun.entries){
    if(!entry?.project)continue
    queue.push({
     id:nextQueueId++,
     label:String(entry.label||'Snapshot').slice(0,MAX_LABEL_LENGTH),
     count:parseMatchCount(entry.count)||DEFAULT_MATCH_COUNT,
     project:structuredClone(entry.project)
    })
    added++
   }
   renderQueue()
   q('[data-launch-status]').textContent=added
    ?'Loaded '+added+(added===1?' snapshot':' snapshots')+' into the queue.'
    :'No project snapshots were available to load.'
   return
  }
  const requeueEntryBtn=event.target.closest('[data-requeue-entry]')
  if(requeueEntryBtn){
   const entry=selectedRun?.entries?.[Number(requeueEntryBtn.dataset.requeueEntry)]
   if(entry?.project){
    queue.push({
     id:nextQueueId++,
     label:String(entry.label||'Snapshot').slice(0,MAX_LABEL_LENGTH),
     count:parseMatchCount(entry.count)||DEFAULT_MATCH_COUNT,
     project:structuredClone(entry.project)
    })
    renderQueue()
    q('[data-launch-status]').textContent='Copied "'+entry.label+'" into the queue.'
   }
   return
  }
  const openEntryProjectBtn=event.target.closest('[data-open-entry-project]')
  if(openEntryProjectBtn&&onOpenProject){
   const entry=selectedRun?.entries?.[Number(openEntryProjectBtn.dataset.openEntryProject)]
   if(entry?.project){
    openEntryProjectBtn.disabled=true
    try{await onOpenProject(structuredClone(entry.project))}
    catch(error){notify('Could not open snapshot: '+error.message)}
    finally{openEntryProjectBtn.disabled=false}
   }
  }
 })

 root.addEventListener('input',event=>{
  const labelEdit=event.target.closest('[data-edit-label]')
  if(labelEdit){
   const entry=queue.find(item=>item.id===Number(labelEdit.dataset.editLabel))
   if(entry)entry.label=labelEdit.value
   return
  }
  const countEdit=event.target.closest('[data-edit-count]')
  if(countEdit){
   const entry=queue.find(item=>item.id===Number(countEdit.dataset.editCount))
   if(entry){
    entry.count=countEdit.value
    const total=queue.reduce((sum,e)=>sum+(parseMatchCount(e.count)||0),0)
    q('[data-queue-summary]').textContent=queue.length+(queue.length===1?' snapshot':' snapshots')+' · '+total.toLocaleString()+' total matches'
   }
  }
 })

 refreshBuilderOptions()
 renderQueue()
 renderRunDetail()

 return {
  element:root,
  refresh(){
   refreshBuilderOptions()
   renderQueue()
   renderRunDetail()
   if(selectedRunId){
    fetchRunDetail(selectedRunId,{quiet:true})
   }
   fetchRunsList({quiet:false,autoOpenLast:true})
  },
  destroy(){
   destroyed=true
   stopPolling()
  }
 }
}
