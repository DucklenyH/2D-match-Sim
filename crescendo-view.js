import {crescendoField as f,crescendoAuto,crescendoStart,toWorld} from './crescendo.js'

const orange='#ff8a2b',edge='#ffd0a0'
// Interpolate robots and airborne NOTES between two recorded 0.1 s frames.
export function crescendoReplay(frames,tick,mix=0){
 const frame=frames[tick],next=frames[tick+1]
 if(!next||mix<=0)return frame
 const between=(a,b)=>a+(b-a)*mix,later=new Map(next.flight.map(n=>[n[3],n]))
 return {...frame,bots:frame.bots.map((b,i)=>({...b,x:between(b.x,next.bots[i].x),y:between(b.y,next.bots[i].y),angle:between(b.angle,next.bots[i].angle)})),
  flight:frame.flight.map(n=>{const to=later.get(n[3]);return to?[between(n[0],to[0]),between(n[1],to[1]),n[2],n[3]]:n})}
}

export function drawNote(c,x,y,r=15){
 c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.strokeStyle='#7a3508';c.lineWidth=r*.62;c.stroke()
 c.strokeStyle=orange;c.lineWidth=r*.42;c.stroke()
}

export function drawCrescendo(c,frame,robots,paths){
 const w=f.width*100,h=f.height*100
 const line=(a,b,color,width=2,dash=[])=>{c.beginPath();c.moveTo(a.x*100,a.y*100);c.lineTo(b.x*100,b.y*100);c.setLineDash(dash);c.strokeStyle=color;c.lineWidth=width;c.stroke();c.setLineDash([])}
 const polygon=(points,fill,stroke,width=2)=>{c.beginPath();points.forEach((p,i)=>i?c.lineTo(p.x*100,p.y*100):c.moveTo(p.x*100,p.y*100));c.closePath();if(fill){c.fillStyle=fill;c.fill()}if(stroke){c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}}
 const circle=(p,r,fill,stroke,width=2)=>{c.beginPath();c.arc(p.x*100,p.y*100,r*100,0,Math.PI*2);if(fill){c.fillStyle=fill;c.fill()}if(stroke){c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}}
 const label=(p,text,color,size=14)=>{c.fillStyle=color;c.font='600 '+size+'px Segoe UI';c.textAlign='center';c.fillText(text,p.x*100,p.y*100)}
 c.fillStyle='#4a4f53';c.fillRect(0,0,w,h)
 for(let y=.3;y<f.height;y+=.3)line({x:0,y},{x:f.width,y},'#ffffff05',1)
 line({x:f.width/2,y:0},{x:f.width/2,y:f.height},'#e8e8e4',5)
 for(const s of [0,1]){
  const col=s?'#4d9df2':'#f0606a',p=(x,y)=>toWorld({x,y},s),amplified=frame.amplified?.[s]??0
  polygon([p(0,0),p(f.wing,0),p(f.wing,f.height),p(0,f.height)],col+'12')
  line(p(f.wing,0),p(f.wing,f.height),col,5)
  line(p(f.start,f.height),p(f.start,3.9),col+'88',2,[9,7]);line(p(f.start,3.9),p(0,3.9),col+'88',2,[9,7])
  // SPEAKER, its SUBWOOFER, and an amplification glow.
  if(amplified)circle(p(0,f.speaker.y),1.75,'#ffd84d26','#ffd84d',4)
  polygon([p(0,f.speaker.y-1.05),p(.92,f.speaker.y-.55),p(.92,f.speaker.y+.55),p(0,f.speaker.y+1.05)],'#262b30',col,4)
  polygon([p(0,f.speaker.y-.55),p(.46,f.speaker.y-.5),p(.46,f.speaker.y+.5),p(0,f.speaker.y+.55)],amplified?'#ffd84d':col,'#f3f3f0',2)
  label(p(1.5,f.speaker.y-.72),'SPEAKER',col,22)
  // AMP pocket and its two status lights.
  polygon([p(f.amp.x-1.65,f.height),p(f.amp.x+1.65,f.height),p(f.amp.x+1.65,f.height-.45),p(f.amp.x-1.65,f.height-.45)],col+'1c',col,2)
  polygon([p(f.amp.x-.31,f.height),p(f.amp.x+.31,f.height),p(f.amp.x+.31,f.height-.12),p(f.amp.x-.31,f.height-.12)],'#e7e9ea',col,2)
  for(const k of [0,1])circle(p(f.amp.x+.62+k*.32,f.height-.23),.1,(frame.bank?.[s]??0)>k?'#ffd84d':'#262b30',col,2)
  label(p(f.amp.x-.9,f.height-.14),'AMP',col,24)
  // Opposing corner belongs to this alliance's HUMAN PLAYER.
  polygon([p(f.width,0),p(14.75,0),p(f.width,1.14)],'#22272b',col,4)
  line(p(14.28,0),p(f.width,1.45),col,4)
  label(p(15.98,.36),frame.supply?.[s]??'',col,32);label(p(13.7,.3),'SOURCE',col,22)
  // STAGE: three legs, core, and three chains with a TRAP between each pair of legs.
  const legs=[p(f.podium.x+.12,f.podium.y),p(5.62,5.41),p(5.62,2.8)]
  polygon(legs,col+'26',col,3)
  for(let k=0;k<3;k++){
   const a=k*2*Math.PI/3,at=(d,side=0)=>p(f.stage.x+Math.cos(a)*d-Math.sin(a)*side,f.stage.y+Math.sin(a)*d+Math.cos(a)*side)
   line(at(.7,-.62),at(.7,.62),'#d9dcda',3,[5,4])
   circle(at(.38),.13,frame.traps?.[s]?.[k]?orange:'#22272b','#d9dcda',2)
  }
  for(const leg of legs)circle(leg,.15,'#b9c0c3','#eef0ef',2)
  label(p(f.stage.x,f.stage.y+.07),'STAGE',col,20)
 }
 if(paths&&!frame.phase){
  for(const s of [0,1])crescendoAuto(robots,s).forEach((plan,slot)=>{
   const color=s?'#9cd2ff':'#ffb9a6';let from=crescendoStart(s*3+slot),step=0
   for(const command of plan){
    const spot=command.action==='spike'?f.spikes[command.slot]:command.action==='centre'?f.centres[command.slot]:command.x!==undefined?command:null
    if(!spot)continue
    const to=toWorld(spot,s)
    line(from,to,color,2,[9,7]);label({x:to.x,y:to.y-.24},String(++step),color,24);from=to
   }
  })
 }
 for(const [x,y] of frame.pieces||[])drawNote(c,x*100,y*100)
}

// NOTES in flight are drawn over the robots.
export function drawCrescendoFlight(c,frame){
 for(const [x,y] of frame.flight||[]){c.save();c.shadowColor='#000a';c.shadowBlur=8;c.shadowOffsetY=9;drawNote(c,x*100,y*100,17);c.restore()}
}
