import {crescendo,checkCrescendo,simulateCrescendo} from './crescendo.js'
import {crescendoActions,crescendoFeatures,newCrescendoPolicy,validCrescendoPolicy} from './crescendo-policy.js'
import {crescendoRobots} from './crescendo-robots.js'
import {crescendoBoundaries,crescendoClock,crescendoPhase} from './crescendo-ui.js'
import {crescendoReplay} from './crescendo-view.js'

export const crescendoTraining={
 version:2024,name:'CRESCENDO',project:crescendo,trials:36,confidence:1,mutation:8,hallRounds:60,hallWinRate:.55,
 actions:crescendoActions,featureCount:crescendoFeatures.length,
 policyKey:'learnedCrescendoPolicy',initialPolicy:newCrescendoPolicy,validPolicy:validCrescendoPolicy,upgradePolicy:policy=>policy,
 tuningKey:'crescendoTuning',tuningNames:['Amp focus','Defense','Ferry'],defaultTuning:[.5,.35,.5],
 prepareRobot(robot){
  const copy=structuredClone(robot)
  checkCrescendo({...crescendo,robots:Array(6).fill(copy)})
  return copy
 },
 simulate:simulateCrescendo,
 presets:()=>structuredClone(crescendoRobots),
 describe:robot=>robot.role+' · '+(robot.speed/.3048).toFixed(1)+' ft/s · '+(robot.shotRange/.3048).toFixed(1)+' ft shots'+
  (robot.movingShot?' · Moving shots':'')+(robot.trapChance>=.5?' · Trap':''),
 boundaries:crescendoBoundaries,teleopTick:181,
 phase:(_,tick)=>crescendoPhase(tick),
 clock:crescendoClock,
 replay:crescendoReplay
}
