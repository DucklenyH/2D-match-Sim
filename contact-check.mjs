// Measure how often robots touch and how much time they waste, for any game with a training adapter.
// node contact-check.mjs <version> [--repo dir] [--run checkpoint.json] [--matches 40] [--seed 1000] [--json]
// A stall count cannot see robots that keep bumping, so this reads positions from recorded matches.
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'

export const touchMargin=.03,nearMargin=.25
export const defending=action=>/defen|guard|mark|screen|chok|block/i.test(action??'')

// Pure measurement of one recorded match. Frames are 0.1 s apart.
export function measureContacts(frames,robots,start=180,end=frames.length){
 const out={robotTicks:0,partner:0,opponent:0,openOpponent:0,partnerHits:0,opponentHits:0,nearMisses:0,slowed:0,
  places:{},actions:{}}
 const last=new Map(),close=new Map()
 const count=(table,key)=>{table[key]=(table[key]??0)+1}
 for(let t=start;t<end;t++){
  const {bots}=frames[t],partner=new Set(),opponent=new Set(),open=new Set()
  for(let i=0;i<6;i++)for(let j=i+1;j<6;j++){
   const a=bots[i],b=bots[j],key=i*6+j,same=(i<3)===(j<3)
   if(a.docked&&b.docked)continue
   const gap=Math.hypot(a.x-b.x,a.y-b.y)-(robots[i].size+robots[j].size)/2
   if(gap<touchMargin){
    const set=same?partner:opponent
    set.add(i);set.add(j)
    const free=!same&&!defending(a.action)&&!defending(b.action)
    if(free){open.add(i);open.add(j)}
    // One bump lasts until the pair has been apart for half a second.
    if(t-(last.get(key)??-99)>5)out[same?'partnerHits':'opponentHits']++
    last.set(key,t);close.delete(key)
    if(same||free){
     count(out.places,(same?'partner':'opponent')+' x'+Math.floor((a.x+b.x)/4)*2+' y'+Math.floor((a.y+b.y)/4)*2)
     count(out.actions,(same?'partner: ':'opponent: ')+[a.action,b.action].sort().join(' + '))
    }
   }else if(gap<nearMargin)close.set(key,t)
   else if(close.has(key)){
    if(close.get(key)-(last.get(key)??-99)>5)out.nearMisses++
    close.delete(key)
   }
  }
  out.robotTicks+=6;out.partner+=partner.size;out.opponent+=opponent.size;out.openOpponent+=open.size
  // Robots in contact that also barely moved lost that time.
  if(t)for(const i of new Set([...partner,...open])){
   const now=bots[i],was=frames[t-1].bots[i]
   if(Math.hypot(now.x-was.x,now.y-was.y)<.1)out.slowed++
  }
 }
 return out
}

// A result is anything that moves the match on: a pickup, pass, score, or a finished climb.
const results=['load','coral','algae','collected','scored','passed','transferred','received','stolen','hasGemstone','docked']
const mark=bot=>results.map(key=>bot[key]??'').join()

// Time robots waste. Defenders and docked robots are left out, and so is work that ends in a result.
export function measureWaste(frames,start=180,end=frames.length){
 const out={activeTicks:0,standing:0,wandering:0,slack:0,longest:0,standingActions:{},wanderingActions:{}}
 const count=(table,key)=>{table[key]=(table[key]??0)+1}
 for(let i=0;i<6;i++){
  const bot=t=>frames[t].bots[i],step=t=>t>start?Math.hypot(bot(t).x-bot(t-1).x,bot(t).y-bot(t-1).y):0
  const event=t=>t>start&&mark(bot(t))!==mark(bot(t-1))
  let still=[],since=start,path=[],origin=start,moving=0
  const settle=useful=>{
   if(!useful&&still.length>=5)for(const t of still){out.standing++;count(out.standingActions,bot(t).action)}
   still=[];moving=0
  }
  const pause=t=>{
   const gap=t-since
   if(gap>150)out.slack+=gap-150
   out.longest=Math.max(out.longest,gap/10);since=t
  }
  for(let t=start;t<end;t++){
   const b=bot(t)
   if(b.docked||defending(b.action)){
    // The tick a climb succeeds is a result, so the time spent on it was not wasted.
    settle(event(t));pause(t);path=[];origin=t+1;continue
   }
   out.activeTicks++
   if(event(t)){settle(true);pause(t);path=[];origin=t;continue}
   if(step(t)<.02){still.push(t);moving=0}
   else if(still.length&&++moving>5)settle(false)
   // Two seconds of driving that ends near where it began, with nothing to show for it.
   path.push(step(t))
   if(path.length>20)path.shift()
   if(path.length===20&&t-origin>=20){
    const length=path.reduce((a,b)=>a+b,0),from=bot(t-20)
    if(length>2&&Math.hypot(b.x-from.x,b.y-from.y)<.35*length){
     out.wandering+=20;count(out.wanderingActions,b.action);path=[];origin=t
    }
   }
  }
  settle(false);pause(end)
 }
 return out
}

export function addContacts(total,next){
 for(const [key,value] of Object.entries(next)){
  if(typeof value==='number')total[key]=(total[key]??0)+value
  else for(const [name,n] of Object.entries(value))(total[key]??={})[name]=(total[key][name]??0)+n
 }
 return total
}

