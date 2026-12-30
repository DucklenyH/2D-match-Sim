import {defaultGame,installedGame} from './games.js'

export function designKeys(version=defaultGame.version){
 return ['name','size','speed','acceleration','skill','capacity','intake','throughput','accuracy','alignment',
  ...installedGame(version).hardware,'dockTime','dockChance','failure','recovery']
}
export function designOf(robot,version){
 return Object.fromEntries(designKeys(version).filter(key=>robot[key]!==undefined).map(key=>[key,robot[key]]))
}
export function strategyKeys(version=defaultGame.version){
 return installedGame(version).strategy
}

export function presetOf(robot,version){
 const out=designOf(robot,version)
 for(const key of strategyKeys(version))if(Object.hasOwn(robot,key))out[key]=structuredClone(robot[key])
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
export function assignDesign(station,design,version){
 const robot={...structuredClone(station),...presetOf(design,version)}
 if(design.role){
  for(const key of strategyKeys(version)){
   if(!Object.hasOwn(design,key))delete robot[key]
  }
 }
 return {robot}
}
