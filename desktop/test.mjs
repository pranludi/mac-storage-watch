import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'
import assert from 'node:assert/strict'
const src=['diagnosis','report'].map(name=>readFileSync(new URL('./'+name+'.js',import.meta.url),'utf8')).join('\n')
const rows=[['a',100,1,1,0,0,true],['a/<img>',100,1,1,0,0,false],['missing',null,null,null,1,0,false]]
const sample={rows,scope:'a',method:'v1',device:'x',total:['',100,1,1,0,0],visited:3,ms:2,at:1}
const scans=process.argv[2]?JSON.parse(readFileSync(process.argv[2],'utf8').split('type="application/json">')[1].split('</script>')[0]):[sample,sample]
class Element {
 value=0
 list=[]
 add(x){this.list.push(x)}
 replaceChildren(){this.list=[]}
 insertRow(){const r=new Element();this.list.push(r);return r}
 insertCell(){return this.insertRow()}
 append(e){this.list.push(e)}
}
const elements={}
const get=id=>elements[id]??=new Element()
get('metric').value=1
const ctx={scans,document:{getElementById:get,createElement:()=>new Element()},Option:class{}}
runInNewContext(src,ctx)
assert.equal(get('history').list.length,scans.length)
assert.ok(get('rows').list.length)
if(!process.argv[2]){
 assert.equal(get('delta').textContent,'0 B')
 assert.equal(get('rows').list.length,2)
 get('rows').list[0].list[0].list[0].onclick()
 assert.equal(get('rows').list.length,1)
 assert.equal(get('rows').list[0].list[0].textContent,'a/<img>')
 get('query').value='missing';get('query').oninput()
 assert.equal(get('rows').list[0].list[2].textContent,'미측정')
}
console.log(scans.length,get('allocated').textContent,get('state').textContent)
if(!process.argv[2]){
 const delta=ctx.difference
 for(const change of [{method:'v2'},{device:'other'},{total:['',0,0,0,1,0]},{total:['',0,0,0,0,1]}]){
  assert.equal(delta(sample,{...sample,...change}),'비교 불가')
 }
 assert.equal(delta(sample,{...sample,total:['',80,80,1,0,0]}),'+20 B')
 get('back').onclick()
 assert.equal(get('rows').list.length,2)
 get('min').value=1
 get('min').oninput()
 assert.equal(get('rows').list.length,0)
 get('back').onclick()
 get('sort').onclick()
 assert.equal(get('rows').list[0].list[0].textContent,'missing')
}

const unsafeName='</script><img src=x>'
const diagnosis={
 inventory:true,inventoryErrors:0,apps:[{name:unsafeName,id:'org.example.a',version:'1',path:'Example.app'}],
 findings:Array.from({length:26},(_,i)=>({
  path:'test/'+i, status:i?'개발·AI':'설치 앱 일치',key:'org.example.a',category:'테스트',allocated:i,logical:i,
  errors:0,skipped:0,evidence:'fixture',advice:'보존',protection:'테스트',confidence:'낮음'
 }))
}
assert.equal(ctx.diagnosticRows(diagnosis,'inventory','example').length,1)
assert.equal(ctx.diagnosticRows(diagnosis,'개발·AI','').length,25)
assert.equal(ctx.diagnosticRows(diagnosis,'all','')[0].allocated,25)
assert.equal(ctx.diagnosticRows(diagnosis,'all','no-such-folder').length,0)
ctx.scans.unshift({...sample,diagnosis})
get('history').value=0
ctx.selectScan()
assert.equal(get('findings').list.length,5)
get('diagnosisSize').value='all'
get('diagnosisSize').onchange()
assert.equal(get('findings').list.length,26)
get('diagnosisSize').value='25'
get('diagnosisSize').onchange()
assert.equal(get('findings').list.length,25)
get('diagnosisNext').onclick()
assert.equal(get('findings').list.length,1)
get('diagnosisFilter').value='inventory'
get('diagnosisFilter').onchange()
assert.equal(get('findings').list[0].list[0].textContent,unsafeName+' · 1')
diagnosis.findings.push({...diagnosis.findings[0],key:'org.example.app'})
get('findings').list[0].list.at(-1).onclick()
assert.equal(get('diagnosisFilter').value,'설치 앱 일치')
assert.equal(get('findings').list.length,1)
console.log('PASS diagnostic filters, pagination, inventory links and literal text')
