// OMA-Bookmark v11 고급 도구
(function(){
const $=id=>document.getElementById(id);
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
let dead=[];
function panel(){
 if($('pro11')){$('pro11').hidden=false;return;}
 const d=document.createElement('div');d.id='pro11';d.className='pro11';
 d.innerHTML=`<div class="pro11-card"><h3>✦ 고급 도구 <button id="p11x">닫기</button></h3>
 <section><h4>죽은 링크 검사 (병렬 최대 16)</h4><button id="p11dead">전체 검사</button> <button id="p11deadDel">죽은 링크 선택 삭제</button><div id="p11deadOut" class="note"></div></section>
 <section><h4>폴더 트리 편집 · 일괄 편집 (선택 항목, 없으면 전체)</h4>
 <input id="p11folderFrom" placeholder="기존 폴더"> → <input id="p11folderTo" placeholder="새 폴더(병합/이름변경)"> <button id="p11folderGo">폴더 이동/병합</button><br>
 <input id="p11tags" placeholder="일괄 태그(쉼표)"> <button id="p11tagsGo">태그 적용</button>
 <input id="p11urlFrom" placeholder="URL 찾을 글자"> → <input id="p11urlTo" placeholder="바꿀 글자"> <button id="p11urlGo">URL 일괄 치환</button>
 <div id="p11bulkOut" class="note"></div></section>
 <section><h4>제목 자동 수집</h4><input id="p11metaUrl" placeholder="https://…" style="width:60%"> <button id="p11meta">제목·설명 가져오기</button><div id="p11metaOut" class="note"></div></section>
 <section><h4>방문 통계 (도메인별)</h4><button id="p11stats">통계 보기</button><div id="p11statsOut"></div></section>
 <section><h4>내보내기 / 가져오기</h4><button id="p11csv">CSV 내보내기</button> <button id="p11md">Markdown 내보내기</button>
 <label>Raindrop/Pocket CSV 가져오기 <input type="file" id="p11imp" accept=".csv,.html,.json"></label><div id="p11expOut" class="note"></div></section>
 <section><h4>백업 압축 · 동기화 폴더</h4><button id="p11gz">백업 gzip 압축본 만들기</button>
 <input id="p11sync" placeholder="동기화 폴더 경로(WebDAV 마운트 등)"> <button id="p11syncGo">그 폴더로 백업 복사</button><div id="p11syncOut" class="note"></div></section>
 <p class="note">Ctrl+K 빠른 검색 · 메모 검색 포함 · 스크린샷 썸네일은 파비콘 캐시로 대체 표시</p></div>`;
 document.body.appendChild(d);
 $('p11x').onclick=()=>d.hidden=true;
 const targets=()=>{const s=window.__bm.selected;return s.size?window.__bm.items.filter(b=>s.has(b.id)):window.__bm.items;};
 $('p11dead').onclick=async()=>{const list=targets().slice(0,2000);$('p11deadOut').textContent='검사 중… '+list.length+'개';
  try{const r=await invoke('check_links',{urls:list.map(b=>b.url)});dead=list.filter((b,i)=>r[i]&&(r[i].status===0||r[i].status>=400));
   $('p11deadOut').innerHTML='죽은 링크 '+dead.length+'개<br>'+dead.slice(0,100).map(b=>esc(b.title||b.url)+' — '+esc(b.url)).join('<br>');}
  catch(e){$('p11deadOut').textContent=String(e);}};
 $('p11deadDel').onclick=async()=>{if(!dead.length||!confirm('죽은 링크 '+dead.length+'개를 삭제할까요? 미리보기 목록이 위에 있어요.'))return;
  await invoke('delete_items',{kind:'bookmarks',ids:dead.map(b=>b.id)});dead=[];await window.__bm.load();$('p11deadOut').textContent='삭제 완료';};
 const bulk=async(payload,out)=>{try{const r=await invoke('bulk_update',payload);await window.__bm.load();$(out).textContent=r+'개 수정';}catch(e){$(out).textContent=String(e);}};
 $('p11folderGo').onclick=()=>bulk({ids:targets().filter(b=>b.folder===$('p11folderFrom').value).map(b=>b.id),folder:$('p11folderTo').value,tags:null,urlFrom:null,urlTo:null},'p11bulkOut');
 $('p11tagsGo').onclick=()=>bulk({ids:targets().map(b=>b.id),folder:null,tags:$('p11tags').value.split(',').map(s=>s.trim()).filter(Boolean),urlFrom:null,urlTo:null},'p11bulkOut');
 $('p11urlGo').onclick=()=>bulk({ids:targets().map(b=>b.id),folder:null,tags:null,urlFrom:$('p11urlFrom').value,urlTo:$('p11urlTo').value},'p11bulkOut');
 $('p11meta').onclick=async()=>{try{const r=await invoke('fetch_meta',{url:$('p11metaUrl').value});
  $('p11metaOut').textContent=(r.title||'(제목 없음)')+' — '+(r.description||'');}catch(e){$('p11metaOut').textContent=String(e);}};
 $('p11stats').onclick=()=>{const m=new Map();[...window.__bm.items,...window.__bm.history].forEach(b=>{const h=window.__bm.hostOf(b.url)||'(기타)';m.set(h,(m.get(h)||0)+(b.visit_count||1));});
  const top=[...m.entries()].sort((a,b)=>b[1]-a[1]).slice(0,20),mx=top[0]?top[0][1]:1;
  $('p11statsOut').innerHTML=top.map(([h,c])=>`<div>${esc(h)} ${c}<div style="height:8px;background:#b07a3f;width:${Math.round(c/mx*100)}%"></div></div>`).join('');};
 const exp=async(name,content)=>{try{const p=await invoke('export_text',{filename:name,content});$('p11expOut').textContent='저장: '+p;}catch(e){$('p11expOut').textContent=String(e);}};
 $('p11csv').onclick=()=>exp('bookmarks.csv','title,url,folder,tags,notes\n'+window.__bm.items.map(b=>[b.title,b.url,b.folder,(b.tags||[]).join(' '),b.notes].map(x=>'"'+String(x??'').replace(/"/g,'""')+'"').join(',')).join('\n'));
 $('p11md').onclick=()=>exp('bookmarks.md',window.__bm.items.map(b=>`- [${String(b.title||b.url).replace(/[\[\]]/g,'')}](${b.url}) ${b.folder?'· '+b.folder:''}`).join('\n'));
 $('p11imp').onchange=async()=>{const f=$('p11imp').files[0];if(!f)return;const text=await f.text();
  try{let r;if(/\.csv$/i.test(f.name)){const rows=text.split(/\r?\n/).slice(1).map(l=>l.split(',')).filter(c=>c.length>=2);
    const items=rows.map(c=>({url:(c[1]||c[0]).replace(/^"|"$/g,''),title:(c[0]||'').replace(/^"|"$/g,'')})).filter(x=>/^https?:/.test(x.url));
    r=await invoke('import_json',{content:JSON.stringify({bookmarks:items}),mode:'merge'});}
   else if(/\.html?$/i.test(f.name))r=await invoke('import_html',{content:text,mode:'merge'});
   else r=await invoke('import_json',{content:text,mode:'merge'});
   await window.__bm.load();$('p11expOut').textContent='가져오기 완료: '+JSON.stringify(r);}catch(e){$('p11expOut').textContent=String(e);}};
 $('p11gz').onclick=async()=>{try{$('p11syncOut').textContent=await invoke('compress_backup');}catch(e){$('p11syncOut').textContent=String(e);}};
 $('p11syncGo').onclick=async()=>{try{$('p11syncOut').textContent=await invoke('sync_backup',{dir:$('p11sync').value});}catch(e){$('p11syncOut').textContent=String(e);}};
}
document.addEventListener('DOMContentLoaded',()=>{const b=$('pro11Btn');if(b)b.onclick=panel;});
})();
