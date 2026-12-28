import {trainPolicies} from './learn.js'
self.onmessage=async({data})=>{
 try{
  const result=await trainPolicies(data.project,data.settings,progress=>self.postMessage({progress}))
  self.postMessage({result})
 }catch(error){self.postMessage({error:error.message})}
}
