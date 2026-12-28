export const rules={
  source:'2026GameManual.pdf • TU22',
  sha256:'5c67300fc412a1eed8ca9dc37fb6644aee05795a2befed1f69736643cbf95139',
  field:{page:18,approxMeters:[16.54,8.07]},
  piece:{page:32,diameterMeters:.15,possessionLimit:null,unlimitedAfterStart:true},
  fouls:{page:49,minor:5,major:15},
  staging:{page:43,total:504,perDepot:24,perChute:24,maxPreload:8,neutral:[360,408]},
  periods:{pages:[44,45],seconds:[20,10,25,25,25,25,30],delay:3},
  points:{pages:[46,47],active:1,inactive:0,autoLevel1:15,maxAuto:2,teleop:[0,10,20,30],win:3,tie:1},
  thresholds:{page:48,events:{'Regional / District':[100,360,50],'District Championship':[240,360,50],'FIRST Championship':[360,500,50]}}
}
export function calculate(rows,event,tie){
  const p=rules.points,threshold=Object.hasOwn(rules.thresholds.events,event)?rules.thresholds.events[event]:null
  if(!threshold||!Array.isArray(rows)||rows.length!==2||![0,1].includes(tie))throw Error('Select an event and FMS result')
  if(rows.some(row=>!Array.isArray(row)||row.length!==13||[...row].some(v=>!Number.isSafeInteger(v)||v<0||v>100000)||row[7]>p.maxAuto||row.slice(8,11).some(v=>v>3)))throw Error('Check counts and TOWER levels')
  const first=rows[0][0]===rows[1][0]?tie:+(rows[0][0]<rows[1][0])
  const results=rows.map((a,s)=>{
    const active=a.slice(0,7).map((_,i)=>i<2||i===6||s!==((first+i)%2))
    const fuel=active.reduce((sum,on,i)=>sum+a[i]*(on?p.active:p.inactive),0)
    const tower=a[7]*p.autoLevel1+a.slice(8,11).reduce((n,l)=>n+p.teleop[l],0)
    const other=rows[1-s]
    const credit=other[11]*rules.fouls.minor+other[12]*rules.fouls.major
    return {fuel,tower,credit,active,total:fuel+tower+credit,bonus:[fuel,fuel,tower].map((v,i)=>v>=threshold[i]),rp:0}
  })
  results.forEach((r,i)=>{
    const diff=r.total-results[1-i].total
    r.rp=r.bonus.filter(Boolean).length+(diff>0?p.win:diff===0?p.tie:0)
  })
  return results
}
