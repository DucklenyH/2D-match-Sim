import {
 studyProfiles,
 studyFields,
 makeStudyRobot,
 studyRobotValues,
 studyFieldPools,
 studyScenarios
} from './robot-study-model.js'

const LAST_STUDY_KEY='drivebase.robotStudies.lastSelected'
const DEFAULT_MAX_MATCHES=1200
const MAX_MATCHES_LIMIT=100000
const MAX_POLL_ERRORS=5
const MATCH_PRESETS=[300,600,1200,2400,4800]
const TERMINAL_STATUSES=new Set(['completed','failed','interrupted'])
const KNOWN_STATUSES=new Set(['queued','running','completed','failed','interrupted'])
const SCENARIO_META_DEFAULTS={
 qualification:{
  id:'qualification',
  label:'Qualification',
  description:'Low-heavy field with shared draws for every concept.'
 },
 playoff:{
  id:'playoff',
  label:'Playoff',
  description:'Stronger field with shared draws for every concept.'
 },
 average:{
  id:'average',
  label:'Average',
  description:'Head-to-head round robin with two Average partners per side.'
 },
 weak:{
  id:'weak',
  label:'Weak',
  description:'Two Low teammates vs three Low opponents.'
 }
}
const QUAL_DELTA_COLUMNS=[
 {key:'anyRPChanceDelta',label:'Any RP Δ'},
 {key:'anyBonusRPChanceDelta',label:'Bonus RP Δ'},
 {key:'energizedChanceDelta',label:'Energized Δ'},
 {key:'superchargedChanceDelta',label:'Supercharged Δ'},
 {key:'traversalChanceDelta',label:'Traversal Δ'}
]
const PRIMARY_FIELD_RE=/capacity|throughput|shot|shoot|rate|speed|accel/i
const EXCLUDE_PRIMARY_RE=/movingShot|autoReturn/i
const CONCEPT_DRAG_TYPE='application/x-robot-study-concept'

const esc=v=>String(v??'')
 .replaceAll('&','&amp;')
 .replaceAll('<','&lt;')
 .replaceAll('>','&gt;')
 .replaceAll('"','&quot;')
 .replaceAll("'",'&#39;')

function slugify(text){
 const s=String(text??'').toLowerCase().replace(/[^a-z0-9]+/g,'-').replace(/^-+|-+$/g,'')
 return s.slice(0,28)||'robot'
}

export function isStudyTerminal(status){
 return TERMINAL_STATUSES.has(status)
}

export function formatStudyStatus(status){
 const key=KNOWN_STATUSES.has(status)?status:'queued'
 return key[0].toUpperCase()+key.slice(1)
}

export function formatStudyRate(value){
 if(value===null||value===undefined||value==='')return '—'
 const num=Number(value)
 if(!Number.isFinite(num))return '—'
 return (num*100).toFixed(1)+'%'
}

export function formatStudyDeltaRate(value){
 if(value===null||value===undefined||value==='')return '—'
 const num=Number(value)
 if(!Number.isFinite(num))return '—'
 const pct=num*100
 const sign=pct>0.0001?'+':''
 return sign+pct.toFixed(1)+'%'
}

export function formatStudyNumber(value,digits=2){
 if(value===null||value===undefined||value==='')return '—'
 const num=Number(value)
 if(!Number.isFinite(num))return '—'
 return num.toFixed(digits)
}

export function formatStudyDeltaNumber(value,digits=2){
 if(value===null||value===undefined||value==='')return '—'
 const num=Number(value)
 if(!Number.isFinite(num))return '—'
 const sign=num>0.0001?'+':''
 return sign+num.toFixed(digits)
}

function isFiniteNum(value){
 return value!==null&&value!==undefined&&value!==''&&Number.isFinite(Number(value))
}

function deltaClass(value){
 if(!isFiniteNum(value))return ''
 const num=Number(value)
 if(num>0.0005)return 'rs-delta-pos'
 if(num<-0.0005)return 'rs-delta-neg'
 return 'rs-delta-flat'
}

function isBenchmarkId(id){
 return String(id??'').trim().toLowerCase()==='average'
}

function parseIntInRange(raw,min,max){
 const text=typeof raw==='string'?raw.trim():raw
 if(text===''||text===null||text===undefined)return null
 const num=Number(text)
 if(!Number.isInteger(num)||num<min||num>max)return null
 return num
}

function safeClone(value){
 return value===undefined?undefined:structuredClone(value)
}

function shortId(id){
 const text=String(id??'')
 return text.length>12?text.slice(0,8)+'…':text
}

function formatTimestamp(value){
 if(!value)return '—'
 const d=new Date(value)
 return Number.isNaN(d.getTime())?String(value):d.toLocaleString()
}

function statusPill(status){
 const safe=KNOWN_STATUSES.has(status)?status:'queued'
 return '<span class="sim-status sim-status-'+safe+'">'+esc(formatStudyStatus(safe))+'</span>'
}

export function normalizeStudyList(data){
 const list=Array.isArray(data)?data:Array.isArray(data?.studies)?data.studies:Array.isArray(data?.runs)?data.runs:null
 if(!list)return []
 return list.slice().sort((a,b)=>{
  const ta=Date.parse(a?.updatedAt??a?.createdAt??'')||0
  const tb=Date.parse(b?.updatedAt??b?.createdAt??'')||0
  return tb-ta
 })
}

export function planStudyMatches({candidateCount,maxMatches}){
 const count=Math.max(0,Math.floor(Number(candidateCount)||0))
 const n=count>0?count+1:1 // includes Average benchmark
 const qualPerRound=count>0?2*n:0
 const playoffPerRound=count>0?2*n:0
 const minimum=qualPerRound+playoffPerRound
 const parsed=parseIntInRange(maxMatches,1,MAX_MATCHES_LIMIT)
 if(count<1||parsed===null){
  return {n,qualPerRound,playoffPerRound,minimum,rounds:0,total:0,qualMatches:0,playoffMatches:0,maxMatches:parsed,valid:parsed!==null,tooLow:false}
 }
 if(parsed<minimum){
  return {n,qualPerRound,playoffPerRound,minimum,rounds:0,total:0,qualMatches:0,playoffMatches:0,maxMatches:parsed,valid:true,tooLow:true}
 }
 const rounds=Math.floor(parsed/minimum)
 const total=rounds*minimum
 return {
  n,
  qualPerRound,
  playoffPerRound,
  minimum,
  rounds,
  total,
  qualMatches:rounds*qualPerRound,
  playoffMatches:rounds*playoffPerRound,
  maxMatches:parsed,
  valid:true,
  tooLow:false
 }
}

export function estimateStudyMatches({candidateCount,maxMatches}){
 return planStudyMatches({candidateCount,maxMatches}).total
}

function formatBasis(basis){
 if(basis==='head-to-head')return 'Head-to-head'
 if(basis==='paired-vs-low')return 'Paired vs Low'
 if(basis==='field-draw'||basis==='shared-field')return 'Shared field draw'
 return basis?String(basis).replaceAll('-',' '):'—'
}

function formatFieldPool({low,average,good,concept}){
 return [low&&low+' Low',average+' Average',good+' Good',concept+' concept slots'].filter(Boolean).join(', ')
}

function formatComparison(comparison){
 if(comparison==='head-to-head')return 'Head-to-head'
 if(comparison==='vs-low')return 'Vs Low alliance'
 if(comparison==='field-draw'||comparison==='shared-field')return 'Shared field draw'
 return comparison?String(comparison).replaceAll('-',' '):''
}

function formatRpKind(rpKind){
 if(rpKind==='qualification')return 'Qualification RP'
 if(rpKind==='descriptive')return 'Descriptive RP (qual metric)'
 if(rpKind==='none')return ''
 return rpKind?String(rpKind):''
}

function formatCompletionReason(reason,progress,{total=0,maxMatches=null}={}){
 if(reason==='converged')return 'Stopped early · win rates converged'
 if(reason==='match-limit'||reason==='max-matches'){
  return total>0&&isFiniteNum(maxMatches)&&total<Number(maxMatches)
   ?'Completed balanced match plan'
   :'Reached maximum matches'
 }
 if(reason==='trial-limit')return 'Reached trial limit'
 return (progress*100).toFixed(1)+'%'
}

