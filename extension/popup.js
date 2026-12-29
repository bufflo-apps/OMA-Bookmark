const $=id=>document.getElementById(id);
chrome.tabs.query({active:true,currentWindow:true},tabs=>{
  const t=tabs&&tabs[0]; if(t){$('title').value=t.title||'';$('url').value=t.url||'';}
});
$('save').onclick=async()=>{
  const data={url:$('url').value.trim(),title:$('title').value.trim(),
    tags:$('tags').value.split(',').map(s=>s.trim()).filter(Boolean),
    notes:'',read_later:$('later').checked};
  if(!/^https?:\/\//.test(data.url)){$('msg').textContent='http/https 페이지만 저장할 수 있어요.';return;}
  try{
    const r=await fetch('http://127.0.0.1:18765/save',{method:'POST',
      headers:{'Content-Type':'application/json','X-OMA-Bookmark':'1'},
      body:JSON.stringify(data)});
    const j=await r.json().catch(()=>({}));
    if(r.ok&&j.ok){$('msg').textContent='저장 완료 (id '+j.id+')';return;}
    throw new Error(j.error||('HTTP '+r.status));
  }catch(e){
    // 앱 수신이 꺼져 있으면 파일로 내려받아 앱에서 가져오게 한다
    const blob=new Blob([JSON.stringify([data],null,2)],{type:'application/json'});
    const a=document.createElement('a');
    a.href=URL.createObjectURL(blob);a.download='omabookmark-save.json';a.click();
    $('msg').textContent='앱 수신이 꺼져 있어 omabookmark-save.json으로 내려받았어요. 앱 ✦ 패널에서 가져오기를 눌러 주세요.';
  }
};
