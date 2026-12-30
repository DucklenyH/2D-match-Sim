import {crystalCaverns,checkCrystal,simulateCrystal,crystalHardware,crystalStrategy} from './crystal-caverns.js'
import {crystalPage} from './crystal-caverns-ui.js'
import {drawCrystalCaverns,drawCrystalFlight,drawCrystal,drawGemstone} from './crystal-caverns-view.js'

export const games=[{
 year:crystalCaverns.game.version,
 name:crystalCaverns.game.name,
 version:crystalCaverns.game.version,
 project:crystalCaverns,
 validate:checkCrystal,
 simulate:simulateCrystal,
 hardware:crystalHardware,
 strategy:crystalStrategy,
 page:crystalPage,
 assets:[
  'crystal-caverns.js','crystal-caverns-policy.js','crystal-caverns-robots.js','crystal-caverns-training.js',
  'crystal-caverns-view.js','crystal-caverns-ui.js','crystal-caverns-traffic.js','crystal-caverns-alliance.js'
 ],
 drawField:drawCrystalCaverns,
 drawFlights:drawCrystalFlight,
 drawLoad(c,bot,station){
  if(bot.load)drawCrystal(c,0,31,bot.loadColor,11)
  if(bot.hasGemstone)drawGemstone(c,0,-31,Number(station>=3),11)
 }
}]

export const defaultGame=games[0]

export function installedGame(version){
 const game=games.find(game=>game.version===version)
 if(!game)throw Error('This game has not been installed.')
 return game
}
