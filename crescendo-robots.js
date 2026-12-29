// Approximations of robot types from 2024 championship playoffs. They are named after the
// robot that inspired them and are not measured copies. CRESCENDO.md lists which values
// come from a source and which are estimates.
const ft=n=>n*.3048,inch=n=>n*.0254
const base={
 capacity:1,preload:1,auto:true,autoPlan:'Adaptive',acceleration:7,skill:.79,intake:.25,sourceTime:1.35,throughput:2.2,
 accuracy:.93,alignment:.35,shotRange:4.6,movingShot:0,ampTime:1,ampAccuracy:.96,passAccuracy:.7,height:.68,
 dockTime:3.5,dockChance:.67,trapTime:3,trapChance:0,harmony:.1,failure:.03,recovery:9,returnAt:12,endgame:'Climb',role:'Balanced'
}
const robot=(name,values)=>({name,...base,...values})
export const crescendoRobots=[
 robot('254-style turret',{size:inch(34),speed:ft(18),skill:.77,movingShot:2.2,accuracy:.95,alignment:.25,shotRange:5.8,passAccuracy:.85,
  dockTime:2.5,dockChance:.69,trapTime:3.5,trapChance:.72,endgame:'Trap',role:'Shooter'}),
 robot('1690-style cycler',{size:inch(32),speed:5.6,skill:.81,acceleration:8,accuracy:.94,shotRange:5.6,movingShot:1.5,height:.66,
  dockChance:.44,trapChance:.6,endgame:'Trap',role:'Balanced'}),
 robot('1678-style ferry shooter',{size:inch(33),speed:5.3,skill:.81,accuracy:.96,shotRange:5.5,passAccuracy:.88,ampTime:.9,
  dockChance:.44,trapChance:.15,role:'Ferry shooter'}),
 robot('1323-style feeder',{size:inch(35),speed:ft(17),skill:.8,accuracy:.94,shotRange:5.2,passAccuracy:.9,sourceTime:1.15,
  dockChance:.67,trapChance:.3,role:'Feeder'}),
 robot('2910-style moving shot',{size:inch(35),speed:ft(16),skill:.81,movingShot:3,accuracy:.94,alignment:.22,shotRange:6.4,passAccuracy:.82,
  dockChance:.57,trapChance:.55,endgame:'Trap',role:'Shooter'}),
 robot('2056-style low rider',{size:inch(33),speed:ft(16),skill:.83,height:.55,accuracy:.94,shotRange:5,ampTime:.85,intake:.15,
  dockTime:2.2,dockChance:.64,trapChance:.25,role:'Balanced'}),
 robot('4522-style amp cycler',{size:inch(33),speed:ft(16.5),skill:.8,accuracy:.92,shotRange:4.2,ampTime:.8,ampAccuracy:.98,
  dockChance:.44,trapChance:.4,role:'Amp cycler'}),
 robot('1477-style harmony',{size:inch(32),speed:ft(16),accuracy:.93,shotRange:5,dockChance:.64,harmony:.82,role:'Shooter'}),
 robot('321-style defender',{size:inch(32),speed:ft(16.5),acceleration:8,skill:.83,accuracy:.86,shotRange:3.2,ampTime:1.2,passAccuracy:.5,
  dockTime:5,dockChance:.24,returnAt:6,role:'Defense'}),
 robot('Average',{size:inch(34),speed:ft(15),skill:.73,acceleration:6,accuracy:.86,alignment:.5,shotRange:3.6,ampTime:1.3,sourceTime:1.65,intake:.35,
  height:.75,passAccuracy:.5,dockTime:5,dockChance:.41,trapChance:.1,failure:.06,role:'Balanced'})
]
export const crescendoLineup=[1,6,8,0,3,5].map(i=>structuredClone(crescendoRobots[i]))
