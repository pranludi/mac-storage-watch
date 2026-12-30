import assert from 'node:assert/strict'
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {randomUUID} from 'node:crypto'
import {join,resolve} from 'node:path'
import {runInNewContext} from 'node:vm'

const src=['review','package','zip'].map(n=>readFileSync(new URL('./'+n+'.js',import.meta.url),'utf8')).join('\n')
const {reviewItems,estimate,analysisPackage}=runInNewContext(src+'\n;({reviewItems,estimate,analysisPackage})')
const reviewPrompt=(items,selected)=>analysisPackage(sample,items,selected,[],{mode:'chat',tools:true})?.prompt??''
const cache={path:'.gradle/caches',allocated:1024,logical:8192,errors:0,skipped:0,status:'개발·AI'}
const app={...cache,path:'Library/Caches/org.example.app',status:'설치 앱 일치',category:'앱 캐시'}
const sample={schema:1,at:1,scope:'diagnose',rows:[],total:['',1024,8192,1,1,2],
  diagnosis:{inventoryErrors:0,findings:[cache,app]}}
const classify=(f,opts={})=>reviewItems({...sample,diagnosis:{findings:[f],...opts}})[0]
for (const change of [{errors:1},{skipped:1},{allocated:null},{allocated:-1},{logical:null},
  {nested:true},{status:'보호'},{status:'설치 목록에서 사라짐'},{status:'미확인 후보'},
  {path:'.npm'},{path:'.ollama/models'},{path:'Library/Application Support/Example'},
  {path:'Library/Containers/Example'},{path:'Library/Caches/../Secrets'}]) {
  assert.equal(classify({...cache,...change}).eligible,false)
}
assert.equal(classify(app,{inventoryErrors:1}).group,'보류')
assert.equal(classify(app,{inventoryErrors:0}).eligible,true)
assert.equal(classify(cache,{findings:[cache,cache]}).eligible,false)
assert.equal(reviewItems({...sample,summaryOnly:true}).length,0)
const project={...sample,scope:'project:Example',diagnosis:{findings:['Example/target','Example/node_modules','Other/target'].map(path=>({...cache,path}))}}
assert.equal(reviewItems(project).filter(i=>i.eligible).length,2)
const quick={schema:1,at:2,scope:'quick',total:sample.total,rows:[['.cargo/registry',1024,2048,1,0,0,true]]}
assert.equal(reviewItems(quick)[0].eligible,true)
const overlapping=['a','a/sub','ab','ab'].map(path=>({...cache,eligible:true,path}))
const totals=estimate(overlapping,new Set(['a','ab','a/sub']))
assert.equal(totals.allocated,2048)
assert.equal(totals.logical,16384)
assert.equal(totals.overlap,2)
assert.equal(estimate([classify({...cache,skipped:1})],new Set([cache.path])).allocated,0)

