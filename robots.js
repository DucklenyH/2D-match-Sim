import {reefStrategy} from './reefscape.js'
import {crescendoHardware,crescendoStrategy} from './crescendo.js'
export function designKeys(version){
 return ['name','size',...(version===2026?['height','storageLimit','shotRange']:[]),'speed','acceleration','skill',
  'capacity','intake','throughput','accuracy','alignment',...(version===2025?['maxLevel','algaeTime','netAccuracy']:[]),...(version===2024?crescendoHardware:[]),...(version===1?['range']:[]),
  'dockTime','dockChance','failure','recovery']
}
export function designOf(robot,version){
 return Object.fromEntries(designKeys(version).filter(key=>robot[key]!==undefined).map(key=>[key,robot[key]]))
}
export function strategyKeys(version){
 return version===2025?reefStrategy:version===2024?crescendoStrategy:version===2026?['role','source','route','preload','auto','autoClimb','autoReturn','level','returnAt']:
  version===2023?['role','auto','autoPath','preload','dock','returnAt','preloadType','nodePreference','feedPlan','dropToHybrid']:['role','auto','dock','returnAt','guard']
}
export function presetOf(r,version){
 const out=designOf(r,version)
 for(const k of strategyKeys(version))if(Object.hasOwn(r,k))out[k]=structuredClone(r[k])
 if(version===2026&&Array.isArray(r.teleopTuning))out.teleopTuning=[...r.teleopTuning]
 if(version===2026&&Array.isArray(r.policy))out.policy=[...r.policy]
 if(version===2026&&r.learnedPolicy)out.learnedPolicy=structuredClone(r.learnedPolicy)
 if(version===2026&&r.turret!==undefined)out.turret=r.turret
 if(version===2026&&r.movingShotSpeed!==undefined)out.movingShotSpeed=r.movingShotSpeed
 if(version===2026&&Array.isArray(r.autoPath))out.autoPath=structuredClone(r.autoPath)
 return out
}
export function sameDesign(a,b,version){
 return JSON.stringify(presetOf(a,version))===JSON.stringify(presetOf(b,version))
}
export function saveDesign(list,robot,version,index=-1){
 const design=presetOf(robot,version)
 design.name=design.name.trim()
 if(!design.name||design.name.length>36)throw Error('Use a robot name of 1 to 36 characters.')
 if(list.some((r,i)=>i!==index&&r.name.toLowerCase()===design.name.toLowerCase()))
  throw Error('That name is already in your library. Choose a different name.')
 const updated=list.slice()
 updated[index<0?list.length:index]=design
 return updated
}
import {effectiveCapacity} from './season.js'
export function assignDesign(station,design,version){
 const robot={...structuredClone(station),...presetOf(design,version)}
 if(design.role&&design.turret===undefined)delete robot.turret
 if(design.role&&design.movingShotSpeed===undefined)delete robot.movingShotSpeed
 if(design.role&&!design.autoPath)delete robot.autoPath
 if(design.role&&!design.teleopTuning)delete robot.teleopTuning
 if(design.role&&!design.policy)delete robot.policy
 if(design.role&&!design.learnedPolicy)delete robot.learnedPolicy
 if(design.role&&!design.learnedReefPolicy)delete robot.learnedReefPolicy
 if(design.role&&!design.learnedCrescendoPolicy)delete robot.learnedCrescendoPolicy
 if(design.role&&!design.crescendoTuning)delete robot.crescendoTuning
 if(design.role&&!sameDesign(station,design,version))delete robot.orders
 const changes=[]
 if(version===2026){
  if((design.role||('size' in design&&'height' in design))&&design.storageLimit===undefined)delete robot.storageLimit
  if((design.role||('size' in design&&'height' in design))&&design.shotRange===undefined)delete robot.shotRange
  robot.capacity=effectiveCapacity(robot)
 robot.alignment=.1;robot.intake=.05;robot.returnAt=Math.min(8,robot.returnAt)
  if(robot.height>.5652&&robot.route==='Trench'){
   robot.route='Bump'
   changes.push('Too tall for the trench. Route changes to Bump.')
  }
  if(robot.preload>robot.capacity){
   robot.preload=robot.capacity
   changes.push('Preload drops to '+robot.capacity+' to fit capacity.')
  }
 }
 return {robot,changes}
}
