# OMA-Bookmark v12 (0.12.0)

> v12: 페이지 아카이브(본문을 로컬 archive/<id>.txt에 저장, 링크가 죽어도 남음)+전문검색(병렬 최대 16), 브라우저 확장(extension/ 폴더, 127.0.0.1 수신 기본 꺼짐·파일 폴백), 스크린샷/대표이미지 썸네일, 읽기목록 읽음상태(안 읽음/읽는 중/읽음, 스마트 폴더). 기존 bookmarks.json 그대로 열림(새 필드 기본값). **v11 이하 빌드 금지.**
> v11: virtual-scroll streaming, favicon cache, search index+debounce, dead-link check, folder/bulk edit, smart folders (fav/read/pin), stats, CSV/Markdown export, Raindrop/Pocket import, gzip/sync backup, CSP+withGlobalTauri off, corruption auto-restore. Do not build v10 or older.


> v10 (0.10.0): renamed from BuffloBookmark to OMA-Bookmark (OMA- = public distribution, Bufflo = internal). No feature change. Do not build v9 or older for distribution.


## v9 (0.9.0) — common progress status (do not build v8 or older)

- Common progress status: export/import file, profile scan/import, dedup, backup/restore and bulk delete now show a bottom-right status card (task, current item, bar, count; indeterminate when the total is not known yet) with completion and error notices. Design, menus, data file and settings unchanged.
- 공통 진행 상태창: 파일 내보내기/가져오기, 프로필 찾기/가져오기, 중복 정리, 백업/복원, 선택 삭제 때 오른쪽 아래 상태창(작업명·현재 항목·막대·개수, 전체를 모르면 indeterminate)과 완료/실패 알림이 나옵니다. 디자인·메뉴·데이터 파일·설정은 그대로입니다.
- Check: bottom version `bufflobookmark-v9 · v0.9.0`; start a long task and watch the status card, then its completion notice; force a failure (bad path/URL) and check the error notice stays until closed.

Import, back up, export and clean browser bookmarks and history (v0.9.0).

- **Browser profiles**: scan Chrome/Chromium/Brave/Edge/Vivaldi/Opera/Thorium/Yandex
  (including snap/flatpak) and Firefox/LibreWolf/Waterfox/Floorp/Zen profiles, then
  import bookmarks **and history**. Profile files are read only — browser data is
  never modified; a locked history database is read from a temporary copy.
  Importing again merges and updates instead of duplicating.
- Bookmarks / History tabs, source (browser + profile) filter with counts,
  folder and tag filters, search, sorting (recent / title / most visited),
  multi-select delete, double-click to open in your default browser.
- **Remove duplicates**: merges bookmarks with the same URL (visits summed,
  tags combined) after making a safety backup.
- **Backups**: manual backup, auto backup (off/hourly/daily/weekly, checked
  while the app runs), restore by merge or replace (replace makes a safety
  backup first). Backups live in `~/.local/share/bufflobookmark/backups/`.
- Import JSON (this app's export/backup, a BuffloBox bookmark backup, or a
  Chromium `Bookmarks` file) and Netscape HTML; export HTML (browser-importable,
  folder tree preserved) or JSON. Empty export path means `~/Downloads`.
- **Export by source (v0.3.0)**: Export HTML / Export JSON opens a dialog where
  you check the browser/profile sources to include (manual items included,
  with bookmark/history counts per source). HTML exports the selected sources'
  bookmarks; JSON can also include their history. Selecting every source is
  the old whole export; a single source puts its name in the file name
  (e.g. `bookmarks-chrome-default-….html`).
- Add/edit/delete bookmarks by hand, with folders, tags and notes.
- Everything is stored in one local JSON file
  (`~/.local/share/bufflobookmark/bookmarks.json`) — no account, no cloud.
  v1 data files open unchanged.

English by default; switch to Korean in the top-right language selector.

## What's new in v0.8.0

- **File / Edit / Tools / Help menu bar**: the top now starts with menus,
  like the other Bufflo programs (program name stays in the title bar
  only). File = add, import from browser profiles / file, export
  HTML/JSON; Edit = delete selected, clear selection, clean duplicates;
  Tools = backup / restore, clean duplicates, sort order; Help = how to
  use, about. Menu items do exactly what the toolbar buttons do; click
  a menu, then slide across to the next one, Esc or click outside to
  close. Language and theme stay on the right of the menu bar.
- **Search moved to the row below**: the search box left the top bar and
  sits in its own row under the toolbar, full width.
- **No feature changes**: import, export, backup/restore, duplicate
  cleaning, add/edit/delete and double-click to open work exactly as in
  v0.7.0; data file and settings are unchanged. Version at the
  bottom-right corner (`bufflobookmark-v9 · v0.9.0`).

