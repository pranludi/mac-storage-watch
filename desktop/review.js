const ideRoot='Library/Application Support/JetBrains'
const versionPattern=/^(?:IntelliJIdea|IdeaIC|DataGrip|WebStorm|Rider|PyCharmCE|PyCharm|CLion|GoLand|PhpStorm|RubyMine|Writerside|DataSpell|RustRover)20[0-9]{2}\.[0-9]{1,2}$/
function ageBand(scan,item) {
  const days=Math.floor((scan.at/1000-item.modified)/86400)
  if (!Number.isSafeInteger(item.modified) || !Number.isFinite(days) || days<0) return '미확인'
  const floor=[365,180,90,30].find(n=>days>=n)
  return floor ? floor+'일 이상' : '30일 미만'
}
const rules = new Map([
  ['.cargo/registry',['Cargo 레지스트리','의존성 재다운로드와 오프라인 빌드 가능 여부 확인']],
  ['.gradle/caches',['Gradle 캐시','실행 중인 빌드와 오프라인 의존성 확인']],
  ['Library/Caches/Homebrew',['Homebrew 캐시','설치 파일 재다운로드 가능 여부 확인']],
  ['Library/Developer/Xcode/DerivedData',['Xcode 빌드 데이터','빌드·인덱싱 재실행 시간과 사용자 산출물 확인']],
  ['Library/Caches/JetBrains',['JetBrains 캐시','IDE 자체 캐시 관리 기능과 인덱싱 비용 확인']],
  ['.npm/_cacache',['npm 콘텐츠 캐시','오프라인 패키지와 재다운로드 비용 확인']]
])

function reviewItems(scan) {
  if (scan.summaryOnly) return []
  const findings = scan.diagnosis?.findings ?? []
  const items = new Map(), duplicates = new Set()
  const put = f => {
    if (items.has(f.path)) duplicates.add(f.path)
    else items.set(f.path,f)
  }
  for (const f of findings) put(f)
  // Quick scans have no diagnostic findings. Never treat the entire npm home as cache.
  const seen = new Set()
  for (const [path,allocated,logical,,errors,skipped,directory] of scan.rows) {
    if (!rules.has(path)) continue
    if (seen.has(path)) duplicates.add(path)
    seen.add(path)
    if (!items.has(path) && directory && (scan.scope==='quick' ||
        scan.scope===path || (path==='.npm/_cacache' && ['diagnose','dev-ai'].includes(scan.scope)))) {
      put({path,allocated,logical,errors,skipped,status:'측정 경로',category:rules.get(path)[0]})
    }
  }
  return [...items.values()].map(f => {
    const {path,allocated,logical,status,errors,skipped} = f
    const item = {...f,risk:null,group:'보호',reason:f.protection || '소유자 및 보존 필요성 확인'}
    item.ide=path===ideRoot || path.startsWith(ideRoot+'/')
    const parts=path.slice(ideRoot.length+1).split('/')
    item.versioned=item.ide && versionPattern.test(parts[0]) && ['보호','잔여물 검토','판정 보류'].includes(status)
    item.plugin=item.versioned && parts.length===2 && parts[1]==='plugins' && f.category==='JetBrains · 플러그인'
    item.aiOnly=false
    item.age=ageBand(scan,f)
    if (duplicates.has(path) || path.includes('\uFFFD') || path.split('/').some(p=>!p||p==='..'||p==='.')) {
      item.reason = '경로 식별 불확실'
    } else if (status==='보호') {
      item.reason = item.ide ? f.protection+' · '+f.advice : f.evidence || item.reason
    } else if (errors!==0 || skipped!==0 || !Number.isSafeInteger(allocated) || allocated<0 ||
               !Number.isSafeInteger(logical) || logical<0 || status==='미측정·부분') {
      item.group = '보류'
      item.reason = '측정 누락 또는 제외 항목 포함 · 재측정 필요'
    } else if (item.plugin && allocated>0) {
      if (status==='잔여물 검토' && ['absent','different'].includes(f.key) && ['90일 이상','180일 이상','365일 이상'].includes(item.age)) {
        Object.assign(item,{group:'플러그인',risk:'높음',reason:'잔여물 검토 · '+f.protection+' · '+f.advice})
      } else {
        Object.assign(item,{group:'보류',aiOnly:true,reason:'설치·실행 근거 또는 변경 기간 확인 필요 · 예상 확보량 제외'})
      }
    } else if (!allocated || f.nested) {
      item.reason = f.nested ? '상위 항목에 포함된 경로' : '할당량 없음'
    } else if (['미확인 후보','설치 목록에서 사라짐'].includes(status)) {
      item.group = '보류'
      item.reason = '앱 이동·공유 데이터 가능 · 소유자 확인 필요'
    } else if (rules.has(path) && ['개발·AI','측정 경로'].includes(status)) {
      const [category,reason] = rules.get(path)
      Object.assign(item,{category,reason,group:'캐시',risk:'중간'})
    } else if (scan.scope.startsWith('project:') && status==='개발·AI' &&
               ['target','node_modules'].some(n=>path===scan.scope.slice(8)+'/'+n)) {
      Object.assign(item,{group:'빌드',risk:'높음',reason:'직접 수정한 파일, 의존성 잠금 파일과 재빌드 가능 여부 확인'})
    } else if (status==='설치 앱 일치' && /^Library\/Caches\/[^/]+$/.test(path)) {
      if (scan.diagnosis.inventoryErrors===0) {
        Object.assign(item,{group:'앱 캐시',risk:'높음',reason:'앱 자체 관리 기능과 오프라인 데이터 보존 여부 확인'})
      } else Object.assign(item,{group:'보류',reason:'설치 목록 불완전 · 소유자 재확인 필요'})
    }
    item.eligible = Boolean(item.risk)
    return item
  }).sort((a,b)=>(b.allocated??-1)-(a.allocated??-1))
}

