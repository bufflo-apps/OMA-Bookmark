const invoke = window.invoke;
const T = {
  en:{sub:'Bookmarks & history',search:'Search title, URL, folder, tag…',add:'Add bookmark',
      grpImport:'Import',grpExport:'Export',lblAdd:'Add',lblProfiles:'Profiles',lblImportFile:'File',lblBackups:'Backup',lblDedup:'Dedup',lblSort:'Sort',theme:'Theme',themeDark:'Dark',themeCalm:'Calm',
      profiles:'From browser profiles',dedup:'Clean duplicates',backups:'Backup / restore',
      imp:'From file (HTML/JSON)',expHtml:'HTML file',expJson:'JSON file',
      hint:'💡 Double-click a bookmark or history item to open it in your default browser. Hover a big icon button to see its name.',
      openFolder:'📁 Open backup folder',openExportFolder:'📁 Open exported folder',
      tabBookmarks:'Bookmarks',tabHistory:'History',
      sources:'Sources',folders:'Folders',tags:'Tags',all:'All',noFolder:'(no folder)',manual:'Manual',
      recent:'Recent',titleSort:'Title',visitsSort:'Most visited',
      addTitle:'Add bookmark',editTitle:'Edit bookmark',url:'URL',title:'Title',folder:'Folder',
      tagsLabel:'Tags (comma separated)',notes:'Notes',cancel:'Cancel',save:'Save',edit:'Edit',del:'Delete',open:'Open',
      empty:'No bookmarks yet. Use “+ Add bookmark”, “Import → From browser profiles”, or “Import → From file (HTML/JSON)”.',
      emptyHistory:'No history yet. Import browser profiles to collect history.',
      noMatch:'Nothing matches.',shown:'shown',total:'total',visits:'visits',lastVisit:'last visit',
      confirmDel:'Delete this item?',confirmBulk:'Delete the selected items?',
      exportPath:'Export file path (empty = ~/Downloads):',
      importMode:'Merge into existing bookmarks? OK = merge, Cancel = replace all (a safety backup is made first).',
      imported:'Imported',added:'added',merged:'merged',skipped:'skipped',exported:'Exported to',dataFile:'Data file',
      selected:'selected',deleteSelected:'Delete selected',clearSelection:'Clear selection',showMore:'Show more',
      profilesTitle:'Import from browser profiles',
      profilesNote:'Profiles are read only — browser data is never modified. Importing again merges and updates instead of duplicating. History is collected too.',
      scanning:'Scanning profiles…',noProfiles:'No browser profile found on this computer.',
      hasBookmarks:'bookmarks',hasHistory:'history',rescan:'🔍 Find profiles again',importAll:'Import all profiles',importSelected:'Import selected profiles',close:'Close',
      importing:'Importing…',importDone:'Imported from {n} profile(s): {b} bookmarks, {h} history entries (duplicates merged).',
      warnings:'Warnings',pickProfile:'Select at least one profile.',
      dedupConfirm:'Clean duplicates? Bookmarks for the same page are merged into one — http/https, www, trailing slash, #fragment and tracking parameters (utm_*, fbclid, gclid…) count as the same page. Tags and visit counts are combined, and a safety backup is made first.',
      dedupDone:'Cleaned {g} duplicate group(s), removed {r} bookmark(s).',dedupNone:'No duplicates found (http/https, www and tracking parameters were checked too).',
      safetyBackup:'Safety backup',backupsTitle:'Backup / restore',backupDir:'Backup folder',
      autoBackup:'Auto backup',off:'Off',hourly:'Hourly',daily:'Daily',weekly:'Weekly',backupNow:'💾 Back up now',
      noBackups:'No backups yet. Press “💾 Back up now”.',restoreMerge:'Restore: merge',restoreReplace:'Restore: replace all',
      confirmReplace:'Replace everything with this backup? A safety backup of the current state is made first.',
      restored:'Restored ({mode}): {b} bookmarks, {h} history entries.',backedUp:'Backup saved',
      kindManual:'manual',kindAuto:'auto',kindPreRestore:'pre-restore',kindPreDedup:'pre-dedup',
      autoBackedUp:'Auto backup saved',items:'items',exportBySource:'Export to a file (HTML / JSON)',exportNote:'Pick the browser/profile sources to include. HTML exports bookmarks only; JSON can also include history from the selected sources. If a source is selected in the left list, it is pre-checked.',exportFormat:'Format',exportHistory:'Include history (JSON)',selectAll:'Select all',selectNone:'Select none',exportSelected:'Export selected sources',exportPathLabel:'Export file path (empty = ~/Downloads)',pickSource:'Select at least one source.',exportCounts:'{b} bookmarks · {h} history',
      importTitle:'Import from file (HTML / JSON)',importMerge:'Merge (recommended)',
      importMergeNote:'Add to your current bookmarks. Same URL + same source is updated, not duplicated.',
      importReplace:'Replace everything',importReplaceNote:'Delete current bookmarks/history first. A safety backup is made automatically.',
      importStart:'Start import',importFileIs:'File: {name}',
      dropHint:'Drop an HTML/JSON bookmark file here to import it.',
      pExport:'Exporting file',pImport:'Importing file',pProfiles:'Importing profiles',pScan:'Scanning profiles',pDedup:'Cleaning duplicates',pBackup:'Backing up',pRestore:'Restoring backup',pDelete:'Deleting items',pDone:'Done',pFailed:'Failed',menuFile:'File',menuEdit:'Edit',menuTools:'Tools',menuHelp:'Help',
      sortRecent:'Sort: Recent',sortTitle:'Sort: Title',sortVisits:'Sort: Most visited',
      usage:'How to use',about:'About OMA-Bookmark',
      usageBody:'• File: add a bookmark, import from browser profiles or an HTML/JSON file, export HTML/JSON by source.\n• Edit: delete or clear the checked items, clean duplicates (same page written differently counts as one).\n• Tools: backup / restore, clean duplicates, choose the sort order.\n• The search box is in the row below the toolbar — it filters title, URL, folder and tag.\n• Double-click a bookmark or history item to open it in your default browser. The Open button does the same with one click.\n• Left list filters by source, folder and tag; check items to delete several at once.',
      aboutBody:'OMA-Bookmark v0.12.0\nImport, back up, export and clean browser bookmarks and history. Everything is stored in one local file on this computer — no account, no cloud.'},
  ko:{sub:'북마크·방문기록',search:'제목·URL·폴더·태그 검색…',add:'북마크 추가',
      grpImport:'가져오기',grpExport:'내보내기',lblAdd:'추가',lblProfiles:'프로필',lblImportFile:'파일',lblBackups:'백업',lblDedup:'중복정리',lblSort:'정렬',theme:'테마',themeDark:'어두운',themeCalm:'차분한',
      profiles:'브라우저 프로필에서',dedup:'중복 정리',backups:'백업/복원',
      imp:'파일에서 (HTML/JSON)',expHtml:'HTML 파일로',expJson:'JSON 파일로',
      hint:'💡 북마크나 방문기록을 더블클릭하면 기본 브라우저로 열립니다. 큰 아이콘 버튼에 마우스를 올리면 이름이 보입니다.',
      openFolder:'📁 백업 폴더 열기',openExportFolder:'📁 내보낸 폴더 열기',
      tabBookmarks:'북마크',tabHistory:'방문기록',
      sources:'출처',folders:'폴더',tags:'태그',all:'전체',noFolder:'(폴더 없음)',manual:'수동',
      recent:'최근순',titleSort:'제목순',visitsSort:'방문순',
      addTitle:'북마크 추가',editTitle:'북마크 수정',url:'URL',title:'제목',folder:'폴더',
      tagsLabel:'태그 (쉼표로 구분)',notes:'메모',cancel:'취소',save:'저장',edit:'수정',del:'삭제',open:'열기',
      empty:'아직 북마크가 없습니다. “+ 북마크 추가”, “가져오기 → 브라우저 프로필에서”, “가져오기 → 파일에서 (HTML/JSON)” 중 하나로 시작하세요.',
      emptyHistory:'아직 방문기록이 없습니다. “가져오기 → 브라우저 프로필에서”를 누르면 방문기록도 모입니다.',
      noMatch:'조건에 맞는 항목이 없습니다.',shown:'개 표시',total:'전체',visits:'회 방문',lastVisit:'마지막 방문',
      confirmDel:'이 항목을 삭제할까요?',confirmBulk:'선택한 항목을 삭제할까요?',
      exportPath:'내보낼 파일 경로 (비우면 ~/Downloads):',
      importMode:'기존 북마크에 병합할까요? 확인 = 병합, 취소 = 전부 교체(안전 백업을 먼저 만듭니다).',
      imported:'가져옴',added:'추가',merged:'병합',skipped:'건너뜀',exported:'내보냄',dataFile:'데이터 파일',
      selected:'개 선택',deleteSelected:'선택 삭제',clearSelection:'선택 해제',showMore:'더 보기',
      profilesTitle:'브라우저 프로필에서 가져오기',
      profilesNote:'프로필 파일은 읽기만 합니다 — 브라우저 데이터는 수정하지 않습니다. 다시 가져오면 중복 없이 병합·갱신되고, 방문기록도 함께 모입니다.',
      scanning:'프로필 찾는 중…',noProfiles:'이 컴퓨터에서 브라우저 프로필을 찾지 못했습니다.',
      hasBookmarks:'북마크',hasHistory:'방문기록',rescan:'🔍 프로필 다시 찾기',importAll:'프로필 전부 가져오기',importSelected:'선택한 프로필 가져오기',close:'닫기',
      importing:'가져오는 중…',importDone:'프로필 {n}개에서 북마크 {b}건, 방문기록 {h}건을 가져왔어요 (중복은 병합).',
      warnings:'주의',pickProfile:'프로필을 하나 이상 선택하세요.',
      dedupConfirm:'중복을 정리할까요? 같은 페이지 북마크를 하나로 합칩니다 — http/https, www, 끝 슬래시, #부분, 추적 파라미터(utm_*, fbclid, gclid 등)가 달라도 같은 페이지로 봅니다. 태그와 방문수는 합치고, 정리 전 안전 백업을 먼저 만듭니다.',
      dedupDone:'중복 {g}묶음을 정리해 {r}건을 지웠어요.',dedupNone:'중복이 없어요 (http/https, www, 추적 파라미터까지 확인했어요).',
      safetyBackup:'안전 백업',backupsTitle:'백업/복원',backupDir:'백업 폴더',
      autoBackup:'자동 백업',off:'끔',hourly:'매시간',daily:'매일',weekly:'매주',backupNow:'💾 지금 백업하기',
      noBackups:'아직 백업이 없습니다. “💾 지금 백업하기”를 누르세요.',restoreMerge:'복원: 병합',restoreReplace:'복원: 전부 교체',
      confirmReplace:'이 백업으로 전부 교체할까요? 현재 상태의 안전 백업을 먼저 만듭니다.',
      restored:'복원했어요 ({mode}): 북마크 {b}건, 방문기록 {h}건.',backedUp:'백업 저장됨',
      kindManual:'수동',kindAuto:'자동',kindPreRestore:'교체 전',kindPreDedup:'중복 정리 전',
      autoBackedUp:'자동 백업 저장됨',items:'건',exportBySource:'파일로 내보내기 (HTML / JSON)',exportNote:'포함할 브라우저·프로필 출처를 고르세요. HTML은 북마크만, JSON은 선택한 출처의 방문기록도 포함할 수 있어요. 왼쪽 목록에서 출처를 골라둔 상태면 그 출처가 미리 체크돼요.',exportFormat:'형식',exportHistory:'방문기록 포함 (JSON)',selectAll:'전부 선택',selectNone:'선택 해제',exportSelected:'선택한 출처 내보내기',exportPathLabel:'내보낼 파일 경로 (비우면 ~/Downloads)',pickSource:'출처를 하나 이상 선택하세요.',exportCounts:'북마크 {b}건 · 방문기록 {h}건',
      importTitle:'파일에서 가져오기 (HTML / JSON)',importMerge:'병합 (권장)',
      importMergeNote:'지금 북마크에 더합니다. 같은 URL + 같은 출처는 중복으로 늘지 않고 갱신돼요.',
      importReplace:'전부 교체',importReplaceNote:'지금 북마크·방문기록을 먼저 지웁니다. 안전 백업은 자동으로 만들어져요.',
      importStart:'가져오기 시작',importFileIs:'파일: {name}',
      dropHint:'HTML/JSON 북마크 파일을 여기에 끌어다 놓으면 가져옵니다.',
      pExport:'파일 내보내는 중',pImport:'파일 가져오는 중',pProfiles:'프로필 가져오는 중',pScan:'프로필 찾는 중',pDedup:'중복 정리 중',pBackup:'백업 중',pRestore:'백업 복원 중',pDelete:'항목 삭제 중',pDone:'완료',pFailed:'실패',menuFile:'파일',menuEdit:'편집',menuTools:'도구',menuHelp:'도움말',
      sortRecent:'정렬: 최근순',sortTitle:'정렬: 제목순',sortVisits:'정렬: 방문순',
      usage:'사용법',about:'OMA-Bookmark 정보',
      usageBody:'• 파일: 북마크 추가, 브라우저 프로필이나 HTML/JSON 파일에서 가져오기, 출처별 HTML/JSON 내보내기.\n• 편집: 체크한 항목 삭제·선택 해제, 중복 정리(표기만 다른 같은 페이지도 하나로).\n• 도구: 백업/복원, 중복 정리, 정렬 방식 고르기.\n• 검색 입력은 도구모음 아래 칸에 있어요 — 제목·URL·폴더·태그로 걸러요.\n• 북마크나 방문기록을 더블클릭하면 기본 브라우저로 열려요. 열기 버튼은 한 번 클릭으로 같아요.\n• 왼쪽 목록에서 출처·폴더·태그로 거르고, 체크해서 여러 개를 한 번에 지울 수 있어요.',
      aboutBody:'OMA-Bookmark v0.12.0\n브라우저 북마크·방문기록을 가져오고, 백업하고, 내보내고, 중복을 정리해요. 데이터는 이 컴퓨터 로컬 파일 하나에만 저장돼요 — 계정도 클라우드도 없어요.'}
};
let lang = localStorage.getItem('bufflobookmark-lang') || 'en';
const THEMES = ['dark-green','navy','dark-gray','caramel','light-gray','slate'];
let theme = THEMES.includes(localStorage.getItem('bufflobookmark-theme'))
  ? localStorage.getItem('bufflobookmark-theme') : 'caramel';
