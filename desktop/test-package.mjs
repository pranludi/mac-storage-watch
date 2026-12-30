import assert from 'node:assert/strict'
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {runInNewContext} from 'node:vm'

const src=['review','package','zip'].map(n=>readFileSync(new URL('./'+n+'.js',import.meta.url),'utf8')).join('\n')
const {reviewItems,analysisPackage,analysisZip}=runInNewContext(src+'\n;({reviewItems,analysisPackage,analysisZip})',{Blob,TextEncoder})
const build={path:'Private/target',status:'개발·AI',allocated:8,logical:40,errors:0,skipped:0,evidence:'private<script>'}
const scan={scope:'project:Private',device:'private-device',method:'private-method',at:Date.now(),
  rows:[],total:['private',8,40,1,0,0],diagnosis:{findings:[build],inventory:true,apps:['private.app'],inventoryErrors:0}}
const records=[{...scan,device:'other'},{...scan,scope:'other'},{...scan,method:'other'},{...scan,at:scan.at+1},
  ...Array.from({length:16},(_,i)=>({...scan,at:scan.at-i*86400000}))]
const pack=(mode,opts={})=>analysisPackage(scan,reviewItems(scan),new Set([build.path]),records,{mode,...opts})
const extras={paths:true,project:true,history:true,inventory:true,summary:true}
for(const mode of ['chat','local','invalid']) {
  const p=pack(mode,extras)
  assert.equal(p.hasPaths,false)
  assert.doesNotMatch(JSON.stringify(p.files),/private|<script/i)
  assert.equal(JSON.parse(p.files['application-inventory.json']).count,1)
  assert.deepEqual(JSON.parse(p.files['storage-history.json']).map(s=>s.daysBefore),Array.from({length:12},(_,i)=>i))
}
assert.match(pack('chat').prompt,/파일 접근은 금지/)
assert.match(pack('local').prompt,/링크를 따라가지/)
assert.equal(pack('deep',{paths:true}).hasPaths,false)
const deep=pack('deep',extras)
assert.match(deep.prompt,/승인 전/)
assert.deepEqual(Object.keys(deep.files).filter(n=>deep.files[n].includes(build.path)),['residue-candidates.json'])
assert.throws(()=>analysisZip({'../unsafe.json':'x'}))
const folder=mkdtempSync('target/zip-')
try {
  for(const p of [pack('chat'),deep]) {
    const path=folder+'/sample.zip'
    writeFileSync(path,Buffer.from(await analysisZip(p.files).arrayBuffer()))
    const unzip=(...args)=>execFileSync('/usr/bin/unzip',args,{encoding:'utf8'})
    unzip('-t',path)
    assert.equal(Object.keys(p.files).length,p.hasPaths?10:8)
    for(const [name,text] of Object.entries(p.files))assert.equal(unzip('-p',path,name),text)
  }
} finally {
  rmSync(folder,{recursive:true})
}
console.log('PASS permission modes, private fields, history isolation and exact ZIP contents')
