const asset = new URL('./navigation.wasm', import.meta.url)

async function loadNavigation() {
 if(typeof WebAssembly!=='object')return null
 try{
  let bytes
  if(asset.protocol==='file:' && typeof process!=='undefined' && process.versions?.node){
   if(process.env.SIM_DISABLE_WASM==='1')return null
   const {readFile}=await import('node:fs/promises')
   bytes=await readFile(asset)
  }else{
   const response=await fetch(asset)
   if(!response.ok)return null
   bytes=await response.arrayBuffer()
  }
  const {instance}=await WebAssembly.instantiate(bytes,{math:{hypot:Math.hypot,sin:Math.sin,cos:Math.cos}})
  return instance.exports
 }catch{
  return null
 }
}

const navigation=await loadNavigation()
export const hasWasmNavigation=!!navigation

export function chargedSegment(start,x,y,margin,approachingStation,step){
 return navigation?.charged_segment(start.x,start.y,x,y,margin,+approachingStation,step)
}

function readRoute(length,end){
 const coordinates=new Float64Array(navigation.memory.buffer,navigation.route_output(),length*2)
 return Array.from({length},(_,i)=>i===length-1?end:{x:coordinates[2*i],y:coordinates[2*i+1]})
}

export function chargedWasmRoute(start,end,margin,approachingStation){
 if(navigation)return readRoute(navigation.charged_route(start.x,start.y,end.x,end.y,margin,+approachingStation),end)
}

export function reefWasmRoute(start,end,size){
 if(navigation)return readRoute(navigation.reef_route(start.x,start.y,end.x,end.y,size),end)
}