function applyTheme(){
  document.documentElement.dataset.theme = theme;
  try{ localStorage.setItem('bufflobookmark-theme', theme); }catch(e){ /* ignore */ }
  $('theme').value = theme;
}
let items = [], history = [], folders = [], tags = [], sources = [], dataPath = '', backupDir = '', settings = { backup_interval: 'off' };
let tab = 'bookmarks';
let selFolder = null, selTag = null, selSource = null; // selSource: [browser, profile]
let editingId = null; let smartMode=null; const searchIndex=new Map(); const favCache=new Map(); const marks=JSON.parse(localStorage.getItem('omabookmark-marks')||'{"fav":[],"read":[],"pin":[]}');
function saveMarks(){localStorage.setItem('omabookmark-marks',JSON.stringify(marks));}
function idx(b){let k=b.id+'|'+(b.updated_at||b.last_visit||0); if(!searchIndex.has(k))searchIndex.set(k,[b.title,b.url,b.folder,b.notes,b.browser,b.profile,...(b.tags||[])].join(' ').toLowerCase()); return searchIndex.get(k);}
let shownLimit = 200;
const selected = new Set();
let profileList = [];
let lastExportPath = '';
const $ = id => document.getElementById(id);
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const fmtDate = ts => ts > 0 ? new Date(ts * 1000).toLocaleDateString(lang === 'ko' ? 'ko-KR' : 'en-US') : '';
const hostOf = url => { try{ return new URL(url).hostname; }catch(e){ return ''; } };
const sourceLabel = (browser, profile) => browser ? (profile ? `${browser} · ${profile}` : browser) : T[lang].manual;

