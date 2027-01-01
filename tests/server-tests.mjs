import test,{after,before} from 'node:test'
import assert from 'node:assert/strict'
import {existsSync,readFileSync} from 'node:fs'
import {defaults,limits,roles,simulate} from '../engine.ts'
import {batch,summarize} from '../lab.ts'
import {games,gameProject} from '../games.js'
import {hasTraining} from '../training-games.js'
import {season} from '../season.js'
import {simulateReef} from '../reefscape.js'
import {simulateCrescendo} from '../crescendo.js'
import {simulateSeason} from '../match2026.js'
import {startServer} from './server-helper.mjs'

let server
before(async()=>{server=await startServer()})
after(()=>server?.close())

// What a value looks like after a trip through JSON.
const wire=value=>JSON.parse(JSON.stringify(value))
const disk=file=>readFileSync(new URL('../'+file,import.meta.url))
const autoSimulators={2024:simulateCrescendo,2025:simulateReef,2026:simulateSeason}
const types={js:'text/javascript; charset=utf-8',mjs:'text/javascript; charset=utf-8',json:'application/json; charset=utf-8',
 css:'text/css; charset=utf-8',html:'text/html; charset=utf-8',png:'image/png',wasm:'application/wasm',wav:'audio/wav',ogg:'audio/ogg'}

async function served(url,file=url.slice(1)){
 const res=await server.send(url)
 // The WebAssembly files are optional local builds, absent from a fresh checkout.
 if(file.endsWith('.wasm')&&!existsSync(new URL('../'+file,import.meta.url))){assert.equal(res.status,404,url);return res}
 assert.equal(res.status,200,url)
 assert.equal(res.headers['content-type'],types[file.split('.').pop()],url)
 assert.equal(res.headers['cache-control'],'no-store',url)
 assert.equal(res.headers['x-content-type-options'],'nosniff',url)
 assert.ok(res.bytes.equals(disk(file)),url+' differs from '+file)
 return res
}