## What's new in v0.7.0

- **BuffloZip v25 size**: icons and fonts go back to the BuffloZip v25
  level (body text 13px, toolbar buttons 52x46 with a 20px icon and a
  12px name label under it, list rows and sidebar tightened to match).
  The fast mouse-over tooltip on every toolbar / row button is kept.
- **No program name in front of the menu**: the top bar no longer shows
  the program name; it starts with the search box, language and theme
  stay on the right. Version stays at the bottom-right corner
  (`bufflobookmark-v7 · v0.7.0`).
- **No feature changes**: import (browser profiles / file), export
  HTML/JSON, backup/restore, duplicate cleaning, add/edit/delete and
  double-click to open in your default browser work exactly as in
  v0.6.0; data file and settings are unchanged.

## What's new in v0.6.0

- **Unified Bufflo screen** (same layout as the other Bufflo programs):
  top bar with logo, search in the middle, language + 🎨 theme on the
  right; below it one big-icon toolbar (64px buttons, 28px icons, small
  name label under each icon, fast tooltip on mouse-over, only
  ➕ Add highlighted); left sidebar (Bookmarks/History, sources, folders,
  tags); bookmarks/history as list rows (checkbox, favicon, bold title,
  address, folder/tag chips, visit info, open/edit/delete on the right);
  status bar at the bottom with the version at the bottom-right corner
  (`bufflobookmark-v6 · v0.6.0`).
- **Themes**: the common Bufflo 6 themes (dark green / navy / dark gray /
  cafe caramel / light gray / slate blue), cafe caramel by default,
  picked with 🎨 at the top right and remembered.
- **No feature changes**: import (browser profiles / file), export
  HTML/JSON with badges, backup/restore, duplicate cleaning, add/edit/
  delete and double-click to open in your default browser all work
  exactly as in v0.5.0; data file and settings are unchanged.

## What's new in v0.5.0

- **Big icon buttons, name on mouse-over**: the top-bar buttons (add, import
  from browser profiles / file, export HTML / JSON, backup / restore, clean
  duplicates) and each card's open / edit / delete buttons are now large
  icons only. Hover (or keyboard-focus) a button and its name appears in a
  tooltip right away, in the selected language. Export HTML and JSON keep a
  small HTML / JSON badge so they stay distinguishable. Dialog buttons keep
  their text, since those are choices to read.

## What's new in v0.4.0

- **New icon** in the BuffloZip style (purple tile, navy outline, teal badge):
  an open book with a bookmark ribbon and a star badge — clearly different from
  BuffloZip and the other Bufflo apps. Icons now ship at 32/128/256/512/1024.
- **Intuitive names, grouped in the top bar**: **Import** (🌐 From browser
  profiles / 📄 From file (HTML/JSON)), **Export** (📤 HTML file / 📤 JSON
  file), **💾 Backup / restore**, **🧹 Clean duplicates**, **+ Add bookmark**.
  Dialogs use the same words (Import from browser profiles, Backup / restore,
  Export to a file, Restore: merge / Restore: replace all).
- **Double-click opens in your default browser.** Single-clicking a card no
  longer opens it by accident; the Open button still works with one click.
- **Duplicate cleaning fixed**: the same page written differently is now one
  duplicate — http/https, `www.`, trailing slash, `#fragment`, default ports
  and tracking parameters (`utm_*`, `fbclid`, `gclid`, …) are ignored, query
  order does not matter. The kept bookmark gets the cleanest URL (https, no
  tracking), combined tags/notes/visit counts, and a safety backup is still
  made first. Different paths, real query values and subdomains stay separate.
- **Import from file**: choosing merge vs. replace is now an explicit dialog
  (no confusing OK/Cancel), the extension-less Chromium `Bookmarks` file can
  be picked, HTML is detected by content, and you can drag & drop a file onto
  the window. Profile import gained Select all / Select none.
- **Backup / export**: “📁 Open backup folder” and, after exporting, “📁 Open
  exported folder”. Exported files are named `bufflobookmark-export-…`, and a
  typed file path gets the matching `.html`/`.json` extension automatically.

## Build (Ubuntu / Arch Linux)

```bash
./build-appimage.sh --install-deps --install
# quick test:
cd src-tauri && env -u LD_LIBRARY_PATH -u WEBKIT_EXEC_PATH cargo run
```

---

# OMA-Bookmark (한국어)

브라우저 북마크·방문기록을 가져오고, 백업하고, 내보내고, 중복을 정리하는 프로그램입니다 (v0.8.0).