export function buildStudyPayload({candidates,maxMatches}){
 const list=Array.isArray(candidates)?candidates:[]
 const filtered=list
  .filter(item=>item&&item.robot&&!item.benchmark&&!isBenchmarkId(item.id))
  .map(item=>{
   const name=String(item.name??item.robot?.name??item.id).trim().slice(0,100)
   const out={id:String(item.id),name,robot:safeClone(item.robot)}
   return out
  })
 if(!filtered.length){
  throw Error('Add at least one concept to the lineup.')
 }
 const seen=new Set()
 for(const c of filtered){
  if(!c.id||seen.has(c.id))throw Error('Each candidate needs a unique ID.')
  seen.add(c.id)
 }
 const plan=planStudyMatches({candidateCount:filtered.length,maxMatches})
 if(!plan.valid||plan.maxMatches===null){
  throw Error('Maximum matches must be a whole number from 1 to '+MAX_MATCHES_LIMIT.toLocaleString()+'.')
 }
 if(plan.tooLow||plan.total<plan.minimum){
  throw Error('Maximum matches is too low. Minimum is '+plan.minimum.toLocaleString()+' matches for '+plan.n+' robots including Average ('+plan.qualPerRound+' qual + '+plan.playoffPerRound+' playoff per round).')
 }
 return {
  mode:'concepts',
  candidates:filtered,
  maxMatches:plan.maxMatches
 }
}

