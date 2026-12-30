import {defaultGame,installedGame} from './games.js'

export const defaults=defaultGame.project
export type Project=typeof defaults

export function validate(project:Project){
 return installedGame(project?.game?.version).validate(project)
}

export function simulate(project:Project,record=true,autoOnly=false){
 return installedGame(project?.game?.version).simulate(project,record,autoOnly)
}