const prompt=reviewPrompt(reviewItems(sample),new Set([cache.path,app.path]))
assert.match(prompt,/Gradle/)
assert.doesNotMatch(prompt,/org.example|Library|\.gradle|\//)
assert.equal(reviewPrompt(reviewItems(sample),new Set()),'')
sample.diagnosis.archives=[[cache.path,'.gradle/caches/example.jar',1024]]
const home=mkdtempSync(resolve('target/review-'))
try {
  const dir=join(home,'Library/Application Support/MacStorageWatch-Rust')
  for (const s of [sample,quick]) {
    const folder=join(dir,s.at+'-'+randomUUID())
    mkdirSync(folder,{recursive:true})
    writeFileSync(join(folder,'snapshot.json'),JSON.stringify(s))
  }
  execFileSync('target/release/storage-cli',['review','--no-open'],{env:{HOME:home}})
  const html=readFileSync(join(dir,'review.html'),'utf8')
  const tags=[...html.matchAll(/<script type="application\/json">([\s\S]*?)<\/script>/g)]
  assert.equal(tags.length,2)
  const element=()=>({children:[],value:0,add(){},setAttribute(){},append(x){this.children.push(x)},replaceChildren(){this.children=[]}})
  const elements={}
  const get=id=>elements[id]??=element()
  const document={getElementById:get,createElement:element,querySelectorAll:()=>tags.map(t=>({textContent:t[1],remove(){}}))}
  runInNewContext(html.split('<script>')[1].split('</script>')[0],{document,Option:class{}})
  assert.equal(get('range').textContent,'선택 없음')
  const box=get('items').children[0].children[1].children[0]
  box.checked=true
  box.onchange()
  assert.equal(get('range').textContent,'0 B ~ 1 KiB')
  assert.equal(get('logical').textContent,'2 KiB')
  assert.doesNotMatch(get('prompt').value,/Cargo/)
  get('tools').checked=true
  get('tools').onchange()
  assert.match(get('prompt').value,/Cargo/)
  get('preview').onclick()
  assert.equal(get('previewFiles').children.length,8)
  assert(get('savePackage').disabled)
  get('approve').checked=true
  get('approve').onchange()
  assert(!get('savePackage').disabled)
  get('history').value=1
  get('history').onchange()
  assert.equal(get('range').textContent,'선택 없음')
  assert.equal(get('potential').textContent,'2 KiB')
  assert.equal(get('prompt').value,'')
  assert(get('savePackage').disabled && get('previewArea').hidden && !get('approve').checked)
  assert.match(JSON.stringify(get('items').children),/example.jar/)
  get('query').value='Gradle'
  get('query').oninput()
  assert.equal(get('items').children.length,1)
  console.log('PASS coverage, risk, overlap, simulated selection, search and snapshot isolation')
} finally {
  rmSync(home,{recursive:true})
}

const now=Date.UTC(2026,1,1)
const plugin={...cache,category:'JetBrains · 플러그인',nested:true,modified:now/1000-100*86400,
  path:'Library/Application Support/JetBrains/Rider2025.1/plugins',status:'판정 보류',key:'partial_inventory',evidence:'<private>',protection:'private',advice:'private'}
const ideItems=f=>reviewItems({...sample,at:now,scope:'jetbrains',diagnosis:{findings:[f]}})
const choice=new Set([plugin.path])
const held=ideItems(plugin)
assert.equal(held[0].aiOnly,true)
assert.equal(estimate(held,choice).allocated,0)
const request=reviewPrompt(held,choice)
assert.match(request,/보류 · 확보량 제외/)
assert.match(request,/목록 불완전/)
assert.match(request,/90일 이상/)
assert.doesNotMatch(request,/private|Rider|2025|Library|\//)
const old={...plugin,key:'different',status:'잔여물 검토'}
assert.equal(estimate(ideItems(old),choice).allocated,1024)
for(const change of [{key:'uncertain'},{modified:now/1000},{modified:null},{errors:1},{skipped:1},{status:'보호'},{path:plugin.path+'/child'}]){
  assert.equal(ideItems({...old,...change})[0].eligible,false)
}
assert.equal(reviewPrompt(ideItems({...plugin,status:'보호'}),choice),'')
console.log('PASS JetBrains evidence, age limits, AI-only selection and redaction')

const fixture={...sample,scope:'jetbrains',at:now,diagnosis:{findings:Array.from({length:9},(_,n)=>({
  ...plugin,path:plugin.path.replace('2025.1','2025.'+(n+1))
}))}}
const elements={}
const get=id=>elements[id]??={value:0,children:[],add(){},setAttribute(){},append(e){this.children.push(e)},replaceChildren(){this.children=[]}}
let index=0
const document={getElementById:get,createElement:()=>get('node'+index++),
  querySelectorAll:()=>[{textContent:JSON.stringify(fixture),remove(){}}]}
runInNewContext(src+'\n'+readFileSync(new URL('./plan.js',import.meta.url),'utf8'),{document,Option:class{}})
assert.equal(get('items').children.length,5)
const firstBox=()=>get('items').children[0].children[1].children[0]
firstBox().checked=true
firstBox().onchange()
assert.equal(get('range').textContent,'합산 대상 없음')
assert.match(get('prompt').value,/보류 · 확보량 제외/)
get('agentMode').value='local'
get('agentMode').onchange()
get('paths').checked=true
get('paths').onchange()
get('preview').onclick()
assert.match(JSON.stringify(get('previewFiles').children),/Rider/)
get('agentMode').value='chat'
get('agentMode').onchange()
assert(get('paths').disabled && !get('paths').checked && get('savePackage').disabled)
assert.equal(get('previewFiles').children.length,0)
assert.doesNotMatch(get('prompt').value,/Rider/)
get('next').onclick()
assert.equal(get('items').children.length,4)
get('prev').onclick()
assert(firstBox().checked)
get('pageSize').value='all'
get('pageSize').onchange()
assert.equal(get('items').children.length,9)
assert(firstBox().checked)
get('reset').onclick()
assert.equal(get('prompt').value,'')
console.log('PASS plugin page navigation, selection, show all and reset')
