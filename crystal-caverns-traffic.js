// Where CRYSTAL CAVERNS robots work and wait, sized to the robots.
// Local coordinates: own alliance wall at x = 0. Pure geometry, so both colours get mirrored copies.

// Clear air between two partners at work. Robots stop within about .1 m of a spot, so .25 leaves a real gap.
export const spotGap=.25

// The MINE face is the 2.56 m slanted edge of its zone, .5u + .866v = 1.11 from the far corner (u = W-x, v = H-y).
// Two robots fit beside each other on it, one on each side of the post at its middle. The third waits at the far wall, off both exit paths.
export function mineSpots(r,field,solids){
 const {width:W,height:H}=field,half=.85,out=[]
 for(const along of [-half,half]){ // 0: wall side, 1: guardrail side
  let push=r*.85,p
  do{
   p={x:W-(1.11+along*.866+push*.5),y:H-(.64-along*.5+push*.866)}
   push+=.02
  }while(push<1&&(p.y>H-r-.04||p.x>W-r-.04||solids.some(o=>Math.hypot(p.x-o.x,p.y-o.y)<o.r+r+.03)))
  out.push(p)
 }
 out.push({x:W-r-.35,y:H-3.05})
 return out
}

// Shooters stand on an arc around the CLASSIFIER. Robots that place use its two halves (1.575 m opening).
export function classifierSpots(r,range,field){
 const {classifier}=field
 if(range<2.2)return [-1,1].map(k=>({x:r+.04,y:classifier.y+k*Math.max(.44,r+.03)}))
 const reach=Math.min(range*.8,2.2)
 return [-42,0,42,-80].map(a=>{
  const t=a*Math.PI/180
  return {x:Math.max(r+.35,reach*Math.cos(t)),y:Math.max(caveExitClear(field,r),classifier.y+reach*Math.sin(t))}
 })
}
const caveExitClear=(field,r)=>field.caveExit.yMax+r+.1

// Give each spot to at most one partner. Keep a robot's own spot while it is free.
// taken: positions partners use or have claimed. Returns -1 when every spot is crowded.
export function freeSpot(spots,taken,r,cost,previous=-1){
 let best=-1,low=Infinity
 for(let k=0;k<spots.length;k++){
  if(taken.some(o=>Math.hypot(o.x-spots[k].x,o.y-spots[k].y)<o.r+r+.1))continue
  const c=cost(spots[k],k)-(k===previous?.6:0)
  if(c<low){low=c;best=k}
 }
 return best
}
