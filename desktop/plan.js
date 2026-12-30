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
  $('prompt').value=reviewPrompt(items,chosen)
  $('selectPrompt').disabled=!$('prompt').value
  const totals=estimate(items,chosen)
  $('range').textContent=totals.count ? '0 B ~ '+size(totals.allocated) : '선택 없음'
  $('logical').textContent=size(totals.logical)
  $('reset').disabled=!chosen.size
  $('selected').textContent='선택 '+chosen.size+'건 · 합산 '+totals.count+'건 · 중복 제외 '+totals.overlap+'건'
  $('breakdown').textContent=['캐시','앱 캐시','빌드'].map(group=>{
    const sum=estimate(items.filter(i=>i.group===group),chosen)
    return sum.count ? group+' '+size(sum.allocated) : ''
  }).filter(Boolean).join('　·　')
}
function draw() {
  const list=$('items')
  list.replaceChildren()
  list.scrollTop=0
  $('filters').replaceChildren()
  const q=$('query').value.toLowerCase()
  let rows=[]
  for (const group of ['후보','선택','보류','보호']) {
    const subset=items.filter(i=>group==='후보'?i.eligible:group==='선택'?chosen.has(i.path):i.group===group)
    const b=add($('filters'),'button',group+' '+subset.length)
    b.setAttribute('aria-pressed',String(mode===group))
    b.onclick=()=>{mode=group;page=0;draw()}
    if (mode===group) rows=subset.filter(i=>[i.category,i.path,i.reason,i.status].some(x=>x?.toLowerCase().includes(q)))
  }
  page=Math.min(page,Math.max(0,Math.ceil(rows.length/20)-1))
  for (const item of rows.slice(page*20,page*20+20)) {
    const card=add(list,'article','')
    add(card,'b','할당 '+size(item.allocated)+'　/　논리 '+size(item.logical))
    if (item.eligible) {
      const label=add(card,'label','')
      const box=add(label,'input','')
      box.type='checkbox'
      box.checked=chosen.has(item.path)
      box.onchange=()=>{
        if (box.checked) chosen.add(item.path)
        else chosen.delete(item.path)
        update()
        if (mode==='선택') draw()
        else $('filters').children[1].textContent='선택 '+chosen.size
      }
      add(label,'span',item.category+' · 위험 '+item.risk)
    } else add(card,'span',item.category+' · '+item.status)
    add(card,'p','~/'+item.path)
    add(card,'div',item.reason)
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
      (item.modified!=null?' · 수정 '+new Date(item.modified*1000).toLocaleDateString('ko-KR'):''))
  }
  if (!rows.length) list.textContent='표시할 항목이 없습니다.'
  $('page').textContent=rows.length+'건 · '+(page+1)+' / '+Math.max(1,Math.ceil(rows.length/20))+'쪽'
  $('prev').disabled=!page
  $('next').disabled=(page+1)*20>=rows.length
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
  mode='후보'
  page=0
  $('query').value=''
  update()
  draw()
}
records.forEach((s,i)=>$('history').add(new Option(new Date(s.at).toLocaleString('ko-KR')+' · '+s.scope,i)))
$('history').onchange=loadReview
$('selectPrompt').onclick=()=>$('prompt').select()
$('reset').onclick=loadReview
$('query').oninput=()=>{page=0;draw()}
$('prev').onclick=()=>{page--;draw()}
$('next').onclick=()=>{page++;draw()}
loadReview()
