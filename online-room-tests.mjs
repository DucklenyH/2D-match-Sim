import test from 'node:test'
import assert from 'node:assert/strict'
import {createServer} from 'node:http'
import {createOnlineRooms} from './online-rooms.mjs'
import {season} from './season.js'

async function setup(t,options={}){
 let time=1000
 const matches=[]
 const createLiveSeason=(project,{aiSlots}={})=>{
  const match={project,aiSlots,inputs:[],tick:0,done:false,frame:{tick:0},step(inputs){
   this.inputs.push(inputs);this.tick++;this.frame={tick:this.tick};this.done=this.tick>=3
  }}
  matches.push(match);return match
 }
 const online=createOnlineRooms({createLiveSeason,season,now:()=>time,autoTick:false,...options})
 const server=createServer(async(req,res)=>{if(!await online.handle(req,res)){res.writeHead(404);res.end()}})
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 t.after(()=>{online.close();server.closeAllConnections();server.close()})
 const post=async(action,body,headers={'Content-Type':'application/json'})=>{
  const res=await fetch('http://127.0.0.1:'+server.address().port+'/online/'+action,
   {method:'POST',headers,body:typeof body==='string'?body:JSON.stringify(body)})
  return {status:res.status,...await res.json()}
 }
 const advance=ms=>{time+=ms;online.tick()}
 const fill=async()=>{
  const host=await post('create',{name:'P0'}),seats=[host]
  for(let i=1;i<6;i++)seats.push(await post('join',{code:host.code.toLowerCase(),name:'P'+i}))
  return seats.map(({code,token,slot})=>({code,token,slot}))
 }
 return {online,post,advance,fill,matches}
}

test('six players start, drive, finish and rematch',async t=>{
 const {post,advance,fill,matches}=await setup(t)
 const seats=await fill(),[host,guest]=seats
 assert.deepEqual(seats.map(s=>s.slot),[0,1,2,3,4,5])
 assert.equal((await post('join',{code:host.code,name:'P6'})).status,409)
 assert.equal((await post('poll',guest)).canStart,false)
 assert.equal((await post('start',guest)).status,403)
 assert.equal((await post('poll',host)).canStart,true)
 const started=await post('start',host)
 assert.equal(started.phase,'countdown')
 assert.equal(started.countdown,3)
 assert.equal(started.matchId,1)
 assert.equal(started.tick,0)
 assert.equal(started.robots.length,6)
 assert.deepEqual(started.aiSlots,[])
 advance(3000)
 await post('poll',{...guest,input:{x:5,y:-.5,shoot:true,intake:'yes'}})
 advance(100)
 assert.deepEqual(matches[0].inputs[0][1],{x:1,y:-.5,intake:false,shoot:true,climb:false})
 advance(500)
 assert.deepEqual(matches[0].inputs.at(-1)[1],{x:0,y:0,intake:false,shoot:false,climb:false})
 const finished=await post('poll',host)
 assert.equal(finished.phase,'finished')
 assert.deepEqual(finished.frame,{tick:3})
 for(const seat of seats)await post('poll',seat)
 assert.equal((await post('start',host)).matchId,2)
 assert.notEqual(matches[0].project.seed,matches[1].project.seed)
})

test('a solo host can start and rematch with AI filling the vacant seats',async t=>{
 const {post,advance,matches}=await setup(t)
 const {code,token,state}=await post('create',{name:'Solo'})
 const host={code,token}
 assert.equal(state.canStart,true)
 assert.deepEqual(state.aiSlots,[])
 const started=await post('start',host)
 assert.equal(started.phase,'countdown')
 assert.deepEqual(started.aiSlots,[1,2,3,4,5])
 assert.deepEqual(matches[0].aiSlots,started.aiSlots)
 assert.deepEqual(started.robots[0],season.robots[0])
 assert.deepEqual(started.robots.slice(1).map(robot=>robot.name).sort(),['Average','Dumper','Good','Low','Turret'])
 assert.equal((await post('join',{code,name:'Guest'})).status,409)
 advance(3300)
 assert.equal((await post('poll',host)).phase,'finished')
 assert.equal((await post('join',{code,name:'Guest'})).slot,1)
 const rematch=await post('start',host)
 assert.deepEqual(rematch.aiSlots,[2,3,4,5])
 assert.deepEqual(rematch.robots[1],season.robots[1])
})

test('an offline seat becomes AI when the host starts',async t=>{
 const {post,advance}=await setup(t)
 const {code,token}=await post('create',{name:'Host'})
 const guest=await post('join',{code,name:'Guest'})
 advance(3100)
 const started=await post('start',{code,token})
 assert.deepEqual(started.aiSlots,[1,2,3,4,5])
 assert.equal(started.players[1],null)
 assert.equal((await post('poll',{code,token:guest.token})).status,403)
})

test('leaving cancels a countdown and passes on the host; idle seats expire',async t=>{
 const {online,post,advance,fill}=await setup(t)
 const seats=await fill(),[host,guest]=seats
 await post('start',host)
 assert.equal((await post('leave',host)).status,200)
 const state=await post('poll',guest)
 assert.equal(state.phase,'lobby')
 assert.equal(state.frame,null)
 assert.equal(state.players[0],null)
 assert.equal((await post('join',{code:host.code,name:'New'})).slot,0)
 assert.equal((await post('poll',guest)).canStart,true)
 advance(59000)
 await post('poll',guest)
 advance(2000)
 assert.equal((await post('poll',guest)).players.filter(Boolean).length,1)
 assert.equal((await post('poll',seats[2])).status,403)
 advance(60000)
 assert.equal(online.size,0)
})

test('rejects bad requests and limits resources',async t=>{
 const {post}=await setup(t,{createPerMinute:3,maxRooms:1})
 assert.equal((await post('create',{name:'  '})).status,400)
 assert.equal((await post('create','{')).status,400)
 assert.equal((await post('create',{name:'x'.repeat(5000)})).status,413)
 assert.equal((await post('create',{name:'A'},{'Content-Type':'text/plain'})).status,415)
 assert.equal((await post('toString',{})).status,404)
 const room=await post('create',{name:'A'})
 assert.equal(room.status,200)
 assert.equal((await post('poll',{code:room.code,token:'wrong'})).status,403)
 assert.equal((await post('poll',{code:room.code,token:room.token,input:{x:'1'}})).status,400)
 assert.equal((await post('create',{name:'B'})).status,503)
 assert.equal((await post('create',{name:'C'})).status,429)
})
