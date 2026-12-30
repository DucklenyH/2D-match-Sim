import {crystalField as f,crystalAuto,crystalPoles,crystalStart,toWorld} from './crystal-caverns.js'

const colorHex={
 orange:{fill:'#f58a24',edge:'#ffd29e'},
 yellow:{fill:'#f2d629',edge:'#fff4a3'},
 green:{fill:'#2ec262',edge:'#a8f5c1'},
 purple:{fill:'#9b4fe0',edge:'#dcb8ff'}
}

export function crystalReplay(frames,tick,mix=0){
 const frame=frames[tick],next=frames[tick+1]
 if(!next||mix<=0)return frame
 const between=(a,b)=>a+(b-a)*mix,later=new Map(next.flight.map(n=>[n[3],n]))
 return {
  ...frame,
  bots:frame.bots.map((b,i)=>({...b,x:between(b.x,next.bots[i].x),y:between(b.y,next.bots[i].y),angle:between(b.angle,next.bots[i].angle)})),
  flight:frame.flight.map(n=>{const to=later.get(n[3]);return to?[between(n[0],to[0]),between(n[1],to[1]),n[2],n[3]]:n})
 }
}

export function drawCrystal(c,x,y,color='orange',r=14){
 const h=colorHex[color]??colorHex.orange
 c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.strokeStyle='#222';c.lineWidth=r*.68;c.stroke()
 c.strokeStyle=h.fill;c.lineWidth=r*.46;c.stroke()
 c.beginPath();c.arc(x,y,r*.98,0,Math.PI*2);c.strokeStyle=h.edge;c.lineWidth=1.4;c.stroke()
}

export function drawGemstone(c,x,y,side,r=14){
 const col=side?'#388eff':'#f04f59'
 c.beginPath()
 c.moveTo(x,y-r);c.lineTo(x-r*.85,y+r*.75);c.lineTo(x+r*.85,y+r*.75);c.closePath()
 c.fillStyle=col;c.fill()
 c.strokeStyle='#fff3a8';c.lineWidth=2;c.stroke()
}