function csvCell(value){
 const text=value===null||value===undefined?'':String(value)
 return /[",\n\r]/.test(text)?'"'+text.replaceAll('"','""')+'"':text
}

function sortQualificationRows(rows){
 return rows.slice().sort((a,b)=>{
  const ra=isFiniteNum(a?.meanRP)?Number(a.meanRP):-Infinity
  const rb=isFiniteNum(b?.meanRP)?Number(b.meanRP):-Infinity
  if(ra!==rb)return rb-ra
  const wa=isFiniteNum(a?.winRate)?Number(a.winRate):-Infinity
  const wb=isFiniteNum(b?.winRate)?Number(b.winRate):-Infinity
  if(wa!==wb)return wb-wa
  const ba=isFiniteNum(a?.anyBonusRPChance)?Number(a.anyBonusRPChance):-Infinity
  const bb=isFiniteNum(b?.anyBonusRPChance)?Number(b.anyBonusRPChance):-Infinity
  if(ba!==bb)return bb-ba
  const sa=isFiniteNum(a?.meanScore)?Number(a.meanScore):-Infinity
  const sb=isFiniteNum(b?.meanScore)?Number(b.meanScore):-Infinity
  return sb-sa
 })
}

function sortPlayoffRows(rows){
 return rows.slice().sort((a,b)=>{
  const wa=isFiniteNum(a?.winRate)?Number(a.winRate):-Infinity
  const wb=isFiniteNum(b?.winRate)?Number(b.winRate):-Infinity
  if(wa!==wb)return wb-wa
  const na=String(a?.name||a?.id||'')
  const nb=String(b?.name||b?.id||'')
  return na.localeCompare(nb)
 })
}

function rankPlayoffRows(rows){
 const sorted=sortPlayoffRows(rows)
 let prevRate=null
 let prevRank=0
 return sorted.map((row,idx)=>{
  const rate=isFiniteNum(row?.winRate)?Number(row.winRate):null
  const rank=rate===null?'—':(prevRate!==null&&Math.abs(rate-prevRate)<=1e-9?prevRank:idx+1)
  if(rate!==null){prevRate=rate;prevRank=rank}
  return {row,rank}
 })
}

function orderScenarioGroups(scenarios){
 if(!Array.isArray(scenarios))return []
 const priority=id=>id==='qualification'?0:id==='playoff'?1:2
 return scenarios.slice().sort((a,b)=>priority(a?.id)-priority(b?.id))
}

function isNewStudySummary(summary){
 const scenarios=Array.isArray(summary?.scenarios)?summary.scenarios:[]
 return scenarios.some(s=>s?.id==='qualification')
}

export function buildStudyCsv(study,scenariosMeta=[]){
 const lines=[]
 const labelFor=id=>scenariosMeta.find(s=>s.id===id)?.label||SCENARIO_META_DEFAULTS[id]?.label||id
 const rankings=Array.isArray(study?.summary?.rankings)?study.summary.rankings:[]
 const scenarios=orderScenarioGroups(study?.summary?.scenarios)
 const features=Array.isArray(study?.summary?.features)?study.summary.features:[]
 const newStudy=isNewStudySummary(study?.summary)

 lines.push([
  'section','scenario','rank','id','name','wins','losses','ties','matches','winRate',
  'meanRP','anyRPChance','anyBonusRPChance','energizedChance','superchargedChance','traversalChance',
  'meanBonusRP','meanScore','vsAverageWinRate'
 ].map(csvCell).join(','))

 if(!newStudy&&rankings.length){
  rankings.forEach((row,idx)=>{
   lines.push([
    'overall','all',idx+1,row.id,row.name,row.wins,row.losses,row.ties,row.matches,row.winRate,
    row.meanRP,row.anyRPChance,row.anyBonusRPChance,row.energizedChance,row.superchargedChance,row.traversalChance,
    row.meanBonusRP,row.meanScore,row.vsAverageWinRate
   ].map(csvCell).join(','))
  })
 }
 for(const group of scenarios){
  const rawList=Array.isArray(group?.rankings)?group.rankings:[]
  const isQual=group?.id==='qualification'
  const isPlayoff=group?.id==='playoff'
  const rankedList=isPlayoff
   ?rankPlayoffRows(rawList)
   :(isQual?sortQualificationRows(rawList):rawList).map((row,idx)=>({row,rank:idx+1}))
  rankedList.forEach(({row,rank})=>{
   lines.push([
    'scenario',labelFor(group.id),rank,row.id,row.name,row.wins,row.losses,row.ties,row.matches,row.winRate,
    isPlayoff?'':row.meanRP,
    isPlayoff?'':row.anyRPChance,
    isPlayoff?'':row.anyBonusRPChance,
    isPlayoff?'':row.energizedChance,
    isPlayoff?'':row.superchargedChance,
    isPlayoff?'':row.traversalChance,
    isPlayoff?'':row.meanBonusRP,
    isPlayoff?'':row.meanScore,
    row.vsAverageWinRate
   ].map(csvCell).join(','))
  })
 }

 const allFeatureEntries=[
  ...(!newStudy?features:[]),
  ...scenarios.flatMap(g=>g?.id==='playoff'?[]:(Array.isArray(g?.features)?g.features:[]))
 ]
 const extraDeltaCols=QUAL_DELTA_COLUMNS.filter(col=>allFeatureEntries.some(f=>isFiniteNum(f?.[col.key])))
 const featureHeader=['section','feature','label','variantId','basis','winRateDelta','rpDelta',...extraDeltaCols.map(c=>c.key),'matches']
 let wroteFeatureHeader=false
 const pushFeatureRow=(section,feat,{omitRp=false}={})=>{
  if(!wroteFeatureHeader){
   lines.push('')
   lines.push(featureHeader.map(csvCell).join(','))
   wroteFeatureHeader=true
  }
  lines.push([
   section,feat.key,feat.label,feat.variantId,feat.basis,feat.winRateDelta,
   omitRp?'':feat.rpDelta,
   ...extraDeltaCols.map(c=>omitRp?'':feat[c.key]),
   feat.matches
  ].map(csvCell).join(','))
 }

 if(!newStudy&&features.length){
  for(const feat of features)pushFeatureRow('overall',feat)
 }
 for(const group of scenarios){
  const sFeats=Array.isArray(group?.features)?group.features:[]
  const isPlayoff=group?.id==='playoff'
  for(const feat of sFeats)pushFeatureRow(labelFor(group.id),feat,{omitRp:isPlayoff})
 }
 return lines.join('\n')+'\n'
}

export function createRobotStudyWorkspace({
 getLibrary,
 saveRobot,
 openOnField,
 openAdvanced,
 onNotify,
 fetchImpl=(...args)=>globalThis.fetch(...args),
 storage=globalThis.localStorage,
 pollIntervalMs=1000
}={}){
 const root=document.createElement('section')
 root.className='pad rs-workspace'
 root.id='robotStudyWorkspace'
 root.setAttribute('aria-label','2026 Robot studies')

 let profiles={average:null,low:null,good:null}
 let fields=[]
 let primaryFields=[]
 let optionalFields=[]
 let scenariosMeta=[]
 let conceptQueue=[]
 let nextConceptSeq=1
 let libraryRobots=[]
 let maxMatches=DEFAULT_MAX_MATCHES
 let launching=false
 let savedRuns=[]
 let historyAvailable=true
 let selectedStudy=null
 let selectedStudyId=null
 let pollTimer=null
 let pollErrors=0
 let detailReqId=0
 let listReqId=0
 let hasAutoRestored=false
 let builderBase='average'
 let editing=null

 function initModelData(){
  const raw=studyProfiles?.()||{}
  profiles={
   dumper:raw.dumper,
   turret:raw.turret,
   average:raw.average??raw.Average??null,
   low:raw.low??raw.Low??raw.weak??null,
   good:raw.good??raw.Good??raw.strong??null
  }
  const rawFields=Array.isArray(studyFields)?studyFields:[]
  fields=rawFields.filter(f=>f&&typeof f.key==='string')
  primaryFields=fields.filter(f=>PRIMARY_FIELD_RE.test(f.key+' '+(f.label||''))&&!EXCLUDE_PRIMARY_RE.test(f.key))
  if(!primaryFields.length)primaryFields=fields.slice(0,4)
  const primarySet=new Set(primaryFields.map(f=>f.key))
  optionalFields=fields.filter(f=>!primarySet.has(f.key))

  const byId=new Map(Object.entries(SCENARIO_META_DEFAULTS).map(([k,v])=>[k,{...v}]))
  if(Array.isArray(studyScenarios)){
   for(const s of studyScenarios){
    if(!s?.id)continue
    const id=String(s.id)
    const fallback=byId.get(id)
    byId.set(id,{
     id,
     label:String(s.label||fallback?.label||id),
     description:String(s.description||fallback?.description||'')
    })
   }
  }
  scenariosMeta=Array.from(byId.values())


 }

 initModelData()

 function readLastStudyId(){
  try{return storage?.getItem?.(LAST_STUDY_KEY)||null}catch{return null}
 }
 function writeLastStudyId(id){
  try{
   if(id)storage?.setItem?.(LAST_STUDY_KEY,id)
   else storage?.removeItem?.(LAST_STUDY_KEY)
  }catch{}
 }
 function notify(message){
  if(typeof onNotify==='function')onNotify(message)
 }

 function formatFieldValue(field,value){
  if(value===undefined||value===null||!Number.isFinite(Number(value)))return '—'
  const num=Number(value)
  if(num===0&&field?.zeroLabel)return field.zeroLabel
  const step=Number(field?.step)||1
  const decimals=step<0.01?3:step<0.1?2:step<1?1:0
  const formatted=num.toFixed(decimals).replace(/\.0+$/,'')
  return field?.unit?formatted+' '+field.unit:formatted
 }

 function specPills(robot){
  if(!robot)return ''
  const vals=studyRobotValues?.(robot)||{}
  const items=primaryFields.filter((f,i)=>i<4||f.key==='shotRange').map(f=>{
   const val=vals[f.key]??(f.key==='shotRange'?0:robot[f.key])
   return '<span>'+esc(f.label)+': <b>'+esc(formatFieldValue(f,val))+'</b></span>'
  })
  return items.join('')
 }

 function uniqueId(prefix,name,existing){
  const base=prefix+'-'+slugify(name)
  let id=base
  let n=2
  while(isBenchmarkId(id)||existing.has(id)){
   id=base+'-'+n++
  }
  return id
 }

 function activeQueue(){
  return conceptQueue.map(v=>({id:v.id,name:v.robot?.name||v.id,robot:v.robot,source:v.source||'Concept',removable:true,conceptId:v.id}))
 }

 function allConceptIds(){
  return new Set(conceptQueue.map(v=>v.id))
 }

 function readFormValues(container){
  const values={}
  const nameInput=container.querySelector('[data-field-name]')
  if(nameInput)values.name=nameInput.value.trim()
  for(const input of container.querySelectorAll('[data-field-key]')){
   const key=input.dataset.fieldKey
   const raw=input.value.trim()
   if(input.validity?.badInput)throw Error('Enter a valid number for '+key+'.')
   if(raw===''){
    if(key==='shotRange')values[key]=null
    continue
   }
   const num=Number(raw)
   if(!Number.isFinite(num))throw Error('Enter a valid number for '+key+'.')
   values[key]=num
  }
  return values
 }

 function writeFormValues(container,robot,nameOverride){
  const values=studyRobotValues?.(robot)||{}
  const nameInput=container.querySelector('[data-field-name]')
  if(nameInput)nameInput.value=nameOverride!==undefined?nameOverride:(robot?.name||'')
  for(const input of container.querySelectorAll('[data-field-key]')){
   const key=input.dataset.fieldKey
   const val=values[key]??robot?.[key]
   input.value=val===undefined||val===null?'':String(val)
  }
 }

 function renderFieldInputs(list,prefix){
  return list.map(f=>{
   const id=prefix+'-'+f.key
   const label=f.label+(f.unit?' ('+f.unit+')':'')+(f.zeroLabel?' · 0 = '+f.zeroLabel:'')
   const attrs=[
    'type="number"',
    f.key==='shotRange'?'placeholder="Default"':'',
    'id="'+esc(id)+'"',
    'data-field-key="'+esc(f.key)+'"',
    f.min!==undefined?'min="'+esc(f.min)+'"':'',
    f.max!==undefined?'max="'+esc(f.max)+'"':'',
    f.step!==undefined?'step="'+esc(f.step)+'"':''
   ].filter(Boolean).join(' ')
   return '<label for="'+esc(id)+'"><span>'+esc(label)+'</span><input '+attrs+'></label>'
  }).join('')
 }

 function renderShell(){
  root.innerHTML=
   '<div class="rs-head">'+
    '<div>'+
     '<h2>Robot concepts</h2>'+
     '<p class="rs-subtle">Compare designs against the Average benchmark in both Qualification and Playoff scenarios.</p>'+
    '</div>'+
    '<div class="row rs-head-actions">'+
     (typeof openAdvanced==='function'?'<button type="button" data-open-advanced>Advanced tools</button>':'')+
    '</div>'+
   '</div>'+

   '<div class="rs-profiles" aria-label="Benchmark and teammate profiles" data-profiles></div>'+

   '<div class="rs-grid">'+
    '<div class="rs-left">'+
     '<section class="sim-subcard">'+
      '<div class="sim-subcard-head">'+
       '<h3>Concept library</h3>'+
       '<span class="rs-subtle">Drag into lineup or click Add</span>'+
      '</div>'+
      '<div class="rs-library-list" role="list" data-library-list></div>'+
     '</section>'+

     '<section class="sim-subcard rs-builder-card" data-builder-card>'+
      '<div class="sim-subcard-head">'+
       '<h3 data-builder-title>Robot Builder</h3>'+
       '<div class="row rs-mini-actions">'+
        '<button type="button" class="sim-chip" data-builder-preset="average">From '+esc(profiles.average?.name||'Average')+'</button>'+
        ['dumper','turret'].filter(key=>profiles[key]).map(key=>'<button type="button" class="sim-chip" data-builder-preset="'+key+'">From '+esc(profiles[key].name||key)+'</button>').join('')+
        (profiles.low?'<button type="button" class="sim-chip" data-builder-preset="low">From '+esc(profiles.low?.name||'Low')+'</button>':'')+
        (profiles.good?'<button type="button" class="sim-chip" data-builder-preset="good">From '+esc(profiles.good?.name||'Good')+'</button>':'')+
       '</div>'+
      '</div>'+
      '<form class="rs-compact-form" data-builder-form>'+
       '<div class="rs-form-primary">'+
        '<label for="rs-build-name"><span>Name</span><input type="text" id="rs-build-name" data-field-name maxlength="36" placeholder="e.g. Turret Sprinter"></label>'+
        renderFieldInputs(primaryFields,'rs-build')+
       '</div>'+
       '<p class="rs-subtle">Robots can shoot at the HUB only from their own alliance zone.</p>'+
       (optionalFields.length?'<details class="rs-optional-fields"><summary>Accuracy &amp; driver skill</summary><div class="rs-form-optional">'+renderFieldInputs(optionalFields,'rs-build')+'</div></details>':'')+
       '<div class="row rs-form-actions">'+
        '<button type="button" class="primary" data-builder-save-queue>Save &amp; queue</button>'+
        '<button type="button" data-builder-queue>Queue only</button>'+
        '<button type="button" data-builder-cancel hidden>Cancel edit</button>'+
        '<button type="button" data-builder-save>Save to library</button>'+
       '</div>'+
       '<p class="rs-status-line" role="status" data-builder-status></p>'+
      '</form>'+
     '</section>'+
    '</div>'+

    '<section class="sim-subcard rs-queue-card" aria-label="Study lineup and launch">'+
     '<div class="sim-subcard-head">'+
      '<h3>Study lineup</h3>'+
      '<span data-queue-count>0 candidates</span>'+
     '</div>'+
     '<div class="rs-bench-row">'+
      '<b class="rs-bench-badge">Average</b>'+
      '<span>Benchmark · included automatically</span>'+
     '</div>'+
     '<div class="rs-dropzone" data-lineup-dropzone aria-label="Queued study candidates"></div>'+
     '<div class="rs-launch-settings">'+
      '<div class="rs-fixed-scenarios" aria-label="Included scenarios" data-scenarios></div>'+
      '<div class="rs-num-row">'+
       '<label>Maximum matches<input type="number" min="1" max="'+MAX_MATCHES_LIMIT+'" step="1" value="'+DEFAULT_MAX_MATCHES+'" data-max-matches aria-describedby="rs-match-plan-note"></label>'+
      '</div>'+
      '<div class="row rs-preset-row">'+
       MATCH_PRESETS.map(n=>'<button type="button" class="sim-chip'+(n===DEFAULT_MAX_MATCHES?' active':'')+'" aria-pressed="'+(n===DEFAULT_MAX_MATCHES)+'" data-match-preset="'+n+'">'+n.toLocaleString()+'</button>').join('')+
      '</div>'+
      '<p class="rs-match-plan" id="rs-match-plan-note" data-match-estimate role="status"></p>'+
      '<p class="rs-subtle">Runs the field simulator without recording replays. Can stop early when results stabilize.</p>'+
     '</div>'+
     '<div class="row rs-launch-actions">'+
      '<button type="button" class="primary rs-run-btn" data-launch-study disabled>Run study</button>'+
      '<button type="button" data-clear-lineup disabled>Clear</button>'+
     '</div>'+
     '<p class="rs-status-line" role="status" data-launch-status></p>'+
    '</section>'+
   '</div>'+

   '<section class="sim-subcard rs-results-card" data-results-card hidden aria-live="polite"></section>'+

   '<section class="sim-subcard rs-history-card" data-history-card>'+
    '<div class="sim-subcard-head">'+
     '<h3>Saved studies</h3>'+
     '<div class="row rs-mini-actions">'+
      '<span class="rs-subtle" data-history-summary></span>'+
      '<button type="button" class="sim-chip" data-refresh-history>Refresh</button>'+
     '</div>'+
    '</div>'+
    '<p class="rs-status-line" role="status" data-history-status></p>'+
    '<div data-history-list></div>'+
   '</section>'

  if(profiles.average){
   writeFormValues(q('[data-builder-form]'),profiles.average,'')
  }
 }

 const q=s=>root.querySelector(s)

 function renderProfiles(){
  const cards=[
   {key:'average',label:profiles.average?.name||'Average',tag:'Benchmark · Auto-included',cls:'rs-profile-avg',robot:profiles.average},
   {key:'low',label:profiles.low?.name||'Low',tag:'Random Qual field pool',cls:'rs-profile-low',robot:profiles.low},
   {key:'good',label:profiles.good?.name||'Good',tag:'Qual field pool · Playoff partner (×2)',cls:'rs-profile-good',robot:profiles.good}
  ]
  q('[data-profiles]').innerHTML=cards.map(c=>
   '<article class="rs-profile-card '+c.cls+'">'+
    '<div class="rs-profile-top"><b>'+esc(c.label)+'</b><span>'+esc(c.tag)+'</span></div>'+
    '<div class="rs-spec-pills">'+(c.robot?specPills(c.robot):'<span>Unavailable</span>')+'</div>'+
   '</article>'
  ).join('')
 }

 function readLibrarySafe(){
  if(typeof getLibrary!=='function')return []
  const list=getLibrary()
  return Array.isArray(list)?list.filter(r=>r&&typeof r==='object'&&r.name):[]
 }

 function renderLibrary(){
  libraryRobots=readLibrarySafe()
  const container=q('[data-library-list]')
  if(!libraryRobots.length){
   container.innerHTML='<p class="rs-subtle">No saved 2026 robots yet. Create one in the Robot Builder below.</p>'
   return
  }
  const queuedNames=new Set(conceptQueue.map(item=>String(item.robot?.name||'').toLowerCase()))
  container.innerHTML=libraryRobots.map((robot,idx)=>{
   const queued=queuedNames.has(String(robot.name||'').toLowerCase())
   return '<article class="rs-lib-card'+(queued?' rs-selected':'')+'" role="listitem" draggable="true" data-concept-index="'+idx+'">'+
    '<div class="rs-lib-grip" aria-hidden="true">⋮⋮</div>'+
    '<div class="rs-lib-body">'+
     '<b>'+esc(robot.name)+'</b>'+
     '<div class="rs-spec-pills">'+specPills(robot)+'</div>'+
    '</div>'+
    '<div class="row rs-mini-actions">'+
    '<button type="button" class="sim-chip" data-edit-concept="'+idx+'" aria-label="Edit '+esc(robot.name)+'">Edit</button>'+
    (openOnField?'<button type="button" class="sim-chip" data-field-concept="'+idx+'" aria-label="Try '+esc(robot.name)+' at R1 in Field Simulator">Try at R1</button>':'')+
    '<button type="button" class="sim-chip'+(queued?' active':'')+'" data-toggle-concept="'+idx+'" aria-pressed="'+queued+'">'+(queued?'Queued':'Add')+'</button></div>'+
   '</article>'
  }).join('')
 }

 function scenarioInfo(id){
  return scenariosMeta.find(s=>s.id===id)||SCENARIO_META_DEFAULTS[id]||{id,label:id,description:''}
 }

 function renderScenarios(){
  const el=q('[data-scenarios]')
  if(!el)return
  const qual=scenarioInfo('qualification')
  const playoff=scenarioInfo('playoff')
  el.innerHTML=
   '<div class="rs-fixed-scenario rs-fixed-qual">'+
    '<div class="rs-fixed-scenario-head"><b>'+esc(qual.label)+'</b></div>'+
    '<small>'+formatFieldPool(studyFieldPools.qualification)+'</small>'+
   '</div>'+
   '<div class="rs-fixed-scenario rs-fixed-playoff">'+
    '<div class="rs-fixed-scenario-head"><b>'+esc(playoff.label)+'</b></div>'+
    '<small>'+formatFieldPool(studyFieldPools.playoff)+'</small>'+
   '</div>'
 }

 function syncPresetButtons(){
  const parsed=parseIntInRange(maxMatches,1,MAX_MATCHES_LIMIT)
  for(const btn of root.querySelectorAll('[data-match-preset]')){
   const active=parsed!==null&&Number(btn.dataset.matchPreset)===parsed
   btn.classList.toggle('active',active)
   btn.setAttribute('aria-pressed',String(active))
  }
 }

 function updateMatchEstimate(){
  const el=q('[data-match-estimate]')
  if(!el)return
  syncPresetButtons()
  const count=activeQueue().length
  const plan=planStudyMatches({candidateCount:count,maxMatches})
  el.classList.remove('rs-inline-error')
  if(!plan.valid){
   el.textContent='Enter a whole number from 1 to '+MAX_MATCHES_LIMIT.toLocaleString()+'.'
   el.classList.add('rs-inline-error')
  }else if(count===0){
   el.textContent='Add candidates to see the planned match count.'
  }else if(plan.tooLow){
   el.textContent='Cap too low · minimum '+plan.minimum.toLocaleString()+' matches for '+plan.n+' robots ('+plan.qualPerRound+' qual + '+plan.playoffPerRound+' playoff per round).'
   el.classList.add('rs-inline-error')
  }else{
   const capNote=plan.total<plan.maxMatches?' of '+plan.maxMatches.toLocaleString()+' cap':''
   const roundLabel=plan.rounds===1?'1 round':plan.rounds.toLocaleString()+' rounds'
   el.textContent='Planned: '+plan.total.toLocaleString()+capNote+' matches ('+roundLabel+' · '+plan.qualMatches.toLocaleString()+' qual + '+plan.playoffMatches.toLocaleString()+' playoff).'
  }
  const launchBtn=q('[data-launch-study]')
  if(launchBtn){
   launchBtn.disabled=launching||count===0||!plan.valid||plan.tooLow||plan.total<plan.minimum
  }
 }

 function renderQueue(){
  const queue=activeQueue()
  const dropzone=q('[data-lineup-dropzone]')
  q('[data-queue-count]').textContent=queue.length+(queue.length===1?' candidate':' candidates')
  const clearBtn=q('[data-clear-lineup]')
  clearBtn.disabled=launching||queue.length===0
  updateMatchEstimate()

  if(!queue.length){
   dropzone.innerHTML='<p class="rs-drop-hint">Drag robots here from the library or click Add.</p>'

   return
  }

  dropzone.innerHTML=queue.map(item=>{
   const summary='<div class="rs-spec-pills">'+specPills(item.robot)+'</div>'
   const removeAttr='data-remove-concept="'+esc(item.conceptId)+'"'
   const label=item.name||item.robot?.name||item.id
   return '<div class="rs-queue-item">'+
    '<div class="rs-queue-main">'+
     '<div class="rs-queue-title"><b>'+esc(label)+'</b><span class="rs-tag">'+esc(item.source)+'</span>'+
      (item.conceptId?'<button type="button" class="sim-chip" data-edit-queued="'+esc(item.conceptId)+'" aria-label="Edit '+esc(label)+'">Edit</button>':'')+
      (item.conceptId&&openOnField?'<button type="button" class="sim-chip" data-field-queued="'+esc(item.conceptId)+'" aria-label="Try '+esc(label)+' at R1 in Field Simulator">Try at R1</button>':'')+
     '</div>'+
     '<div class="rs-queue-meta">'+summary+'</div>'+
    '</div>'+
    '<button type="button" class="rs-remove-btn" '+removeAttr+' aria-label="Remove '+esc(label)+'">&times;</button>'+
   '</div>'
  }).join('')

 }

 function addConceptToQueue(robot){
  if(!robot)return false
  const lower=String(robot.name||'').trim().toLowerCase()
  if(conceptQueue.some(item=>String(item.robot?.name||'').trim().toLowerCase()===lower)){
   setStatus(q('[data-launch-status]'),'"'+robot.name+'" is already in the lineup.',false)
   return false
  }
  const id=uniqueId('concept',robot.name||('c'+nextConceptSeq++),allConceptIds())
  conceptQueue.push({id,robot:safeClone(robot),source:'Concept'})
  renderLibrary()
  renderQueue()
  setStatus(q('[data-launch-status]'),'Added "'+robot.name+'" to lineup.',false)
  return true
 }

 function setStatus(el,text,isError=false){
  if(!el)return
  el.textContent=text
  el.classList.toggle('rs-inline-error',Boolean(isError))
  el.setAttribute('role',isError?'alert':'status')
 }

 function formatWinMeter(rate){
  const winPct=formatStudyRate(rate)
  const hasWin=isFiniteNum(rate)
  const winMeter=hasWin?'<meter min="0" max="1" value="'+Math.max(0,Math.min(1,Number(rate)))+'"></meter>':''
  return '<span class="rate-meter">'+winMeter+'<b>'+esc(winPct)+'</b></span>'
 }

 function formatWlt(row){
  return [row.wins,row.losses,row.ties].every(isFiniteNum)
   ?row.wins+'–'+row.losses+'–'+row.ties
   :'—'
 }

 function renderQualificationTable(rows){
  if(!Array.isArray(rows)||!rows.length){
   return '<p class="rs-subtle">No qualification rows yet.</p>'
  }
  const sorted=sortQualificationRows(rows)
  const body=sorted.map((row,idx)=>{
   const isAvg=isBenchmarkId(row.id)
   return '<tr class="'+(isAvg?'rs-bench-tr':'')+'">'+
    '<td>'+(idx+1)+'</td>'+
    '<td><b>'+esc(row.name||row.id)+'</b>'+(isAvg?' <span class="rs-tag rs-tag-avg">Benchmark</span>':'')+'</td>'+
    '<td class="rs-metric-primary"><b>'+esc(formatStudyNumber(row.meanRP,2))+'</b></td>'+
    '<td>'+formatWinMeter(row.winRate)+'</td>'+
    '<td>'+esc(formatStudyRate(row.anyRPChance))+'</td>'+
    '<td>'+esc(formatStudyRate(row.anyBonusRPChance))+'</td>'+
    '<td>'+esc(formatStudyRate(row.energizedChance))+'</td>'+
    '<td>'+esc(formatStudyRate(row.superchargedChance))+'</td>'+
    '<td>'+esc(formatStudyRate(row.traversalChance))+'</td>'+
    '<td>'+esc(formatWlt(row))+'</td>'+
    '<td>'+esc(row.matches??'—')+'</td>'+
   '</tr>'
  }).join('')
  return '<div class="result-table"><table class="rs-table rs-table-qual"><thead><tr>'+
   '<th>#</th><th>Robot</th>'+
   '<th title="Mean ranking points per match (sort order)">Mean RP</th>'+
   '<th title="Win % = wins ÷ all matches">Win %</th>'+
   '<th title="Chance to earn at least 1 RP">Any RP</th>'+
   '<th title="Chance to earn at least 1 bonus RP">Bonus RP</th>'+
   '<th title="Chance to earn Energized RP">Energized</th>'+
   '<th title="Chance to earn Supercharged RP">Supercharged</th>'+
   '<th title="Chance to earn Traversal RP">Traversal</th>'+
   '<th>W–L–T</th><th>Matches</th>'+
   '</tr></thead><tbody>'+body+'</tbody></table></div>'
 }

 function renderPlayoffTable(rows){
  if(!Array.isArray(rows)||!rows.length){
   return '<p class="rs-subtle">No playoff rows yet.</p>'
  }
  const ranked=rankPlayoffRows(rows)
  const hasVsAvg=ranked.some(({row})=>!isBenchmarkId(row.id)&&isFiniteNum(row?.vsAverageWinRate))
  const body=ranked.map(({row,rank})=>{
   const isAvg=isBenchmarkId(row.id)
   const vsAvg=isAvg?'—':formatStudyRate(row.vsAverageWinRate)
   return '<tr class="'+(isAvg?'rs-bench-tr':'')+'">'+
    '<td>'+esc(rank)+'</td>'+
    '<td><b>'+esc(row.name||row.id)+'</b>'+(isAvg?' <span class="rs-tag rs-tag-avg">Benchmark</span>':'')+'</td>'+
    '<td>'+formatWinMeter(row.winRate)+'</td>'+
    (hasVsAvg?'<td>'+esc(vsAvg)+'</td>':'')+
    '<td>'+esc(formatWlt(row))+'</td>'+
    '<td>'+esc(row.matches??'—')+'</td>'+
   '</tr>'
  }).join('')
  return '<div class="result-table"><table class="rs-table rs-table-playoff"><thead><tr>'+
   '<th>#</th><th>Robot</th>'+
   '<th title="Win % = wins ÷ all matches">Win %</th>'+
   (hasVsAvg?'<th title="Head-to-head win rate vs Average">vs Avg</th>':'')+
   '<th>W–L–T</th><th>Matches</th>'+
   '</tr></thead><tbody>'+body+'</tbody></table></div>'
 }

 function renderRankingsTable(rows,{rpKind=''}={}){
  if(!Array.isArray(rows)||!rows.length){
   return '<p class="rs-subtle">No ranking rows yet.</p>'
  }
  const hasRP=rows.some(row=>isFiniteNum(row?.meanRP))
  const hasBonusRP=rows.some(row=>isFiniteNum(row?.meanBonusRP))
  const hasScore=rows.some(row=>isFiniteNum(row?.meanScore))
  const hasVsAvg=rows.some(row=>!isBenchmarkId(row.id)&&isFiniteNum(row?.vsAverageWinRate))
  const rpTitle=rpKind?'RP ('+rpKind+')':'Mean RP'
  const body=rows.map((row,idx)=>{
   const isAvg=isBenchmarkId(row.id)
   const vsAvg=isAvg?'—':formatStudyRate(row.vsAverageWinRate)
   return '<tr class="'+(isAvg?'rs-bench-tr':'')+'">'+
    '<td>'+(idx+1)+'</td>'+
    '<td><b>'+esc(row.name||row.id)+'</b>'+(isAvg?' <span class="rs-tag rs-tag-avg">Benchmark</span>':'')+'</td>'+
    '<td>'+formatWinMeter(row.winRate)+'</td>'+
    (hasRP?'<td title="'+esc(rpTitle)+'">'+esc(formatStudyNumber(row.meanRP,2))+'</td>':'')+
    (hasBonusRP?'<td>'+esc(formatStudyNumber(row.meanBonusRP,2))+'</td>':'')+
    (hasScore?'<td>'+esc(formatStudyNumber(row.meanScore,1))+'</td>':'')+
    (hasVsAvg?'<td>'+esc(vsAvg)+'</td>':'')+
    '<td>'+esc(formatWlt(row))+'</td>'+
    '<td>'+esc(row.matches??'—')+'</td>'+
   '</tr>'
  }).join('')
  return '<div class="result-table"><table class="rs-table"><thead><tr>'+
   '<th>#</th><th>Robot</th><th title="Win % = wins ÷ all matches">Win %</th>'+
   (hasRP?'<th title="'+esc(rpTitle)+'">RP</th>':'')+
   (hasBonusRP?'<th>Bonus RP</th>':'')+
   (hasScore?'<th>Score</th>':'')+
   (hasVsAvg?'<th>vs Avg</th>':'')+
   '<th>W–L–T</th><th>Matches</th>'+
   '</tr></thead><tbody>'+body+'</tbody></table></div>'
 }

 function renderFeaturesTable(features,title='Feature deltas vs Average',{scenarioId=''}={}){
  if(!Array.isArray(features)||!features.length)return ''
  const isPlayoff=scenarioId==='playoff'
  const hasBasis=features.some(f=>Boolean(f?.basis))
  const hasRpDelta=!isPlayoff&&(scenarioId==='qualification'||features.some(f=>isFiniteNum(f?.rpDelta)))
  const extraCols=isPlayoff?[]:QUAL_DELTA_COLUMNS.filter(col=>features.some(f=>isFiniteNum(f?.[col.key])))
  const rows=features.map(f=>
   '<tr>'+
    '<td><b>'+esc(f.label||f.key)+'</b></td>'+
    '<td>'+esc(f.variantId||'—')+'</td>'+
    (hasBasis?'<td><span class="rs-tag">'+esc(formatBasis(f.basis))+'</span></td>':'')+
    '<td class="'+deltaClass(f.winRateDelta)+'"><b>'+esc(formatStudyDeltaRate(f.winRateDelta))+'</b></td>'+
    (hasRpDelta?'<td class="'+deltaClass(f.rpDelta)+'"><b>'+esc(formatStudyDeltaNumber(f.rpDelta,2))+'</b></td>':'')+
    extraCols.map(c=>'<td class="'+deltaClass(f[c.key])+'">'+esc(formatStudyDeltaRate(f[c.key]))+'</td>').join('')+
    '<td>'+esc(f.matches??'—')+'</td>'+
   '</tr>'
  ).join('')
  return '<div class="rs-section-block">'+
   '<h4>'+esc(title)+'</h4>'+
   '<div class="result-table"><table class="rs-table"><thead><tr>'+
    '<th>Feature</th><th>Variant</th>'+
    (hasBasis?'<th>Basis</th>':'')+
    '<th>Win % Δ</th>'+
    (hasRpDelta?'<th>RP Δ</th>':'')+
    extraCols.map(c=>'<th>'+esc(c.label)+'</th>').join('')+
    '<th>Matches</th>'+
   '</tr></thead><tbody>'+rows+'</tbody></table></div>'+
  '</div>'
 }

 function renderScenarioPanel(s){
  const id=String(s?.id||'')
  const info=scenarioInfo(id)
  const isQual=id==='qualification'
  const isPlayoff=id==='playoff'
  const metaBits=[]
  if(isQual){
   metaBits.push('Ranked by mean RP')
   metaBits.push(selectedStudy.fieldPools?formatFieldPool(selectedStudy.fieldPools.qualification):'Shared field draw')
  }else if(isPlayoff){
   metaBits.push(selectedStudy.fieldPools?formatFieldPool(selectedStudy.fieldPools.playoff):'Historical playoff format')
   metaBits.push('Ranked by overall win % (shared rank on ties) · no RP')
  }else if(id==='weak'){
   metaBits.push('2 Low teammates vs Low alliance')
  }else if(info.description){
   metaBits.push(info.description)
  }
  const comp=formatComparison(s.comparison)
  if(comp&&!isQual&&!isPlayoff)metaBits.push(comp)
  if(!isPlayoff){
   const rpLabel=formatRpKind(s.rpKind)
   if(rpLabel)metaBits.push(rpLabel)
  }
  if(s.comparison==='vs-low'||id==='weak')metaBits.push('vs Avg N/A')

  const tableHtml=isQual
   ?renderQualificationTable(s.rankings)
   :isPlayoff
    ?renderPlayoffTable(s.rankings)
    :renderRankingsTable(s.rankings,{rpKind:formatRpKind(s.rpKind)})
  const featuresHtml=Array.isArray(s.features)&&s.features.length
   ?renderFeaturesTable(s.features,info.label+' feature deltas',{scenarioId:id})
   :''
  const panelCls=isQual?'rs-scenario-qualification':isPlayoff?'rs-scenario-playoff':'rs-scenario-legacy'
  return '<article class="rs-scenario-panel '+panelCls+'" data-scenario-panel="'+esc(id)+'">'+
   '<div class="rs-scenario-title"><h4>'+esc(info.label)+'</h4><span>'+esc(metaBits.filter(Boolean).join(' · '))+'</span></div>'+
   tableHtml+
   featuresHtml+
  '</article>'
 }

 function renderResults(){
  const card=q('[data-results-card]')
  if(!selectedStudy){
   card.hidden=true
   card.innerHTML=''
   return
  }
  card.hidden=false
  const total=Number(selectedStudy.total)||0
  const completed=Number(selectedStudy.completed)||0
  const converged=selectedStudy.completionReason==='converged'
  const progress=converged?1:total>0?Math.min(1,completed/total):0
  const modeLabel=selectedStudy.mode==='concepts'?'Robot concepts':'Archived study'
  const summary=selectedStudy.summary||{}
  const rankings=Array.isArray(summary.rankings)?summary.rankings:[]
  const scenarios=orderScenarioGroups(summary.scenarios)
  const features=Array.isArray(summary.features)?summary.features:[]
  const newStudy=isNewStudySummary(summary)
  const hasExportableData=Boolean(scenarios.length||(!newStudy&&(rankings.length||features.length)))

  const showError=selectedStudy.error||(selectedStudy.status==='failed'||selectedStudy.status==='interrupted')
  const errorText=selectedStudy.error||(selectedStudy.status==='interrupted'?'Study was interrupted before finishing.':'Study failed.')

  const metaParts=[selectedStudy.id]
  if(selectedStudy.createdAt)metaParts.push(formatTimestamp(selectedStudy.createdAt))
  if(isFiniteNum(selectedStudy.maxMatches)){
   const cap=Number(selectedStudy.maxMatches)
   metaParts.push(total>0&&total<cap?'Cap: '+cap.toLocaleString()+' ('+total.toLocaleString()+' planned)':'Cap: '+cap.toLocaleString()+' matches')
  }else if(isFiniteNum(selectedStudy.trials)){
   metaParts.push('Legacy max trials: '+selectedStudy.trials)
  }

  const scenarioSection=scenarios.length
   ?'<div class="rs-scenario-panels">'+scenarios.map(renderScenarioPanel).join('')+'</div>'
   :''

  const legacyRankingScenarios=Array.isArray(summary.rankingScenarios)&&summary.rankingScenarios.length
   ?'Pooled: '+summary.rankingScenarios.map(id=>scenarioInfo(id).label).join(', ')
   :''
  const legacyOverall=(!newStudy&&rankings.length)
   ?'<div class="rs-section-block rs-legacy-block"><div class="rs-scenario-title"><h4>Overall rankings (legacy)</h4><span>'+esc((legacyRankingScenarios?legacyRankingScenarios+' · ':'')+'Win % = wins ÷ all matches')+'</span></div>'+renderRankingsTable(rankings)+'</div>'
   :''
  const legacyFeatures=(!newStudy&&features.length)
   ?renderFeaturesTable(features,'Overall feature deltas (legacy)')
   :''

  card.innerHTML=
   '<div class="sim-subcard-head">'+
    '<div>'+
     '<h3>'+esc(modeLabel)+' · '+esc(shortId(selectedStudy.id))+'</h3>'+
     '<p class="sim-detail-meta">'+esc(metaParts.filter(Boolean).join(' · '))+'</p>'+
    '</div>'+
    '<div class="row sim-detail-actions">'+
     statusPill(selectedStudy.status)+
     '<button type="button" data-result-refresh>Refresh</button>'+
     '<button type="button" data-export-csv'+(hasExportableData?'':' disabled')+'>Export CSV</button>'+
     '<button type="button" class="primary" data-export-ndjson>Export NDJSON</button>'+
     '<button type="button" data-result-close>Close</button>'+
    '</div>'+
   '</div>'+
   '<div class="sim-progress-block">'+
    '<div class="sim-progress-text"><strong>'+completed.toLocaleString()+' / '+total.toLocaleString()+' matches</strong><span>'+esc(formatCompletionReason(selectedStudy.completionReason,progress,{total,maxMatches:selectedStudy.maxMatches}))+'</span></div>'+
    '<progress max="1" value="'+progress+'" aria-label="Study progress"></progress>'+
   '</div>'+
   (showError?'<p class="sim-error-banner" role="alert">'+esc(errorText)+'</p>':'')+
   (!scenarios.length&&!rankings.length&&!showError&&!isStudyTerminal(selectedStudy.status)?'<p class="rs-subtle">Running simulations… rankings update as results arrive.</p>':'')+
   scenarioSection+
   legacyOverall+
   legacyFeatures
 }

 function formatHistoryCap(run){
  if(isFiniteNum(run?.maxMatches))return Number(run.maxMatches).toLocaleString()
  if(isFiniteNum(run?.trials))return run.trials+' trials'
  return '—'
 }

 function renderHistory(){
  const card=q('[data-history-card]')
  const summaryEl=q('[data-history-summary]')
  const listEl=q('[data-history-list]')
  if(!historyAvailable){
   summaryEl.textContent='Unavailable'
   listEl.innerHTML='<p class="rs-subtle">Saved study history is not exposed by this server.</p>'
   return
  }
  summaryEl.textContent=savedRuns.length+(savedRuns.length===1?' study':' studies')
  if(!savedRuns.length){
   listEl.innerHTML='<p class="rs-subtle">No saved studies yet.</p>'
   return
  }
  const rows=savedRuns.map(run=>{
   const active=run.id===selectedStudyId
   const total=Number(run.total)||0
   const completed=Number(run.completed)||0
   const modeLabel=run.mode==='concepts'?'Concepts':run.mode==='features'?'Features':'Study'
   const count=Array.isArray(run.candidates)?run.candidates.filter(c=>!isBenchmarkId(c?.id)).length:(run.candidateCount??'—')
   const reasonNote=run.completionReason==='converged'?'<span class="sim-arch-note">Converged early</span>':''
   return '<tr class="'+(active?'sim-run-selected':'')+'">'+
    '<td><b>'+esc(run.name||shortId(run.id))+'</b><span class="sim-arch-note">'+esc(formatTimestamp(run.updatedAt||run.createdAt))+'</span></td>'+
    '<td>'+esc(modeLabel)+'</td>'+
    '<td>'+statusPill(run.status)+reasonNote+'</td>'+
    '<td>'+completed.toLocaleString()+' / '+total.toLocaleString()+'</td>'+
    '<td>'+esc(formatHistoryCap(run))+'</td>'+
    '<td>'+esc(count)+'</td>'+
    '<td class="sim-row-actions">'+
     '<button type="button" class="sim-chip" data-open-study="'+esc(run.id)+'">'+(active?'Open':'View')+'</button> '+
     '<button type="button" class="sim-chip" data-download-study="'+esc(run.id)+'">NDJSON</button>'+
    '</td>'+
   '</tr>'
  }).join('')
  listEl.innerHTML='<div class="result-table"><table class="rs-table"><thead><tr>'+
     '<th>Study</th><th>Mode</th><th>Status</th><th>Progress</th><th>Max matches</th><th>Candidates</th><th>Actions</th>'+
   '</tr></thead><tbody>'+rows+'</tbody></table></div>'
 }

 async function requestJson(path,options={}){
  const res=await fetchImpl(path,options)
  const data=await res.json().catch(()=>null)
  if(!res.ok){
   const err=Error(data?.error??('Server returned HTTP '+res.status+' for '+path+'.'))
   err.status=res.status
   throw err
  }
  return data
 }

 function stopPolling(){
  if(pollTimer!==null){
   clearTimeout(pollTimer)
   pollTimer=null
  }
 }

 function schedulePolling(){
  stopPolling()
  if(!selectedStudyId)return
  if(selectedStudy&&isStudyTerminal(selectedStudy.status))return
  if(pollErrors>=MAX_POLL_ERRORS)return
  pollTimer=setTimeout(()=>{
   pollTimer=null
   if(selectedStudyId)fetchStudyDetail(selectedStudyId,{quiet:true})
  },pollIntervalMs)
 }

 async function fetchStudyDetail(id,{quiet=false}={}){
  const reqId=++detailReqId
  const prevStatus=selectedStudy?.id===id?selectedStudy.status:null
  selectedStudyId=id
  writeLastStudyId(id)
  if(!quiet)setStatus(q('[data-history-status]'),'Loading study…')
  try{
   const study=await requestJson('/robot-studies/'+encodeURIComponent(id))
   if(reqId!==detailReqId)return
   pollErrors=0
   selectedStudy=study
   if(!quiet)setStatus(q('[data-history-status]'),'')
   const idx=savedRuns.findIndex(r=>r.id===study.id)
   if(idx>=0)savedRuns[idx]={...savedRuns[idx],...study}
   else savedRuns.unshift(study)
   renderResults()
   renderHistory()
   if(prevStatus&&prevStatus!==study.status&&isStudyTerminal(study.status)){
    notify('Robot study '+shortId(study.id)+' '+study.status+'.')
    fetchHistory({quiet:true,restoreLast:false})
    return
   }
   schedulePolling()
  }catch(error){
   if(reqId!==detailReqId)return
   pollErrors++
   if(error.status===404){
    if(readLastStudyId()===id)writeLastStudyId(null)
    if(selectedStudy?.id===id)selectedStudy=null
    selectedStudyId=null
    stopPolling()
    renderResults()
    renderHistory()
    if(!quiet)setStatus(q('[data-history-status]'),'Saved study no longer exists.',true)
    return
   }
   if(!quiet)setStatus(q('[data-history-status]'),'Could not load study: '+error.message,true)
   schedulePolling()
  }
 }

 async function fetchHistory({quiet=false,restoreLast=false}={}){
  const reqId=++listReqId
  if(!quiet)setStatus(q('[data-history-status]'),'Loading saved studies…')
  try{
   const data=await requestJson('/robot-studies')
   if(reqId!==listReqId)return
   historyAvailable=true
   savedRuns=normalizeStudyList(data)
   if(!quiet)setStatus(q('[data-history-status]'),'')
   renderHistory()
   if(restoreLast&&!selectedStudyId){
    const lastId=readLastStudyId()
    const match=lastId&&(savedRuns.some(r=>r.id===lastId)?lastId:null)
    const target=match||(savedRuns.find(r=>!isStudyTerminal(r.status))?.id??null)
    if(target)await fetchStudyDetail(target,{quiet:true})
   }
  }catch(error){
   if(reqId!==listReqId)return
   if(error.status===404||error.status===405||error.status===501){
    historyAvailable=false
    setStatus(q('[data-history-status]'),'')
    renderHistory()
    if(restoreLast&&!selectedStudyId){
     const lastId=readLastStudyId()
     if(lastId)await fetchStudyDetail(lastId,{quiet:true})
    }
    return
   }
   setStatus(q('[data-history-status]'),'Could not load history: '+error.message,true)
  }
 }

 function triggerDownload(url,filename=''){
  const link=document.createElement('a')
  link.href=url
  link.download=filename
  document.body.append(link)
  link.click()
  link.remove()
 }

 function exportNdjson(id){
  if(!id)return
  triggerDownload('/simulation-runs/'+encodeURIComponent(id)+'/results','')
 }

 function exportCsv(study){
  if(!study)return
  const csv=buildStudyCsv(study,scenariosMeta)
  const blob=new Blob([csv],{type:'text/csv;charset=utf-8'})
  const url=URL.createObjectURL(blob)
  triggerDownload(url,'robot-study-'+slugify(study.id)+'.csv')
  setTimeout(()=>URL.revokeObjectURL(url),2000)
 }

 async function launchStudy(){
  if(launching)return
  const statusEl=q('[data-launch-status]')
  let payload
  try{
   const queue=activeQueue()
   maxMatches=q('[data-max-matches]').value
   payload=buildStudyPayload({

    candidates:queue,
    maxMatches
   })
  }catch(error){
   setStatus(statusEl,error.message,true)
   return
  }

  launching=true
  pollErrors=0
  q('[data-launch-study]').disabled=true
  q('[data-clear-lineup]').disabled=true
  setStatus(statusEl,'Submitting study…')
  try{
   const created=await requestJson('/robot-studies',{
    method:'POST',
    headers:{'Content-Type':'application/json'},
    body:JSON.stringify(payload)
   })
   setStatus(statusEl,'Study launched ('+formatStudyStatus(created?.status)+').')
   notify('Robot study launched.')
   if(created?.id){
    selectedStudy={
     ...created,
     mode:payload.mode,
     maxMatches:created.maxMatches??payload.maxMatches,
     candidates:created.candidates??payload.candidates
    }
    selectedStudyId=created.id
    writeLastStudyId(created.id)
    renderResults()
    renderHistory()
    await fetchStudyDetail(created.id,{quiet:true})
   }
   await fetchHistory({quiet:true,restoreLast:false})
  }catch(error){
   setStatus(statusEl,'Could not launch study: '+error.message,true)
  }finally{
   launching=false
   renderQueue()
  }
 }

 function conceptKey(robot){
  return String(robot?.name||'').trim().toLowerCase()
 }

 function loadBuilder(robot=null,preset='average'){
  builderBase=preset
  editing=null
  if(robot){
   const saved=readLibrarySafe().find(item=>conceptKey(item)===conceptKey(robot))
   editing={original:safeClone(robot),previousName:saved?.name}
  }
  const form=q('[data-builder-form]')
  writeFormValues(form,robot||profiles[preset],robot?.name||'')
  q('[data-builder-title]').textContent=robot?'Edit '+robot.name:'Robot Builder'
  q('[data-builder-cancel]').hidden=!robot
  q('[data-builder-save-queue]').textContent=editing?.previousName?'Update & queue':'Save & queue'
  q('[data-builder-save]').textContent=editing?.previousName?'Update saved robot':'Save to library'
  q('[data-builder-queue]').hidden=!!editing?.previousName
  q('[data-builder-queue]').textContent=robot?'Update lineup only':'Queue only'
  setStatus(q('[data-builder-status]'),'')
  form.querySelector('[data-field-name]').focus()
 }

 function buildFromBuilderForm(){
  const form=q('[data-builder-form]')
  const values=readFormValues(form)
  const name=String(values.name||'').trim()
  if(!name)throw Error('Enter a robot name.')
  if(name.length>36)throw Error('Use a robot name of 1 to 36 characters.')
  const base=editing?.original||profiles[builderBase]||profiles.average||undefined
  const robot=makeStudyRobot(values,base)
  robot.name=name
  return robot
 }

 function handleBuilderAction(action){
  const statusEl=q('[data-builder-status]')
  try{
   const robot=buildFromBuilderForm()
   const key=conceptKey(robot)
   const previous=conceptKey(editing?.original)
   const queued=editing&&conceptQueue.find(item=>conceptKey(item.robot)===previous)
   if(conceptQueue.some(item=>item!==queued&&conceptKey(item.robot)===key)){
    throw Error('A robot with that name is already in the lineup.')
   }
   if((!editing?.previousName||key!==previous)&&readLibrarySafe().some(item=>conceptKey(item)===key)){
    throw Error('A saved robot already uses that name.')
   }
   let result=robot
   if(action!=='queue'){
    if(typeof saveRobot!=='function')throw Error('Saving robots is not available here.')
    result=(editing?.previousName?saveRobot(robot,{previousName:editing.previousName}):saveRobot(robot))??robot
    notify('Saved "'+result.name+'".')
   }
   if(queued)queued.robot=safeClone(result)
   if(action!=='save'&&!queued){

    addConceptToQueue(result)
   }else{
    renderLibrary()
    renderQueue()
   }
   if(editing)loadBuilder()
   const message=action==='queue'?(queued?'Updated lineup for':'Queued'):queued?'Saved and updated lineup for':action==='save'?'Saved':'Saved and queued'
   setStatus(statusEl,message+' "'+result.name+'".')
  }catch(error){
   setStatus(statusEl,error?.message||String(error),true)
  }
 }

 // Event wiring
 renderShell()
 renderProfiles()


 renderLibrary()
 renderScenarios()
 renderQueue()
 renderResults()
 renderHistory()

 root.addEventListener('click',async event=>{
  if(event.target.closest('[data-open-advanced]')){
   openAdvanced?.()
   return
  }
  const fieldBtn=event.target.closest('[data-field-concept],[data-field-queued]')
  if(fieldBtn){
   const robot=fieldBtn.hasAttribute('data-field-queued')
    ?conceptQueue.find(item=>item.id===fieldBtn.dataset.fieldQueued)?.robot
    :libraryRobots[Number(fieldBtn.dataset.fieldConcept)]
   if(!robot)return
   fieldBtn.disabled=true
   try{await openOnField(robot)}
   catch(error){notify('Could not simulate '+robot.name+': '+error.message)}
   finally{fieldBtn.disabled=false}
   return
  }
  const editBtn=event.target.closest('[data-edit-concept],[data-edit-queued]')
  if(editBtn){
   const robot=editBtn.dataset.editQueued
    ?conceptQueue.find(item=>item.id===editBtn.dataset.editQueued)?.robot
    :libraryRobots[Number(editBtn.dataset.editConcept)]
   if(robot)loadBuilder(robot)
   return
  }
  if(event.target.closest('[data-builder-cancel]')){
   loadBuilder()
   return
  }
  const presetBtn=event.target.closest('[data-builder-preset]')
  if(presetBtn){
   const key=presetBtn.dataset.builderPreset
   if(profiles[key]){
    loadBuilder(null,key)
    setStatus(q('[data-builder-status]'),'Loaded '+key+' values.')
   }
   return
  }
  if(event.target.closest('[data-builder-save-queue]')){
   handleBuilderAction('save-queue')
   return
  }
  if(event.target.closest('[data-builder-queue]')){
   handleBuilderAction('queue')
   return
  }
  if(event.target.closest('[data-builder-save]')){
   handleBuilderAction('save')
   return
  }
  const toggleConcept=event.target.closest('[data-toggle-concept]')
  if(toggleConcept){
   const robot=libraryRobots[Number(toggleConcept.dataset.toggleConcept)]
   if(!robot)return
   const lower=String(robot.name||'').toLowerCase()
   const idx=conceptQueue.findIndex(item=>String(item.robot?.name||'').toLowerCase()===lower)
   if(idx>=0){
    conceptQueue.splice(idx,1)
    renderLibrary()
    renderQueue()
   }else{
    addConceptToQueue(robot)
   }
   return
  }
  const remConcept=event.target.closest('[data-remove-concept]')
  if(remConcept){
   conceptQueue=conceptQueue.filter(v=>v.id!==remConcept.dataset.removeConcept)
   renderLibrary()
   renderQueue()
   return
  }
  if(event.target.closest('[data-clear-lineup]')){
   conceptQueue=[]
   renderLibrary()
   renderQueue()
   return
  }
  const matchPreset=event.target.closest('[data-match-preset]')
  if(matchPreset){
   maxMatches=Number(matchPreset.dataset.matchPreset)
   q('[data-max-matches]').value=String(maxMatches)
   updateMatchEstimate()
   return
  }
  if(event.target.closest('[data-launch-study]')){
   launchStudy()
   return
  }
  if(event.target.closest('[data-result-refresh]')){
   if(selectedStudyId){pollErrors=0;fetchStudyDetail(selectedStudyId,{quiet:false})}
   return
  }
  if(event.target.closest('[data-result-close]')){
   stopPolling()
   selectedStudy=null
   selectedStudyId=null
   writeLastStudyId(null)
   renderResults()
   renderHistory()
   return
  }
  if(event.target.closest('[data-export-ndjson]')){
   if(selectedStudyId)exportNdjson(selectedStudyId)
   return
  }
  if(event.target.closest('[data-export-csv]')){
   if(selectedStudy)exportCsv(selectedStudy)
   return
  }
  if(event.target.closest('[data-refresh-history]')){
   fetchHistory({quiet:false,restoreLast:false})
   return
  }
  const openBtn=event.target.closest('[data-open-study]')
  if(openBtn){
   pollErrors=0
   fetchStudyDetail(openBtn.dataset.openStudy,{quiet:false})
   return
  }
  const dlBtn=event.target.closest('[data-download-study]')
  if(dlBtn){
   exportNdjson(dlBtn.dataset.downloadStudy)
  }
 })

 root.addEventListener('input',event=>{
  if(event.target.matches('[data-max-matches]')){maxMatches=event.target.value;updateMatchEstimate()}
 })

 root.addEventListener('submit',event=>{
  if(event.target.matches('[data-builder-form]')){
   event.preventDefault()
   handleBuilderAction('save-queue')
  }
 })

 // Drag-and-drop from concept library into study lineup
 const dropzone=q('[data-lineup-dropzone]')
 root.addEventListener('dragstart',event=>{
  const card=event.target.closest('[data-concept-index]')
  if(!card)return
  const idx=card.dataset.conceptIndex
  event.dataTransfer?.setData(CONCEPT_DRAG_TYPE,idx)
  if(event.dataTransfer)event.dataTransfer.effectAllowed='copy'
  card.classList.add('rs-dragging')
 })
 root.addEventListener('dragend',event=>{
  const card=event.target.closest('[data-concept-index]')
  card?.classList.remove('rs-dragging')
  dropzone.classList.remove('rs-drop-active')
 })
 dropzone.addEventListener('dragover',event=>{
  if(!event.dataTransfer?.types.includes(CONCEPT_DRAG_TYPE))return
  event.preventDefault()
  if(event.dataTransfer)event.dataTransfer.dropEffect='copy'
  dropzone.classList.add('rs-drop-active')
 })
 dropzone.addEventListener('dragleave',event=>{
  if(!dropzone.contains(event.relatedTarget))dropzone.classList.remove('rs-drop-active')
 })
 dropzone.addEventListener('drop',event=>{
  event.preventDefault()
  dropzone.classList.remove('rs-drop-active')
  const raw=event.dataTransfer?.getData(CONCEPT_DRAG_TYPE)
  if(!raw)return
  const idx=Number(raw)
  if(!Number.isInteger(idx)||idx<0||idx>=libraryRobots.length)return

  addConceptToQueue(libraryRobots[idx])
 })

 return {
  root,
  queuedRobots:()=>conceptQueue.map(item=>item.robot),
  refresh(){
   renderLibrary()
   renderProfiles()

   renderScenarios()
   renderQueue()
   renderResults()
   renderHistory()
   pollErrors=0
   if(selectedStudyId){
    fetchStudyDetail(selectedStudyId,{quiet:true})
   }
   fetchHistory({quiet:hasAutoRestored,restoreLast:!hasAutoRestored})
   hasAutoRestored=true
  }
 }
}
