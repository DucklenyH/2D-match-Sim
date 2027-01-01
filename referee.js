import {W,H,zone,wallX,towerY} from './season.js'
import {rules} from './rebuilt.js'

export function atTower(b){
 return wallX(b.side,b.x)<=1.15+b.r && Math.abs(b.y-(b.side?H-towerY:towerY))<=.626+b.r
}

// One observation every 100 ms. Contacts use a bit mask per robot.
export class Referee {
 constructor(bots,rows,score,event){
  Object.assign(this,{bots,rows,score,event})
  this.pins=new Map()
  this.previous=bots.map(()=>0)
  this.towerCalls=bots.map(()=>0)
  this.across=bots.map(()=>false)
 }
 penalize(i,rule,major=true){
  const b=this.bots[i],pts=major?rules.fouls.major:rules.fouls.minor
  b.fouls++
  this.rows[b.side][major?12:11]++
  this.score[1-b.side]+=pts
  this.event(i,rule+' · '+(major?'Major':'Minor')+' · opponent +'+pts)
 }
 launch(i){
  const b=this.bots[i]
  if(wallX(b.side,b.x)-b.r>zone)this.penalize(i,'G407')
 }
 observe(phase,contacts,shared=[]){
  const bots=this.bots
  for(let i=0;i<6;i++){
   const b=bots[i],touch=contacts[i]|shared[i],newTouch=touch&~this.previous[i]
   // A push can reach the tower without starting a new bumper contact.
   this.towerCalls[i]&=touch
   const crossed=phase===0&&wallX(b.side,b.x)-b.r>W/2+.0254
   if(crossed&&!this.across[i])this.penalize(i,'G403')
   this.across[i]=crossed
   for(let j=b.side?0:3;j<(b.side?3:6);j++){
    const o=bots[j]
    const bit=1<<j
    if(crossed&&(newTouch&contacts[i]&bit))this.penalize(i,'G403 contact')
    if(phase===7&&(touch&bit)&&!(this.towerCalls[i]&bit)&&atTower(o)){
     this.towerCalls[i]|=bit
     this.penalize(i,'G420')
     if(o.docked){o.level=3;this.event(j,'G420 · awarded L3')}
    }
    const key=i*6+j
    let pin=this.pins.get(key)
    // A defender applying pressure and arresting translation is a pin proxy.
    const pressing=(contacts[i]&(1<<j))&&b.mark===j&&o.v<.38&&!o.docked
    if(!pin&&!pressing)continue
    if(!pin){
     pin={x:b.x,y:b.y,u:o.x,v:o.y,count:0,away:0,moved:0,other:0}
     this.pins.set(key,pin)
     this.pins.delete(j*6+i)
    }
    pin.away=Math.hypot(b.x-o.x,b.y-o.y)>=1.83+b.r+o.r?pin.away+1:0
    pin.moved=Math.hypot(b.x-pin.x,b.y-pin.y)>=1.83?pin.moved+1:0
    pin.other=Math.hypot(o.x-pin.u,o.y-pin.v)>=1.83?pin.other+1:0
    if(Math.max(pin.away,pin.moved,pin.other)>30){this.pins.delete(key);continue}
    if(pin.away||pin.moved||pin.other||!pressing)continue
    pin.count++
    if(pin.count===31)this.penalize(i,'G418',false)
    if(pin.count>31&&(pin.count-31)%30===0)this.penalize(i,'G418')
   }
   this.previous[i]=contacts[i]|shared[i]
  }
 }
}
