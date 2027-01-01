import test from 'node:test'
import assert from 'node:assert/strict'
import {reefscape,simulateReef,checkReef,reefResults,compileReefAuto,reefRanges} from '../reefscape.js'
import {mutateReefTeam} from '../reef-lab.js'
import {presetOf,assignDesign} from '../robots.js'
import {newReefPolicy,reefChoice,updateReefPolicy,validReefPolicy,trainReefTeam} from '../reef-policy.js'
test('REEFSCAPE recorded match, batch, and AUTO preview share deterministic results',()=>{
 const p=structuredClone(reefscape),recorded=simulateReef(p),batch=simulateReef(p,false),auto=simulateReef(p,true,true)
 assert.deepEqual(recorded.score,batch.score);assert.deepEqual(recorded.results,batch.results)
 assert.deepEqual(recorded.frames.slice(0,181),auto.frames);assert.equal(recorded.frames.length,1561)
 assert.deepEqual(p,reefscape)
})
test('CORAL and ALGAE remain conserved and upper branches never double-score',()=>{
 for(let seed=1;seed<=12;seed++){
  const p=structuredClone(reefscape);p.seed=seed;p.robots.forEach((r,i)=>{r.role=i%2?'Algae specialist':'Balanced';r.humanPlan=['Hold','Return to field','Shoot net'][seed%3];r.netAccuracy=.5;r.accuracy=.65})
  const m=simulateReef(p),last=m.frames.at(-1),coralScored=m.results.reduce((n,r)=>n+r.levels.reduce((a,b)=>a+b,0),0)
  assert.equal(last.supply.reduce((a,b)=>a+b,0)+last.pieces.filter(p=>p[2]==='Coral').length+m.bots.reduce((n,b)=>n+b.coral,0)+coralScored,126)
  assert.equal(last.reefAlgae.flat().filter(Boolean).length+last.pieces.filter(p=>p[2]==='Algae').length+m.bots.reduce((n,b)=>n+b.algae,0)+m.humanPlayers.reduce((n,h)=>n+h.held,0)+m.results.reduce((n,r)=>n+r.net,0),18)
  for(const rows of last.nodes)for(const row of rows.slice(1))assert.ok(row.every(n=>n<=1))
  for(const f of m.frames)for(const b of f.bots){assert.ok(Number.isFinite(b.x)&&Number.isFinite(b.y));assert.ok(b.x>=.39&&b.x<=17.16&&b.y>=.39&&b.y<=7.66)}
 }
})
test('AUTO uses fixed commands and does not opportunistically collect',()=>{
 const p=structuredClone(reefscape);p.robots.forEach(r=>{r.preload=0;r.autoPath=[{action:'wait',seconds:15}]})
 const m=simulateReef(p,true,true);assert.deepEqual(m.score,[0,0]);assert.ok(m.bots.every(b=>b.collected===0))
 const programs=p.robots.map(compileReefAuto);p.seed=999;assert.deepEqual(programs,p.robots.map(compileReefAuto))
})
test('manual qualification thresholds include Coopertition and three win RP',()=>{
 const state={score:[100,90],coral:[50,40],algaePoints:[12,12],leave:[3,2],autoCoral:[1,0],barge:[16,12],credit:[0,0],processor:[2,2],net:[0,0],cageProtected:[false,false],nodes:[0,1].map(()=>[7,7,7,0].map(n=>[n,...Array(11).fill(0)]))}
 const [red,blue]=reefResults(state);assert.deepEqual(red.bonus,[true,true,true]);assert.equal(red.rp,6);assert.deepEqual(blue.bonus,[false,true,false]);assert.equal(blue.rp,1)
 state.processor[1]=1;assert.equal(reefResults(state)[0].bonus[1],false)
})
test('joint mutation preserves valid robots and distinct upper-branch reservations',()=>{
 let seed=12;const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296};let team=structuredClone(reefscape.robots.slice(0,3))
 for(let k=0;k<80;k++){team=mutateReefTeam(team,[],reefRanges,random,k);checkReef({...reefscape,robots:[...team,...reefscape.robots.slice(3)]});const claims=team.flatMap(r=>r.autoPath.filter(c=>c.action==='score'&&c.level>1).map(c=>c.level+':'+c.branch));assert.equal(new Set(claims).size,claims.length)}
})
test('saved designs preserve independent AUTO instructions and 2025 attributes',()=>{
 const r=structuredClone(reefscape.robots[0]),saved=presetOf(r,2025),assigned=assignDesign(reefscape.robots[3],saved,2025).robot
 assert.deepEqual(assigned.autoPath,r.autoPath);assert.equal(assigned.maxLevel,4);assert.equal(assigned.humanPlan,r.humanPlan)
 saved.autoPath[0].branch=4;assert.notEqual(r.autoPath[0].branch,4);assert.notEqual(assigned.autoPath[0].branch,4)
})
test('REEFSCAPE policies respect action masks and update from outcomes',()=>{
 const policy=newReefPolicy(),features=[1,0,0,0,0,0,0,0,0,0,0],mask=[true,true,false,false,false,false]
 const trace=reefChoice(policy,features,mask,()=>.01),before=reefChoice(policy,features,mask).probabilities[trace.action]
 updateReefPolicy(policy,[trace],1,0)
 assert.ok(reefChoice(policy,features,mask).probabilities[trace.action]>before)
 assert.ok(validReefPolicy(policy));assert.equal(reefChoice(policy,features,Array(6).fill(false)),null)
 assert.ok(reefChoice(policy,features,mask).probabilities.slice(2).every(p=>p===0))
})
test('self-play updates all three policies, alternates colors, and preserves AUTO and source data',async()=>{
 const base=structuredClone(reefscape),before=structuredClone(base),calls=[]
 const play=(p,record,auto,learning)=>{calls.push({side:learning.side,seed:p.seed});return simulateReef(p,record,auto,learning)}
 const team=await trainReefTeam(base,base.robots.slice(0,3),8,play,()=>{},()=>false)
 assert.deepEqual(base,before);assert.deepEqual(calls.map(c=>c.side),[0,1,0,1,0,1,0,1]);assert.equal(new Set(calls.map(c=>c.seed)).size,8)
 team.forEach((r,i)=>{assert.equal(r.learnedReefPolicy.episodes,8);assert.ok(validReefPolicy(r.learnedReefPolicy));assert.deepEqual(r.autoPath,base.robots[i].autoPath);assert.notDeepEqual(r.learnedReefPolicy.weights,newReefPolicy(r.role).weights)})
 const trained={...base,robots:[...team,...base.robots.slice(3)]}
 assert.deepEqual(simulateReef(trained,true,true).frames,simulateReef(base,true,true).frames)
 assert.deepEqual(simulateReef(trained).score,simulateReef(trained,false).score)
 const saved=presetOf(team[0],2025);assert.ok(validReefPolicy(saved.learnedReefPolicy));assert.equal(assignDesign(team[0],base.robots[0],2025).robot.learnedReefPolicy,undefined)
 await assert.rejects(trainReefTeam(base,team,8,play,()=>{},()=>true),/Stopped/)
})
