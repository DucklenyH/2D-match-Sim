import {boundaries} from './season.js'

const cues=[
 [boundaries[0],'/match-start.wav'],
 [boundaries[1],'/auto-end.ogg'],
 [boundaries[7],'/endgame.ogg'],
 [boundaries[8],'/auto-end.ogg']
]

export function cueBetween(previous,tick){
 return cues.findLast(([at])=>previous<at&&tick>=at)?.[1]
}

export function createMatchCues(){
 const clips=new Map()
 let enabled=true,unlocked=false,playing=null
 return {
  get enabled(){return enabled},
  setEnabled(value){
   enabled=value
   if(!value){playing=null;for(const clip of clips.values())clip.pause()}
  },
  unlock(){
   if(unlocked)return
   unlocked=true
   // Play muted in the initial gesture so later server-driven cues can play.
   for(const src of new Set(cues.map(([,path])=>path))){
    const clip=new Audio(src)
    clip.preload='auto'
    clip.volume=.68
    clip.muted=true
    clips.set(src,clip)
    const restore=()=>{
     if(playing!==clip){clip.pause();clip.currentTime=0}
     clip.muted=false
    }
    clip.play().then(restore,restore)
   }
  },
  advance(previous,tick){
   const clip=clips.get(cueBetween(previous,tick))
   if(!enabled||!clip)return
   if(playing&&playing!==clip)playing.pause()
   playing=clip
   clip.muted=false
   clip.currentTime=0
   clip.play().catch(()=>{})
  }
 }
}