function applyLang(){
  const t = T[lang];
  $('search').placeholder = t.search;
  $('menuFileBtn').textContent = t.menuFile; $('menuEditBtn').textContent = t.menuEdit;
  $('menuToolsBtn').textContent = t.menuTools; $('menuHelpBtn').textContent = t.menuHelp;
  const menuLabels = {add:t.add, profiles:`${t.grpImport} · ${t.profiles}`,
    import:`${t.grpImport} · ${t.imp}`, exportHtml:`${t.grpExport} · ${t.expHtml}`,
    exportJson:`${t.grpExport} · ${t.expJson}`, deleteSelected:t.deleteSelected,
    clearSelection:t.clearSelection, dedup:t.dedup, backups:t.backups,
    sortRecent:t.sortRecent, sortTitle:t.sortTitle, sortVisits:t.sortVisits,
    usage:t.usage, about:t.about};
  document.querySelectorAll('[data-menu-label]').forEach(el => {
    if (menuLabels[el.dataset.menuLabel]) el.textContent = menuLabels[el.dataset.menuLabel];
  });
  $('helpClose').textContent = t.close;
  const tip=(id,label)=>{const el=$(id);el.dataset.tip=label;el.setAttribute('aria-label',label);};
  tip('addBtn',t.add); tip('profilesBtn',`${t.grpImport} · ${t.profiles}`);
  $('grpImport').textContent = t.grpImport; $('grpExport').textContent = t.grpExport;
  $('lblAdd').textContent = t.lblAdd; $('lblProfiles').textContent = t.lblProfiles;
  $('lblImportFile').textContent = t.lblImportFile; $('lblBackups').textContent = t.lblBackups;
  $('lblDedup').textContent = t.lblDedup; $('lblSort').textContent = t.lblSort;
  document.querySelector('.themePick').title = t.theme;
  $('themeDark').label = t.themeDark; $('themeCalm').label = t.themeCalm;
  $('hint').textContent = t.hint;
  $('backupOpenFolderBtn').textContent = t.openFolder;
  $('exportOpenFolderBtn').textContent = t.openExportFolder;
  $('profilesSelectAll').textContent = t.selectAll; $('profilesSelectNone').textContent = t.selectNone;
  $('importTitle').textContent = t.importTitle; $('importMergeLabel').textContent = t.importMerge;
  $('importMergeNote').textContent = t.importMergeNote; $('importReplaceLabel').textContent = t.importReplace;
  $('importReplaceNote').textContent = t.importReplaceNote; $('importRun').textContent = t.importStart;
  $('importClose').textContent = t.close;
  tip('dedupBtn',t.dedup); tip('backupsBtn',t.backups);
  tip('importBtn',`${t.grpImport} · ${t.imp}`); tip('exportHtmlBtn',`${t.grpExport} · ${t.expHtml}`); tip('exportJsonBtn',`${t.grpExport} · ${t.expJson}`);
  $('hSources').textContent = t.sources; $('hFolders').textContent = t.folders; $('hTags').textContent = t.tags;
  $('sort').options[0].textContent = t.recent; $('sort').options[1].textContent = t.titleSort; $('sort').options[2].textContent = t.visitsSort;
  $('dlgCancel').textContent = t.cancel; $('dlgSave').textContent = t.save;
  $('profilesTitle').textContent = t.profilesTitle; $('profilesNote').textContent = t.profilesNote;
  $('profilesClose').textContent = t.close; $('profilesRescan').textContent = t.rescan;
  $('profilesImportAll').textContent = t.importAll; $('profilesImport').textContent = t.importSelected;
  $('backupsTitle').textContent = t.backupsTitle; $('autoBackupLabel').textContent = t.autoBackup;
  $('backupNowBtn').textContent = t.backupNow; $('backupsClose').textContent = t.close;
  const iv = $('backupInterval');
  iv.options[0].textContent = t.off; iv.options[1].textContent = t.hourly;
  iv.options[2].textContent = t.daily; iv.options[3].textContent = t.weekly;
  $('exportTitle').textContent = t.exportBySource; $('exportNote').textContent = t.exportNote;
  $('exportFormatLabel').textContent = t.exportFormat; $('exportHistoryLabel').textContent = t.exportHistory;
  $('exportAllSources').textContent = t.selectAll; $('exportNoSources').textContent = t.selectNone;
  $('exportPathLabel').textContent = t.exportPathLabel; $('exportClose').textContent = t.close;
  $('exportRun').textContent = t.exportSelected;
  $('bulkDelete').textContent = t.deleteSelected; $('bulkClear').textContent = t.clearSelection;
  $('moreBtn').textContent = t.showMore;
  document.querySelectorAll('[data-i18n]').forEach(el => {
    const k = el.dataset.i18n;
    el.textContent = k === 'tags' ? t.tagsLabel : t[k];
  });
  $('lang').value = lang;
  document.documentElement.lang = lang;
}