- **브라우저 프로필**: Chrome/Chromium/Brave/Edge/Vivaldi/Opera/Thorium/Yandex
  (snap/flatpak 포함)와 Firefox/LibreWolf/Waterfox/Floorp/Zen 프로필을 찾아
  북마크와 **방문기록**을 가져옵니다. 프로필 파일은 읽기만 하고 브라우저
  데이터는 수정하지 않습니다(잠긴 기록 DB는 임시 복사본으로 읽음).
  다시 가져오면 중복 없이 병합·갱신됩니다.
- 북마크/방문기록 탭, 출처(브라우저+프로필) 필터와 개수, 폴더·태그 분류,
  검색, 정렬(최근/제목/방문), 여러 개 선택 삭제, 더블클릭해 기본 브라우저로 열기.
- **중복 정리**: 같은 URL 북마크를 하나로 병합합니다(방문수 합산, 태그 합침).
  정리 전 안전 백업을 먼저 만듭니다.
- **백업**: 수동 백업, 자동 백업(끔/매시간/매일/매주, 앱이 켜진 동안 확인),
  병합/교체 복원(교체 전 안전 백업). 백업 위치는
  `~/.local/share/bufflobookmark/backups/`입니다.
- 가져오기: JSON(이 앱 내보내기/백업, BuffloBox 북마크 백업, Chromium
  `Bookmarks` 파일)과 Netscape HTML. 내보내기: HTML(브라우저 가져오기 호환,
  폴더 구조 유지)과 JSON. 경로를 비우면 `~/Downloads`에 저장됩니다.
- **출처별 내보내기 (v0.3.0)**: HTML/JSON 내보내기 버튼을 누르면 출처 선택
  창이 열립니다. 브라우저·프로필 출처(수동 항목 포함, 출처마다 북마크·
  방문기록 개수 표시)를 체크해 골라 내보낼 수 있습니다. HTML은 선택한
  출처의 북마크만, JSON은 방문기록 포함 여부도 고를 수 있습니다. 전부
  선택하면 기존 전체 내보내기와 같고, 출처 하나만 고르면 파일명에 출처가
  붙습니다(예: `bookmarks-chrome-default-….html`).
- 수동 추가/수정/삭제, 폴더·태그·메모.
- 데이터는 로컬 JSON 파일 하나(`~/.local/share/bufflobookmark/bookmarks.json`)에만
  저장되고 계정도 클라우드도 없습니다. v1 데이터 파일 그대로 열립니다.

기본 언어는 영어이고, 오른쪽 위에서 한국어로 바꿀 수 있습니다.

## v0.8.0에서 좋아진 것

- **파일·편집·도구·도움말 메뉴바**: 상단이 다른 Bufflo 프로그램처럼
  메뉴부터 시작해요(프로그램 이름은 타이틀바에만). 파일 = 추가,
  브라우저 프로필/파일 가져오기, HTML/JSON 내보내기; 편집 = 선택 삭제,
  선택 해제, 중복 정리; 도구 = 백업/복원, 중복 정리, 정렬 방식;
  도움말 = 사용법, 정보. 메뉴 항목은 도구모음 버튼과 똑같이 동작하고,
  메뉴를 펼친 뒤 옆으로 옮기면 넘어가며 Esc나 바깥 클릭으로 닫혀요.
  언어·테마는 메뉴바 오른쪽 그대로예요.
- **검색 입력은 아래 칸으로**: 검색창이 상단 바에서 도구모음 아래
  전용 줄로 내려가 전체 너비로 나와요.
- **기능 변경 없음**: 가져오기, 내보내기, 백업/복원, 중복 정리,
  추가/수정/삭제, 더블클릭 열기는 v0.7.0과 똑같이 됩니다. 데이터
  파일과 설정도 그대로예요. 버전은 오른쪽 아래 구석
  (`bufflobookmark-v9 · v0.9.0`)에 나옵니다.

## v0.7.0에서 좋아진 것

- **BuffloZip v25 사이즈**: 아이콘·폰트를 BuffloZip v25 수준으로
  되돌렸어요(본문 13px, 도구모음 버튼 52x46·아이콘 20px·아래 이름표
  12px, 리스트 행과 사이드바도 같은 규격으로 조임). 도구모음·행
  버튼의 마우스오버 툴팁은 그대로 유지합니다.
- **메뉴 앞 프로그램 이름 제거**: 상단 바에 프로그램 이름을 넣지
  않고 검색창부터 시작해요. 언어·테마는 오른쪽 그대로, 버전은
  오른쪽 아래 구석(`bufflobookmark-v7 · v0.7.0`)에 나옵니다.
- **기능 변경 없음**: 가져오기(브라우저 프로필/파일), HTML/JSON
  내보내기, 백업/복원, 중복 정리, 추가/수정/삭제, 더블클릭으로
  기본 브라우저 열기는 v0.6.0과 똑같이 됩니다. 데이터 파일과
  설정도 그대로예요.