export function drawCrystalCaverns(c,frame,robots,paths){
 const w=f.width*100,h=f.height*100
 const line=(a,b,color,width=2,dash=[])=>{c.beginPath();c.moveTo(a.x*100,a.y*100);c.lineTo(b.x*100,b.y*100);c.setLineDash(dash);c.strokeStyle=color;c.lineWidth=width;c.stroke();c.setLineDash([])}
 const rect=(x,y,a,b,fill,stroke,width=2)=>{c.beginPath();c.rect(x*100,y*100,a*100,b*100);if(fill){c.fillStyle=fill;c.fill()}if(stroke){c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}}
 const polygon=(points,fill,stroke,width=2)=>{c.beginPath();points.forEach((p,i)=>i?c.lineTo(p.x*100,p.y*100):c.moveTo(p.x*100,p.y*100));c.closePath();if(fill){c.fillStyle=fill;c.fill()}if(stroke){c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}}
 const circle=(p,r,fill,stroke,width=2)=>{c.beginPath();c.arc(p.x*100,p.y*100,r*100,0,Math.PI*2);if(fill){c.fillStyle=fill;c.fill()}if(stroke){c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}}
 const label=(p,text,color,size=14)=>{c.fillStyle=color;c.font='600 '+size+'px Segoe UI';c.textAlign='center';c.fillText(text,p.x*100,p.y*100)}

 c.fillStyle='#454a4f';c.fillRect(0,0,w,h)
 for(let y=.3;y<f.height;y+=.3)line({x:0,y},{x:f.width,y},'#ffffff05',1)
 // Midline
 line({x:f.midline,y:0},{x:f.midline,y:f.height},'#d9dcda',5)

 // JEWELRY (exact middle)
 const jpts=[0,1,2,3,4,5].map(k=>({x:f.jewelry.x+Math.cos(k*Math.PI/3)*f.jewelry.r,y:f.jewelry.y+Math.sin(k*Math.PI/3)*f.jewelry.r}))
 polygon(jpts,'#282c32','#cbd2da',3)
 circle(f.jewelry,.15,'#191d22','#e8ecf0',2)
 label({x:f.jewelry.x,y:f.jewelry.y-.42},'JEWELRY','#e2e7ed',16)

 for(const s of [0,1]){
  const col=s?'#4d9df2':'#f0606a',p=(x,y)=>toWorld({x,y},s)
  // Start lines (broken around CAVE and Climb)
  line(p(f.start,1.46),p(f.start,2.67),'#adb4bc',5)
  line(p(f.start,5.54),p(f.start,f.height),'#adb4bc',5)
  // Protected Zones
  const oct=r=>[0,1,2,3,4,5,6,7].map(k=>{const a=k*Math.PI/4;return p(f.cave.x+Math.cos(a)*r,f.cave.y+Math.sin(a)*r)})
  // CAVE octagonal zone (matching STEP Red Cave Area / Blue Cave & Manual p. 8)
  polygon(oct(f.cave.zoneHalf),col+'18',col,3)
  // MINE slanted corner zone (cross-corner: in opposing alliance's Scoring Table corner, STEP & Manual pp. 3, 8)
  polygon([p(f.width-1.768,f.height),p(f.width-1.856,8.006),p(f.width-.102,6.993),p(f.width,7.147)],col+'24',col,3)
  polygon([p(f.width,f.height),p(f.width-1.768,f.height),p(f.width,7.147)],'#23272c',col,3)
  label(p(f.width-.75,7.92),'MINE ('+(frame.supply?.[s]??'')+')',col,18)
  // CLASSIFIER + zone
  const clz=p(f.classifier.zoneDepth,f.classifier.y-f.classifier.zoneHalf)
  rect(s?clz.x:0,clz.y,f.classifier.zoneDepth,f.classifier.zoneHalf*2,col+'22',col,3)
  rect(s?w/100-.16:0,f.classifier.y-.78,.16,1.56,'#1f2429',col,3)
  label(p(.95,f.classifier.y+.05),'CLASSIFIER: '+(frame.classifier?.[s]??0),col,17)
  // CAVE EXIT (Climb area + truss + 6 brown rungs)
  const cb=p(f.caveExit.xMin,0)
  rect(s?p(f.caveExit.xMax,0).x:cb.x,0,f.caveExit.xMax-f.caveExit.xMin,f.caveExit.yMax,col+'18',col,3)
  for(const post of f.caveExit.posts)circle(p(post.x,post.y),post.r,'#b9c0c3','#eff2f5',2)
  for(const rx of [1.78,2.32,2.95,3.55,4.17,4.71])line(p(rx,.15),p(rx,.88),'#9e6835',5)
  label(p(3.25,1.25),'CAVE EXIT',col,18)

  // CAVE (two stacked octagons + 12 STEP-verified poles per side)
  polygon(oct(f.cave.r),'#2f343a',col,3)
  polygon(oct(f.cave.upperR),'#3f464e','#cdd4dc',2)
  const poles=frame.poles?.[s]
  crystalPoles(s).forEach((pole,idx)=>{
   const wp=p(pole.x,pole.y),hcol=(colorHex[pole.color]??colorHex.orange).fill
   circle(wp,.11,hcol,'#14181d',2)
   const cnt=poles?.[idx]?.count??0
   if(cnt>0)label({x:wp.x,y:wp.y+.05},String(cnt),'#ffffff',15)
  })
 }

 if(paths&&!frame.phase){
  for(const s of [0,1])crystalAuto(robots,s).forEach((plan,slot)=>{
   const color=s?'#9cd2ff':'#ffb9a6';let from=crystalStart(s*3+slot),step=0
   for(const command of plan){
    const spot=command.action==='wing'?f.wingCrystals[command.slot]:command.action==='midline'?{x:f.midline,y:f.midCrystals[command.slot].y}:command.x!==undefined?command:null
    if(!spot)continue
    const to=command.action==='midline'?spot:toWorld(spot,s)
    line(from,to,color,2,[9,7]);label({x:to.x,y:to.y-.22},String(++step),color,22);from=to
   }
  })
 }

 for(const [x,y,col] of frame.pieces||[])drawCrystal(c,x*100,y*100,col,13)
 // Draw Gemstones on peg/floor/jewelry (carried Gemstone drawn on robot in field.js)
 for(const s of [0,1]){
  const st=frame.gemstoneState?.[s],gp=frame.gemstonePos?.[s]
  if(gp&&(st==='peg'||st==='floor'||st==='jewelry'))drawGemstone(c,gp.x*100,gp.y*100,s,15)
 }
}

export function drawCrystalFlight(c,frame){
 for(const [x,y,col] of frame.flight||[]){
  c.save();c.shadowColor='#000a';c.shadowBlur=8;c.shadowOffsetY=8;drawCrystal(c,x*100,y*100,col,16);c.restore()
 }
}
