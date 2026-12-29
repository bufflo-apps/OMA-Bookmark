// OMA-Bookmark v12 — 페이지 아카이브·전문검색·읽기목록·썸네일·브라우저 확장
(function(){
const $=id=>document.getElementById(id);
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
let cancelFlag=false, extOn=false;
const targets=()=>{const s=window.__bm.selected;return s.size?window.__bm.items.filter(b=>s.has(b.id)):window.__bm.items;};
function panel(){
 if($('pro12')){$('pro12').hidden=false;return;}
 const d=document.createElement('div');d.id='pro12';d.className='pro11';
 d.innerHTML=`<div class="pro11-card"><h3>📚 아카이브 · 읽기목록 · 확장 <button id="p12x">닫기</button></h3>
 <section><h4>페이지 아카이브 (본문 저장 — 링크가 죽어도 남음)</h4>
 <p class="note">선택한 북마크(없으면 전체)를 한 개씩 저장해요. 진행률·취소가 있고, 스크린샷 썸네일도 같이 찍어요(크로미엄 없으면 대표이미지).</p>
 <button id="p12arc">본문 저장 시작</button> <button id="p12arcCancel" disabled>취소</button>
 <button id="p12arcDel">선택 아카이브 삭제</button>
 <progress id="p12prog" value="0" max="100" style="width:100%"></progress>
 <div id="p12arcOut" class="note"></div></section>
 <section><h4>본문 전문 검색</h4>
 <input id="p12q" placeholder="아카이브 본문에서 찾기 (2자 이상)" style="width:65%"> <button id="p12search">검색</button>
 <div id="p12hits"></div></section>
 <section><h4>읽기 목록 · 읽음 상태 (선택 항목, 없으면 전체)</h4>
 <button data-read="unread">📖 안 읽음</button> <button data-read="reading">🔖 읽는 중</button>
 <button data-read="read">✅ 읽음</button> <button data-read="">상태 지우기</button>
 <div id="p12readOut" class="note">왼쪽 스마트 폴더에서 안 읽음/읽는 중/읽음/아카이브됨으로 걸러 볼 수 있어요.</div></section>
 <section><h4>스크린샷 썸네일</h4>
 <button id="p12thumb">선택 항목 썸네일 찍기</button>
 <div id="p12thumbOut" class="note">목록 카드 왼쪽에 썸네일이 보여요. 본문 저장 때도 같이 찍혀요.</div></section>
 <section><h4>브라우저 확장 (지금 페이지 한 번에 저장)</h4>
 <button id="p12extExport">확장 폴더 내보내기 (Downloads)</button>
 <button id="p12extServer">확장 수신 켜기</button>
 <button id="p12extImport">확장 저장 파일 가져오기</button>
 <div id="p12extOut" class="note">수신은 기본 꺼짐이고 켜도 이 컴퓨터 안에서만 받아요(127.0.0.1). 설치 방법은 내보낸 폴더의 설치안내.txt에 있어요.</div></section>
 <section><h4>아카이브 본문 보기</h4><div id="p12view" class="note">전문 검색 결과를 누르거나, 목록에서 아카이브된 항목을 골라 아래 버튼을 누르세요.</div>
 <button id="p12viewBtn">선택한 첫 항목 본문 보기</button>
 <pre id="p12text" style="white-space:pre-wrap;max-height:300px;overflow:auto"></pre></section>
 </div>`;
 document.body.appendChild(d);
 $('p12x').onclick=()=>d.hidden=true;
 const view=async id=>{try{const r=await invoke('get_archive',{id});
   $('p12view').textContent='본문 '+r.chars.toLocaleString()+'자 · 저장 '+new Date(r.archived_at*1000).toLocaleString();
   $('p12text').textContent=r.text;}catch(e){$('p12view').textContent=String(e);$('p12text').textContent='';}};
 $('p12viewBtn').onclick=()=>{const t=targets()[0];if(t)view(t.id);};
 $('p12arc').onclick=async()=>{
  const list=targets().slice(0,2000);cancelFlag=false;
  $('p12arcCancel').disabled=false;$('p12arc').disabled=true;
  let ok=0,fail=0;const fails=[];
  for(let i=0;i<list.length;i++){
   if(cancelFlag)break;
   $('p12prog').value=Math.round(i/list.length*100);
   $('p12arcOut').textContent=`저장 중 ${i+1}/${list.length} — ${list[i].title||list[i].url}`;
   try{const r=await invoke('archive_bookmark',{id:list[i].id});ok++;
     $('p12arcOut').textContent=`완료 ${i+1}/${list.length} · 본문 ${r.chars.toLocaleString()}자${r.thumb?' · 썸네일 있음':''}`;
   }catch(e){fail++;if(fails.length<10)fails.push((list[i].title||list[i].url)+': '+e);}
  }
  $('p12prog').value=cancelFlag?$('p12prog').value:100;
  $('p12arcOut').innerHTML=(cancelFlag?'취소됨 · ':'')+`성공 ${ok} · 실패 ${fail}`+
    (fails.length?'<br>'+fails.map(esc).join('<br>'):'');
  $('p12arcCancel').disabled=true;$('p12arc').disabled=false;
  await window.__bm.load();
 };
 $('p12arcCancel').onclick=()=>{cancelFlag=true;};
 $('p12arcDel').onclick=async()=>{const list=targets().filter(b=>b.archived_at>0);
  if(!list.length){$('p12arcOut').textContent='삭제할 아카이브가 없어요.';return;}
  if(!confirm('아카이브 본문 '+list.length+'개를 삭제할까요? 북마크 자체는 남아요.'))return;
  const n=await invoke('delete_archive',{ids:list.map(b=>b.id)});
  await window.__bm.load();$('p12arcOut').textContent=n+'개 삭제 완료';};
 $('p12search').onclick=async()=>{const q=$('p12q').value.trim();
  $('p12hits').innerHTML='<p class="note">검색 중…</p>';
  try{const hits=await invoke('search_fulltext',{query:q});
   $('p12hits').innerHTML=hits.length?hits.map(h=>
     `<div class="profileRow"><div class="grow"><b>${esc(h.title||h.url)}</b> · ${h.count}번<br><span class="note">${esc(h.snippet)}</span></div><button data-view="${h.id}">본문</button></div>`).join('')
     :'<p class="note">아카이브 본문에 없어요. 먼저 본문 저장을 해 주세요.</p>';
   d.querySelectorAll('[data-view]').forEach(b=>b.onclick=()=>view(Number(b.dataset.view)));
  }catch(e){$('p12hits').innerHTML='<p class="note">'+esc(e)+'</p>';}};
 $('p12q').addEventListener('keydown',e=>{if(e.key==='Enter')$('p12search').click();});
 d.querySelectorAll('[data-read]').forEach(b=>b.onclick=async()=>{
  const list=targets();
  const n=await invoke('set_read_state',{ids:list.map(x=>x.id),state:b.dataset.read});
  await window.__bm.load();
  $('p12readOut').textContent=n+'개 상태 변경 완료';});
 $('p12thumb').onclick=async()=>{const list=targets().slice(0,200);let ok=0;
  for(let i=0;i<list.length;i++){$('p12thumbOut').textContent=`찍는 중 ${i+1}/${list.length}`;
   try{if(await invoke('capture_thumb',{id:list[i].id}))ok++;}catch(e){}}
  await window.__bm.load();$('p12thumbOut').textContent='썸네일 '+ok+'/'+list.length+'개 완료';};
 $('p12extExport').onclick=async()=>{try{$('p12extOut').textContent='내보냄: '+await invoke('export_extension')+' — 설치안내.txt를 보세요.';}
  catch(e){$('p12extOut').textContent=String(e);}};
 $('p12extServer').onclick=async()=>{try{extOn=!extOn;
   $('p12extOut').textContent=await invoke('extension_server',{on:extOn});
   $('p12extServer').textContent=extOn?'확장 수신 끄기':'확장 수신 켜기';
   if(extOn)$('p12extOut').textContent+=' 저장 후 목록 새로고침은 패널을 닫았다 열거나 검색을 눌러 주세요.';
  }catch(e){extOn=false;$('p12extOut').textContent=String(e);}};
 $('p12extImport').onclick=async()=>{try{$('p12extOut').textContent=await invoke('import_extension_download');
   await window.__bm.load();}catch(e){$('p12extOut').textContent=String(e);}};
}
document.addEventListener('DOMContentLoaded',()=>{const b=$('pro12Btn');if(b)b.onclick=panel;});
})();