## v0.6.0에서 좋아진 것

- **전체 프로그램 공통 화면**으로 맞췄습니다: 상단 바(왼쪽 로고, 가운데
  검색, 오른쪽 언어 + 🎨 테마), 그 아래 큰 아이콘 도구모음 한 줄(64px
  버튼, 28px 아이콘, 아이콘 아래 작은 이름표, 마우스오버 툴팁, 강조는
  ➕ 추가 하나만), 왼쪽 사이드바(북마크/방문기록, 출처, 폴더, 태그),
  가운데 리스트 행(체크박스, 파비콘, 굵은 제목, 주소, 폴더/태그 칩,
  방문 정보, 오른쪽 열기/수정/삭제), 하단 상태바와 오른쪽 아래 구석
  버전 표기(`bufflobookmark-v6 · v0.6.0`).
- **테마**: Bufflo 공통 6종(다크그린·곤색·다크그레이·카페 카라멜·
  연한그레이·슬레이트 블루), 기본은 카페 카라멜, 오른쪽 위 🎨에서
  고르면 기억합니다.
- **기능 변경 없음**: 가져오기(브라우저 프로필/파일), HTML/JSON 내보내기
  (배지 구별), 백업/복원, 중복 정리, 추가/수정/삭제, 더블클릭 기본
  브라우저 열기가 v0.5.0과 똑같이 동작하고 데이터 파일·설정도 그대로입니다.

## v0.5.0에서 좋아진 것

- **버튼 아이콘 크게, 이름은 마우스오버로**: 위쪽 버튼(추가, 브라우저
  프로필/파일에서 가져오기, HTML/JSON 내보내기, 백업/복원, 중복 정리)과
  카드마다의 열기/수정/삭제 버튼이 큰 아이콘만으로 바뀌었습니다. 마우스를
  올리거나 키보드 포커스를 주면 선택한 언어로 이름이 바로 툴팁으로
  보입니다. HTML/JSON 내보내기는 작은 HTML/JSON 배지가 붙어 구별됩니다.
  창 안의 선택 버튼은 읽어야 하는 선택이라 글자를 그대로 뒀습니다.

## v0.4.0에서 좋아진 것

- **아이콘 변경**: BuffloZip처럼 보라 바탕·남색 테두리·청록 배지 스타일로,
  책갈피 리본이 꽂힌 책 + 별 배지라 Zip 등 다른 Bufflo 프로그램과 구별됩니다.
  아이콘은 32/128/256/512/1024 크기로 들어갑니다.
- **이름을 직관적으로, 위쪽에 묶어서**: **가져오기**(🌐 브라우저 프로필에서 /
  📄 파일에서 (HTML/JSON)), **내보내기**(📤 HTML 파일로 / 📤 JSON 파일로),
  **💾 백업/복원**, **🧹 중복 정리**, **+ 북마크 추가**. 창 제목도 같은 말을
  씁니다(브라우저 프로필에서 가져오기, 백업/복원, 파일로 내보내기,
  복원: 병합 / 복원: 전부 교체).
- **더블클릭하면 기본 브라우저로 열립니다.** 카드를 한 번 눌러도 실수로 열리지
  않고, 열기 버튼은 한 번 클릭으로 그대로 열립니다.
- **중복 정리 수정**: 같은 페이지인데 표기만 다른 것도 중복으로 봅니다 —
  http/https, `www.`, 끝 슬래시, `#부분`, 기본 포트, 추적 파라미터
  (`utm_*`, `fbclid`, `gclid` 등)는 무시하고 쿼리 순서도 상관없습니다.
  남는 북마크는 가장 깨끗한 주소(https, 추적 없음)로 통일되고 태그·메모·
  방문수가 합쳐지며, 정리 전 안전 백업은 그대로 먼저 만듭니다. 경로가 다르거나
  실제 쿼리 값이 다르거나 서브도메인이 다르면 별개로 둡니다.
- **파일에서 가져오기**: 병합/교체를 헷갈리는 확인/취소 대신 선택 창으로
  고르고, 확장자 없는 Chromium `Bookmarks` 파일도 고를 수 있으며, HTML은
  내용으로 판별하고, 파일을 창에 끌어다 놓아도 가져옵니다. 프로필 가져오기에는
  전부 선택/선택 해제가 생겼습니다.
- **백업/내보내기**: “📁 백업 폴더 열기”와 내보낸 뒤 “📁 내보낸 폴더 열기”가
  생겼습니다. 내보낸 파일명은 `bufflobookmark-export-…`이고, 파일 경로를 직접
  적으면 맞는 `.html`/`.json` 확장자가 자동으로 붙습니다.

## 빌드 (Ubuntu / Arch Linux)

```bash
./build-appimage.sh --install-deps --install
```
