// Optional WebAssembly kernel for FUEL floor physics (source: rust/rebuilt-physics).
//
// Loading is synchronous on import, so every worker is ready before its first message:
// Node reads the file, browser module workers use a synchronous request. A page's main
// thread may await initRebuiltPhysics() instead. If the artifact is missing or stale,
// fuel.js keeps using its JavaScript implementation, which gives identical results.
const ABI=4
const artifact=new URL('./rebuilt_physics.wasm',import.meta.url)
let kernel=null,enabled=true,failure=null,owner=null

function attach(instance){
 const w=instance.exports
 if(w.abi?.()!==ABI)throw Error('rebuilt_physics.wasm does not match rebuilt-physics-wasm.js; rebuild it')
 const {buffer}=w.memory,capacity=w.capacity()
 kernel={w,capacity,configured:null,
  params:new Float64Array(buffer,w.params(),w.param_count()),
  state:new Uint8Array(buffer,w.state(),w.state_size()),
  piece:new Float64Array(buffer,w.state(),4*capacity),
  cell:new Int32Array(buffer,w.cells(),capacity),
  observation:new Float64Array(buffer,w.observation(),6),
  dirty:new Uint16Array(buffer,w.dirty(),capacity),
  picked:new Uint16Array(buffer,w.picked(),capacity),
  pairs:new Int32Array(buffer,w.pairs(),capacity)}
 failure=null
}
const node=globalThis.process?.versions?.node&&globalThis.process.getBuiltinModule
function loadSync(){
 let bytes
 if(node)bytes=process.getBuiltinModule('node:fs').readFileSync(artifact)
 else if(typeof document==='undefined'&&typeof XMLHttpRequest!=='undefined'){
  const request=new XMLHttpRequest()
  request.open('GET',artifact,false);request.responseType='arraybuffer';request.send()
  if(request.status!==200)throw Error('rebuilt_physics.wasm: HTTP '+request.status)
  bytes=request.response
 }else return
 attach(new WebAssembly.Instance(new WebAssembly.Module(bytes),{}))
}
try{loadSync()}catch(error){failure=error}

// For a page's main thread, or to supply bytes or a compiled module yourself.
// Affects Fuel objects created afterwards. Rejects when loading fails.
export async function initRebuiltPhysics(source){
 if(kernel)return
 if(source===undefined){
  const response=await fetch(artifact)
  if(!response.ok)throw Error('rebuilt_physics.wasm: HTTP '+response.status)
  source=await response.arrayBuffer()
 }
 const result=await WebAssembly.instantiate(source,{})
 if(!kernel)attach(result.instance??result)
}
export function rebuiltPhysicsStatus(){
 return {active:Boolean(kernel&&enabled),loaded:Boolean(kernel),error:failure?.message??null}
}
// Lets tests and benchmarks compare both implementations in one process.
export function useRebuiltPhysics(on){enabled=on}

// One kernel serves every Fuel object. Matches run one at a time, so the state is
// swapped only when a different live object is used.
class FloorState {
 constructor(pieces){
  this.pieces=pieces;this.saved=null
  this.claim();kernel.w.reset()
 }
 claim(){
  if(owner===this)return
  if(owner)owner.saved=kernel.state.slice()
  if(this.saved){kernel.state.set(this.saved);this.saved=null}
  owner=this
 }
 has(f){this.claim();return kernel.w.is_moving(f.id)===1}
 get size(){this.claim();return kernel.w.moving_count()}
 place(f){this.claim();kernel.w.place(f.id,f.x,f.y,f.vx,f.vy)}
 remove(f){this.claim();kernel.w.remove(f.id)}
 mirror(count){
  const {dirty,piece,cell}=kernel,all=this.pieces
  for(let k=0;k<count;k++){
   const id=dirty[k],f=all[id],j=4*id
   f.x=piece[j];f.y=piece[j+1];f.vx=piece[j+2];f.vy=piece[j+3];f.cell=cell[id]
  }
 }
 step(){this.claim();this.mirror(kernel.w.step())}
 supply(zone){
  this.claim()
  kernel.w.count_supply(this.pieces.length,zone)
  const [redHome,redFar,redNeutral,blueHome,blueFar,blueNeutral]=kernel.observation
  return [
   {home:redHome,far:redFar,neutral:redNeutral},
   {home:blueHome,far:blueFar,neutral:blueNeutral},
  ]
 }
 regions(bot,zone){
  this.claim()
  kernel.w.observe_regions(this.pieces.length,bot.side,bot.x,bot.y,zone)
  const [home,midfield,far,nearestHome,nearestMidfield,nearestFar]=kernel.observation
  return {regionCounts:[home,midfield,far],nearest:[nearestHome,nearestMidfield,nearestFar]}
 }
 findFuel(bot,robot,bots,period,tick,zone,targetY){
  this.claim()
  const claims=bots.filter(other=>other!==bot&&other.side===bot.side)
  const flags=bot.side
   | (period===0?2:0)
   | (robot.height>.5652?4:0)
   | (robot.source==='Neutral'?8:0)
   | (bot.mode==='Raid'?16:0)
   | (bot.intent==='Collect at home'?32:0)
   | (bot.mode==='Relay'?64:0)
  return kernel.w.find_fuel(
   this.pieces.length,bot.x,bot.y,Math.max(.1,robot.speed*robot.skill),robot.capacity-bot.load,
   robot.intake,Math.max(1,Math.floor(robot.size/.15)),zone,targetY,
   tick<bot.retryFuelAt?bot.avoidFuel:-1,bot.pick,robot.learnedPolicy?(bot.learnedRegion??-1):-1,flags,
   claims[0]?.pick??-1,claims[1]?.pick??-1,
  )
 }
 // Returns the number of pieces taken; read them with picked(k).
 push(b,radius,span,slots,contacts,i,tick){
  this.claim()
  const {w,pairs,dirty}=kernel
  const count=w.push(b.x,b.y,b.vx,b.vy,b.r,Math.cos(b.angle),Math.sin(b.angle),
   (b.r+.35)**2,(b.r+radius)**2,span,slots,i,tick)
  this.mirror(count)
  // Every changed piece touched this robot; keep the same bookkeeping JavaScript leaves.
  for(let k=0;k<count;k++){const f=this.pieces[dirty[k]];f.touch=i;f.last=tick}
  for(let k=w.pair_count()-1;k>=0;k--){
   const other=pairs[k]
   contacts[i]|=1<<other;contacts[other]|=1<<i
  }
  return w.picked_count()
 }
 picked(k){return this.pieces[kernel.picked[k]]}
}
// Returns null when the kernel is unavailable. params: see configure() in lib.rs.
export function floorState(pieces,count,params){
 if(!kernel||!enabled||count>kernel.capacity||params.length!==kernel.params.length)return null
 if(kernel.configured!==params){
  kernel.params.set(params);kernel.w.configure();kernel.configured=params
 }
 return new FloorState(pieces)
}
