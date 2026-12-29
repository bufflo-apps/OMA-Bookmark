// 우클릭 메뉴: 페이지/링크를 바로 저장
chrome.runtime.onInstalled.addListener(()=>{
  chrome.contextMenus.create({id:'oma-save-page',title:'OMA-Bookmark에 저장',contexts:['page']});
  chrome.contextMenus.create({id:'oma-save-link',title:'이 링크를 OMA-Bookmark에 저장',contexts:['link']});
});
chrome.contextMenus.onClicked.addListener(async(info,tab)=>{
  const data={url:info.linkUrl||info.pageUrl||(tab&&tab.url)||'',
    title:(tab&&tab.title)||'',tags:[],notes:'',read_later:true};
  try{
    await fetch('http://127.0.0.1:18765/save',{method:'POST',
      headers:{'Content-Type':'application/json','X-OMA-Bookmark':'1'},
      body:JSON.stringify(data)});
  }catch(e){/* 수신 꺼짐: 팝업 저장 시 파일 폴백 사용 */}
});