function estimate(items,selected) {
  const roots = [], totals = {allocated:0,logical:0,count:0,overlap:0}
  const candidates = items.filter(i=>i.eligible && selected.has(i.path))
  for (const item of candidates.sort((a,b)=>a.path.length-b.path.length)) {
    if (roots.some(root=>item.path===root || item.path.startsWith(root+'/'))) {
      totals.overlap++
      continue
    }
    roots.push(item.path)
    totals.count++
    totals.allocated += item.allocated
    totals.logical += item.logical
  }
  return totals
}

function ageBandFromItem(i) {
  return ['30일 미만','30일 이상','90일 이상','180일 이상','365일 이상'].includes(i.age)?i.age:'미확인'
}
// No snapshot-provided text enters the shareable prompt.
function reviewPrompt(items,selected) {
  const rows = items.filter(i=>(i.eligible || i.aiOnly) && selected.has(i.path)).map((i,n)=>{
    if (i.plugin) {
      const signal = i.key==='partial_inventory'?'목록 불완전 · 표준 앱·Spotlight·프로세스·서비스 미발견':i.key==='absent'?'동일 제품 미발견':i.key==='different'?'다른 버전 감지':'설치 또는 실행 확인 불완전'
      return [n+1,'JetBrains 플러그인',Math.ceil(i.allocated/1048576)+' MiB','높음',i.aiOnly?'보류 · 확보량 제외':'검토 후보',signal,ageBandFromItem(i)].join(' | ')
    }
    const label = rules.get(i.path)?.[0] ?? (i.group==='빌드'?'프로젝트 빌드':'앱 캐시')
    return [n+1,label,Math.ceil(i.allocated/1048576)+' MiB',i.risk==='높음'?'높음':'중간','검토 후보','경로 기준',ageBandFromItem(i)].join(' | ')
  })
  if (!rows.length) return ''
  return [
    '아래 요약만 읽기 전용으로 검토해 줘. 도구 실행, 파일 접근·변경, 외부 전송 및 삭제 명령 제안은 하지 마.',
    '후보별 재생성 가능성, 활성 빌드와 오프라인 사용 위험, 확인할 질문과 도구 자체의 관리 방법을 표로 정리해 줘.',
    '근거가 부족하면 보류하고 할당량을 확보 가능량으로 단정하지 마.',
    '후보를 검토 가능·확인 필요·보존으로 나누고 중복 합산하지 마. 미변경 기간은 미사용 증거가 아니야.',
    'IDE는 다른 설치 위치와 버전, 실행 서비스, 사용자 제작 플러그인 및 재설치 가능성을 확인할 질문을 제시해 줘. 설정·작업 기록은 보존해.',
    '번호 | 유형 | 할당량(MiB 올림) | 위험 | 상태 | 근거 | 미변경 기간',...rows
  ].join('\n')
}
