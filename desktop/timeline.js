const $ = id => document.getElementById(id)
const records = []
let invalid = 0
for (const tag of document.querySelectorAll('script[type="application/json"]')) {
  try {
    const s = JSON.parse(tag.textContent)
    if (s.schema !== 1 || !Number.isFinite(new Date(s.at).getTime()) || !s.device ||
        !s.method || !s.scope || !Array.isArray(s.total) || !Array.isArray(s.rows) ||
        !s.rows.every(r => Array.isArray(r) && typeof r[0] === 'string')) throw Error()
    s.segment = invalid
    records.push(s)
  } catch { invalid++ }
  tag.remove()
}
const groups = groupHistory(records)
const fmt = n => {
  if (n == null) return '비교 불가'
  const i = Math.min(4,Math.floor(Math.log2(Math.max(1,Math.abs(n)))/10))
  return (n/1024**i).toLocaleString('ko-KR',{maximumFractionDigits:2})+' '+['B','KiB','MiB','GiB','TiB'][i]
}
const signed = n => (n > 0 ? '+' : '')+fmt(n)
const time = s => new Date(s.at).toLocaleString('ko-KR')
const add = (parent,type,text,cls='') => {
  const el = document.createElement(type)
  el.textContent = text
  el.className = cls
  parent.append(el)
  return el
}
const limit = () => Math.max(1,Math.round(+$('threshold').value || 1024))*1048576
let mode = 'day'
function inspect(p,metric,button) {
  document.querySelector('#points .selected')?.classList.remove('selected')
  button.classList.add('selected')
  $('interval').textContent = (p.before ? time(p.before)+' → ' : '')+time(p.s)+'　·　'+(p.note || signed(p.delta))
  const list = $('drivers')
  list.replaceChildren()
  $('quality').textContent = ''
  if (!p.before) {
    $('quality').textContent = '인접한 두 기간의 기록이 필요합니다. 같은 기간 안의 변화는 스캔별로 확인하세요.'
    return
  }
  if (p.before.summaryOnly || p.s.summaryOnly) {
    $('quality').textContent = '상세 이력 한도 초과 · 기간 합계만 표시합니다.'
    return
  }
  const changes = drivers(p,metric)
  $('quality').textContent = (p.delta == null ? '총량 비교 보류 · 개별 경로만 참고하세요. ' : '')+
    (p.s.omitted || p.before.omitted ? '일부 하위 경로가 생략됐습니다. ' : '')+
    (changes.length ? '' : '비교 가능한 공통 경로에서 증가를 확인하지 못했습니다.')
  for (const c of changes) {
    const card = add(list,'article','')
    add(card,'b',signed(c.delta),c.delta >= limit() ? 'hot' : '')
    add(card,'div',c.path)
    add(card,'p',(c.category ? c.category+' · ' : '')+fmt(c.from)+' → '+fmt(c.to))
    if (c.detail) add(card,'small','하위 증가　'+c.detail.path+'　'+signed(c.detail.delta))
  }
}
function render() {
  if (!groups.length) return
  const group = groups[+$('group').value], metric = +$('metric').value
  const points = series(group,mode,metric,records)
  const unit = {day:'일별',week:'주별 · 월요일 시작',month:'월별',scan:'스캔별'}
  for (const key in unit) $(key).setAttribute('aria-pressed',String(key === mode))
  $('conditions').textContent = group[0].method+' · 기기 '+group[0].device.slice(0,8)
  $('range').textContent = unit[mode]+' · '+Intl.DateTimeFormat().resolvedOptions().timeZone+' · '+points.length+'개 기록 구간 · '+group.filter(s=>s.summaryOnly).length+'건은 요약만 제공'
  const top = points.reduce((best,p) => p.delta > (best?.delta ?? 0) ? p : best,null)
  const threshold = limit()
  $('latest').textContent = points[0].value == null ? '미측정' : fmt(points[0].value)
  $('change').textContent = signed(points[0].delta)
  $('peak').textContent = top ? signed(top.delta) : points.some(p=>p.delta!=null) ? '증가 없음' : '비교 불가'
  $('alerts').textContent = points.some(p=>p.delta!=null) ? points.filter(p=>p.delta >= threshold).length+'건' : '비교 불가'
  const max = points.reduce((n,p)=>Math.max(n,p.value ?? 0),1)
  const list = $('points')
  list.replaceChildren()
  list.scrollTop = 0
  const focus = top || points.find(p=>p.before) || points[0]
  for (const p of points) {
    const partial = p.s.total[4] || p.value == null
    const button = add(list,'button','',partial ? 'row partial' : 'row')
    add(button,'span',p.label+(p.count>1?' · '+p.count+'회':'')+(partial?' · 부분':''))
    add(button,'span','','bar').style.width = (p.value || 0)*100/max+'%'
    add(button,'span',p.value == null ? '미측정' : fmt(p.value))
    const alert = p.delta >= threshold
    add(button,'span',p.note || (alert ? '급증 ' : '')+signed(p.delta),alert?'hot':'')
    button.onclick = () => inspect(p,metric,button)
    if (p === focus) button.onclick()
  }
}
$('coverage').textContent = '저장 기록 '+records.length+'건 · 측정 조건 '+groups.length+'개 · 읽기 실패 '+invalid+'건'+(invalid?' · 누락된 기록이 있어 해석에 주의하세요.':'')
groups.forEach((g,i) => $('group').add(new Option((i+1)+'. '+g[0].scope+' · '+g.length+'회',i)))
for (const key of ['day','week','month','scan']) $(key).onclick = () => { mode = key; render() }
$('group').onchange = $('metric').onchange = render
$('threshold').onchange = () => {
  $('threshold').value = limit()/1048576
  render()
}
if (groups.length && series(groups[0],'day',1).length === 1) mode = 'scan'
render()
