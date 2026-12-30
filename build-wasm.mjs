import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const executable=process.platform==='win32'?'cargo.exe':'cargo'
const installedCargo=join(process.env.CARGO_HOME||join(homedir(),'.cargo'),'bin',executable)
const cargo=process.env.CARGO||(existsSync(installedCargo)?installedCargo:executable)
const root=fileURLToPath(new URL('.',import.meta.url))
const target='wasm32-unknown-unknown'

for(const [crate,artifact] of [['navigation','navigation'],['rebuilt-physics','rebuilt_physics']]){
 const directory=join(root,'rust',crate)
 const manifest=join(directory,'Cargo.toml')
 const targetDirectory=join(directory,'target')
 const build=spawnSync(cargo,[
  'build','--manifest-path',manifest,'--target',target,'--target-dir',targetDirectory,'--release',
 ],{stdio:'inherit',cwd:root})
 if(build.error)throw build.error
 if(build.status!==0)process.exit(build.status??1)
 copyFileSync(join(targetDirectory,target,'release',artifact+'.wasm'),join(root,artifact+'.wasm'))
}