async function load(){
  try{
    const r = await invoke('list_bookmarks');
    items = r.items; history = r.history; folders = r.folders; tags = r.tags;
    sources = r.sources; dataPath = r.data_path; backupDir = r.backup_dir; settings = r.settings;
    render();
  }catch(err){ $('status').textContent = String(err); }
}

function smartMatch(b){
  if(!smartMode||smartMode==='recentAdd')return true;
  if(smartMode==='fav')return marks.fav.includes(b.id);
  if(smartMode==='pin')return marks.pin.includes(b.id);
  if(smartMode==='archived')return (b.archived_at||0)>0;
  const st=b.read_state||(marks.read.includes(b.id)?'unread':'');
  return st===smartMode; // unread | reading | read
}
function filtered(){
  const q = $('search').value.trim().toLowerCase();
  const matchSource = b => selSource === null || (b.browser === selSource[0] && b.profile === selSource[1]);
  let out;
  if (tab === 'history') {
    out = history.filter(b => matchSource(b) &&
      (!q || idx(b).includes(q)));
  } else {
    out = items.filter(b => matchSource(b) &&
      (selFolder === null || b.folder === selFolder) &&
      (selTag === null || b.tags.includes(selTag)) &&
      (!q || idx(b).includes(q)) && smartMatch(b));
  }
  const sort = $('sort').value;
  if (sort === 'title') out.sort((a,b) => (a.title||a.url).localeCompare(b.title||b.url));
  else if (sort === 'visits') out.sort((a,b) => b.visit_count - a.visit_count || b.last_visit - a.last_visit);
  else if (tab === 'history') out.sort((a,b) => b.last_visit - a.last_visit || b.visit_count - a.visit_count);
  else out.sort((a,b) => Math.max(b.last_visit, b.added_at, b.updated_at) - Math.max(a.last_visit, a.added_at, a.updated_at));
  return out;
}

