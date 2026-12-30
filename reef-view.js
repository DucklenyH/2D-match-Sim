import {reefField as f,localToWorld,compileReefAuto,reefStart} from './reefscape.js'
import {barge,coralMarks,branchName} from './reef-field.js'
const routeCache=new WeakMap()
function routes(r,i){const key=JSON.stringify([r.autoRoutes?.[i%3]??r.autoPath,r.size,i]),old=routeCache.get(r);if(old?.key===key)return old.value;const value=compileReefAuto(r,i);routeCache.set(r,{key,value});return value}
export function drawReef(c,frame,robots,paths){
 const w=f.width*100,h=f.height*100
 const line=(a,b,color,width=2,dash=[])=>{c.beginPath();c.moveTo(a.x*100,a.y*100);c.lineTo(b.x*100,b.y*100);c.strokeStyle=color;c.lineWidth=width;c.setLineDash(dash);c.stroke();c.setLineDash([])}
 const circle=(x,y,r,fill,stroke)=>{c.beginPath();c.arc(x*100,y*100,r*100,0,Math.PI*2);c.fillStyle=fill;c.fill();if(stroke){c.strokeStyle=stroke;c.lineWidth=2;c.stroke()}}
 const polygon=(points,fill,stroke,width=2)=>{c.beginPath();points.forEach((p,i)=>i?c.lineTo(p.x*100,p.y*100):c.moveTo(p.x*100,p.y*100));c.closePath();c.fillStyle=fill;c.fill();c.strokeStyle=stroke;c.lineWidth=width;c.stroke()}
 const hex=(s,r,fill,stroke)=>polygon(Array.from({length:6},(_,k)=>localToWorld({x:4.49+Math.cos(Math.PI/6+k*Math.PI/3)*r,y:4.025+Math.sin(Math.PI/6+k*Math.PI/3)*r},s)),fill,stroke)
 const label=(p,text,color='#eef1ed',size=16)=>{c.fillStyle=color;c.font='600 '+size+'px Segoe UI';c.textAlign='center';c.fillText(text,p.x*100,p.y*100)}
 c.fillStyle='#272d32';c.fillRect(0,0,w,h)
 polygon([{x:1.6,y:0},{x:f.width-1.6,y:0},{x:f.width,y:1.6},{x:f.width,y:f.height-1.6},{x:f.width-1.6,y:f.height},{x:1.6,y:f.height},{x:0,y:f.height-1.6},{x:0,y:1.6}],'#4d5355','#e0e2dc',4)
 for(let y=.3;y<f.height;y+=.25)line({x:1.6,y},{x:f.width-1.6,y},'#ffffff05',1)
 line({x:8.775,y:.1},{x:8.775,y:7.95},'#e0e2dc',2)
 for(let s=0;s<2;s++){
  const col=s?'#559deb':'#f16d76',p=x=>localToWorld(x,s)
  polygon([p({x:8.19,y:0}),p({x:9.36,y:0}),p({x:9.36,y:barge.length}),p({x:8.19,y:barge.length})],col+'25',col,3)
  hex(s,1.371,col+'22',col);hex(s,.959,'#9ca6aa','#f0eeee',4);hex(s,.73,'#36414a','#c5cfd3',2)
  for(let face=0;face<6;face++){
   const a=face*Math.PI/3
   for(let branch=face*2;branch<face*2+2;branch++){
    const t=branch%2?.165:-.165
    for(let level=1;level<=4;level++){
     const radius=.77+(level-1)*.105,point=p({x:4.49+Math.cos(a)*radius-Math.sin(a)*t,y:4.025+Math.sin(a)*radius+Math.cos(a)*t}),count=frame.nodes?.[s]?.[level-1]?.[branch]||0
     circle(point.x,point.y,.047,count?'#fff5d6':'#626c76',count?'#fff':'#b8c0c2')
    }
   }
   if(frame.reefAlgae?.[s]?.[face]){const point=p({x:4.49+Math.cos(a)*.72,y:4.025+Math.sin(a)*.72});circle(point.x,point.y,.206,'#50d6ab','#b3ffe6')}
   const point=p({x:4.49+Math.cos(a)*1.23,y:4.025+Math.sin(a)*1.23});label(point,branchName(face*2)+' / '+branchName(face*2+1),col,12)
  }
  label(p({x:4.49,y:4.04}),'REEF',col,18)
  line(p({x:7.56,y:.08}),p({x:7.56,y:7.97}),'#1b2025',5)
  label(p({x:7.1,y:.34}),'START',col,12)
  for(const lower of [false,true]){
   const a=p({x:0,y:lower?6.45:1.6}),b=p({x:1.6,y:lower?8.05:0});line(a,b,col,18);line(a,b,'#e3e8e9',4)
   label(p({x:1.7,y:lower?7.47:.58}),'CORAL STATION',col,14)
  }
  for(const mark of coralMarks){const pt=p(mark);line({x:pt.x-.07,y:pt.y},{x:pt.x+.07,y:pt.y},'#d0d5d6',2);line({x:pt.x,y:pt.y-.07},{x:pt.x,y:pt.y+.07},'#d0d5d6',2)}
  line(p({x:5.625,y:8.02}),p({x:6.335,y:8.02}),col,22);label(p({x:5.98,y:7.65}),'PROCESSOR',col,14)
  // NET is overhead. The transparent mesh does not obstruct floor travel.
  polygon([p({x:8.17,y:.09}),p({x:9.39,y:.09}),p({x:9.39,y:3.75}),p({x:8.17,y:3.75})],col+'0c',col+'88')
  for(let y=.2;y<3.7;y+=.2)line(p({x:8.17,y}),p({x:9.39,y}),col+'22',1)
  for(let k=0;k<3;k++){const pt=p({x:8.775,y:4.025-barge.cages[k]});c.fillStyle='#202b30';c.fillRect(pt.x*100-10,pt.y*100-10,20,20);c.strokeStyle=col;c.lineWidth=3;c.strokeRect(pt.x*100-10,pt.y*100-10,20,20);label({x:pt.x+.35,y:pt.y+.05},'C'+(k+1),col,12)}
 }
 circle(8.775,4.025,.29,'#89969b','#e4e9e7')
 if(paths)robots.forEach((r,i)=>{let prev=reefStart(i);const col=i<3?'#ffd7a0':'#9de0ff';routes(r,i).forEach((command,k)=>{for(const p of command.route){line(prev,p,col,2,[8,6]);prev=p}if(command.action!=='wait'){circle(command.target.x,command.target.y,.09,col);label({x:command.target.x,y:command.target.y-.14},String(k+1),col,13)}})})
 for(const [x,y,type] of frame.pieces||[]){if(type==='Algae')circle(x,y,.206,'#50d6ab','#b3ffe6');else{c.save();c.translate(x*100,y*100);c.rotate(.35);c.fillStyle='#f4f0dc';c.fillRect(-15,-5,30,10);c.strokeStyle='#bbb9ab';c.strokeRect(-15,-5,30,10);c.restore()}}
}
