// Runs the real server.mjs on a free loopback port with an empty, temporary results folder.
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {mkdtemp,readdir,rm} from 'node:fs/promises'
import {createServer,request} from 'node:http'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'

async function freePort(){
 const probe=createServer().listen(0,'127.0.0.1')
 await once(probe,'listening')
 const {port}=probe.address()
 probe.close()
 await once(probe,'close')
 return port
}

export async function startServer(){
 const results=await mkdtemp(join(tmpdir(),'drivebase-server-test-'))
 const port=await freePort()
 const child=spawn(process.execPath,[fileURLToPath(new URL('../server.mjs',import.meta.url))],{
  env:{...process.env,DRIVEBASE_HOST:'127.0.0.1',DRIVEBASE_PORT:String(port),
   DRIVEBASE_SIMULATION_RESULTS_DIR:results,DRIVEBASE_BATCH_WORKERS:'2'},
  stdio:['ignore','pipe','pipe']
 })
 const exited=once(child,'exit')
 let errors=''
 child.stderr.setEncoding('utf8').on('data',text=>errors+=text)
 async function close(){
  child.kill()
  await exited
  await rm(results,{recursive:true,force:true,maxRetries:5})
 }
 try{
  await Promise.race([once(child.stdout,'data'),exited.then(([code])=>{throw Error('Test server exited ('+code+'): '+errors)})])
 }catch(error){await close();throw error}
 // node:http rather than fetch, so tests can send any Host header.
 function send(path,{method='GET',headers={},body}={}){
  return new Promise((resolve,reject)=>{
   const req=request({host:'127.0.0.1',port,path,method,headers,agent:false},res=>{
    const parts=[]
    res.on('data',part=>parts.push(part))
    res.on('error',reject)
    res.on('end',()=>{
     const bytes=Buffer.concat(parts)
     resolve({status:res.statusCode,headers:res.headers,bytes,json:()=>JSON.parse(bytes.toString('utf8'))})
    })
   })
   req.on('error',reject)
   req.end(body)
  })
 }
 const post=(path,body,headers={})=>send(path,{method:'POST',headers:{'Content-Type':'application/json',...headers},
  body:typeof body==='string'?body:JSON.stringify(body)})
 return {send,post,close,saved:()=>readdir(results)}
}
