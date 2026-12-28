import {randomBytes,randomInt,timingSafeEqual} from 'node:crypto'
import {gzipSync} from 'node:zlib'
import {assignDesign} from './robots.js'
import {studyProfiles} from './robot-study-model.js'

const codeAlphabet='ABCDEFGHJKLMNPQRSTUVWXYZ23456789'
const codeLength=6
const tickMs=100
const maxBodyBytes=2048
const defaults={
 countdownMs:3000,
 inputTimeoutMs:500,
 // Background tabs throttle timers to about once a second.
 connectedMs:3000,
 seatGraceMs:60000,
 maxRooms:50,
 maxRoomsPerAddress:10,
 maxMatches:8,
 createPerMinute:20,
 joinPerMinute:60
}
const neutral=()=>({x:0,y:0,intake:false,shoot:false,climb:false})
const botProfiles=Object.values(studyProfiles())

class OnlineError extends Error{
 constructor(status,message){super(message);this.status=status}
}
const fail=(status,message)=>{throw new OnlineError(status,message)}

function cleanName(value){
 if(typeof value!=='string')fail(400,'Enter a name')
 const name=value.replace(/[\p{Cc}\p{Cf}]/gu,'').trim()
 if(!name||name.length>24)fail(400,'Name must be 1–24 characters')
 return name
}
function cleanInput(value){
 if(value===undefined||value===null)return neutral()
 if(typeof value!=='object'||Array.isArray(value))fail(400,'Invalid input')
 const axis=v=>{
  if(v===undefined)return 0
  if(!Number.isFinite(v))fail(400,'Invalid input')
  return Math.max(-1,Math.min(1,v))
 }
 return {x:axis(value.x),y:axis(value.y),intake:value.intake===true,shoot:value.shoot===true,climb:value.climb===true}
}
async function readBody(req){
 const parts=[]
 let size=0
 for await(const part of req){
  size+=part.length
  // Keep draining an oversized body so the client can still read the 413.
  if(size<=maxBodyBytes)parts.push(part)
 }
 if(size>maxBodyBytes)fail(413,'Request too large')
 let body
 try{body=JSON.parse(Buffer.concat(parts).toString('utf8'))}catch{fail(400,'Invalid JSON')}
 if(!body||typeof body!=='object'||Array.isArray(body))fail(400,'Invalid request')
 return body
}

