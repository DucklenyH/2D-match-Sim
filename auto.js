import {shotLimit} from './season.js'

export function routine(r,i){
 const lane=i%3,y=[1.8,3.05,6.18][lane],gate=r.route==='Trench'?(lane===2?7.43:.64):[2.04,2.98,5.65][lane]
 const shoot=+(r.alignment+r.preload/Math.min(r.throughput,shotLimit(r))+.3).toFixed(1)
 const path=[]
 function step(x,y,seconds,action='Drive'){
  path.push({x,y,seconds,action})
 }
 step(3.55,y,Math.min(5,shoot),'Shoot')
 step(3.35,gate,1)
 step(5.94,gate,1.7,'Intake')
 step(7.99,[2,3.48,5.86][lane],2,'Intake')
 step(8.1,[2.85,4.48,5.02][lane],2,'Intake')
 step(5.94,gate,2,'Intake')
 step(3.35,gate,1.8)
 step(3.18,y,5.5,'Shoot')
 return path
}
export function varyPath(path,random){
 return path.map(w=>{
  const shift=(v,d,min,max)=>Math.max(min,Math.min(max,+(v+(random()-.5)*d).toFixed(3)))
  return random()<.45?{...w,x:shift(w.x,.64,.46,w.action==='Shoot'?3.55:8.24),y:shift(w.y,.68,.46,7.61),seconds:+shift(w.seconds,1.6,.2,20).toFixed(1)}:{...w}
 })
}

// Timed cubic segments share one velocity vector at each junction.
export function planRoute(start,path,r){
 const points=[{...start,end:0,vx:0,vy:0}]
 for(const w of path){
  const ticks=Math.round(w.seconds*10)
  points.push({...w,end:points.at(-1).end+ticks,duration:ticks/10,vx:0,vy:0})
 }
 for(let j=1;j<points.length-1;j++){
  const a=points[j-1],b=points[j],c=points[j+1]
  if(b.action==='Shoot')continue
  const u=Math.hypot(b.x-a.x,b.y-a.y),v=Math.hypot(c.x-b.x,c.y-b.y)
  if(Math.min(u,v)<.01)continue
  const x=(b.x-a.x)/u+(c.x-b.x)/v,y=(b.y-a.y)/u+(c.y-b.y)/v
  // The bisector shrinks toward zero as the turn approaches a reversal.
  const speed=Math.min(r.speed*r.skill,u/b.duration,v/c.duration,Math.sqrt(r.acceleration*Math.min(u,v)))
  b.vx=x*speed/2;b.vy=y*speed/2
 }
 return points
}
export function routePoint(a,b,tick){
 const h=b.duration,t=Math.min(1,Math.max(0,(tick-a.end)/(10*h)))
 const blend=t*t*(3-2*t),left=h*t*(1-t)**2,right=-h*t*t*(1-t)
 return {x:a.x+(b.x-a.x)*blend+left*a.vx+right*b.vx,
         y:a.y+(b.y-a.y)*blend+left*a.vy+right*b.vy}
}

// Equivalent Bezier controls for drawing the controller's reference curve.
export function routeControls(a,b){
 const k=b.duration/3
 return [a.x+k*a.vx,a.y+k*a.vy,b.x-k*b.vx,b.y-k*b.vy,b.x,b.y]
}
