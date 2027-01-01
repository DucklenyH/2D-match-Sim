import test from 'node:test'
import assert from 'node:assert/strict'
import {Fuel} from '../fuel.js'
import {simulateSeason} from '../match2026.js'
import {season,tactics,W,H} from '../season.js'
import {newPolicy,policyFeatures} from '../policy.js'
import {rebuiltPhysicsStatus,useRebuiltPhysics} from '../rebuilt-physics-wasm.js'

function stream(seed){
 return ()=>{
  seed=(seed+0x6d2b79f5)>>>0
  let x=Math.imul(seed^(seed>>>15),seed|1)
  x^=x+Math.imul(x^(x>>>7),x|61)
  return ((x^(x>>>14))>>>0)/4294967296
 }
}
function using(wasm,run){
 useRebuiltPhysics(wasm)
 try{return run()}finally{useRebuiltPhysics(true)}
}
// Object.is semantics via deepStrictEqual: every double must match, including -0.
const floor=fuel=>fuel.all.map(f=>[f.x,f.y,f.vx,f.vy,f.cell,fuel.moving.has(f)])

function world(seed,wasm){
 const random=stream(seed),config=season.robots
 const bots=config.map((_,i)=>({x:1+random()*(W-2),y:1+random()*(H-2),r:.32+random()*.13,vx:0,vy:0,
  angle:random()*6,load:8,collected:0,collectTo:30,intakeClock:0,pick:-1,side:+(i>=3),aim:stream(seed+i)}))
 const fuel=using(wasm,()=>new Fuel(bots,config,random))
 assert.equal(Boolean(fuel.floor),wasm)
 const contacts=new Uint8Array(6)
 return {fuel,bots,contacts,advance(tick){
  contacts.fill(0)
  bots.forEach((b,i)=>{
   if(tick%25===0){b.vx=(random()-.5)*9;b.vy=(random()-.5)*9}
   b.x=Math.min(W-b.r,Math.max(b.r,b.x+b.vx*.1));b.y=Math.min(H-b.r,Math.max(b.r,b.y+b.vy*.1));b.angle+=b.vx*.1
   fuel.push(b,contacts,i,tick,.1)
   if(b.load>20&&tick%7===0){b.load--;fuel.relay(b,i,tick,1+random()*(W-2),1+random()*(H-2))}
  })
  if(tick%10===0)fuel.feed(tick/10%2)
  fuel.advanceAir(tick+1,bots,()=>{},()=>{})
  fuel.step();fuel.step()
 }}
}
const robots=b=>b.map(({x,y,load,collected,pick,intakeClock,lastPickup,cargo})=>({x,y,load,collected,pick,intakeClock,lastPickup,cargo:cargo.map(f=>f.id)}))

test('WASM floor physics is bit-identical to JavaScript, with live objects interleaved',()=>{
 const status=rebuiltPhysicsStatus()
 assert.ok(status.loaded,'Run npm run build:wasm first. '+status.error)
 const pairs=[11,12,13].map(seed=>[world(seed,false),world(seed,true)])
 for(let tick=0;tick<400;tick++)for(const [js,wasm] of pairs){
  js.advance(tick);wasm.advance(tick)
  assert.deepStrictEqual(floor(wasm.fuel),floor(js.fuel),'tick '+tick)
  assert.deepStrictEqual(robots(wasm.bots),robots(js.bots))
  assert.deepStrictEqual(wasm.contacts,js.contacts)
  assert.equal(wasm.fuel.moving.size,js.fuel.moving.size)
 }
})
test('WASM seeded matches reproduce every JavaScript frame, event and score',()=>{
 const status=rebuiltPhysicsStatus()
 assert.ok(status.loaded,'Run npm run build:wasm first. '+status.error)
 for(let k=0;k<6;k++){
  const p=structuredClone({...season,seed:7001+k})
  p.robots.forEach((r,i)=>{
   r.role=tactics[(i*3+k)%tactics.length]
   r.source=(i+k)%2?'Neutral':'Home first'
   if(k>=3&&i%2===0){
    r.learnedPolicy=newPolicy()
    r.learnedPolicy.weights[[0,5,6][(i+k)%3]*policyFeatures.length]=5
   }
  })
  if(k%2)p.outpost=['Open chute','Shoot at HUB']
  const expected=using(false,()=>simulateSeason(p)),actual=using(true,()=>simulateSeason(p))
  // Fail at the first divergent frame instead of formatting two entire replays.
  assert.equal(actual.frames.length,expected.frames.length)
  for(const [i,frame] of expected.frames.entries()){
   assert.deepStrictEqual(actual.frames[i],frame,'seed '+p.seed+' frame '+i)
  }
  // Live robot controllers have per-match closures. Compare their saved data below.
  for(const key of ['events','score','rows','results','remaining','humanPlayers','bonus']){
   assert.deepStrictEqual(actual[key],expected[key],'seed '+p.seed+' '+key)
  }
  assert.ok(JSON.stringify(actual)===JSON.stringify(expected),'seed '+p.seed+' serialized replay differs')
 }
})
