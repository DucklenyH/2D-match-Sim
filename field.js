import {drawReef} from './reef-view.js'
import {drawCrescendo,drawCrescendoFlight,drawNote} from './crescendo-view.js'
import {arena,airborne,overhead} from './arena.js'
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
 if(g.version===2026)arena(c,frame,robots,paths)
 else if(g.version===2025)drawReef(c,frame,robots,paths)
 else if(g.version===2024)drawCrescendo(c,frame,robots,paths)
 else if(g.version===2023){
  const top=252,cy=527,gd=143
  rect(0,0,w,h,'#42464a')
  for(let y=0;y<h;y+=12)line(0,y,w,y,'#ffffff04',1)
  line(w/2,0,w/2,h,'#ececec',3)
  for(const side of [0,1]){
   const col=side?'#3288ee':'#e1474c',other=side?'#e1474c':'#3288ee'
   c.save();if(side){c.translate(w,0);c.scale(-1,1)}
   // Figure 5-6: Community and opposite-alliance loading zone share an end.
   c.beginPath();c.moveTo(gd,top);c.lineTo(336,top);c.lineTo(336,405);c.lineTo(491,405);c.lineTo(491,h);c.lineTo(gd,h);c.closePath();c.fillStyle=col+'20';c.fill();c.strokeStyle=col;c.lineWidth=5;c.stroke()
   c.beginPath();c.moveTo(0,0);c.lineTo(671,0);c.lineTo(671,126);c.lineTo(336,126);c.lineTo(336,top);c.lineTo(0,top);c.closePath();c.fillStyle=other+'20';c.fill();c.strokeStyle=other;c.lineWidth=5;c.stroke()
   // Physical barrier divides the substation opening from the GRID.
   rect(0,top-7,336,14,'#d3d6d7','#7d868d',2)
   rect(0,top,gd,h-top,'#24282c','#bac0c4',3)
   for(let row=0;row<3;row++)for(let n=0;n<9;n++){
    const x=12+(2-row)*43,y=top+n*(h-top)/9+5,count=frame.nodes?.[side]?.[row]?.[n]||0
    rect(x,y,38,51,row===0?'#9ca3a8':col+'66','#b9bfc3',1,2)
    if(row===0){rect(x+5,y+7,28,36,count?'#ead166':'#454b50',null,0,2)}
    else if([0,4,8].includes(n)){rect(x+7,y+12,24,27,count?'#b587dd':'#55565e','#c9cbd4',2,3)}
    else{dot(x+19,y+25, count?12:5,count?'#f4d64e':'#dfe5e8','#fff',1)}
   }
   // Station center: 251 cm beyond GRID front, centered in Community.
   const sx=394
   rect(sx-96.5,cy-123.5,193,247,'#a6adb1','#e9edef',3)
   rect(sx-61,cy-122,122,244,'#c9ced1','#f7f9fa',3)
   for(const dx of [-96,61]){rect(sx+dx,cy-122,35,244,'#e1e5e7','#868f96',1);for(let yy=-110;yy<120;yy+=30)line(sx+dx,cy+yy,sx+dx+35,cy+yy,'#b3bcc2',1)}
   for(const yy of [-95,0,95]){line(sx-56,cy+yy,sx+56,cy+yy,'#89969d',3)}
   rect(sx-19,cy-83,38,166,'#e9cb30','#fff2a1',2)
   // Cable protector from station to scoring-table guardrail.
   rect(sx-8,cy+124,16,h-cy-124,'#22282d','#92999e',1)
   // Opponent DOUBLE station is inline with this alliance wall.
   rect(0,7,20,top-20,'#c7d0d5','#fff',2)
   for(const yy of [65,175])rect(4,yy-25,43,50,other,'#edf1f4',3,3)
   // Opponent SINGLE station is inline with the upper guardrail.
   rect(0,0,268,17,'#b8c3cb','#e6ebef',2)
   rect(105,0,58,34,other,'#f3f5f6',3,3)
   c.restore()
   c.textAlign='center';c.font='bold 17px Segoe UI';c.fillStyle='#f1f4f6'
   c.fillText(side?'BLUE COMMUNITY':'RED COMMUNITY',side?w-300:300,740)
   c.fillText(side?'RED LOADING ZONE':'BLUE LOADING ZONE',side?w-410:410,75)
   c.font='bold 12px Segoe UI';c.fillText('SINGLE',side?w-220:220,39)
   c.save();c.translate(side?w-62:62,126);c.rotate(-Math.PI/2);c.fillText('DOUBLE SUBSTATION',0,0);c.restore()
  }
  if(paths)robots.forEach((robot,i)=>{
   let x=(i<3?2.25:g.width-2.25)*100,y=[3.1,5.1,7.1][i%3]*100
   for(const command of robot.autoPath||[]){
    const target=command.action==='move'?[i<3?command.x*100:(g.width-command.x)*100,command.y*100]:command.action==='pickup'?[i<3?712:w-712,(3.44+(command.slot||0)*1.22)*100]:command.action==='score'?[i<3?195:w-195,(2.52+((command.node??4)+.5)*5.49/9)*100]:[i<3?394:w-394,527]
    line(x,y,target[0],target[1],i<3?'#ff999b':'#8bc9ff',3,[10,8]);dot(target[0],target[1],5,i<3?'#ffb1b3':'#addaff');[x,y]=target
   }
  })
  for(const [x,y,type] of frame.pieces){
   if(type==='Cube')rect(x*100-12,y*100-12,24,24,'#a46cd0','#ddbcfa',2,4)
   else{dot(x*100,y*100,12,'#e8c83e','#fff19c',2);dot(x*100,y*100,5,'#ffed8b')}
  }
 }else {
 rect(0,0,w,h,'#202b3a')
 for(let x=0;x<w;x+=50)line(x,0,x,h,'#354152',1)
 for(let y=0;y<h;y+=50)line(0,y,w,y,'#354152',1)
 for(let x=100;x<w;x+=100)for(let y=100;y<h;y+=100)dot(x,y,2,'#556174')
 line(w/2,0,w/2,h,'#a3afbf',3,[16,12])
 dot(w/2,h/2,108,'#ffffff05','#96a6ba77',3)
 for(const side of [0,1]){
  c.save()
  if(side){c.translate(w,0);c.scale(-1,1)}
  const col=side?'#4893ff':'#ff5265',depth=g.protectedDepth*100
  rect(0,0,depth,h,col+'30')
  line(depth,0,depth,h,col,4)
  line(g.start*100,0,g.start*100,h,col+'aa',3,[12,10])
  for(let y=0;y<h;y+=24)line(2,y,24,y+20,col+'99',7)
  for(const fy of g.lanes){
    const y=fy*h
    rect(2,y-84,45,168,'#101a28',col,5,6)
    rect(11,y-71,22,142,col,null,0,3)
    for(let j=-60;j<=60;j+=15)line(12,y+j,32,y+j,col==='#4893ff'?'#285ca6':'#982f49',5)
    rect(g.start*100-45,y-45,90,90,null,col+'99',3,8)
    line(55,y-64,103,y-64,col,3);line(55,y+64,103,y+64,col,3)
  }
  line(0,4,w*.29,4,col,9);line(0,h-4,w*.29,h-4,col,9)
  c.restore()
 }
 for(const [x,y] of g.blocks){
  c.save();c.translate(x*w,y*h)
  const a=g.blockSize*50
  rect(-a,-a+7,2*a,2*a,'#111b27',null,0,9)
  rect(-a,-a,2*a,2*a,'#475567','#8a98a9',4,9)
  rect(-a+12,-a+12,2*a-24,2*a-24,'#293543','#647287',3,4)
  for(const k of [-1,1]){
   line(-a+14,k*(a-14),a-14,-k*(a-14),'#637082',6)
   for(const j of [-1,1])dot(k*(a-7),j*(a-7),3,'#19232e')
  }
  c.restore()
 }
 for(const fy of g.lanes){
  const y=fy*h
  rect(w/2-15,y-53,30,106,'#111c29','#a2acbb',3,6)
  for(let i=-1;i<=1;i++)dot(w/2,y+i*31,10,'#ffbc42','#ffdd82')
 }
 if(paths)frame.bots.forEach((b,i)=>{
  const target=b.action==='Ready'?(i<3?g.columns[0]:1-g.columns[0])*w:b.target*100
  line(b.x*100,b.y*100,target,b.y*100,i<3?'#ff8391':'#79baff',5,[13,10])
 })
 for(const [x,y] of frame.pieces){
   dot(x*100,y*100+4,16,'#101722')
   dot(x*100,y*100,15,'#ffb62e','#ffe099',3);dot(x*100-4,y*100-5,5,'#ffdc7d')
 }
 }
 frame.bots.forEach((b,i)=>{
  c.save();c.translate(b.x*100,b.y*100);c.scale(robots[i].size,robots[i].size)
  if(frame.playerSlot===i){
   dot(0,0,79,null,'#17202a',10)
   dot(0,0,79,null,'#fff19b',5)
  }
  const col=i<3?'#ed374b':'#2878ed',light=i<3?'#ff929d':'#8ac3ff'
  if(g.version>=2023&&g.version<=2025)c.rotate(b.angle||0)
  if(g.version===2026){
   if(b.z){const scale=1+b.z*.55;c.scale(scale,scale);rect(-45,-46+b.z*65,102,108,'#07122690',null,0,10)}
   c.rotate(b.angle)
   if(b.mark>=0)dot(0,0,70,'#ffac2414','#ffb448',4)
  }
  rect(-52,-49,104,106,'#0c1421',null,0,13)
  rect(-50,-50,100,100,col,light,3,11)
  for(const j of [-1,1])for(const k of [-1,1])rect(j*30-13,k*43-7,26,14,'#131f2b','#8290a1',2,3)
  rect(-39,-34,78,68,'#141d2ba0',null,0,6)
  if(g.version>=2023&&g.version<=2025){
   rect(-43,-43,13,86,'#152328','#80918a',2,4);rect(30,-43,13,86,'#152328','#80918a',2,4)
   for(const y of [-30,-10,10,30]){dot(-36,y,4,'#b1c0b6');dot(36,y,4,'#b1c0b6')}
   rect(-29,-26,58,52,'#c3ccc0','#e4ead9',2,7)
   rect(-20,-18,40,36,'#26393d','#81968b',2,5)
   rect(-17,-43,34,8,'#d9ded1','#f6f3df',2,3)
   line(0,-38,0,-22,'#f7f3d9',3)
   c.rotate(-(b.angle||0))
  }
  if(g.version===2026){
   rect(45,-34,11,68,'#101820',light,2,4)
   for(let y=-28;y<34;y+=10)rect(46,y,9,4,'#abb7c3')
   c.rotate(-b.angle)
   dot(0,0,39,'#0f1621cc')
   if(Number.isFinite(b.turretAngle)){
    c.save();c.rotate(b.turretAngle)
    rect(28,-5,31,10,'#ffe978','#26313d',2,4)
    c.restore()
   }
  }
  c.textAlign='center';c.fillStyle='white';c.font=g.version===2026?'bold 34px Arial':'bold 43px Arial'
  c.fillText((i<3?'R':'B')+(i%3+1),0,g.version===2026?3:15)
  if(g.version===2026){c.font='bold 23px Arial';c.fillStyle='#ffe978';c.fillText(b.level?'L'+b.level:b.autoUp?'L1':b.load,0,28)}
  else if(g.version===2025&&b.load){if(b.loadType==='Algae')dot(0,28,16,'#50d6ab','#b3ffe6');else rect(-15,23,30,10,'#f4f0dc','#bbb9ab')}
  else if(g.version===2024){if(b.load)drawNote(c,0,31,11)}
  else if(g.version===2023&&b.load){if(b.loadType==='Cube')rect(-12,21,24,18,'#9450c9','#e8caff',2,5);else{c.beginPath();c.moveTo(0,18);c.lineTo(-13,39);c.lineTo(13,39);c.closePath();c.fillStyle='#e0c72d';c.fill();c.strokeStyle='#fff29b';c.stroke()}}
  else for(let j=0;j<Math.min(6,b.load);j++)dot((j-(Math.min(6,b.load)-1)/2)*12,28,5,'#ffc446')
  c.restore()
 })
 if(g.version===2026){overhead(c);airborne(c,frame)}
 if(g.version===2024)drawCrescendoFlight(c,frame)
 rect(2,2,w-4,h-4,null,'#afbbc990',4,8)
}
