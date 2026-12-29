// Calendar arithmetic uses local dates converted to day numbers, including across DST.
function period(at, mode) {
  const d = new Date(at)
  const year = d.getFullYear(), month = d.getMonth()
  const day = Date.UTC(year, month, d.getDate()) / 86400000
  const iso = n => new Date(n * 86400000).toISOString().slice(0, 10)
  if (mode === 'month') return [year * 12 + month, iso(day).slice(0, 7)]
  if (mode === 'week') {
    const monday = day - (d.getDay() + 6) % 7
    return [Math.floor(monday / 7), iso(monday) + ' 주']
  }
  if (mode === 'scan') return [at, d.toLocaleString('ko-KR')]
  return [day, iso(day)]
}

function groupHistory(records) {
  const groups = new Map()
  for (const s of records.slice().sort((a,b) => b.at - a.at)) {
    const key = JSON.stringify([s.device, s.scope, s.method])
    if (!groups.has(key)) groups.set(key, [])
    groups.get(key).push(s)
  }
  return [...groups.values()]
}

function comparable(a,b) {
  return Number.isSafeInteger(a[1]) && Number.isSafeInteger(b[1]) &&
    a[4] === 0 && b[4] === 0 && a[5] === b[5]
}

function series(group, mode, metric, all = group) {
  const other = mode === 'scan' ? [] : [...new Set(all.filter(s =>
    s.device === group[0]?.device && (s.scope !== group[0].scope || s.method !== group[0].method)
  ).map(s => period(s.at,mode)[0]))]
  const points = []
  for (const s of group) {
    const [key,label] = period(s.at, mode)
    if (mode !== 'scan' && points.at(-1)?.key === key) {
      points.at(-1).count++
      continue
    }
    points.push({key,label,s,count:1,value:s.total[metric],delta:null})
  }
  for (const [i,p] of points.entries()) {
    const prev = points[i+1]
    if (!prev) { p.note = '첫 기록'; continue }
    const gap = mode === 'scan' ? 0 : Math.round(p.key-prev.key)-1
    if (gap > 0) {
      const changed = other.filter(k => k > prev.key && k < p.key).length
      const unit = {day:'일',week:'주',month:'개월'}[mode]
      p.note = [changed && '다른 조건 '+changed+unit, gap > changed && '기록 없음 '+(gap-changed)+unit].filter(Boolean).join(' · ')
      continue
    }
    if (p.s.segment !== prev.s.segment) { p.note = '중간 기록 읽기 실패'; continue }
    if (prev.s.at === p.s.at) { p.note = '시각 중복'; continue }
    p.before = prev.s
    if (!comparable(p.s.total,prev.s.total) || !Number.isSafeInteger(p.value) ||
        !Number.isSafeInteger(prev.value)) {
      p.note = p.s.total[5] !== prev.s.total[5] ? '제외 수 변경' : '부분 측정'
      continue
    }
    p.delta = p.value-prev.value
  }
  return points
}

function pathIndex(s) {
  const map = new Map()
  for (const row of s.rows) {
    // Ambiguous names (including lossy conversions) cannot identify a unique item.
    map.set(row[0], map.has(row[0]) ? null : row)
  }
  for (const f of s.diagnosis?.findings ?? []) {
    if (!map.has(f.path)) map.set(f.path,[f.path,f.allocated,f.logical,null,f.errors,f.skipped,null,f.category])
    else if (map.get(f.path)) map.set(f.path,[...map.get(f.path).slice(0,7),f.category])
  }
  return map
}

function drivers(point, metric) {
  if (!point.before || point.before.summaryOnly || point.s.summaryOnly) return []
  const prior = pathIndex(point.before), changes = []
  for (const [path,row] of pathIndex(point.s)) {
    const old = prior.get(path)
    if (!row || !old || !comparable(row, old) || row[6] !== old[6] ||
        !Number.isSafeInteger(row[metric]) || !Number.isSafeInteger(old[metric])) continue
    const delta = row[metric]-old[metric]
    if (delta > 0) changes.push({path,delta,from:old[metric],to:row[metric],category:row[7]})
  }
  changes.sort((a,b) => b.delta-a.delta || b.path.length-a.path.length)
  const nested = (a,b) => a === '.' || b.startsWith(a+'/')
  const top = []
  for (const c of changes) {
    if (top.some(x => nested(x.path,c.path) || nested(c.path,x.path))) continue
    c.detail = changes.find(x => x !== c && nested(c.path,x.path))
    top.push(c)
    if (top.length === 8) break
  }
  return top
}
