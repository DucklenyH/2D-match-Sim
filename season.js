import {rules} from './rebuilt.js'
import {validPolicy} from './policy.js'
export const [W,H]=rules.field.approxMeters
export const zone=4.03, hub=zone+1.19/2, mid=H/2
export const tactics=['Cycle','Rapid','Stockpile','Raid','Overrun','Defense','Hybrid','Relay']
export const routes=['Bump','Trench']
export const outpostPlans=['Feed on request','Open chute','Shoot at HUB','Adaptive']
export const sources=['Neutral','Home first']
export const stages=['AUTO','Assessment','Transition','Shift 1','Shift 2','Shift 3','Shift 4','End game','Review','Final']
export const boundaries=[0,200,230,330,580,830,1080,1330,1630,1660]
export function period(tick){
 let n=0
 while(tick>=boundaries[n+1])n++
 return n
}
// The first-inactive alliance is off during odd shifts.
export function active(n,side,first){
 return n>=3&&n<=6 ? (n-3)%2===Number(side===first) : n===0||n===2||n===7
}
export const wallX=(side,x)=>side?W-x:x
export const wallY=(side,y)=>side?H-y:y
export const towerY=4.3
export const intakeY=[2.3,mid,5.77]
export const port=(i,route)=>route==='Trench'?(i%3===2?H-.64:.64):i%3===2?5.56:i%3===0?2.06:2.96
export const ranges={
 size:[.64,.9],height:[.25,.762],speed:[.5,6],acceleration:[.5,10],skill:[.1,1],
 capacity:[1,115,1],preload:[0,8,1],intake:[.05,.05],throughput:[.2,30],alignment:[.1,.1],
 accuracy:[0,1],shotRange:[0,65*.3048],failure:[0,1],recovery:[1,30],level:[0,3,1],dockChance:[0,1],
 returnAt:[1,8],dockTime:[1,30],autoReturn:[1,20]
}
export function fuelCapacity(robot){
 const width=robot.size/.0254,height=robot.height/.0254
 const packed=Math.floor(115*Math.pow(width/(.9/.0254),2)*(height/(.762/.0254)))
 return Math.max(1,Math.min(115,packed))
}
export function effectiveCapacity(robot){
 const physical=fuelCapacity(robot)
 if(!Object.hasOwn(robot,'storageLimit'))return physical
 const limit=robot.storageLimit
 if(!Number.isInteger(limit)||limit<1||limit>physical)throw Error('Invalid storageLimit. Choose a whole number from 1 to '+physical+'.')
 return limit
}
export const hasTurret=robot=>robot.turret??Boolean(robot.movingShotSpeed)
export const shotLimit=robot=>hasTurret(robot)?12:30
export const choices={role:tactics,route:routes,source:sources,event:Object.keys(rules.thresholds.events)}
export const season={
 game:{name:'REBUILT 2026',version:2026,width:W,height:H,event:choices.event[0]},seed:42,
 robots:['Atlas','Nova','Titan','Orion','Vega','Apex'].map((name,i)=>({
  name,role:'Cycle',route:i%3===0?'Trench':'Bump',source:i%3===1?'Neutral':'Home first',
  size:.8,height:.54,speed:3.8,acceleration:4,skill:.93,capacity:64,preload:8,
  intake:.05,throughput:5,alignment:.1,accuracy:.8,failure:.02,recovery:5,
  auto:true,autoClimb:false,autoReturn:9,level:2,dockChance:.9,dockTime:5,returnAt:6
 }))
}
// Manual pp. 22–25. The 15 degree slopes meet at the measured crest.
export const terrain={depth:1.128,width:1.854,rise:.1654,angle:15,clearance:.5652,opening:1.279}
export function surface(x,y){
 const dx=Math.abs(Math.min(x,W-x)-hub),edge=Math.min(y,H-y)
 if(dx<.597&&edge<terrain.opening)return 'Trench'
 if(dx<terrain.depth/2&&edge>=mid-.595-terrain.width&&edge<mid-.595)return 'Bump'
 return 'Carpet'
}
export function elevation(x,y){
 return surface(x,y)==='Bump'?terrain.rise*(1-Math.abs(Math.min(x,W-x)-hub)/(terrain.depth/2)):0
}
const robotSchema={...season.robots[0]}
export function checkSeason(p){
 // Migrate legacy derived fields on an isolated copy. Validation and simulation
 // must never modify a caller's saved design or an optimization candidate.
 p=structuredClone(p)
 function check(obj,ref){
  if(!obj||Array.isArray(obj)||Object.keys(obj).length!==Object.keys(ref).length)throw Error('Missing or unexpected TU22 properties')
  for(const [k,v] of Object.entries(ref)){
   const x=obj[k],limit=ref===season.game?null:ranges[k]
   if(typeof x!==typeof v||!Object.hasOwn(obj,k)||
    (limit&&(!Number.isFinite(x)||x<limit[0]||x>limit[1]||(limit[2]&&!Number.isInteger(x))))||
    (choices[k]&&!choices[k].includes(x)))throw Error('Invalid '+k)
  }
 }
 const {outpost,...setup}=p??{}
 if(outpost!==undefined&&(!Array.isArray(outpost)||outpost.length!==2||outpost.some(plan=>!outpostPlans.includes(plan))))throw Error('Choose one OUTPOST plan per alliance.')
 check(setup,season);check(p.game,season.game)
 for(const k of ['name','version','width','height'])if(p.game[k]!==season.game[k])throw Error('TU22 field is fixed')
 if(!Number.isInteger(p.seed)||p.seed<0||p.seed>2147483647||!Array.isArray(p.robots)||p.robots.length!==6)throw Error('Expected a valid seed and six robots')
 p.robots.forEach(r=>{
  // Capacity is derived from the current size model; this refreshes older saved robot records.
  if(r&&Number.isFinite(r.size)&&Number.isFinite(r.height))r.capacity=effectiveCapacity(r)
  if(r){r.alignment=.1;r.intake=.05;r.returnAt=Math.min(8,r.returnAt)}
  const {orders=[],policy,autoPath,movingShotSpeed,turret,teleopTuning,learnedPolicy,storageLimit,shotRange,...design}=r
  if(learnedPolicy!==undefined&&!validPolicy(learnedPolicy))throw Error('Invalid learned policy')
  if(teleopTuning!==undefined&&(!Array.isArray(teleopTuning)||teleopTuning.length!==3||
   !teleopTuning.every(value=>Number.isFinite(value)&&value>=0&&value<=1)))throw Error('Invalid TELEOP tuning')
  if(turret!==undefined&&typeof turret!=='boolean')throw Error("Invalid turret setting")
  if(shotRange!==undefined&&(!Number.isFinite(shotRange)||shotRange<0||shotRange>ranges.shotRange[1]))throw Error('Invalid shooting range. Use 0–65 feet.')
  if(movingShotSpeed!==undefined&&(!Number.isFinite(movingShotSpeed)||movingShotSpeed<0||movingShotSpeed>3))throw Error("Invalid moving shot speed")
  if(autoPath!==undefined&&(!Array.isArray(autoPath)||autoPath.length>40||autoPath.some(w=>!w||![w.x,w.y,w.seconds].every(Number.isFinite)||w.x<0||w.x>W||w.y<0||w.y>H||w.seconds<.1||w.seconds>20||!['Drive','Shoot','Intake'].includes(w.action))))throw Error('Invalid AUTO path')
  if(policy&&(!Array.isArray(policy)||policy.length!==4||!policy.every(k=>tactics.includes(k))))throw Error('Invalid shift policy')
  check(design,robotSchema)
  if(!Array.isArray(orders)||orders.length>64||orders.some(o=>
   !o||(o.intake!==undefined&&typeof o.intake!=='boolean')||!Number.isInteger(o.t)||o.t<0||o.t>=1630||(o.t>0&&o.t<230)||
   !Number.isFinite(o.x)||o.x<0||o.x>W||!Number.isFinite(o.y)||o.y<0||o.y>H))
   throw Error('Invalid drive orders. Use up to 64 targets, at kickoff or during TELEOP.')
  if(!r.name.trim()||r.name.length>36)throw Error('Check robot name')
  if(r.preload>r.capacity)throw Error('Preload exceeds capacity. Reduce preload first.')
  if(r.route==='Trench'&&r.height>.5652)throw Error('Trench clearance is 22.25 in. Choose Bump or reduce height.')
 })
 return p
}
