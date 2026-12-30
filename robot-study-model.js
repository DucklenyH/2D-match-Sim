import {season, fuelCapacity, effectiveCapacity, shotLimit, ranges} from './season.js'

import {display,internal} from './units.js'

// Illustrative engineering assumptions, not measured team statistics.
// All profiles share the same chassis, crossing, preload and match strategy.
const average={...season.robots[0],name:'Average',storageLimit:15,capacity:15}
export const studyFields=[
 {key:'capacity',label:'Capacity',min:1,max:fuelCapacity(average),step:1,unit:'FUEL'},
 {key:'throughput',label:'Shooting rate',min:.2,max:shotLimit(average),step:.1,unit:'FUEL/s'},
 {key:'speed',label:'Drive speed',min:.5,max:6,step:.1,unit:'m/s'},
 {key:'acceleration',label:'Acceleration',min:.5,max:10,step:.1,unit:'m/s²'},
 {key:'shotRange',label:'Shooting range',min:0,max:display('shotRange',ranges.shotRange[1]),step:.1,unit:'ft',zeroLabel:'No distance limit'},
 {key:'accuracy',label:'Shot accuracy',min:0,max:1,step:.01,unit:'fraction'},
 {key:'skill',label:'Driver skill',min:.1,max:1,step:.01,unit:'fraction'}
]
export function studyRobotValues(robot){
 return Object.fromEntries(studyFields.map(({key})=>[
  key,key==='capacity'?effectiveCapacity(robot):key==='shotRange'?display(key,robot[key])??null:robot[key]
 ]))
}
export function makeStudyRobot(values={},base=average){
 const robot=structuredClone(base)
 for(const {key} of studyFields){
  if(!Object.hasOwn(values,key))continue
  if(key==='shotRange'&&values[key]===null){delete robot.shotRange;continue}
  const value=key==='shotRange'&&Number.isFinite(values[key])?internal(key,values[key],robot[key]):values[key]
  const [min,max]=ranges[key]
  if(!Number.isFinite(value)||value<min||value>max)throw Error('Invalid '+key)
  robot[key==='capacity'?'storageLimit':key]=value
 }
 robot.capacity=effectiveCapacity(robot)
 robot.preload=Math.min(robot.preload,robot.capacity)
 robot.throughput=Math.min(robot.throughput,shotLimit(robot))
 return robot
}
export function studyProfiles(){
 return {
  low:{...makeStudyRobot({capacity:10,throughput:3,speed:3,acceleration:3,accuracy:.65,skill:.8}),name:'Low'},
  average:makeStudyRobot(),
  good:{...makeStudyRobot({capacity:25,throughput:8,speed:4.8,acceleration:6,accuracy:.9,skill:.98}),name:'Good'},
  dumper:{...makeStudyRobot({shotRange:10}),name:'Dumper',turret:false},
  turret:{...makeStudyRobot({shotRange:0}),name:'Turret',turret:true,movingShotSpeed:1.2}
 }
}
export const studyScenarios=[
 {id:'qualification',label:'Qualification',description:'A Low-heavy 60-robot field. Compare ranking-point chances and wins.'},
 {id:'playoff',label:'Playoff',description:'A smaller field of Average, Good, and concept robots. Compare win rates.'}
]

export const studyFieldPools={
 qualification:{low:40,average:9,good:3,concept:8},
 playoff:{low:0,average:9,good:3,concept:4}
}
