const $=id=>document.getElementById(id)
function bytes(n){
 if(n==null)return '미측정'
 const i=Math.min(4,Math.floor(Math.log2(Math.max(1,Math.abs(n)))/10))
 return (n/1024**i).toLocaleString('ko-KR',{maximumFractionDigits:2})+' '+['B','KiB','MiB','GiB','TiB'][i]
}
function parent(path){
 if(path==='.')return ''
 const i=path.lastIndexOf('/')
 return i<0?'.':path.slice(0,i)
}
function difference(s,old){
 if(!old||s.method!==old.method||s.device!==old.device||s.total[4]||old.total[4]||s.total[1]==null||old.total[1]==null||s.total[5]!==old.total[5])return '비교 불가'
 const n=s.total[1]-old.total[1]
 return (n>0?'+':'')+bytes(n)
}
let scan,paths,folders,prefix='',page=0,order=-1
function selectScan(){
 const index=+$('history').value
 scan=scans[index]
 paths=new Set(scan.rows.map(r=>r[0]))
 folders=new Set(scan.rows.map(r=>parent(r[0])))
 const [_,a,l,f,e,k]=scan.total
 $('volume').textContent=scan.os+' · '+scan.arch+'　홈 볼륨'
 $('free').textContent=scan.volume?'사용 가능 '+bytes(scan.volume[1])+' / '+bytes(scan.volume[0]):'볼륨 미측정'
 $('bar').hidden=!scan.volume
 if(scan.volume){$('bar').max=scan.volume[0];$('bar').value=scan.volume[0]-scan.volume[1]}
 $('allocated').textContent=bytes(a)
 $('logical').textContent=bytes(l)
 $('files').textContent=f?.toLocaleString()??'—'
 $('delta').textContent=difference(scan,scans[index+1])
 $('state').textContent=(e?'부분 스캔':'스캔 완료')+'　·　'+scan.visited.toLocaleString()+'개 확인　·　'+scan.ms/1000+'초　·　오류 '+e+'　·　건너뜀 '+k
 $('detail').textContent=scan.omitted?'목록에서 생략한 하위 항목 '+scan.omitted.toLocaleString()+'개 · 측정된 크기는 합계에 포함':''
 $('method').textContent=scan.method
 $('growth').textContent='측정 범위가 같고 오류가 없는 두 기록이 필요합니다.'
 if($('delta').textContent!=='비교 불가'){
  const old=new Map(scans[index+1].rows.map(r=>[r[0],r[1]]))
  const changes=scan.rows.filter(r=>r[1]!=null&&old.get(r[0])!=null&&r[1]!==old.get(r[0]))
   .map(r=>[r[0],r[1]-old.get(r[0])]).sort((a,b)=>Math.abs(b[1])-Math.abs(a[1]))
  $('growth').textContent=changes.length?'공통 경로 · 상하위 중복 포함, 합산 금지\n'+changes.slice(0,8).map(([p,d])=>(d>0?'+':'')+bytes(d)+'　'+p).join('\n'):'공통 경로의 할당량 변화 없음'
 }
 navigate('')
}
function navigate(p){prefix=p;page=0;$('query').value='';$('min').value=0;render()}
function render(){
 const m=+$('metric').value,q=$('query').value.toLowerCase(),min=+$('min').value*1048576
 const rows=scan.rows.filter(r=>(!min||r[m]>=min)&&(q?r[0].toLowerCase().includes(q):prefix?parent(r[0])===prefix:!paths.has(parent(r[0]))))
 .sort((a,b)=>order*((a[m]??-1)-(b[m]??-1)))
 const max=rows.reduce((v,r)=>Math.max(v,r[m]??0),1)
 $('rows').replaceChildren()
 $('up').disabled=!prefix
 $('path').textContent=q?'전체 검색':prefix||'스캔 루트'
 for(const r of rows.slice(page*50,page*50+50)){
 const tr=$('rows').insertRow(),cell=tr.insertCell()
 if(r[6]&&folders.has(r[0])){
 const b=document.createElement('button');b.textContent='› '+r[0];b.onclick=()=>navigate(r[0]);cell.append(b)
 }else cell.textContent=r[0]
 if(r[7]){const note=document.createElement('small');note.textContent=' · '+r[7];cell.append(note)}
 const meter=document.createElement('meter');meter.max=max;meter.value=r[m]??0;tr.insertCell().append(meter)
 tr.insertCell().textContent=bytes(r[m]);tr.insertCell().textContent=r[3]?.toLocaleString()??'—';tr.insertCell().textContent=r[4]+' / '+r[5]
 }
 $('prev').disabled=!page;$('next').disabled=(page+1)*50>=rows.length
 $('page').textContent=rows.length+'개 · '+(page+1)+'쪽'
}
scans.forEach((s,i)=>$('history').add(new Option(new Date(s.at).toLocaleString('ko-KR')+' · '+s.scope,i)))
$('history').onchange=selectScan
$('up').onclick=()=>navigate(paths.has(parent(prefix))?parent(prefix):'')
$('back').onclick=()=>navigate('')
$('prev').onclick=()=>{page--;render()}
$('next').onclick=()=>{page++;render()}
$('sort').onclick=()=>{order*=-1;$('sort').textContent=order<0?'크기 ↓':'크기 ↑';page=0;render()}
for(const id of ['query','metric','min'])$(id).oninput=()=>{page=0;render()}
selectScan()
