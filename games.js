import {reefscape} from './reefscape.js'
import {season} from './season.js'
import {crescendo} from './crescendo.js'
import {chargedUp} from './chargedup.js'

// Register a year only after its manual-backed simulator and editor are implemented.
// The legacy Circuit Relay demo is not an FRC season.
export const games=[
 {year:2023,name:'CHARGED UP',version:2023,project:chargedUp},
 {year:2024,name:'CRESCENDO',version:2024,project:crescendo},
 {year:2025,name:'REEFSCAPE',version:2025,project:reefscape},
 {year:2026,name:'REBUILT',version:2026,project:season}
]

export function gameProject(version){
 const game=games.find(game=>game.version===version)
 if(!game)throw Error('This FRC game has not been added yet.')
 return structuredClone(game.project)
}
