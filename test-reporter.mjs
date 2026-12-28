export default async function* reporter(source){
 for await(const {type,data} of source){
  if(type==='test:pass')yield 'PASS '+data.name+'\n'
  if(type==='test:fail')yield 'FAIL '+data.name+'\n'+String(data.details?.error?.cause?.stack??data.details?.error?.stack??'').slice(0,1200)+'\n'
  if(type==='test:summary')yield JSON.stringify(data)+'\n'
 }
}
