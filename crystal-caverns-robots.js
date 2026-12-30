// Fictional robot presets for CRYSTAL CAVERNS (2027).
// Ordered so slots [0,1,2] and [3,4,5] are each legal drafted alliances (2 upper-tier + 1 Third).
const ft=n=>n*.3048,inch=n=>n*.0254
const base={
 size:inch(34),height:inch(42),speed:ft(16),acceleration:7,skill:.80,
 capacity:1,preload:1,preloadColor:'auto',auto:true,autoPlan:'Adaptive',
 intake:.25,mineTime:.9,placeTime:1.1,throughput:2.2,accuracy:.90,placeAccuracy:.95,alignment:.30,
 shotRange:4.5,passAccuracy:.80,maxCaveLevel:2,
 gemstoneTime:1.6,gemstoneChance:.85,
 dockTime:3.5,dockChance:.88,failure:.03,recovery:9,returnAt:10,
 endgame:'Climb',role:'Balanced',tier:'Elite'
}
const robot=(name,values)=>({name,...base,...values})

export const crystalRobots=[
 // Alliance 1 (Red default): 2 Elite + 1 Third
 robot('Apex All-Rounder',{tier:'Elite',size:inch(34),height:inch(46),speed:ft(17.5),acceleration:8.0,skill:.82,
  intake:.20,mineTime:.70,placeTime:.90,throughput:2.5,accuracy:.94,placeAccuracy:.97,alignment:.25,
  shotRange:5.5,passAccuracy:.86,maxCaveLevel:2,gemstoneTime:1.4,gemstoneChance:.92,
  dockTime:2.8,dockChance:.92,returnAt:8,role:'Balanced',autoPlan:'Adaptive'}),
 robot('Cave Specialist',{tier:'Elite',size:inch(33),height:inch(45),speed:ft(16.8),acceleration:7.5,skill:.81,
  intake:.22,mineTime:.65,placeTime:.75,throughput:2.6,accuracy:.91,placeAccuracy:.98,alignment:.22,
  shotRange:4.5,passAccuracy:.82,maxCaveLevel:2,gemstoneTime:1.6,gemstoneChance:.88,
  dockTime:3.2,dockChance:.90,returnAt:8,role:'Cave cycler',autoPlan:'Adaptive'}),
 robot('L1 Classifier Third',{tier:'Third',size:inch(33),height:inch(28),speed:ft(14.5),acceleration:5.6,skill:.76,
  intake:.32,mineTime:1.05,placeTime:1.45,throughput:1.8,accuracy:.82,placeAccuracy:.91,alignment:.36,
  shotRange:3.2,passAccuracy:.68,maxCaveLevel:1,gemstoneTime:0,gemstoneChance:0,
  dockTime:6.0,dockChance:.72,returnAt:10,failure:.05,role:'Classifier',autoPlan:'Preload only',
  crystalTuning:[.9,.35,.5],endgame:'Defend jewelry'}),

 // Alliance 2 (Blue default): 1 Elite + 1 Strong + 1 Third
 robot('Classifier Sprinter',{tier:'Elite',size:inch(34),height:inch(44),speed:ft(18.0),acceleration:8.2,skill:.80,
  intake:.22,mineTime:.65,placeTime:1.05,throughput:2.8,accuracy:.96,placeAccuracy:.95,alignment:.25,
  shotRange:6.2,passAccuracy:.90,maxCaveLevel:2,gemstoneTime:1.5,gemstoneChance:.90,
  dockTime:3.0,dockChance:.88,returnAt:8,role:'Classifier',autoPlan:'Adaptive',crystalTuning:[.9,.35,.5]}),
 robot('Solid Scorer',{tier:'Strong',size:inch(34),height:inch(42),speed:ft(15.8),acceleration:6.5,skill:.78,
  intake:.28,mineTime:1.0,placeTime:1.3,throughput:2.1,accuracy:.88,placeAccuracy:.93,alignment:.32,
  shotRange:4.0,passAccuracy:.76,maxCaveLevel:2,gemstoneTime:2.2,gemstoneChance:.78,
  dockTime:4.5,dockChance:.82,returnAt:10,failure:.04,role:'Balanced',autoPlan:'Adaptive'}),
 robot('Endgame Climber Third',{tier:'Third',size:inch(32),height:inch(30),speed:ft(14.2),acceleration:5.4,skill:.75,
  intake:.32,mineTime:1.1,placeTime:1.5,throughput:1.7,accuracy:.80,placeAccuracy:.90,alignment:.38,
  shotRange:2.8,passAccuracy:.64,maxCaveLevel:1,gemstoneTime:2.4,gemstoneChance:.68,
  dockTime:4.5,dockChance:.86,returnAt:9,failure:.05,role:'Balanced',autoPlan:'Preload only'}),

 // Additional Roster Presets (2 Elite, 1 Strong, 2 Third)
 robot('Midline Rusher',{tier:'Elite',size:inch(35),height:inch(45),speed:ft(17.2),acceleration:7.8,skill:.81,
  intake:.18,mineTime:.80,placeTime:.95,throughput:2.6,accuracy:.93,placeAccuracy:.96,alignment:.24,
  shotRange:5.8,passAccuracy:.92,maxCaveLevel:2,gemstoneTime:1.2,gemstoneChance:.94,
  dockTime:2.6,dockChance:.91,returnAt:8,role:'Balanced',autoPlan:'Midline rush'}),
 robot('Low-Climb Cycler',{tier:'Strong',size:inch(33),height:inch(42),speed:ft(16.0),acceleration:6.8,skill:.78,
  intake:.26,mineTime:.90,placeTime:1.2,throughput:2.2,accuracy:.86,placeAccuracy:.94,alignment:.30,
  shotRange:3.8,passAccuracy:.74,maxCaveLevel:0+2,gemstoneTime:0,gemstoneChance:0,
  dockTime:5.2,dockChance:.75,returnAt:10,failure:.04,role:'Cave cycler',autoPlan:'Adaptive'}),
 robot('Wing Feeder Third',{tier:'Third',size:inch(33),height:inch(29),speed:ft(14.6),acceleration:5.8,skill:.76,
  intake:.30,mineTime:1.05,placeTime:1.5,throughput:1.9,accuracy:.78,placeAccuracy:.90,alignment:.35,
  shotRange:4.8,passAccuracy:.84,maxCaveLevel:1,gemstoneTime:0,gemstoneChance:0,
  dockTime:6.5,dockChance:.68,returnAt:10,failure:.05,role:'Feeder',autoPlan:'Wing clear'}),
 robot('Tough Defender Third',{tier:'Third',size:inch(32),height:inch(26),speed:ft(15.0),acceleration:6.4,skill:.78,
  intake:.34,mineTime:1.2,placeTime:1.7,throughput:1.6,accuracy:.70,placeAccuracy:.88,alignment:.40,
  shotRange:0,passAccuracy:.55,maxCaveLevel:1,gemstoneTime:0,gemstoneChance:0,
  dockTime:7.2,dockChance:.62,returnAt:10,failure:.05,role:'Defense',autoPlan:'Preload only',endgame:'Defend jewelry'})
]

export const crystalLineup=[0,1,2,3,4,5].map(i=>structuredClone(crystalRobots[i]))