test('the page and every module it can import are served',async()=>{
 const page=(await served('/','index.html')).bytes.toString('utf8')
 const queue=[...page.matchAll(/(?:src|href)="(\/[^"]+)"/g)].map(match=>match[1]),seen=new Set()
 while(queue.length){
  const url=queue.pop()
  if(seen.has(url))continue
  seen.add(url)
  const file=url==='/mp4-muxer.js'?'node_modules/mp4-muxer/build/mp4-muxer.mjs':url.slice(1)
  const res=await served(url,file)
  if(!url.endsWith('.js')||url==='/mp4-muxer.js')continue
  const imports=/(?:\bfrom\s*|\bimport\s*\(?\s*|\bnew (?:Worker|URL)\(\s*)['"]((?:\.\/|\/)[\w./-]+\.(?:js|wasm))['"]/g
  for(const [,target] of res.bytes.toString('utf8').matchAll(imports))queue.push(new URL(target,'http://localhost'+url).pathname)
 }
 for(const url of ['/app.js','/style.css','/miss-daisy.png','/auto-worker.js','/learn-worker.js','/navigation.wasm','/rebuilt_physics.wasm'])
  assert.ok(seen.has(url),url+' is no longer reachable from the page')
})

test('assets that are not plain imports are served with their media types',async()=>{
 for(const url of ['/match-start.wav','/auto-end.ogg','/endgame.ogg','/navigation.wasm','/rebuilt_physics.wasm','/miss-daisy.png'])await served(url)
 await served('/mp4-muxer.js','node_modules/mp4-muxer/build/mp4-muxer.mjs')
 // A query string does not change which file is served.
 assert.ok((await server.send('/app.js?v=1')).bytes.equals(disk('app.js')))
})

test('historical tournament URLs still serve the legacy files',async()=>{
 for(const name of ['evolve.js','search.js','training.js','match-worker.js','selfplay.json'])await served('/'+name,'legacy/'+name)
})

test('files outside the allow list are not readable',async()=>{
 for(const url of ['/server.mjs','/package.json','/engine.ts','/legacy/evolve.js','/tests/server-tests.mjs','/simulation-results/','/../package.json','/%2e%2e/package.json']){
  const res=await server.send(url)
  assert.equal(res.status,404,url)
  assert.deepEqual(res.json(),{},url)
 }
})

test('/config describes every registered game',async()=>{
 const res=await server.send('/config')
 assert.equal(res.status,200)
 assert.deepEqual(res.json(),wire({defaults,limits,roles,season,games,local:true}))
})

for(const {version,name} of games){
 test(version+' '+name+' runs /match, /batch and /auto',async()=>{
  const project=gameProject(version)
  const match=await server.post('/match',{project})
  assert.equal(match.status,200,match.bytes.toString())
  assert.deepEqual(match.json(),wire(simulate(project)))

  // Three matches on two workers must come back in seed order.
  const chunk=await server.post('/batch',{project,count:3})
  assert.equal(chunk.status,200,chunk.bytes.toString())
  const rows=batch(project,3)
  assert.deepEqual(chunk.json(),wire({rows,summary:summarize(rows)}))

  const auto=await server.post('/auto',{project})
  const run=autoSimulators[version]
  if(!run){assert.equal(auto.status,400);assert.ok(auto.json().error);return}
  assert.equal(auto.status,200,auto.bytes.toString())
  const {frames,events,score}=run(project,true,true)
  assert.ok(frames.length)
  assert.deepEqual(auto.json(),wire({frames,events,score}))
 })
}

test('bad simulation requests are refused',async()=>{
 const project=gameProject(2026)
 for(const count of [0,101,1.5,undefined]){
  const res=await server.post('/batch',{project,count})
  assert.equal(res.status,400,String(count));assert.match(res.json().error,/1–100/)
 }
 assert.equal((await server.post('/match','{')).status,400)
 assert.equal((await server.post('/match',{project},{'Content-Type':'text/plain'})).status,404)
 assert.equal((await server.send('/match')).status,404)
 assert.equal((await server.post('/nothing',{project})).status,404)
})

test('a new results folder has no training, runs or studies',async()=>{
 for(const {version} of games){
  const res=await server.send('/training?game='+version)
  if(!hasTraining(version)){assert.equal(res.status,400);assert.match(res.json().error,/not available/);continue}
  assert.equal(res.status,200)
  assert.deepEqual(res.json(),{id:null,error:''})
 }
 assert.deepEqual((await server.send('/training')).json(),{id:null,error:''})
 for(const url of ['/simulation-runs','/robot-studies']){
  const res=await server.send(url)
  assert.equal(res.status,200,url);assert.deepEqual(res.json(),{runs:[]},url)
 }
 assert.deepEqual(await server.saved(),[])
})

test('requests that are not from this computer cannot simulate or read runs',async()=>{
 const project=gameProject(2026)
 const outsiders=[{Host:'example.com'},{Host:'localhost.example.com'},{'X-Forwarded-For':'203.0.113.5'},{Forwarded:'for=203.0.113.5'}]
 for(const headers of outsiders){
  const label=JSON.stringify(headers)
  const config=await server.send('/config',{headers})
  assert.equal(config.status,200,label);assert.equal(config.json().local,false,label)
  for(const path of ['/match','/batch','/auto','/training','/simulation-runs','/robot-studies'])
   assert.equal((await server.post(path,{project,count:1},headers)).status,403,label+' POST '+path)
  for(const path of ['/training','/simulation-runs','/robot-studies'])
   assert.equal((await server.send(path,{headers})).status,403,label+' GET '+path)
 }
 assert.deepEqual(await server.saved(),[])
 for(const Host of ['localhost','LOCALHOST:80','127.0.0.1:1','[::1]:4173'])
  assert.equal((await server.send('/config',{headers:{Host}})).json().local,true,Host)
})
