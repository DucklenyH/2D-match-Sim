// Shape-preserving cubic interpolation. Stop at reversals and never
// extrapolate past either recorded position, even after a collision.
function slope(a,b){
 return a*b<=0?0:2*a*b/(a+b)
}
export function curve(a,b,c,d,t){
 const delta=c-b
 return b+delta*t*t*(3-2*t)+t*(1-t)*((1-t)*slope(b-a,delta)-t*slope(delta,d-c))
}

// Express a recorded angle on the nearest revolution to its neighbour.
function nearAngle(reference,angle){
 const delta=angle-reference
 return Math.abs(delta)<=Math.PI?angle:reference+Math.atan2(Math.sin(delta),Math.cos(delta))
}

export function blendAngle(from,to,mix){
 return from+(nearAngle(from,to)-from)*mix
}

export function replayFrame(frames,tick,mix,selected){
 const frame=frames[tick],next=frames[tick+1]||frame
 const at=j=>frames[Math.min(frames.length-1,Math.max(0,j))].bots
 const before=at(tick-1),after=at(tick+2)
 const bots=frame.bots.map((b,i)=>{
  const axis=k=>curve(before[i][k],b[k],next.bots[i][k],after[i][k],mix)
  // Engine angles are continuous across full revolutions. A symmetric
  // filter suppresses quick direction flicker without adding playback lag.
  function heading(j){
   if(j<=0||j>=frames.length-1)return at(j)[i].angle
   return (at(j-1)[i].angle+2*at(j)[i].angle+at(j+1)[i].angle)/4
  }
  function turret(){
   const start=b.turretAngle,end=nearAngle(start,next.bots[i].turretAngle)
   return curve(nearAngle(start,before[i].turretAngle),start,end,nearAngle(end,after[i].turretAngle),mix)
  }
  return {...b,x:axis('x'),y:axis('y'),z:axis('z'),
   ...(Number.isFinite(b.turretAngle)?{turretAngle:turret()}:{}),
   angle:curve(heading(tick-1),heading(tick),heading(tick+1),heading(tick+2),mix)}
 })
 return {...frame,bots,selected,next,mix,source:frame}
}
