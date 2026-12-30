import {checkReef,simulateReef} from './reefscape.js'
import {checkCrescendo,simulateCrescendo} from './crescendo.js'
import {simulateSeason} from './match2026.js'
import {checkSeason} from './season.js'
import {checkCharged,simulateCharged} from './chargedup.js'
import {display,units} from './units.js'
import demo from './relay.json' with {type:'json'}
export const defaults = {
  game:demo, seed:42,
  robots:Array.from({length:6},(_,i)=>({
    name:['Atlas','Nova','Titan','Orion','Vega','Apex'][i], role:'Cycle', guard:2.2,
    speed:[3.9,3.3,4.4,3.6,4.2,3.7][i], acceleration:4, size:.8, skill:.93,
    capacity:[3,2,3,3,3,2][i], intake:.45, throughput:2, accuracy:.87,
    alignment:.4, range:1.1, failure:.03, recovery:6, auto:true, dock:true,
    dockTime:5, dockChance:.92, returnAt:12
  }))
}
export type Project=typeof defaults
export const limits:Record<string,number[]> = {
  guard:[1,5],seed:[0,2147483647,1],width:[14,22],height:[8,12],auto:[1,60,1],teleop:[1,300,1],endgame:[1,60,1],
  autoPoints:[0,100,1],points:[0,100,1],dockPoints:[0,100,1],foulPoints:[0,100,1],bonusAt:[1,10000,1],
  limit:[1,12,1],start:[2,3],protectedDepth:[1,3],blockSize:[.4,1.2],
  speed:[.5,6],acceleration:[.5,10],size:[.55,1],skill:[.1,1],capacity:[1,12,1],
  intake:[.1,5],throughput:[.2,10],accuracy:[0,1],alignment:[0,4],range:[.6,3],
  failure:[0,1],recovery:[1,30],dockTime:[1,30],dockChance:[0,1],returnAt:[1,60]
}
export const roles=['Cycle','Rapid','Defense','Adaptive']
export function validate(p:Project){
  if(p?.game?.version===2026)return checkSeason(p)
  if(p?.game?.version===2023)return checkCharged(p)
  if(p?.game?.version===2025)return checkReef(p)
  if(p?.game?.version===2024)return checkCrescendo(p)
  function check(obj:any, template:any){
    if(!obj || Object.keys(obj).length!==Object.keys(template).length) throw Error('Unexpected or missing fields')
    for(const key in template){
      const v=obj[key], [min,max,int]=limits[key]||[]
      if(typeof v!==typeof template[key] || (typeof v==='number' && (!Number.isFinite(v)||v<min||v>max||(int&&!Number.isInteger(v))))
        || (key==='name' && (!v.trim()||v.length>36)) || (key==='role'&&!roles.includes(v)))
        {const unit=key==='height'?'fieldHeight':key
        throw Error('Check '+key+(min!=null?' ('+display(unit,min)+' to '+display(unit,max)+' '+(units[unit]||'')+')':''))}
    }
  }
  check(p,defaults)
  check(p.game,demo)
  const g=p.game
  if(g.version!==1 || !Array.isArray(p.robots)||p.robots.length!==6) throw Error('Expected version 1 and six robots')
  if(!Array.isArray(g.lanes)||g.lanes.length!==3||!Array.isArray(g.columns)||!g.columns.length||g.columns.length>8||!Array.isArray(g.blocks)||g.blocks.length>16) throw Error('Invalid layout')
  const within=(n:number,min:number,max:number)=>Number.isFinite(n)&&n>=min&&n<=max
  g.lanes.forEach((y,i)=>{
    if(!within(y,.09,.91)||i&&y-g.lanes[i-1]<.17)throw Error('Check lane spacing')
  })
  g.columns.forEach((x,i)=>{
    if(!within(x,.24,.47)||i&&x-g.columns[i-1]<.025)throw Error('Check piece spacing')
  })
  for(const b of g.blocks)if(!Array.isArray(b)||b.length!==2||!within(b[0],.08,.92)||!within(b[1],.08,.92)||g.lanes.some(y=>Math.abs(y-b[1])*g.height<g.blockSize/2+.51))throw Error('Keep obstacles clear of driving lanes')
  p.robots.forEach(r=>{check(r,defaults.robots[0]);if(r.capacity>g.limit)throw Error(r.name+' exceeds possession limit')})
}
export function phase(g:Project['game'],t:number){
  return t<g.auto?'Auto':t<g.auto+g.teleop?'Teleop':t<g.auto+g.teleop+g.endgame?'Endgame':'Final'
}
export function simulate(p:Project,record=true){
  if(p?.game?.version===2026)return simulateSeason(p,record)
  if(p?.game?.version===2023)return simulateCharged(p,record)
  if(p?.game?.version===2025)return simulateReef(p,record)
  if(p?.game?.version===2024)return simulateCrescendo(p,record)
  validate(p)
  const {game:g, robots}=p, total=g.auto+g.teleop+g.endgame, dt=.1
  let seed=p.seed
  function random(){
    seed=(Math.imul(seed,1664525)+1013904223)>>>0
    return seed/4294967296
  }
  const score=[0,0], frames:any[]=[],events:any[]=[], pieces:number[][]=[]
  const bots=robots.map((r,i)=>{
    const side=+(i>=3), y=g.lanes[i%3]*g.height, x=side?g.width-g.start:g.start
    for(const f of g.columns)pieces.push([g.width*(side?1-f:f),y])
    return {x,y,side,v:0,target:x,action:'Ready',load:0,points:0,collected:0,scored:0,missed:0,
      auto:0,docked:false,fouls:0,elapsed:0,unloading:false,inside:false,fail:random()<r.failure?Math.floor(random()*total*10):-10000,
      time:{} as Record<string,number>}
  })
  function capture(){
    if(record)frames.push({score:[...score],pieces:pieces.slice(),bots:bots.map(({x,y,v,target,action,load,points,scored,collected})=>({x,y,v,target,action,load,points,scored,collected}))})
  }
  capture()
  for(let tick=0;tick<total*10;tick++){
    const t=tick/10,period=phase(g,t)
    for(let j=0;j<6;j++){
      const i=(j+tick)%6,r=robots[i],b=bots[i],s=b.side,dir=s?-1:1,home=s?g.width:0
      const opponent=bots[(i+3)%6],radius=r.size/2
      function event(msg:string){if(record)events.push({tick:tick+1,i,msg})}
      function act(name:string){
        if(b.action!==name)b.elapsed=0
        b.action=name
        b.elapsed+=dt
        b.time[name]=(b.time[name]||0)+dt
      }
      const dock=period==='Endgame'&&r.dock&&total-t<=r.returnAt
      const defense=period!=='Auto'&&(r.role==='Defense'||r.role==='Adaptive'&&score[s]>score[1-s]+8)
      if(tick>=b.fail&&tick<b.fail+r.recovery*10 ||period==='Auto'&&!r.auto||b.docked){
        b.v=0;b.target=b.x;act(b.docked?'Docked':period==='Auto'&&!r.auto?'Waiting':'Repair')
        continue
      }
      if(!b.load)b.unloading=false
      if(b.load>=(r.role==='Rapid'?1:r.capacity))b.unloading=true
      let piece=-1,nearest=Infinity
      for(let k=0;k<pieces.length;k++){
        const [x,y]=pieces[k],d=Math.abs(x-b.x)
        if(y===b.y&&(x-g.width/2)*dir<0&&d<nearest){nearest=d;piece=k}
      }
      const defend=defense&&!dock&&!b.load
      const target=dock?.85:defend?g.width-r.guard:b.unloading?r.range:
        piece<0?g.width/2-.55:(pieces[piece][0]-home)*dir
      b.target=home+dir*target
      const delta=b.target-b.x, accel=r.acceleration*dt
      const desired=Math.sign(delta)*Math.min(r.speed*r.skill,Math.sqrt(2*r.acceleration*Math.abs(delta)))
      b.v+=Math.max(-accel,Math.min(accel,desired-b.v))
      let next=b.x+b.v*dt
      if(Math.abs(delta)<=Math.abs(b.v*dt)&&delta*b.v>=0){next=b.target;b.v=0}
      const bound=opponent.x-dir*(r.size+robots[(i+3)%6].size)/2
      if((next-bound)*dir>0){next=bound;b.v=0}
      b.x=Math.min(g.width-radius,Math.max(radius,next))
      const inside=(b.x-home)*dir>g.width-g.protectedDepth
      if(inside&&!b.inside){score[1-s]+=g.foulPoints;b.fouls++;event('Zone foul')}
      b.inside=inside
      if(defend){act('Defending');continue}
      if(Math.abs(b.x-b.target)>.001){act(b.v===0?'Blocked':dock?'Returning':b.unloading?'Delivering':'Collecting');continue}
      if(dock){
        act('Docking')
        if(b.elapsed+1e-8>=r.dockTime){
          b.elapsed=0
          if(random()<r.dockChance){b.docked=true;b.points+=g.dockPoints;score[s]+=g.dockPoints;event('Docked +'+g.dockPoints)}
          else event('Dock failed')
        }
      }else if(b.unloading){
        act('Scoring')
        if(b.elapsed+1e-8>=r.alignment+1/r.throughput){
          b.load--;b.elapsed-=1/r.throughput
          if(random()<r.accuracy){
            const points=period==='Auto'?g.autoPoints:g.points
            b.scored++;b.points+=points;score[s]+=points
            if(period==='Auto')b.auto+=points
            event('Scored +'+points)
          }else{b.missed++;event('Missed')}
        }
      }else{
        act('Intaking')
        if(b.elapsed+1e-8>=r.intake){
          b.load++;b.collected++;b.elapsed=0
          if(piece>=0)pieces.splice(piece,1)
          event('Collected')
        }
      }
    }
    capture()
  }
  return {score,frames,events,bots,bonus:score.map(n=>n>=g.bonusAt)}
}
