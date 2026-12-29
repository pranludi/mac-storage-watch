import assert from 'node:assert/strict'
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {randomUUID} from 'node:crypto'
import {join,resolve} from 'node:path'
import {runInNewContext} from 'node:vm'

const src = readFileSync(new URL('./trends.js',import.meta.url),'utf8')
const api = runInNewContext(src+'\n;({period,series,groupHistory,drivers})')
const {period,series,groupHistory,drivers} = api
const at = (day,hour=12) => new Date(day+'T'+hour+':00:00').getTime()
const GiB = 1024**3
const row = (path,n) => [path,n*GiB,n*GiB*2,1,0,0,true,null]
const sample = (day,n,hour) => ({
  schema:1,device:'fixture',method:'example-v1',scope:'Example',at:at(day,hour),
  total:row('',n),rows:[row('Example',n),row('Example/cache',n-1),row('Example/cache/build',n/2)]
})
const a = sample('2024-01-01',5,18), b = sample('2023-12-31',2)
const same = sample('2024-01-01',3)
const [group] = groupHistory([b,a,same])
for (const mode of ['day','week','month']) {
  const points = series(group,mode,1)
  assert.equal(points.length,2)
  assert.equal(points[0].count,2)
  assert.equal(points[0].delta,3*GiB)
  assert.equal(series(group,mode,2)[0].delta,6*GiB)
  const list = drivers(points[0],1)
  assert.equal(list.length,1)
  assert.equal(list[0].path,'Example/cache')
  assert.equal(list[0].detail.path,'Example/cache/build')
  assert.equal(series([sample('2024-03-01',9),b],mode,1)[0].delta,null)
}
assert.equal(series(group,'scan',1)[0].delta,2*GiB)
assert.equal(series([sample('2024-03-01',2),sample('2024-02-29',4)],'day',1)[0].delta,-2*GiB)
assert.equal(period(at('2024-03-11'),'day')[0]-period(at('2024-03-10'),'day')[0],1)
assert.equal(groupHistory([a,{...a,device:'other'},{...a,scope:'other'},{...a,method:'excluded'}]).length,4)
for (const i of [4,5]) {
  const partial = structuredClone(a)
  partial.total[i]++
  partial.rows.forEach(r=>r[i]++)
  assert.equal(series([partial,b],'day',1)[0].delta,null)
  assert.equal(drivers(series([partial,b],'day',1)[0],1).length,0)
}
assert.equal(drivers({s:a,before:{...b,summaryOnly:true}},1).length,0)
assert.equal(drivers({s:a,before:{...b,rows:[]}},1).length,0)

const later = sample('2024-01-04',9)
const other = {...sample('2024-01-03',2),scope:'other'}
assert.equal(series([later,a],'day',1,[later,other,a])[0].note,'다른 조건 1일 · 기록 없음 1일')
assert.equal(series([{...a,segment:1},b],'day',1)[0].delta,null)

const home = mkdtempSync(resolve('target/trends-'))
const dir = join(home,'Library/Application Support/MacStorageWatch-Rust')
try {
  const cases = [a,b,same,...Array.from({length:13},(_,i)=>sample('2023-12-'+(10+i),2))]
  for (const s of cases) {
    const folder = join(dir,s.at+'-'+randomUUID())
    mkdirSync(folder,{recursive:true})
    writeFileSync(join(folder,'snapshot.json'),JSON.stringify(s))
  }
  execFileSync('target/release/storage-cli',['trends','--no-open'],{env:{HOME:home}})
  const file = join(dir,'trends.html')
  const html = readFileSync(file,'utf8')
  const tags = [...html.matchAll(/<script type="application\/json">([\s\S]*?)<\/script>/g)]
  assert.equal(tags.length,cases.length)
  const elements = new Map()
  const element = () => ({
    value:0,children:[],style:{},classList:{add(){},remove(){}},
    setAttribute(){},add(){},append(x){this.children.push(x)},replaceChildren(){this.children=[]}
  })
  const getElementById = id => {
    if (!elements.has(id)) elements.set(id,element())
    return elements.get(id)
  }
  const document = {getElementById,createElement:element,querySelector:()=>null,
    querySelectorAll:()=>tags.map(t=>({textContent:t[1],remove(){}}))}
  const get = getElementById
  get('metric').value=1
  runInNewContext(html.split('<script>')[1].split('</script>')[0],{document,Option:class{}})
  for (const id of ['day','week','month']) {
    get(id).onclick()
    assert.equal(get('change').textContent,'+3 GiB')
    assert.equal(get('alerts').textContent,'1건')
    assert.equal(get('drivers').children.length,1)
  }
  get('threshold').value=3073
  get('threshold').onchange()
  assert.equal(get('alerts').textContent,'0건')
  get('metric').value=2
  get('metric').onchange()
  assert.equal(get('alerts').textContent,'1건')
  assert.equal(get('change').textContent,'+6 GiB')
  console.log('PASS calendar boundaries, gaps, coverage, ranking, 16-snapshot report, threshold and metric')
} finally {
  rmSync(home,{recursive:true})
}
