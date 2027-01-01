import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {test} from 'node:test'

const cwd=fileURLToPath(new URL('..',import.meta.url))
const fixture=`
 import {createHash} from 'node:crypto'
 import {chargedUp,simulateCharged} from './chargedup.js'
 import {reefscape,reefRoute,simulateReef} from './reefscape.js'
 import {hasWasmNavigation} from './navigation-wasm.js'

 const routes=Array.from({length:128},(_,i)=>reefRoute(
  {x:.5+i*157%165/10,y:.5+i*29%70/10},
  {x:.5+i*97%165/10,y:.5+i*47%70/10},
  .55+i%40/100,
 ))
 const matches=[[chargedUp,simulateCharged],[reefscape,simulateReef]].map(([project,simulate])=>{
  const robots=project.robots.map((robot,i)=>({...robot,size:.65+i*.05,speed:3+i*.33}))
  return [simulate(project,true),simulate({...project,seed:905,robots},false)]
 })
 const digest=createHash('sha256').update(JSON.stringify({routes,matches})).digest('hex')
 console.log(JSON.stringify({hasWasmNavigation,digest}))
`

function run(disabled){
 const result=spawnSync(process.execPath,['--input-type=module','--eval',fixture],{
  cwd,encoding:'utf8',timeout:120_000,env:{...process.env,SIM_DISABLE_WASM:disabled?'1':'0'},
 })
 assert.equal(result.status,0,result.error?.message||result.stderr)
 return JSON.parse(result.stdout)
}

test('Wasm routing preserves JavaScript routes, match results, and replay snapshots',()=>{
 const wasm=run(false)
 assert.equal(wasm.hasWasmNavigation,true,'Build navigation.wasm with npm run build:wasm first')
 const javascript=run(true)
 assert.equal(javascript.hasWasmNavigation,false)
 assert.equal(wasm.digest,javascript.digest)
})
