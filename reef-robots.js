import {reefscape} from './reefscape.js'
// Approximations of robots seen in 2025 playoffs, not measurements of the real machines.
// REEFSCAPE.md lists the source or the word "estimated" for every parameter.

// One AUTO per starting position, so three presets can share an alliance without
// reaching for the same BRANCHES. Outside robots cycle CORAL; the middle robot scores its
// preload and then either works ALGAE or adds one more CORAL.
function playoffAuto({corals,pickup,middleAlgae}){
 const side=(station,branches)=>branches.slice(0,corals).flatMap((branch,i)=>[...(i?[{action:pickup,station}]:[]),{action:'score',level:4,branch}])
 const middle=[{action:'score',level:4,branch:0},...(middleAlgae?[{action:'algae',face:0},{action:'net',y:3.2},{action:'algae',face:5},{action:'net',y:2.2}].slice(0,middleAlgae*2):
  corals>1?[{action:'station',station:0,lane:2},{action:'score',level:4,branch:1}]:[])]
 return [side(0,[10,9,8,11]),middle,side(1,[2,5,4,3])]
}
const base=reefscape.robots[0]
function robot(name,basis,auto,values){
 const autoRoutes=playoffAuto(auto)
 return {...structuredClone(base),name,role:'Balanced',algaeGoal:'Net',cage:'Deep',humanPlan:'Shoot net',humanAccuracy:.6,
  failure:.015,recovery:8,returnAt:12,coralIntake:'Both',...values,autoPath:structuredClone(autoRoutes[0]),autoRoutes,basis}
}
const presets=[
 robot('2910-style all-rounder','2025 champion: fast at every job and a 1.5 s climb',{corals:4,pickup:'floor',middleAlgae:2},
  {size:.84,speed:4.6,acceleration:6.2,skill:.44,intake:.55,throughput:1.43,accuracy:.95,alignment:.97,algaeTime:.83,netAccuracy:.92,dockTime:1.5,dockChance:.95}),
 robot('1323-style floor cycler','2025 champion: ground CORAL and heavy L1 volume',{corals:4,pickup:'floor',middleAlgae:2},
  {size:.86,speed:4.6,acceleration:6,skill:.44,intake:.55,throughput:1.3,accuracy:.95,alignment:1.04,algaeTime:.9,netAccuracy:.9,dockTime:3,dockChance:.95}),
 robot('1690-style suction cycler','Einstein finalist: quickest AUTO and L1 finisher',{corals:4,pickup:'floor',middleAlgae:2},
  {size:.84,speed:4.7,acceleration:6.5,skill:.43,intake:.48,throughput:1.56,accuracy:.94,alignment:.97,algaeTime:.98,netAccuracy:.88,dockTime:3,dockChance:.98}),
 robot('2056-style algae cycler','Daly champion: most NET ALGAE of the top CORAL robots',{corals:4,pickup:'floor',middleAlgae:2},
  {size:.86,speed:4.57,acceleration:6,skill:.44,intake:.55,throughput:1.3,accuracy:.95,alignment:1.04,algaeTime:.75,netAccuracy:.95,dockTime:3.5,dockChance:.77}),
 robot('4414-style overhead cycler','Einstein finalist: ground CORAL, less certain climb',{corals:3,pickup:'floor',middleAlgae:1},
  {size:.86,speed:4.5,acceleration:6,skill:.44,intake:.62,throughput:1.3,accuracy:.94,alignment:1.07,algaeTime:.9,netAccuracy:.88,dockTime:3.5,dockChance:.62}),
 robot('254-style quick climber','Published binder: low gearing, station or ground CORAL',{corals:3,pickup:'floor',middleAlgae:2},
  {size:.86,speed:4.02,acceleration:7,skill:.46,intake:.66,throughput:1.3,accuracy:.94,alignment:1.04,algaeTime:.83,netAccuracy:.92,dockTime:2,dockChance:.9}),
 robot('5449-style coral specialist','Division playoff: high CORAL output, little ALGAE',{corals:3,pickup:'station',middleAlgae:0},
  {size:.86,speed:4.4,acceleration:5.5,skill:.43,role:'Coral specialist',coralIntake:'Station',intake:1.1,throughput:1.04,accuracy:.93,alignment:1.16,algaeTime:1.8,netAccuracy:.5,dockTime:4,dockChance:.7}),
 robot('6238-style net specialist','Division: six NET ALGAE a match, few CORAL',{corals:2,pickup:'station',middleAlgae:2},
  {size:.86,speed:4.3,acceleration:5.5,skill:.42,role:'Algae specialist',coralIntake:'Station',intake:1.54,throughput:.85,accuracy:.88,alignment:1.39,algaeTime:.9,netAccuracy:.92,dockTime:4.5,dockChance:.6}),
 robot('4272-style third partner','2025 champion third robot: steady station cycles',{corals:2,pickup:'station',middleAlgae:1},
  {size:.88,speed:4.2,acceleration:5.2,skill:.42,coralIntake:'Station',intake:1.32,throughput:.91,accuracy:.92,alignment:1.28,algaeTime:1.35,netAccuracy:.75,dockTime:4,dockChance:.95}),
 robot('2158-style defender','Second-pick defense praised in playoff threads',{corals:1,pickup:'station',middleAlgae:0},
  {size:.92,speed:4.5,acceleration:6.5,skill:.45,role:'Defense',coralIntake:'Station',intake:1.76,throughput:.72,accuracy:.85,alignment:1.51,algaeTime:1.95,netAccuracy:.5,dockTime:5,dockChance:.7})
]
// `basis` is shown to people and is not part of a robot design.
export const reefPresets=()=>presets.map(({basis,...design})=>structuredClone(design))
export const reefPresetBasis=name=>presets.find(preset=>preset.name===name)?.basis??''