function render(){
  const t = T[lang];
  $('tabBookmarks').textContent = `${t.tabBookmarks} (${items.length})`;
  $('tabHistory').textContent = `${t.tabHistory} (${history.length})`;
  $('tabBookmarks').classList.toggle('active', tab === 'bookmarks');
  $('tabHistory').classList.toggle('active', tab === 'history');

  $('sourceList').innerHTML =
    `<button class="side-item ${selSource===null?'active':''}" data-source="__all__"><span>📚 ${t.all}</span><span class="cnt">${tab==='history'?history.length:items.length}</span></button>` +
    sources.map(([browser, profile, bc, hc], i) => {
      const count = tab === 'history' ? hc : bc;
      if (!count) return '';
      const active = selSource && selSource[0] === browser && selSource[1] === profile;
      return `<button class="side-item ${active?'active':''}" data-source="${i}"><span>🌐 ${esc(sourceLabel(browser, profile))}</span><span class="cnt">${count}</span></button>`;
    }).join('');
  $('folderList').innerHTML =
    `<button class="side-item ${selFolder===null?'active':''}" data-folder="__all__"><span>📚 ${t.all}</span><span class="cnt">${items.length}</span></button>` +
    folders.map(([f,c]) =>
      `<button class="side-item ${selFolder===f?'active':''}" data-folder="${esc(f)}"><span>📁 ${esc(f || t.noFolder)}</span><span class="cnt">${c}</span></button>`).join('');
  $('tagList').innerHTML = tags.length
    ? tags.map(([tag,c]) =>
      `<button class="side-item ${selTag===tag?'active':''}" data-tag="${esc(tag)}"><span>#${esc(tag)}</span><span class="cnt">${c}</span></button>`).join('')
    : '<div style="color:#7a5c3e;padding:2px 9px">—</div>';
  $('folderHints').innerHTML = folders.filter(([f]) => f).map(([f]) => `<option value="${esc(f)}">`).join('');
  document.querySelectorAll('[data-source]').forEach(b => b.onclick = () => {
    if (b.dataset.source === '__all__') selSource = null;
    else { const s = sources[Number(b.dataset.source)]; selSource = [s[0], s[1]]; }
    shownLimit = 200; render();
  });
  document.querySelectorAll('[data-folder]').forEach(b => b.onclick = () => {
    selFolder = b.dataset.folder === '__all__' ? null : b.dataset.folder; shownLimit = 200; render();
  });
  document.querySelectorAll('[data-tag]').forEach(b => b.onclick = () => {
    selTag = selTag === b.dataset.tag ? null : b.dataset.tag; shownLimit = 200; render();
  });

  const out = filtered();
  const page = out.slice(0, shownLimit);
  const totalAll = tab === 'history' ? history.length : items.length;
  $('status').textContent = `${page.length} / ${out.length} ${t.shown} · ${t.total} ${totalAll} · ${t.dataFile}: ${dataPath}`;
  $('status').title = $('status').textContent;
  $('bulk').hidden = selected.size === 0;
  $('bulkCount').textContent = `${selected.size} ${t.selected}`;
  $('moreBtn').hidden = out.length <= shownLimit;

  $('list').innerHTML = page.length ? page.map(b => { const host = hostOf(b.url); return `
    <div class="card${selected.has(b.id)?' selected':''}" data-card="${b.id}" title="${esc(T[lang].hint)}">
      <input type="checkbox" class="sel" data-sel="${b.id}" ${selected.has(b.id)?'checked':''}>
      <span class="fav${b.thumb_at?' hasThumb':''}" ${b.thumb_at?`data-thumb="${b.id}"`:''}>🔖${host && favCache.get(host)!==false ? `<img alt="" loading="lazy" data-fav="${esc(host)}" src="https://${esc(host)}/favicon.ico">` : ''}</span>
      <div class="body">
        <div class="t" data-open="${b.id}">${esc(b.title || b.url)}</div>
        <div class="u" data-open="${b.id}">${esc(b.url)}</div>
        ${b.notes ? `<div class="notes">${esc(b.notes)}</div>` : ''}
        <div class="meta">
          ${b.folder ? `<span class="chip" data-chip-folder="${esc(b.folder)}">📁 ${esc(b.folder)}</span>` : ''}
          ${(b.tags || []).map(tag => `<span class="chip" data-chip-tag="${esc(tag)}">#${esc(tag)}</span>`).join('')}
          <span>🌐 ${esc(sourceLabel(b.browser, b.profile))}</span>
          ${b.read_state?`<span class="chip">${{unread:'📖 안 읽음',reading:'🔖 읽는 중',read:'✅ 읽음'}[b.read_state]||esc(b.read_state)}</span>`:''}
          ${b.archived_at?`<span class="chip" title="본문 아카이브 있음">🗄️ ${(b.archive_chars||0).toLocaleString()}자</span>`:''}
          ${b.visit_count ? `<span>${b.visit_count} ${t.visits}</span>` : ''}
          ${b.last_visit ? `<span>${t.lastVisit} ${fmtDate(b.last_visit)}</span>` : ''}
        </div>
      </div>
      <div class="acts">
        <button class="iconBtn" data-mark="fav" data-id="${b.id}" title="즐겨찾기">${marks.fav.includes(b.id)?'★':'☆'}</button><button class="iconBtn" data-mark="read" data-id="${b.id}" title="읽기 목록">📖</button><button class="iconBtn" data-mark="pin" data-id="${b.id}" title="고정">📌</button><button class="iconBtn" data-open="${b.id}" data-tip="${esc(t.open)}" aria-label="${esc(t.open)}"><span class="btnIcon">↗️</span><span class="btnLabel">${esc(t.open)}</span></button>
        ${tab === 'bookmarks' ? `<button class="iconBtn" data-edit="${b.id}" data-tip="${esc(t.edit)}" aria-label="${esc(t.edit)}"><span class="btnIcon">✏️</span><span class="btnLabel">${esc(t.edit)}</span></button>` : ''}
        <button class="iconBtn" data-del="${b.id}" data-tip="${esc(t.del)}" aria-label="${esc(t.del)}"><span class="btnIcon">🗑️</span><span class="btnLabel">${esc(t.del)}</span></button>
      </div>
    </div>`; }).join('')
    : `<div class="empty"><span class="emptyIcon">${tab === 'history' ? '🕘' : '🔖'}</span>${totalAll ? t.noMatch : (tab === 'history' ? t.emptyHistory : t.empty)}</div>`;

  document.querySelectorAll('img[data-fav]').forEach(im=>{im.onerror=()=>{favCache.set(im.dataset.fav,false);im.remove();};im.onload=()=>favCache.set(im.dataset.fav,true);});
  document.querySelectorAll('[data-thumb]').forEach(el=>{
    const io=new IntersectionObserver(async es=>{if(!es[0].isIntersecting)return;io.disconnect();
      try{const uri=await invoke('get_thumb',{id:Number(el.dataset.thumb)});
        if(uri){const im=document.createElement('img');im.alt='';im.className='thumbImg';im.src=uri;el.appendChild(im);}}catch(e){}
    });io.observe(el);});
  document.querySelectorAll('[data-mark]').forEach(el=>el.onclick=()=>{const a=marks[el.dataset.mark],id=Number(el.dataset.id),i=a.indexOf(id); if(i>=0)a.splice(i,1);else a.push(id); saveMarks(); render();});
  const sm=[['', '전체'],['fav','★ 즐겨찾기'],['unread','📖 안 읽음'],['reading','🔖 읽는 중'],['read','✅ 읽음'],['archived','🗄️ 아카이브됨'],['pin','📌 고정'],['recentAdd','🕘 최근 추가']];
  $('smartList').innerHTML=sm.map(([k,l])=>`<button class="side-item ${smartMode===k||(!smartMode&&!k)?'active':''}" data-smart="${k}"><span>${l}</span></button>`).join('');
  document.querySelectorAll('[data-smart]').forEach(b=>b.onclick=()=>{smartMode=b.dataset.smart||null; if(smartMode==='recentAdd'){$('sort').value='recent';} shownLimit=200; render();});
  const pool = tab === 'history' ? history : items;
  document.querySelectorAll('[data-sel]').forEach(el => el.onchange = () => {
    const id = Number(el.dataset.sel);
    if (el.checked) selected.add(id); else selected.delete(id);
    const card = el.closest('.card'); if (card) card.classList.toggle('selected', el.checked);
    $('bulk').hidden = selected.size === 0;
    $('bulkCount').textContent = `${selected.size} ${T[lang].selected}`;
  });
  const openItem = async id => {
    const b = pool.find(x => x.id === Number(id));
    if (!b) return;
    try{ await invoke('open_url', { id: b.id, url: b.url, kind: tab }); load(); }
    catch(err){ $('status').textContent = String(err); }
  };
  // 열기 버튼만 한 번 클릭으로 열고, 카드/제목/URL은 더블클릭해야 기본 브라우저로 열린다.
  document.querySelectorAll('button[data-open]').forEach(el =>
    el.onclick = () => openItem(el.dataset.open));
  document.querySelectorAll('[data-card]').forEach(el => el.ondblclick = e => {
    if (e.target.closest('button, input, .chip')) return;
    openItem(el.dataset.card);
  });
  document.querySelectorAll('[data-edit]').forEach(el => el.onclick = () => {
    const b = items.find(x => x.id === Number(el.dataset.edit));
    if (b) openDialog(b);
  });
  document.querySelectorAll('[data-del]').forEach(el => el.onclick = async () => {
    if (!confirm(T[lang].confirmDel)) return;
    try{
      await invoke('delete_items', { kind: tab, ids: [Number(el.dataset.del)] });
      selected.delete(Number(el.dataset.del));
      load();
    }catch(err){ $('status').textContent = String(err); }
  });
  document.querySelectorAll('[data-chip-folder]').forEach(el => el.onclick = () => { selFolder = el.dataset.chipFolder; render(); });
  document.querySelectorAll('[data-chip-tag]').forEach(el => el.onclick = () => { selTag = el.dataset.chipTag; render(); });
}

function openDialog(b){
  editingId = b ? b.id : null;
  $('dlgTitle').textContent = b ? T[lang].editTitle : T[lang].addTitle;
  $('fUrl').value = b ? b.url : '';
  $('fTitle').value = b ? b.title : '';
  $('fFolder').value = b ? b.folder : (selFolder || '');
  $('fTags').value = b ? b.tags.join(', ') : (selTag || '');
  $('fNotes').value = b ? b.notes : '';
  $('dlgErr').textContent = '';
  $('overlay').hidden = false;
  $('fUrl').focus();
}
function closeDialog(){ $('overlay').hidden = true; editingId = null; }

$('addBtn').onclick = () => openDialog(null);
$('dlgCancel').onclick = closeDialog;
$('overlay').onclick = e => { if (e.target === $('overlay')) closeDialog(); };
document.addEventListener('keydown', e => {
  if (e.key === 'Escape') { closeDialog(); closeMenus(); $('profilesOverlay').hidden = true; $('backupsOverlay').hidden = true; $('exportOverlay').hidden = true; $('importOverlay').hidden = true; $('helpOverlay').hidden = true; }
});
$('dlgSave').onclick = async () => {
  try{
    await invoke('save_bookmark', {
      id: editingId,
      url: $('fUrl').value,
      title: $('fTitle').value,
      folder: $('fFolder').value,
      tags: $('fTags').value.split(',').map(s => s.trim()).filter(Boolean),
      notes: $('fNotes').value
    });
    closeDialog(); load();
  }catch(err){ $('dlgErr').textContent = String(err); }
};
['fUrl','fTitle','fFolder','fTags','fNotes'].forEach(id =>
  $(id).addEventListener('keydown', e => { if (e.key === 'Enter') $('dlgSave').click(); }));

let searchTimer; $('search').oninput = () => { clearTimeout(searchTimer); searchTimer=setTimeout(()=>{shownLimit=200;render();},120); };
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();$('search').focus();$('search').select();}});
new IntersectionObserver(es=>{if(es[0].isIntersecting&&!$('moreBtn').hidden){shownLimit+=200;render();}}).observe($('moreBtn'));
$('sort').onchange = render;
$('moreBtn').onclick = () => { shownLimit += 200; render(); };
$('tabBookmarks').onclick = () => { tab = 'bookmarks'; selected.clear(); shownLimit = 200; render(); };
$('tabHistory').onclick = () => { tab = 'history'; selected.clear(); shownLimit = 200; render(); };
$('bulkClear').onclick = () => { selected.clear(); render(); };
$('bulkDelete').onclick = async () => {
  if (!selected.size || !confirm(T[lang].confirmBulk)) return;
  const n = selected.size;
  BuffloProgress.start('delete', T[lang].pDelete, '', { countText: n + ' ' + T[lang].selected });
  try{
    await invoke('delete_items', { kind: tab, ids: [...selected] });
    selected.clear(); await load();
    BuffloProgress.done('delete', T[lang].pDelete + ' · ' + T[lang].pDone, '', { done: n, total: n });
  }catch(err){ $('status').textContent = String(err);
    BuffloProgress.error('delete', T[lang].pDelete + ' · ' + T[lang].pFailed, String(err)); }
};

// ---------- 출처별 내보내기 ----------
// sources: [browser, profile, 북마크수, 방문기록수]. 수동 항목은 browser='' 로 온다.
function openExport(format){
  $('exportFormat').value = format;
  $('exportHistory').disabled = format !== 'json';
  $('exportStatus').textContent = '';
  $('exportSources').innerHTML = sources.length ? sources.map(([browser, profile, bc, hc], i) => {
    const pre = selSource === null || (selSource[0] === browser && selSource[1] === profile);
    return `<label class="sourceRow">
      <input type="checkbox" data-export-source="${i}" ${pre ? 'checked' : ''}>
      <span class="grow"><b>${browser ? '🌐' : '✏️'} ${esc(sourceLabel(browser, profile))}</b></span>
      <span>${T[lang].exportCounts.replace('{b}', bc).replace('{h}', hc)}</span>
    </label>`;
  }).join('') : `<div class="empty">${T[lang].noMatch}</div>`;
  $('exportOverlay').hidden = false;
}
$('exportFormat').onchange = () => { $('exportHistory').disabled = $('exportFormat').value !== 'json'; };
$('exportAllSources').onclick = () =>
  document.querySelectorAll('[data-export-source]').forEach(el => el.checked = true);
$('exportNoSources').onclick = () =>
  document.querySelectorAll('[data-export-source]').forEach(el => el.checked = false);
$('exportClose').onclick = () => { $('exportOverlay').hidden = true; };
$('exportOverlay').onclick = e => { if (e.target === $('exportOverlay')) $('exportOverlay').hidden = true; };
$('exportRun').onclick = async () => {
  const picked = [...document.querySelectorAll('[data-export-source]:checked')]
    .map(el => { const s = sources[Number(el.dataset.exportSource)]; return { browser: s[0], profile: s[1] }; });
  if (!picked.length) { $('exportStatus').textContent = T[lang].pickSource; return; }
  // 전부 선택이면 null(전체)로 보내 파일명·동작을 기존 전체 내보내기와 같게 둔다.
  const all = picked.length === sources.length;
  const expect = sources.filter((s, i) => picked.some(p => p.browser === s[0] && p.profile === s[1]))
    .reduce((a, s) => a + s[2] + ($('exportFormat').value === 'json' && $('exportHistory').checked ? s[3] : 0), 0);
  BuffloProgress.start('export', T[lang].pExport,
    $('exportFormat').value.toUpperCase() + ' · ' + ($('exportPath').value || '~/Downloads'),
    { countText: picked.length + ' / ' + sources.length + ' · ' + expect + ' ' + T[lang].items });
  try{
    $('exportRun').disabled = true;
    const r = await invoke('export_file', {
      format: $('exportFormat').value,
      destPath: $('exportPath').value,
      sources: all ? null : picked,
      includeHistory: $('exportHistory').checked
    });
    const msg = `${T[lang].exported}: ${r.path} (${r.count} ${T[lang].items})`;
    lastExportPath = r.path; $('exportOpenFolderBtn').hidden = false;
    $('exportStatus').textContent = msg;
    $('status').textContent = msg;
    BuffloProgress.done('export', T[lang].pExport + ' · ' + T[lang].pDone, msg, { done: r.count, total: r.count, unit: T[lang].items });
  }catch(err){ $('exportStatus').textContent = String(err);
    BuffloProgress.error('export', T[lang].pExport + ' · ' + T[lang].pFailed, String(err)); }
  $('exportRun').disabled = false;
};
$('exportOpenFolderBtn').onclick = async () => {
  try{ await invoke('open_folder', { path: lastExportPath }); }
  catch(err){ $('exportStatus').textContent = String(err); }
};
$('exportHtmlBtn').onclick = () => openExport('html');
$('exportJsonBtn').onclick = () => openExport('json');
let pendingImportFile = null;
function showImportDialog(file){
  if (!file) return;
  pendingImportFile = file;
  $('importFileName').textContent = T[lang].importFileIs.replace('{name}', file.name);
  $('importStatus').textContent = '';
  document.querySelector('input[name="importMode"][value="merge"]').checked = true;
  $('importOverlay').hidden = false;
}
$('importBtn').onclick = () => $('importFile').click();
$('importFile').onchange = () => {
  const file = $('importFile').files[0];
  $('importFile').value = '';
  showImportDialog(file);
};
$('importClose').onclick = () => { $('importOverlay').hidden = true; pendingImportFile = null; };
$('importOverlay').onclick = e => { if (e.target === $('importOverlay')) $('importClose').click(); };
$('importRun').onclick = async () => {
  const file = pendingImportFile;
  if (!file) return;
  const mode = document.querySelector('input[name="importMode"]:checked').value;
  BuffloProgress.start('import', T[lang].pImport, file.name,
    { countText: Math.max(1, Math.round(file.size / 1024)) + ' KB' });
  try{
    $('importRun').disabled = true;
    const content = await file.text();
    // 확장자 없는 Chromium 'Bookmarks' 파일도 고를 수 있게 내용으로 판별한다.
    const isHtml = /\.html?$/i.test(file.name) ||
      /^\s*<!doctype netscape/i.test(content) || /<DL\b/i.test(content) && /<A\s+HREF=/i.test(content);
    const r = await invoke(isHtml ? 'import_html' : 'import_json', { content, mode });
    await load();
    const msg = `${T[lang].imported}: ${r.added} ${T[lang].added} · ${r.merged} ${T[lang].merged} · ${r.skipped} ${T[lang].skipped} · ${T[lang].total} ${r.total}` +
      (r.history_total ? ` · ${T[lang].tabHistory} ${r.history_total}` : '');
    $('importStatus').textContent = msg;
    $('status').textContent = msg;
    pendingImportFile = null;
    BuffloProgress.done('import', T[lang].pImport + ' · ' + T[lang].pDone, msg,
      { countText: r.total + ' ' + T[lang].items });
    setTimeout(() => { $('importOverlay').hidden = true; }, 900);
  }catch(err){ $('importStatus').textContent = String(err);
    BuffloProgress.error('import', T[lang].pImport + ' · ' + T[lang].pFailed, String(err)); }
  $('importRun').disabled = false;
};
// 파일 끌어다 놓기로도 가져오기 (HTML/JSON, 확장자 없는 Bookmarks 파일 포함)
document.addEventListener('dragover', e => { e.preventDefault(); $('hint').textContent = T[lang].dropHint; });
document.addEventListener('dragleave', e => { if (!e.relatedTarget) $('hint').textContent = T[lang].hint; });
document.addEventListener('drop', e => {
  e.preventDefault();
  $('hint').textContent = T[lang].hint;
  const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
  if (file) showImportDialog(file);
});

$('dedupBtn').onclick = async () => {
  if (!confirm(T[lang].dedupConfirm)) return;
  BuffloProgress.start('dedup', T[lang].pDedup, '', { countText: items.length + ' ' + T[lang].items });
  try{
    const r = await invoke('dedup_bookmarks');
    await load();
    $('status').textContent = (r.removed
      ? T[lang].dedupDone.replace('{g}', r.groups).replace('{r}', r.removed)
      : T[lang].dedupNone) +
      (r.safety_backup_path ? `\n${T[lang].safetyBackup}: ${r.safety_backup_path}` : '');
    BuffloProgress.done('dedup', T[lang].pDedup + ' · ' + T[lang].pDone, $('status').textContent,
      { countText: r.removed + ' ' + T[lang].items });
  }catch(err){ $('status').textContent = String(err);
    BuffloProgress.error('dedup', T[lang].pDedup + ' · ' + T[lang].pFailed, String(err)); }
};

// ---------- 브라우저 프로필 ----------
async function scanProfiles(){
  BuffloProgress.start('scan', T[lang].pScan, T[lang].scanning);
  $('profilesStatus').textContent = T[lang].scanning;
  $('profilesList').innerHTML = '';
  try{
    profileList = await invoke('scan_profiles');
    $('profilesStatus').textContent = profileList.length ? '' : T[lang].noProfiles;
    $('profilesList').innerHTML = profileList.map((p, i) => `
      <label class="profileRow">
        <input type="checkbox" data-profile="${i}" checked>
        <span class="grow"><b>${esc(p.browser)}</b> · ${esc(p.profile)}
          <span class="path">${esc(p.path)}</span></span>
        <span>${p.has_bookmarks ? '🔖 ' + T[lang].hasBookmarks : ''} ${p.has_history ? '🕘 ' + T[lang].hasHistory : ''}</span>
      </label>`).join('');
    BuffloProgress.done('scan', T[lang].pScan + ' · ' + T[lang].pDone,
      profileList.length ? profileList.map(p => p.browser + ' · ' + p.profile).join('\n') : T[lang].noProfiles,
      { done: profileList.length, total: profileList.length });
  }catch(err){ $('profilesStatus').textContent = String(err);
    BuffloProgress.error('scan', T[lang].pScan + ' · ' + T[lang].pFailed, String(err)); }
}
async function importProfiles(paths){
  BuffloProgress.start('profiles', T[lang].pProfiles, T[lang].importing,
    { countText: (paths.length || profileList.length) + ' profile(s)' });
  $('profilesStatus').textContent = T[lang].importing;
  $('profilesImport').disabled = true; $('profilesImportAll').disabled = true;
  try{
    const r = await invoke('import_profiles', { paths });
    await load();
    let msg = T[lang].importDone.replace('{n}', r.profiles)
      .replace('{b}', r.bookmarks_upserted).replace('{h}', r.history_upserted);
    if (r.warnings && r.warnings.length) {
      msg += `\n${T[lang].warnings}:\n` + r.warnings.join('\n');
    }
    $('profilesStatus').textContent = msg;
    $('status').textContent = msg;
    BuffloProgress.done('profiles', T[lang].pProfiles + ' · ' + T[lang].pDone, msg,
      { done: r.profiles, total: r.profiles, unit: 'profile(s)' });
  }catch(err){ $('profilesStatus').textContent = String(err);
    BuffloProgress.error('profiles', T[lang].pProfiles + ' · ' + T[lang].pFailed, String(err)); }
  $('profilesImport').disabled = false; $('profilesImportAll').disabled = false;
}
$('profilesBtn').onclick = () => { $('profilesOverlay').hidden = false; scanProfiles(); };
$('profilesClose').onclick = () => { $('profilesOverlay').hidden = true; };
$('profilesOverlay').onclick = e => { if (e.target === $('profilesOverlay')) $('profilesOverlay').hidden = true; };
$('profilesRescan').onclick = scanProfiles;
$('profilesSelectAll').onclick = () =>
  document.querySelectorAll('[data-profile]').forEach(el => el.checked = true);
$('profilesSelectNone').onclick = () =>
  document.querySelectorAll('[data-profile]').forEach(el => el.checked = false);
$('profilesImportAll').onclick = () => importProfiles([]);
$('profilesImport').onclick = () => {
  const paths = [...document.querySelectorAll('[data-profile]:checked')]
    .map(el => profileList[Number(el.dataset.profile)].path);
  if (!paths.length) { $('profilesStatus').textContent = T[lang].pickProfile; return; }
  importProfiles(paths);
};

// ---------- 백업 ----------
const kindLabel = k => ({ manual: T[lang].kindManual, auto: T[lang].kindAuto,
  'pre-restore': T[lang].kindPreRestore, 'pre-dedup': T[lang].kindPreDedup }[k] || k);
async function loadBackups(){
  $('backupsDir').textContent = `${T[lang].backupDir}: ${backupDir}`;
  $('backupInterval').value = settings.backup_interval || 'off';
  try{
    const list = await invoke('list_backups');
    $('backupsList').innerHTML = list.length ? list.map(b => `
      <div class="backupRow">
        <span class="grow"><b>${esc(kindLabel(b.kind))}</b> · ${b.created_at ? new Date(b.created_at * 1000).toLocaleString(lang === 'ko' ? 'ko-KR' : 'en-US') : ''}
          · 🔖 ${b.bookmark_count} · 🕘 ${b.history_count}
          <span class="path">${esc(b.path)}</span></span>
        <button data-restore-merge="${esc(b.id)}">${T[lang].restoreMerge}</button>
        <button data-restore-replace="${esc(b.id)}">${T[lang].restoreReplace}</button>
      </div>`).join('')
      : `<div class="empty">${T[lang].noBackups}</div>`;
    const doRestore = async (id, mode) => {
      if (mode === 'replace' && !confirm(T[lang].confirmReplace)) return;
      BuffloProgress.start('restore', T[lang].pRestore, id + ' · ' + mode);
      try{
        const r = await invoke('restore_backup', { id, mode });
        await load(); await loadBackups();
        $('backupsStatus').textContent =
          T[lang].restored.replace('{mode}', mode).replace('{b}', r.bookmarks).replace('{h}', r.history) +
          (r.safety_backup_path ? `\n${T[lang].safetyBackup}: ${r.safety_backup_path}` : '');
        BuffloProgress.done('restore', T[lang].pRestore + ' · ' + T[lang].pDone, $('backupsStatus').textContent,
          { countText: (r.bookmarks + r.history) + ' ' + T[lang].items });
      }catch(err){ $('backupsStatus').textContent = String(err);
        BuffloProgress.error('restore', T[lang].pRestore + ' · ' + T[lang].pFailed, String(err)); }
    };
    document.querySelectorAll('[data-restore-merge]').forEach(el =>
      el.onclick = () => doRestore(el.dataset.restoreMerge, 'merge'));
    document.querySelectorAll('[data-restore-replace]').forEach(el =>
      el.onclick = () => doRestore(el.dataset.restoreReplace, 'replace'));
  }catch(err){ $('backupsStatus').textContent = String(err); }
}
$('backupsBtn').onclick = () => { $('backupsOverlay').hidden = false; $('backupsStatus').textContent = ''; loadBackups(); };
$('backupsClose').onclick = () => { $('backupsOverlay').hidden = true; };
$('backupsOverlay').onclick = e => { if (e.target === $('backupsOverlay')) $('backupsOverlay').hidden = true; };
$('backupNowBtn').onclick = async () => {
  BuffloProgress.start('backup', T[lang].pBackup, backupDir);
  try{
    const r = await invoke('backup_now');
    await load(); await loadBackups();
    $('backupsStatus').textContent = `${T[lang].backedUp}: ${r.path}`;
    BuffloProgress.done('backup', T[lang].pBackup + ' · ' + T[lang].pDone, r.path);
  }catch(err){ $('backupsStatus').textContent = String(err);
    BuffloProgress.error('backup', T[lang].pBackup + ' · ' + T[lang].pFailed, String(err)); }
};
$('backupOpenFolderBtn').onclick = async () => {
  try{ await invoke('open_folder', { path: backupDir }); }
  catch(err){ $('backupsStatus').textContent = String(err); }
};
$('backupInterval').onchange = async () => {
  try{
    settings = await invoke('save_settings', { backupInterval: $('backupInterval').value });
    checkAutoBackup();
  }catch(err){ $('backupsStatus').textContent = String(err); }
};

async function checkAutoBackup(){
  try{
    const r = await invoke('maybe_auto_backup');
    if (r) { $('status').textContent = `${T[lang].autoBackedUp}: ${r.path}`;
      BuffloProgress.done('backup', T[lang].pBackup + ' · ' + T[lang].pDone, r.path); }
  }catch(e){ $('status').textContent = T[lang].pBackup + ' · ' + T[lang].pFailed + ': ' + String(e); }
}

$('theme').onchange = () => { theme = $('theme').value; applyTheme(); };
$('lang').onchange = () => { lang = $('lang').value; localStorage.setItem('bufflobookmark-lang', lang); applyLang(); render(); };

// ---------- 메뉴바 (파일·편집·도구·도움말) ----------
// 메뉴 항목은 도구모음 버튼과 똑같은 동작을 한다.
const MENUS = [['menuFileBtn','menuFile'],['menuEditBtn','menuEdit'],
               ['menuToolsBtn','menuTools'],['menuHelpBtn','menuHelp']];
function closeMenus(){
  MENUS.forEach(([btn, drop]) => { $(drop).hidden = true;
    $(btn).classList.remove('open'); $(btn).setAttribute('aria-expanded','false'); });
}
function openMenu(btnId, dropId){
  const wasOpen = !$(dropId).hidden;
  closeMenus();
  if (!wasOpen) { $(dropId).hidden = false; $(btnId).classList.add('open');
    $(btnId).setAttribute('aria-expanded','true'); }
}
MENUS.forEach(([btn, drop]) => {
  $(btn).onclick = e => { e.stopPropagation(); openMenu(btn, drop); };
  // 펼쳐진 상태에서 옆 메뉴로 마우스를 옮기면 그 메뉴로 넘어간다.
  $(btn).onmouseenter = () => {
    if (MENUS.some(([, d]) => !$(d).hidden) && $(drop).hidden) openMenu(btn, drop);
  };
});
document.addEventListener('click', e => { if (!e.target.closest('.menu')) closeMenus(); });
function showHelp(which){
  $('helpTitle').textContent = which === 'about' ? T[lang].about : T[lang].usage;
  $('helpBody').textContent = which === 'about' ? T[lang].aboutBody : T[lang].usageBody;
  $('helpOverlay').hidden = false;
}
$('helpClose').onclick = () => { $('helpOverlay').hidden = true; };
$('helpOverlay').onclick = e => { if (e.target === $('helpOverlay')) $('helpOverlay').hidden = true; };
const menuActions = {
  add: () => $('addBtn').click(),
  profiles: () => $('profilesBtn').click(),
  import: () => $('importBtn').click(),
  exportHtml: () => $('exportHtmlBtn').click(),
  exportJson: () => $('exportJsonBtn').click(),
  deleteSelected: () => $('bulkDelete').click(),
  clearSelection: () => $('bulkClear').click(),
  dedup: () => $('dedupBtn').click(),
  backups: () => $('backupsBtn').click(),
  sortRecent: () => { $('sort').value = 'recent'; render(); },
  sortTitle: () => { $('sort').value = 'title'; render(); },
  sortVisits: () => { $('sort').value = 'visits'; render(); },
  usage: () => showHelp('usage'),
  about: () => showHelp('about'),
};
document.querySelectorAll('[data-menu]').forEach(el => el.onclick = () => {
  closeMenus();
  const fn = menuActions[el.dataset.menu];
  if (fn) fn();
});

applyTheme();
applyLang();
load().then(checkAutoBackup);
setInterval(checkAutoBackup, 10 * 60 * 1000);

window.__bm={get items(){return items},get history(){return history},get folders(){return folders},get selected(){return selected},load,render,esc,hostOf};
