const $=id=>document.getElementById(id)
// Snapshot strings are data only. No HTML interpolation or external actions.
let diagnosisPage=0

function diagnosticRows(d,group,query){
 const q=query.toLowerCase()
 const appView=group==='inventory'
 const source=appView?d.apps:d.findings
 return source.filter(f=>{
  if(group==='플러그인')return f.category==='JetBrains · 플러그인' && (!q||[f.path,f.evidence].some(x=>x?.toLowerCase().includes(q)))
  if(!appView && group && group!=='all' && f.status!==group)return false
  if(group==='설치 앱 일치'&&q.startsWith('='))return f.key.toLowerCase()===q.slice(1)
  return !q||[f.name,f.id,f.path,f.version,f.category,f.evidence,f.key,f.status].some(s=>s?.toLowerCase().includes(q))
 }).sort((a,b)=>appView?a.name.localeCompare(b.name):(b.allocated??-1)-(a.allocated??-1))
}
function drawDiagnosis(){
 const d=scan.diagnosis
 if(!d)return
 const mode=$('diagnosisFilter').value
 const list=diagnosticRows(d,mode,$('diagnosisQuery').value)
 const target=$('findings')
 target.replaceChildren()
 const limit=$('diagnosisSize').value
 const diagnosisSize=limit==='all'?Math.max(1,list.length):Number(limit)||5
 for(const f of list.slice(diagnosisPage*diagnosisSize,(diagnosisPage+1)*diagnosisSize)){
  const card=document.createElement('article')
  const line=(tag,text)=>{
   const node=document.createElement(tag)
   node.textContent=text
   card.append(node)
  }
  if(mode==='inventory'){
   line('b',f.name+' · '+(f.version||'버전 미확인'))
   line('p',f.id||'번들 ID 미확인')
   line('small',f.path)
   const linked=d.findings.filter(x=>x.status==='설치 앱 일치'&&x.key.toLowerCase()===f.id.toLowerCase())
   if(linked.length){
    const b=document.createElement('button')
    b.textContent='ID 일치 '+linked.length+'건 · '+bytes(linked.reduce((sum,x)=>sum+x.allocated,0))+' 보기'
    b.onclick=()=>{$('diagnosisFilter').value='설치 앱 일치';$('diagnosisQuery').value='='+f.id;resetDiagnosis()}
    card.append(b)
   }
  }else{
   line('b',f.category+'　·　'+f.status+(f.nested?'　·　상위 합계에 포함':''))
   line('span','할당 '+bytes(f.allocated)+'　/　논리 '+bytes(f.logical))
   line('p','~/'+f.path)
   line('div',f.evidence+'　·　확신도 '+f.confidence)
   line('div','보호 사유　'+f.protection+'　·　'+f.advice)
   const date=f.modified==null?'미확인':new Date(f.modified*1000).toLocaleString('ko-KR')
   line('small',(f.category.startsWith('JetBrains · ') && f.evidence.includes('파일 미변경')?'최신 파일 수정 ':'항목 수정 ')+date+'　·　오류 '+f.errors+' / 제외 '+f.skipped)
  }
  target.append(card)
 }
 if(!list.length)target.textContent='이 조건에 해당하는 항목이 없습니다.'
 $('diagnosisPrev').disabled=diagnosisPage===0
 $('diagnosisNext').disabled=(diagnosisPage+1)*diagnosisSize>=list.length
 $('diagnosisPage').textContent=list.length.toLocaleString()+'건 · '+(diagnosisPage+1)+' / '+Math.max(1,Math.ceil(list.length/diagnosisSize))+'쪽'
}
function showDiagnosis(){
 const d=scan.diagnosis
 $('diagnosis').hidden=!d
 if(!d)return
 const count=name=>d.findings.filter(f=>name==='플러그인'?f.category==='JetBrains · 플러그인':f.status===name).length
 const observed=count('설치 목록에서 사라짐')
 $('diagnosisTitle').textContent=scan.scope==='jetbrains'?'JetBrains 정밀 진단':scan.scope==='diagnose'?'앱 잔여물 · 개발 및 AI 환경 진단':d.inventory?'앱 데이터 및 잔여물 검토':'개발·AI 저장 공간'
 $('diagnosisInfo').textContent=d.inventory?
  '앱 '+d.apps.length+'개 · 설치 목록 오류·제외 '+d.inventoryErrors+'건 · 미확인 후보 '+count('미확인 후보')+'건 · 이전 설치 목록에서 사라진 ID와 일치 '+observed+'건':
  count('플러그인')?'JetBrains 플러그인 '+count('플러그인')+'개 폴더 · 앱과 실행 흔적은 스캔 시점 기준입니다.':'경로 규칙에 따른 분류입니다. 실제 사용 여부는 확인하지 않습니다.'
 $('diagnosisWarning').textContent=(d.inventoryErrors?'설치 목록이 불완전해 제거 여부를 비교하지 않습니다. ':'')+
  '삭제 가능 여부를 판정하지 않습니다. 수정 시각은 마지막 사용 시각과 다릅니다. 중첩 항목은 합산하지 마세요.'
 $('dockerBox').hidden=!d.docker
 $('dockerText').textContent=d.docker||''
 $('diagnosisFilter').value=scan.scope==='jetbrains'&&count('플러그인')?'플러그인':'all'
 $('diagnosisQuery').value=''
 const badges=$('diagnosisGroups')
 badges.replaceChildren()
 for(const [key,name] of [['inventory','설치 목록'],['설치 앱 일치','ID 일치'],['미확인 후보','미확인 후보'],['설치 목록에서 사라짐','이전 목록에만 있음'],['플러그인','플러그인'],['잔여물 검토','잔여물 검토'],['판정 보류','판정 보류'],['보호','보호'],['개발·AI','개발·AI'],['미측정·부분','미측정·부분']]){
  const n=key==='inventory'?d.apps.length:count(key)
  if(!n)continue
  const b=document.createElement('button')
  b.textContent=name+' '+n
  b.onclick=()=>{$('diagnosisFilter').value=key;$('diagnosisQuery').value='';resetDiagnosis()}
  badges.append(b)
 }
 resetDiagnosis()
}
function resetDiagnosis(){diagnosisPage=0;drawDiagnosis()}
$('diagnosisQuery').oninput=resetDiagnosis
$('diagnosisFilter').onchange=resetDiagnosis
$('diagnosisPrev').onclick=()=>{diagnosisPage--;drawDiagnosis()}
$('diagnosisNext').onclick=()=>{diagnosisPage++;drawDiagnosis()}

$('diagnosisSize').onchange=resetDiagnosis
