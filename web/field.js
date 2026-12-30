import {drawCrystal,drawGemstone,drawCrystalCaverns,drawCrystalFlight} from './crystal-caverns-view.js'
export function draw(canvas,g,frame,robots,paths){
 const w=g.width*100,h=g.height*100
 if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h}
 const c=canvas.getContext('2d')
 function rect(x,y,a,b,fill,stroke,line=2,r=0){
  c.beginPath();c.roundRect(x,y,a,b,r)
  if(fill){c.fillStyle=fill;c.fill()}
  if(stroke){c.strokeStyle=stroke;c.lineWidth=line;c.stroke()}
 }
 function line(x,y,u,v,col,n=2,d=[]){
  c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.setLineDash(d);c.strokeStyle=col;c.lineWidth=n;c.stroke();c.setLineDash([])
 }
 function dot(x,y,r,col,stroke,n=2){
  c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.fillStyle=col;c.fill()
  if(stroke){c.lineWidth=n;c.strokeStyle=stroke;c.stroke()}
 }
 drawCrystalCaverns(c,frame,robots,paths)
 frame.bots.forEach((b,i)=>{
  c.save();c.translate(b.x*100,b.y*100);c.scale(robots[i].size,robots[i].size)
  if(frame.playerSlot===i){
   dot(0,0,79,null,'#17202a',10)
   dot(0,0,79,null,'#fff19b',5)
  }
  const col=i<3?'#ed374b':'#2878ed',light=i<3?'#ff929d':'#8ac3ff'
  c.rotate(b.angle||0)
  rect(-52,-49,104,106,'#0c1421',null,0,13)
  rect(-50,-50,100,100,col,light,3,11)
  for(const j of [-1,1])for(const k of [-1,1])rect(j*30-13,k*43-7,26,14,'#131f2b','#8290a1',2,3)
  rect(-39,-34,78,68,'#141d2ba0',null,0,6)
   rect(-43,-43,13,86,'#152328','#80918a',2,4);rect(30,-43,13,86,'#152328','#80918a',2,4)
   for(const y of [-30,-10,10,30]){dot(-36,y,4,'#b1c0b6');dot(36,y,4,'#b1c0b6')}
   rect(-29,-26,58,52,'#c3ccc0','#e4ead9',2,7)
   rect(-20,-18,40,36,'#26393d','#81968b',2,5)
   rect(-17,-43,34,8,'#d9ded1','#f6f3df',2,3)
   line(0,-38,0,-22,'#f7f3d9',3)
   c.rotate(-(b.angle||0))

  c.textAlign='center';c.fillStyle='white';c.font='bold 43px Arial'
  c.fillText((i<3?'R':'B')+(i%3+1),0,15)
  if(b.load)drawCrystal(c,0,31,b.loadColor,11)
  if(b.hasGemstone)drawGemstone(c,0,-31,i>=3?1:0,11)
  c.restore()
 })
 drawCrystalFlight(c,frame)
 rect(2,2,w-4,h-4,null,'#afbbc990',4,8)
}