export function drawLineup(robots,game,random){
 if(!robots.length)throw Error('Cannot draw from an empty roster')
 for(let attempt=0;attempt<5000;attempt++){
  // Small rosters can play on both sides. Keep the original six-draw stream otherwise.
  let pool=[]
  const ids=Array.from({length:6},(_,slot)=>{
   if(!pool.length||(slot===3&&robots.length<6))pool=robots.map((_,i)=>i)
   return pool.splice(Math.floor(random()*pool.length),1)[0]
  })
  const team=start=>ids.slice(start,start+3).map(i=>robots[i])
  if(!game.allianceAllowed||game.allianceAllowed(team(0))&&game.allianceAllowed(team(3)))return ids.map(i=>robots[i])
 }
 throw Error('No legal lineup')
}

export function contactStudy(game,robots,{matches=40,seed=1000}={}){
 let q=7
 const random=()=>((q=(Math.imul(q,1664525)+1013904223)>>>0)/4294967296)
 const total={},waste={},longest=[],scores=[]
 for(let m=0;m<matches;m++){
  const lineup=drawLineup(robots,game,random)
  const out=game.simulate({...game.project,robots:lineup,seed:seed+m},true,false,null)
  scores.push(...out.score)
  const start=game.teleopTick??180,lost=measureWaste(out.frames,start,game.boundaries?.at(-2)??out.frames.length-60)
  addContacts(total,measureContacts(out.frames,lineup,start,out.frames.length-30))
  addContacts(waste,lost)
  longest.push(lost.longest)
 }
 const mean=scores.reduce((a,b)=>a+b,0)/scores.length
 const se=Math.sqrt(scores.reduce((a,b)=>a+(b-mean)**2,0)/(scores.length-1)/scores.length)
 const percent=n=>100*n/total.robotTicks
 const top=(table,n)=>Object.entries(table??{}).sort((a,b)=>b[1]-a[1]).slice(0,n).map(([name,ticks])=>[name,+(ticks/10/matches).toFixed(2)])
 return {matches,score:mean,se,partner:percent(total.partner),opponent:percent(total.opponent),
  openOpponent:percent(total.openOpponent),partnerHits:total.partnerHits/matches,opponentHits:total.opponentHits/matches,
  nearMisses:total.nearMisses/matches,slowedSeconds:total.slowed/10/matches,
  standing:100*waste.standing/waste.activeTicks,wandering:100*waste.wandering/waste.activeTicks,
  slack:100*waste.slack/waste.activeTicks,longest:longest.sort((a,b)=>a-b)[Math.floor(matches/2)],
  standingActions:top(waste.standingActions,8),wanderingActions:top(waste.wanderingActions,6),
  actions:top(total.actions,12),places:top(total.places,8)}
}

if(process.argv[1]&&import.meta.url===pathToFileURL(resolve(process.argv[1])).href){
 const args=process.argv.slice(2),option=(name,fallback)=>args.includes('--'+name)?args[args.indexOf('--'+name)+1]:fallback
 const repo=resolve(option('repo','.')),load=file=>import(pathToFileURL(resolve(repo,file)))
 const {trainingGame}=await load('training-games.js'),{strategyRobot,rosterRobots}=await load('evolution.js')
 const game=trainingGame(+args[0]),run=option('run')
 if(game?.version!==+args[0])throw Error('Unknown training game '+args[0])
 const sets={default:game.presets().map(r=>game.prepareRobot(r))}
 if(run){
  const saved=JSON.parse(readFileSync(run)),state=saved.state??saved
  sets.trained=rosterRobots?rosterRobots(state,game):state.entries.map(e=>strategyRobot(e,e,game))
 }
 for(const [name,robots] of Object.entries(sets)){
  const r=contactStudy(game,robots,{matches:+option('matches',40),seed:+option('seed',1000)})
  if(args.includes('--json')){console.log(JSON.stringify({game:game.name,name,...r}));continue}
  console.log(`${game.name} ${name}: score ${r.score.toFixed(1)} ± ${(1.96*r.se).toFixed(1)}, ${r.matches} matches`)
  console.log(`  time touching: partner ${r.partner.toFixed(1)}%, opponent ${r.opponent.toFixed(1)}% (${r.openOpponent.toFixed(1)}% with nobody defending)`)
  console.log(`  per match: ${r.partnerHits.toFixed(1)} partner bumps, ${r.opponentHits.toFixed(1)} opponent bumps, ${r.nearMisses.toFixed(1)} near misses, ${r.slowedSeconds.toFixed(1)} robot-seconds slow in contact`)
  console.log(`  wasted time: standing ${r.standing.toFixed(1)}%, circling ${r.wandering.toFixed(1)}%, beyond 15 s without a result ${r.slack.toFixed(1)}%; longest gap in a typical match ${r.longest.toFixed(0)} s`)
  console.log('  standing, seconds per match: '+r.standingActions.map(([k,v])=>k+' '+v).join(' | '))
  console.log('  circling, times per match: '+r.wanderingActions.map(([k,v])=>k+' '+(v*10).toFixed(1)).join(' | '))
  console.log('  seconds per match by action: '+r.actions.map(([k,v])=>k+' '+v).join(' | '))
  console.log('  seconds per match by place (m): '+r.places.map(([k,v])=>k+' '+v).join(' | '))
 }
}