export function createOnlineRooms({createLiveSeason,season,now=Date.now,autoTick=true,...options}){
 const settings={...defaults,...options}
 const rooms=new Map()
 const rates=new Map()

 function limit(address,action,max){
  const key=action+' '+address,time=now()
  let rate=rates.get(key)
  if(!rate||time-rate.since>=60000){rate={since:time,count:0};rates.set(key,rate)}
  if(++rate.count>max)fail(429,'Too many attempts. Wait a minute and try again.')
 }
 const activeMatches=()=>[...rooms.values()].filter(room=>room.phase==='countdown'||room.phase==='playing').length
 const connected=player=>now()-player.seen<settings.connectedMs
 const ready=room=>room.phase==='lobby'||room.phase==='finished'

 function state(room,player){
  return {
   code:room.code,
   phase:room.phase,
   players:room.players.map(p=>p&&{name:p.name,connected:connected(p)}),
   canStart:player===room.host&&ready(room)&&activeMatches()<settings.maxMatches,
   countdown:room.phase==='countdown'?Math.max(0,Math.ceil((room.startAt-now())/1000)):null,
   tick:room.live?.tick??0,
   frame:room.live?.frame??null,
   game:season.game,
   robots:room.robots??season.robots,
   aiSlots:room.aiSlots,
   matchId:room.matchId
  }
 }
 function seat(room,name){
  const slot=room.players.indexOf(null)
  if(slot<0)fail(409,'Room is full')
  const player={name,token:randomBytes(24).toString('base64url'),seen:now(),input:neutral(),inputAt:0}
  room.players[slot]=player
  room.host??=player
  return {slot,player}
 }
 function remove(room,slot){
  const player=room.players[slot]
  room.players[slot]=null
  // Return to the lobby so the host can restart with the updated lineup.
  if(room.phase==='countdown'){
   room.phase='lobby';room.live=null;room.startAt=null;room.robots=null;room.aiSlots=[]
  }
  if(room.host===player)room.host=room.players.find(Boolean)??null
  if(!room.host)rooms.delete(room.code)
 }
 function find(body){
  const code=typeof body.code==='string'?body.code.toUpperCase():''
  return rooms.get(code)??fail(404,'Room not found')
 }
 function authenticate(body){
  const room=find(body)
  const token=Buffer.from(typeof body.token==='string'?body.token:'')
  const slot=room.players.findIndex(p=>{
   if(!p)return false
   const expected=Buffer.from(p.token)
   return expected.length===token.length&&timingSafeEqual(expected,token)
  })
  if(slot<0)fail(403,'Your seat has expired. Join the room again.')
  const player=room.players[slot]
  player.seen=now()
  return {room,player,slot}
 }

 const actions={
  create(body,address){
   limit(address,'create',settings.createPerMinute)
   const name=cleanName(body.name)
   if(rooms.size>=settings.maxRooms||[...rooms.values()].filter(r=>r.address===address).length>=settings.maxRoomsPerAddress)
    fail(503,'Too many open rooms. Try again shortly.')
   let code
   do code=Array.from({length:codeLength},()=>codeAlphabet[randomInt(codeAlphabet.length)]).join('')
   while(rooms.has(code))
   const room={code,address,phase:'lobby',players:Array(6).fill(null),host:null,live:null,startAt:null,steps:0,matchId:0,robots:null,aiSlots:[]}
   rooms.set(code,room)
   const {slot,player}=seat(room,name)
   return {code,token:player.token,slot,state:state(room,player)}
  },
  join(body,address){
   limit(address,'join',settings.joinPerMinute)
   const name=cleanName(body.name),room=find(body)
   if(room.phase==='countdown'||room.phase==='playing')fail(409,'Match already in progress')
   const {slot,player}=seat(room,name)
   return {code:room.code,token:player.token,slot,state:state(room,player)}
  },
  poll(body){
   const {room,player}=authenticate(body)
   player.input=cleanInput(body.input)
   player.inputAt=now()
   return state(room,player)
  },
  start(body){
   const {room,player}=authenticate(body)
   if(player!==room.host)fail(403,'Only the host can start')
   if(!ready(room))fail(409,'Match already started')
   if(activeMatches()>=settings.maxMatches)fail(503,'The server is at its match limit. Try again shortly.')
   if(typeof createLiveSeason!=='function')fail(503,'Live matches are not available on this server')
   const project=structuredClone(season)
   project.seed=randomInt(2147483648)
   const aiSlots=room.players.flatMap((p,slot)=>p&&connected(p)?[]:[slot])
   const profiles=[...botProfiles]
   for(const slot of aiSlots){
    const [profile]=profiles.splice(randomInt(profiles.length),1)
    project.robots[slot]=assignDesign(project.robots[slot],profile,2026).robot
   }
   try{room.live=createLiveSeason(project,{aiSlots})}
   catch(error){console.error('Online match failed to start:',error);fail(500,'The match could not be started')}
   for(const slot of aiSlots)room.players[slot]=null
   room.robots=project.robots
   room.aiSlots=aiSlots
   room.phase='countdown'
   room.startAt=now()+settings.countdownMs
   room.steps=0
   room.matchId++
   for(const p of room.players)if(p){p.input=neutral();p.inputAt=0}
   return state(room,player)
  },
  leave(body){
   const {room,slot}=authenticate(body)
   remove(room,slot)
   return {ok:true}
  }
 }

 function step(room){
  const time=now()
  const due=Math.floor((time-room.startAt)/tickMs)
  // After a long stall, resume at normal speed instead of replaying the gap.
  if(due-room.steps>5){room.startAt=time-(room.steps+1)*tickMs;return step(room)}
  while(room.steps<due&&!room.live.done){
   room.live.step(room.players.map(p=>p&&time-p.inputAt<settings.inputTimeoutMs?{...p.input}:neutral()))
   room.steps++
  }
  if(room.live.done)room.phase='finished'
 }
 function tick(){
  const time=now()
  for(const room of rooms.values()){
   if(room.phase==='countdown'&&time>=room.startAt)room.phase='playing'
   if(room.phase==='playing'){
    try{step(room)}
    catch(error){console.error('Online match failed:',error);room.phase='finished'}
   }
   const stale=p=>!p||time-p.seen>=settings.seatGraceMs
   if(room.players.every(stale))rooms.delete(room.code)
   else if(room.phase==='lobby'||room.phase==='finished')room.players.forEach((p,slot)=>{if(p&&stale(p))remove(room,slot)})
  }
  for(const [key,rate] of rates)if(time-rate.since>=60000)rates.delete(key)
 }
 // Poll more often than the simulation step so timer jitter cannot slow matches.
 const timer=autoTick?setInterval(tick,20):null
 timer?.unref()

 async function handle(req,res){
  if(!req.url.startsWith('/online/'))return false
  const send=(status,value)=>{
   let content=JSON.stringify(value)
   res.setHeader('Content-Type','application/json; charset=utf-8')
   if(content.length>1400&&/\bgzip\b/.test(req.headers['accept-encoding']??'')){
    content=gzipSync(content,{level:1})
    res.setHeader('Content-Encoding','gzip')
   }
   res.writeHead(status)
   res.end(content)
  }
  try{
   const name=req.url.slice('/online/'.length)
   if(req.method!=='POST'||!Object.hasOwn(actions,name))fail(404,'Not found')
   // Requiring JSON forces a preflight, so other sites cannot drive these endpoints.
   if(req.headers['content-type']?.split(';')[0].trim()!=='application/json')fail(415,'Send JSON')
   const body=await readBody(req)
   send(200,actions[name](body,req.socket.remoteAddress))
  }catch(error){
   if(!(error instanceof OnlineError))console.error('Online request failed:',error)
   send(error.status??500,{error:error instanceof OnlineError?error.message:'Online request failed'})
  }
  return true
 }

 return {handle,tick,close(){clearInterval(timer);rooms.clear()},get size(){return rooms.size}}
}
