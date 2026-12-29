import {reefWasmRoute} from './navigation-wasm.js'
// REEFSCAPE geometry in one alliance's own frame: x grows away from its ALLIANCE WALL and
// y grows toward its drivers' right. Blue is the 180 degree rotation. SI units, nominal
// dimensions from the 2025 manual sections 5.1-5.6 and 6.3.4, cross-checked against the
// AprilTag based field constants listed in REEFSCAPE.md.
export const reefField={width:17.55,height:8.05,reefX:4.49,reefY:4.025,reefApothem:.83,zoneApothem:1.1875,start:7.56}
const f=reefField
export const barge={x:f.width/2,halfDepth:.585,length:3.72,cages:[1.05,2.14,3.24]}
export const localToWorld=(p,s)=>s?{x:f.width-p.x,y:f.height-p.y}:{...p}
export const reefStart=i=>localToWorld({x:f.start,y:[1.45,4.025,6.6][i%3]},+(i>=3))
export const coralMarks=[f.reefY-1.829,f.reefY,f.reefY+1.829].map(y=>({x:1.22,y}))
// Face 0 points at the BARGE. Even faces carry low ALGAE, which blocks L2 and L3.
// Odd faces, including the one facing the drivers, carry high ALGAE, which blocks only L3.
export const blockedByAlgae=(level,face)=>level===3||level===2&&face%2===0
export const branchName=branch=>['HG','FE','DC','BA','LK','JI'][Math.floor(branch/2)][branch%2]
// Two robots fit side by side along a 1.93 m CORAL STATION opening.
export const stationLanes=[0,.55,-.55]
export function stationPoint(station,lane=0){
 const y=1.2-stationLanes[lane]*.5877
 return {x:1.2+stationLanes[lane]*.809,y:station?f.height-y:y}
}
// Where a human player's CORAL comes to rest for ground intakes: two spots per station.
export function feedPoint(station,spot){
 const along=spot?.5:-.5,y=2+along*-.5877
 return {x:2.15+along*.809,y:station?f.height-y:y}
}
export function reefTarget(command,robot,slot=0){
 const c=command
 if(c.action==='move')return {x:c.x,y:c.y}
 if(c.action==='station')return stationPoint(c.station,c.lane)
 if(c.action==='floor'){const [a,b]=[feedPoint(c.station,0),feedPoint(c.station,1)];return {x:(a.x+b.x)/2,y:(a.y+b.y)/2}}
 if(c.action==='pickup')return {...coralMarks[c.slot??0]}
 if(c.action==='net')return {x:f.width/2+(c.far?1.15:-1.15),y:c.y??2.1}
 if(c.action==='processor')return {x:5.98,y:f.height-robot.size/2-.1}
 if(c.action==='climb')return {x:f.width/2-.15,y:f.height/2-barge.cages[slot%3]}
 if(c.action==='wait')return reefStart(slot%3)
 const face=c.face??Math.floor((c.branch??0)/2),a=face*Math.PI/3,tangent=c.action==='algae'?0:((c.branch??0)%2?1:-1)*.165
 const radius=f.reefApothem+robot.size/2+.24
 return {x:f.reefX+Math.cos(a)*radius-Math.sin(a)*tangent,y:f.reefY+Math.sin(a)*radius+Math.cos(a)*tangent}
}
// True when a bumper square of this size, treated as a circle, overlaps the REEF ZONE hexagon.
export function inReefZone(p,size){
 const dx=p.x-f.reefX,dy=p.y-f.reefY,reach=f.zoneApothem+size/2
 return Math.abs(dx)<reach&&Math.abs(dx*.5+dy*.8660254)<reach&&Math.abs(dx*.5-dy*.8660254)<reach
}
export const inBargeZone=(p,size)=>Math.abs(p.x-barge.x)<=barge.halfDepth+size/2&&p.y<=barge.length+size/2
const clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),distance=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
// Conservative circular clearance for the hexagon, plus the BARGE center upright.
// Navigation is planned around these fixed solids; AUTO routes are compiled before play.
const solids=[{x:4.49,y:4.025,r:.959},{x:17.55-4.49,y:4.025,r:.959},{x:8.775,y:4.025,r:.29}]
export const reefSolids=()=>solids
export function clearPath(a,b,size){
 const edge=size/2+.05,clear=size/2+.06
 if(b.x<edge||b.x>17.55-edge||b.y<edge||b.y>8.05-edge||Math.min(b.x,17.55-b.x)+Math.min(b.y,8.05-b.y)<1.6+size*.71)return false
 const dx=b.x-a.x,dy=b.y-a.y,l=dx*dx+dy*dy
 for(const o of solids){
  const u=l?clamp(((o.x-a.x)*dx+(o.y-a.y)*dy)/l,0,1):0,ox=a.x+u*dx-o.x,oy=a.y+u*dy-o.y
  if(Math.sqrt(ox*ox+oy*oy)<Math.min(o.r+clear-.025,Math.sqrt((a.x-o.x)**2+(a.y-o.y)**2)-.001))return false
 }
 return true
}
export function reefRoute(start,end,size){
 if(clearPath(start,end,size))return [end]
 const route=reefWasmRoute(start,end,size)
 if(route)return route
 const clear=size/2+.06
 const valid=p=>p.x>=size/2+.05&&p.x<=17.55-size/2-.05&&p.y>=size/2+.05&&p.y<=8.05-size/2-.05&&Math.min(p.x,17.55-p.x)+Math.min(p.y,8.05-p.y)>=1.6+size*.71
 const visible=(a,b)=>{if(!valid(b))return false;const dx=b.x-a.x,dy=b.y-a.y,l=dx*dx+dy*dy;return solids.every(o=>{const u=l?clamp(((o.x-a.x)*dx+(o.y-a.y)*dy)/l,0,1):0;return Math.hypot(a.x+u*dx-o.x,a.y+u*dy-o.y)>=Math.min(o.r+clear-.025,Math.hypot(a.x-o.x,a.y-o.y)-.001)})}
 if(visible(start,end))return [end]
 const nodes=[start,end];for(const o of solids)for(let k=0;k<16;k++){const a=k*Math.PI/8,p={x:o.x+Math.cos(a)*(o.r+clear+.12),y:o.y+Math.sin(a)*(o.r+clear+.12)};if(valid(p))nodes.push(p)}
 const costs=nodes.map(()=>Infinity),prev=[],visited=new Set();costs[0]=0
 for(let step=0;step<nodes.length;step++){let u=-1;for(let k=0;k<nodes.length;k++)if(!visited.has(k)&&(u<0||costs[k]<costs[u]))u=k;if(u<0||!Number.isFinite(costs[u]))break;if(u===1){const path=[];for(let j=1;j!==0;j=prev[j])path.unshift(nodes[j]);return path}visited.add(u);for(let v=1;v<nodes.length;v++)if(!visited.has(v)&&visible(nodes[u],nodes[v])){const d=costs[u]+distance(nodes[u],nodes[v]);if(d<costs[v]){costs[v]=d;prev[v]=u}}}
 return []
}
// Nearest point a robot of this size can actually reach, for pieces lying against a wall.
export function approach(p,size){
 const rad=size/2+.06,q={x:clamp(p.x,rad,f.width-rad),y:clamp(p.y,rad,f.height-rad)}
 const gap=1.62+size*.71-Math.min(q.x,f.width-q.x)-Math.min(q.y,f.height-q.y)
 if(gap>0){q.x+=(q.x<f.width/2?1:-1)*gap/2;q.y+=(q.y<f.height/2?1:-1)*gap/2}
 for(const o of solids){
  const dx=q.x-o.x,dy=q.y-o.y,d=Math.hypot(dx,dy)||1,min=o.r+size/2+.07
  if(d<min){q.x=o.x+dx/d*min;q.y=o.y+dy/d*min}
 }
 return q
}
// Opponent CAGES are off limits (G418), so routes across midfield pass between the
// alliance's own CAGES instead.
const lanes=[f.reefY-1.6,f.reefY-2.69]
export function fieldRoute(start,end,size,side){
 const from=start.x-barge.x,to=end.x-barge.x
 if(from*to>=0||Math.min(Math.abs(from),Math.abs(to))<.5)return reefRoute(start,end,size)
 let best=null,cost=Infinity
 for(const y of lanes){
  const gate=localToWorld({x:barge.x,y},side),d=distance(start,gate)+distance(gate,end)
  if(d<cost){cost=d;best=gate}
 }
 const first=reefRoute(start,best,size),second=reefRoute(best,end,size)
 return first.length&&second.length?[...first,...second]:reefRoute(start,end,size)
}
