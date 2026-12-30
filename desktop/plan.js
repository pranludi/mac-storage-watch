const $ = id => document.getElementById(id)
const records = [], chosen = new Set()
let failed=0, items=[], page=0, mode='후보'
for (const tag of document.querySelectorAll('script[type="application/json"]')) {
  try {
    const s=JSON.parse(tag.textContent)
    if (s.schema!==1 || !Number.isSafeInteger(s.at) || typeof s.scope!=='string' ||
        !Array.isArray(s.total) || !Array.isArray(s.rows) || !s.rows.every(r=>Array.isArray(r)) ||
        !(s.diagnosis?.findings ?? []).every(f=>typeof f.path==='string')) throw Error()
    records.push(s)
  } catch { failed++ }
  tag.remove()
}
function size(n) {
  if (!Number.isSafeInteger(n)) return '미측정'
  const i=Math.min(4,Math.floor(Math.log2(Math.max(1,n))/10))
  return (n/1024**i).toLocaleString('ko-KR',{maximumFractionDigits:2})+' '+['B','KiB','MiB','GiB','TiB'][i]
}
function add(parent,tag,text) {
  const el=document.createElement(tag)
  el.textContent=text
  parent.append(el)
  return el
}
function update() {
  refreshPackage()
  $('selectPrompt').disabled=!$('prompt').value
  const totals=estimate(items,chosen)
  $('range').textContent=totals.count ? '0 B ~ '+size(totals.allocated) : chosen.size?'합산 대상 없음':'선택 없음'
  $('logical').textContent=size(totals.logical)
  $('reset').disabled=!chosen.size
  $('selected').textContent='선택 '+chosen.size+'건 · AI 전용 '+items.filter(i=>i.aiOnly&&chosen.has(i.path)).length+'건 · 합산 '+totals.count+'건 · 중복 제외 '+totals.overlap+'건'
  $('breakdown').textContent=['캐시','앱 캐시','빌드','플러그인'].map(group=>{
    const sum=estimate(items.filter(i=>i.group===group),chosen)
    return sum.count ? group+' '+size(sum.allocated) : ''
  }).filter(Boolean).join('　·　')
}
function draw() {
  const list=$('items')
  list.replaceChildren()
  $('filters').replaceChildren()
  const q=$('query').value.toLowerCase()
  let rows=[]
  for (const group of ['후보','선택','보류','보호','플러그인','JetBrains']) {
    const subset=items.filter(i=>group==='후보'?i.eligible:group==='선택'?chosen.has(i.path):
      group==='플러그인'?i.plugin:group==='JetBrains'?i.ide:i.group===group)
    if (!subset.length && ['플러그인','JetBrains'].includes(group)) continue
    const b=add($('filters'),'button',group+' '+subset.length)
    b.setAttribute('aria-pressed',String(mode===group))
    b.onclick=()=>{mode=group;page=0;draw()}
    if (mode===group) rows=subset.filter(i=>[i.category,i.path,i.reason,i.status,i.evidence].some(x=>x?.toLowerCase().includes(q)))
  }
  const perPage=$('pageSize').value==='all'?Math.max(rows.length,1):Number($('pageSize').value)||5
  page=Math.min(page,Math.max(0,Math.ceil(rows.length/perPage)-1))
  for (const item of rows.slice(page*perPage,(page+1)*perPage)) {
    const card=add(list,'article','')
    add(card,'b','할당 '+size(item.allocated)+'　/　논리 '+size(item.logical))
    if (item.eligible || item.aiOnly) {
      const label=add(card,'label','')
      const box=add(label,'input','')
      box.type='checkbox'
      box.checked=chosen.has(item.path)
      box.onchange=()=>{
        if (box.checked) chosen.add(item.path)
        else chosen.delete(item.path)
        clearPrivateOptions()
        update()
        if (mode==='선택') draw()
        else $('filters').children[1].textContent='선택 '+chosen.size
      }
      add(label,'span',(item.plugin?item.path.split('/').at(-2)+' · 플러그인':item.category)+(item.aiOnly?' · 보류 · AI 검토만': ' · 위험 '+item.risk))
    } else add(card,'span',item.category+' · '+item.status)
    add(card,'p','~/'+item.path)
    add(card,'div',item.reason)
    if (item.ide && item.evidence && item.evidence!==item.reason) add(card,'div',item.evidence+' · 확신도 '+item.confidence)
    if (item.eligible && ['.gradle/caches','.cargo/registry'].includes(item.path)) {
      const data=records[+$('history').value].diagnosis?.archives
      const files=Array.isArray(data) ? data.filter(r=>Array.isArray(r) && r[0]===item.path) : []
      if (files.length) {
        const box=add(card,'details','')
        add(box,'summary','패키지 파일 검토 · 할당량 상위 '+files.length+'개')
        add(box,'p','상위 합계에 포함됩니다. 사용 여부와 재다운로드 가능성을 확인하기 전에는 보존하세요. 개별 파일을 직접 지우지 마세요.')
        for (const [,path,n] of files) add(box,'div',size(n)+' · ~/'+path)
      } else add(card,'p',data?'조건에 맞는 패키지 파일 없음':'파일 목록은 새 통합 진단 또는 개발·AI 진단이 필요합니다.')
    }
    add(card,'small','오류 '+item.errors+' · 제외 '+item.skipped+
      (item.modified!=null?(item.versioned?' · 최신 파일 수정 ':' · 수정 ')+new Date(item.modified*1000).toLocaleDateString('ko-KR'):''))
  }
  if (!rows.length) list.textContent='표시할 항목이 없습니다.'
  $('page').textContent=rows.length+'건 · '+(page+1)+' / '+Math.max(1,Math.ceil(rows.length/perPage))+'쪽'
  $('prev').disabled=!page
  $('next').disabled=(page+1)*perPage>=rows.length
}
function loadReview() {
  const s=records[+$('history').value]
  if (!s) { $('coverage').textContent='사용 가능한 기록 없음 · 읽기 실패 '+failed+'건'; return }
  items=reviewItems(s)
  $('coverage').textContent='스냅샷 기준 · 오류 '+s.total[4]+' · 제외 '+s.total[5]+' · 기록 읽기 실패 '+failed+
    '건 · '+(s.total[4]?'부분 측정 · ':'')+'기록 시점 이후의 변경은 반영되지 않습니다.'
  $('note').textContent=s.summaryOnly?'요약 전용 기록 · 경로 분석 불가':!items.length?
    '통합 진단이나 프로젝트 빌드 기록을 선택하세요.':'완전히 측정된 지정 경로만 선택할 수 있습니다. 보류·보호 항목은 합산하지 않습니다.'
  $('potential').textContent=items.some(i=>i.eligible)?size(estimate(items,new Set(items.map(i=>i.path))).allocated):'후보 없음'
  chosen.clear()
  resetOptions()
  const plugins=items.filter(i=>i.plugin)
  const root=items.find(i=>i.path===ideRoot)
  $('ide').hidden=!plugins.length
  const total=rows=>size(rows.reduce((sum,i)=>sum+(i.allocated??0),0))
  $('ideSummary').textContent='IDE 데이터 '+size(root?.allocated)+'　·　플러그인 '+plugins.length+'개 폴더 '+total(plugins)+
    '　·　검토 후보 '+total(plugins.filter(i=>i.eligible))+'　·　보류 '+total(plugins.filter(i=>i.group==='보류'))+
    '　·　보호 '+total(plugins.filter(i=>i.group==='보호'))
  if (plugins.length) $('note').textContent='플러그인만 별도 집계합니다. 보류 항목의 AI 검토 선택은 예상 확보량에 포함되지 않습니다.'
  mode=s.scope==='jetbrains'?(plugins.length?'플러그인':'JetBrains'):'후보'
  if (!items.some(i=>i.ide) && mode==='JetBrains') mode='후보'
  page=0
  $('query').value=''
  update()
  draw()
}
records.forEach((s,i)=>$('history').add(new Option(new Date(s.at).toLocaleString('ko-KR')+' · '+s.scope,i)))
$('history').onchange=loadReview
$('selectPrompt').onclick=()=>$('prompt').select()
$('reset').onclick=loadReview
$('pageSize').onchange=()=>{page=0;draw()}
$('query').oninput=()=>{page=0;draw()}
$('prev').onclick=()=>{page--;draw()}
$('next').onclick=()=>{page++;draw()}
// Invalidate previously reviewed content whenever selection, mode or consent changes.
const options=['tools','summary','inventory','includeHistory','product','paths','project']
let pending=null
function clearPrivateOptions() {
  for (const id of ['product','paths','project']) $(id).checked=false
}
function resetOptions() {
  $('agentMode').value='chat'
  for (const id of options) $(id).checked=false
}
function refreshPackage() {
  pending=null
  $('approve').checked=false
  $('savePackage').disabled=true
  $('previewArea').hidden=true
  $('previewFiles').replaceChildren()
  $('saveResult').textContent=''
  const scan=records[+$('history').value],mode=$('agentMode').value
  $('agentGuide').textContent=agentModes.get(mode).guide
  $('paths').disabled=mode==='chat'
  $('project').disabled=mode!=='deep'||!$('paths').checked||!scan.scope.startsWith('project:')
  $('product').disabled=!items.some(i=>i.plugin && chosen.has(i.path))
  $('inventory').disabled=!scan.diagnosis?.inventory
  $('includeHistory').disabled=!scan.method||!scan.device
  for (const id of options) if ($(id).disabled) $(id).checked=false
  const settings={mode}
  for (const id of options) settings[id==='includeHistory'?'history':id]=$(id).checked
  const pack=analysisPackage(scan,items,chosen,records,settings,failed)
  $('prompt').value=pack?.prompt??''
  $('notice').textContent=pack?pack.notices:'검토 후보 또는 AI 검토 전용 항목을 먼저 선택하세요.'
  $('notice').className=pack?.hasPaths||settings.product?'hot':''
  $('preview').disabled=!pack
  $('fileCount').textContent=pack?Object.keys(pack.files).length+'개 파일 · 선택 '+chosen.size+'건':''
  $('preview').onclick=()=>{
    if (!pack) return
    pending=pack
    $('approve').checked=false
    $('savePackage').disabled=true
    $('previewFiles').replaceChildren()
    for (const [name,text] of Object.entries(pack.files)) {
      const box=add($('previewFiles'),'details','')
      add(box,'summary',name)
      add(box,'pre',text)
      box.open=name==='residue-candidates.json'
    }
    $('previewArea').hidden=false
  }
}
$('agentMode').onchange=()=>{clearPrivateOptions();refreshPackage()}
for (const id of options) $(id).onchange=refreshPackage
$('approve').onchange=()=>{$('savePackage').disabled=!pending||!$('approve').checked}
$('savePackage').onclick=()=>{
  if (!pending||!$('approve').checked) return
  try {
    const url=URL.createObjectURL(analysisZip(pending.files))
    const a=document.createElement('a')
    a.href=url
    a.download='MacStorageWatch-Analysis'+(pending.hasPaths?'-PRIVATE':'')+'.zip'
    a.click()
    setTimeout(()=>URL.revokeObjectURL(url),30000)
    $('saveResult').textContent='브라우저에 저장을 요청했습니다. 다운로드 목록에서 확인하세요.'
  } catch {
    $('saveResult').textContent='저장 요청 실패 · 포함 자료나 항목 수를 줄여 다시 시도하세요.'
  }
}
if (!records.length) $('package').hidden=true
loadReview()
