// Public units. Keep SI inside the simulator so older seeds remain reproducible.
export const units={
 size:'in',height:'in',speed:'ft/s',movingShotSpeed:'ft/s',movingShot:'ft/s',acceleration:'ft/s²',
 width:'ft',fieldHeight:'ft',start:'ft',protectedDepth:'ft',blockSize:'ft',
 range:'ft',shotRange:'ft',guard:'ft',x:'ft',y:'ft'
}
function factor(key){
 const unit=units[key]
 if(unit==='in')return 0.0254
 return unit?.startsWith('ft') ? 0.3048 : 1
}
export function display(key,value){
 if(value==null||!units[key])return value
 return Number((value/factor(key)).toFixed(3))
}
export function internal(key,value,original){
 if(!units[key])return value
 if(original!=null&&display(key,original)===value)return original
 return Number((value*factor(key)).toFixed(12))
}
export function limitsFor(key,bounds){
 if(!units[key]||!bounds)return bounds||[]
 const [min,max,integer]=bounds
 return [display(key,min),display(key,max),integer]
}
export function readInput(key,value,original,bounds){
 if(!units[key])return value
 if(display(key,original)===value)return original
 if(bounds)for(const edge of bounds.slice(0,2))if(value===display(key,edge))return edge
 return internal(key,value)
}
function convert(obj,intoEngine=false){
 for(const key of Object.keys(obj)){
  const val=obj[key]
  if(val&&typeof val==='object')convert(val,intoEngine)
  else if(typeof val==='number'&&Object.hasOwn(units,key)){
   const k=key==='height'&&'width' in obj?'fieldHeight':key
   obj[key]=intoEngine?internal(k,val):Number((val/factor(k)).toFixed(12))
  }
 }
}
export function imperialCopy(input){
 const data=structuredClone(input)
 convert(data)
 return {...data,unitSystem:'imperial',unitGuide:{robotDimensions:'in',fieldDimensions:'ft',distances:'ft',speed:'ft/s',acceleration:'ft/s²'}}
}
export function readProject(input){
 if(!input||typeof input!=='object'||Array.isArray(input))throw Error('Choose a JSON project file.')
 if(input.unitSystem===undefined)return input
 if(input.unitSystem!=='imperial')throw Error('Unknown project units')
 const {unitSystem,unitGuide,...p}=structuredClone(input)
 convert(p,true)
 return p
}
export function imperialRules(rules){
 return {...rules,unitSystem:'imperial',field:{page:18,approxInches:[651.2,317.7]},
  piece:{page:32,diameterInches:5.91,possessionLimit:null,unlimitedAfterStart:true}}
}
