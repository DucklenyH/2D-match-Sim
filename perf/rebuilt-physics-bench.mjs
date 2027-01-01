// Usage: node perf/rebuilt-physics-bench.mjs [matches]   Compares JavaScript with WebAssembly.
import {Fuel} from '../fuel.js'
import {simulateSeason} from '../match2026.js'
import {season} from '../season.js'
import {rebuiltPhysicsStatus,useRebuiltPhysics} from '../rebuilt-physics-wasm.js'

const matches=Number(process.argv[2]||12),status=rebuiltPhysicsStatus()
if(!status.loaded){console.error('Build rebuilt_physics.wasm first: '+status.error);process.exit(1)}
let physics=0
for(const name of ['step','push']){
 const run=Fuel.prototype[name]
 Fuel.prototype[name]=function(...args){const t=performance.now();run.apply(this,args);physics+=performance.now()-t}
}
const median=a=>a.toSorted((x,y)=>x-y)[a.length>>1],times={js:[],wasm:[]},floor={js:[],wasm:[]}
for(let k=-2;k<matches;k++){
 const scores=[]
 // Alternate which runs first so drift and garbage collection affect both.
 for(const mode of k%2?['js','wasm']:['wasm','js']){
  useRebuiltPhysics(mode==='wasm');physics=0
  const t=performance.now(),{score}=simulateSeason({...season,seed:2026+k},false)
  if(k>=0){times[mode].push(performance.now()-t);floor[mode].push(physics)}
  scores.push(score.join())
 }
 if(scores[0]!==scores[1])throw Error('Scores differ for seed '+(2026+k))
}
for(const [label,data] of [['Whole match',times],['step + push',floor]]){
 const js=median(data.js),wasm=median(data.wasm)
 console.log(`${label}: JS ${js.toFixed(1)} ms, WASM ${wasm.toFixed(1)} ms, ${(js/wasm).toFixed(2)}x (median of ${matches})`)
}
