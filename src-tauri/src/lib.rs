// OMA-Bookmark v4 — 아이콘 교체(Zip식 보라 바탕+책갈피), 직관적인 이름
// (가져오기 브라우저/파일 · 백업/복원 · 내보내기 HTML/JSON · 중복 정리),
// 더블클릭 시 기본 브라우저 열기, 중복 판정 개선(http/https·www·끝 슬래시·
// #부분·추적 파라미터를 같은 페이지로), 파일 가져오기 병합/교체 선택창,
// 확장자 없는 Chromium Bookmarks 파일·끌어다 놓기 가져오기, 폴더 열기.
// OMA-Bookmark v2 — BuffloBox/SRVR 북마크 관리(bookmarks.rs, 2,579줄)와 대조해
// v1(수동 북마크만)에 없던 원본 본체를 새로 구현했다. 원본 코드는 복사하지 않았다.
//   - 브라우저 프로필 스캔/가져오기: Chromium 계열(Bookmarks JSON + History SQLite),
//     Firefox 계열(places.sqlite). 프로필 파일은 읽기 전용으로만 다룬다.
//     잠긴 DB는 임시 복사본(-wal 포함, -shm 제외)을 읽기 전용으로 연다.
//   - 다시 가져오기 병합 규칙, 방문기록, 출처 필터, 선택 삭제,
//     같은 URL 중복 병합(안전 백업 먼저), 백업/복원(병합·교체)/주기 자동 백업,
//     HTML(Netscape)·JSON 내보내기, HTML·Chromium Bookmarks 파일 가져오기.
// 저장: 로컬 JSON 하나. v1 형식 {version,next_id,bookmarks}에 history/settings와
// 북마크의 browser/profile/added_at를 선택 필드로 더했다 — v1 파일 그대로 열린다.

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Bookmark {
    #[serde(default)]
    pub id: i64,
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default)]
    pub visit_count: i64,
    #[serde(default)]
    pub last_visit: i64,
    #[serde(default)]
    pub browser: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub added_at: i64,
    /// v12 읽기 상태: "" | "unread" | "reading" | "read"
    #[serde(default)]
    pub read_state: String,
    /// v12 본문 아카이브 시각(0=없음). 본문은 data_dir/archive/<id>.txt
    #[serde(default)]
    pub archived_at: i64,
    #[serde(default)]
    pub archive_chars: i64,
    /// v12 스크린샷/대표이미지 썸네일 시각(0=없음). 파일은 data_dir/thumbs/<id>.*
    #[serde(default)]
    pub thumb_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct HistoryItem {
    #[serde(default)]
    pub id: i64,
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub browser: String,
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub visit_count: i64,
    #[serde(default)]
    pub last_visit: i64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    #[serde(default = "default_interval")]
    pub backup_interval: String,
    #[serde(default)]
    pub last_backup_at: i64,
}
fn default_interval() -> String {
    "off".into()
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            backup_interval: default_interval(),
            last_backup_at: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct Store {
    #[serde(default = "default_version")]
    version: i64,
    #[serde(default)]
    next_id: i64,
    #[serde(default)]
    bookmarks: Vec<Bookmark>,
    #[serde(default)]
    history: Vec<HistoryItem>,
    #[serde(default)]
    settings: Settings,
}
fn default_version() -> i64 {
    1
}
impl Default for Store {
    fn default() -> Self {
        Store {
            version: 1,
            next_id: 1,
            bookmarks: Vec::new(),
            history: Vec::new(),
            settings: Settings::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct BackupFile {
    #[serde(default = "default_version")]
    version: i64,
    #[serde(default)]
    created_at: i64,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    bookmarks: Vec<Bookmark>,
    #[serde(default)]
    history: Vec<HistoryItem>,
}

#[derive(Serialize)]
pub struct ListResult {
    pub items: Vec<Bookmark>,
    pub history: Vec<HistoryItem>,
    pub total: usize,
    pub history_total: usize,
    pub folders: Vec<(String, usize)>,
    pub tags: Vec<(String, usize)>,
    pub sources: Vec<(String, String, usize, usize)>,
    pub data_path: String,
    pub backup_dir: String,
    pub settings: Settings,
}

#[derive(Serialize, Default)]
pub struct ImportResult {
    pub added: usize,
    pub merged: usize,
    pub skipped: usize,
    pub total: usize,
    pub history_added: usize,
    pub history_merged: usize,
    pub history_total: usize,
}

#[derive(Serialize, Clone)]
pub struct BrowserProfile {
    pub browser: String,
    pub profile: String,
    pub path: String,
    pub kind: String,
    pub has_bookmarks: bool,
    pub has_history: bool,
}

#[derive(Serialize)]
pub struct ProfileImportResult {
    pub profiles: usize,
    pub bookmarks_found: usize,
    pub bookmarks_upserted: usize,
    pub history_found: usize,
    pub history_upserted: usize,
    pub warnings: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct BackupInfo {
    pub id: String,
    pub created_at: i64,
    pub kind: String,
    pub path: String,
    pub bookmark_count: usize,
    pub history_count: usize,
    pub exists: bool,
}

#[derive(Serialize)]
pub struct DedupResult {
    pub groups: usize,
    pub removed: usize,
    pub safety_backup_path: String,
}

#[derive(Serialize)]
pub struct RestoreResult {
    pub mode: String,
    pub bookmarks: usize,
    pub history: usize,
    pub safety_backup_path: String,
}

#[derive(Serialize)]
pub struct ExportResult {
    pub path: String,
    pub count: usize,
    pub history_count: usize,
}

#[derive(Deserialize, Clone)]
pub struct SourceSel {
    #[serde(default)]
    pub browser: String,
    #[serde(default)]
    pub profile: String,
}

fn source_selected(sel: &Option<Vec<SourceSel>>, browser: &str, profile: &str) -> bool {
    match sel {
        None => true,
        Some(list) => list
            .iter()
            .any(|s| s.browser == browser && s.profile == profile),
    }
}

fn export_slug(sel: &Option<Vec<SourceSel>>) -> String {
    match sel {
        None => String::new(),
        Some(list) if list.len() == 1 => {
            let raw = if list[0].browser.is_empty() {
                "manual".to_string()
            } else if list[0].profile.is_empty() {
                list[0].browser.clone()
            } else {
                format!("{}-{}", list[0].browser, list[0].profile)
            };
            let slug: String = raw
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect();
            format!("-{}", slug.trim_matches('-'))
        }
        Some(_) => "-selected".to_string(),
    }
}

static LOCK: Mutex<()> = Mutex::new(());

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}
fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("bufflobookmark");
        }
    }
    home_dir().join(".local/share/bufflobookmark")
}
fn data_path() -> PathBuf {
    data_dir().join("bookmarks.json")
}
fn backups_dir() -> PathBuf {
    data_dir().join("backups")
}

fn load_store() -> Result<Store, String> {
    let p = data_path();
    if !p.exists() {
        return Ok(Store::default());
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    if text.trim().is_empty() {
        return Ok(Store::default());
    }
    if let Ok(mut s) = serde_json::from_str::<Store>(&text) {
        if s.next_id <= 0 {
            s.next_id = s
                .bookmarks
                .iter()
                .map(|b| b.id)
                .chain(s.history.iter().map(|h| h.id))
                .max()
                .unwrap_or(0)
                + 1;
        }
        return Ok(s);
    }
    if let Ok(items) = serde_json::from_str::<Vec<Bookmark>>(&text) {
        let next = items.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        return Ok(Store {
            version: 1,
            next_id: next,
            bookmarks: items,
            history: Vec::new(),
            settings: Settings::default(),
        });
    }
    // 손상 시 최신 백업 자동 복원
    if let Ok(backups) = list_backups_blocking() {
        if let Some(b) = backups.first() {
            if let Ok(raw) = std::fs::read_to_string(&b.path) {
                if let Ok(data) = serde_json::from_str::<BackupFile>(&raw) {
                    let next = data
                        .bookmarks
                        .iter()
                        .map(|x| x.id)
                        .chain(data.history.iter().map(|x| x.id))
                        .max()
                        .unwrap_or(0)
                        + 1;
                    let store = Store {
                        version: 1,
                        next_id: next,
                        bookmarks: data.bookmarks,
                        history: data.history,
                        settings: Settings::default(),
                    };
                    let _ = save_store(&store);
                    return Ok(store);
                }
            }
        }
    }
    let items: Vec<Bookmark> =
        serde_json::from_str(&text).map_err(|e| format!("bookmarks.json parse error: {e}"))?;
    let next = items.iter().map(|b| b.id).max().unwrap_or(0) + 1;
    Ok(Store {
        version: 1,
        next_id: next,
        bookmarks: items,
        history: Vec::new(),
        settings: Settings::default(),
    })
}

fn save_store(store: &Store) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("bookmarks.json.tmp");
    let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, data_path()).map_err(|e| e.to_string())
}

fn normalize_url(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.is_empty() {
        return Err("URL is empty".into());
    }
    if u.starts_with("http://") || u.starts_with("https://") || u.starts_with("ftp://") {
        return Ok(u.to_string());
    }
    if u.contains("://") {
        return Err(format!(
            "Only http://, https:// or ftp:// URLs are allowed: {u}"
        ));
    }
    if let Some((scheme, rest)) = u.split_once(':') {
        let scheme_like = !scheme.is_empty()
            && scheme
                .chars()
                .next()
                .map(|c| c.is_ascii_alphabetic())
                .unwrap_or(false)
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
        let port_like = rest
            .chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false);
        if scheme_like && !port_like {
            return Err(format!(
                "Only http://, https:// or ftp:// URLs are allowed: {u}"
            ));
        }
    }
    Ok(format!("https://{u}"))
}

fn clean_tags(tags: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags {
        let t = t.trim().trim_start_matches('#').trim().to_string();
        if !t.is_empty() && !out.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
            out.push(t);
        }
    }
    out
}

fn usable_bookmark_url(url: &str) -> bool {
    let u = url.trim();
    !u.is_empty() && !u.starts_with("place:")
}
fn usable_history_url(url: &str) -> bool {
    let u = url.trim();
    if u.is_empty() {
        return false;
    }
    for prefix in [
        "place:",
        "chrome://",
        "chrome-extension://",
        "about:",
        "data:",
        "javascript:",
        "moz-extension://",
        "view-source:",
    ] {
        if u.starts_with(prefix) {
            return false;
        }
    }
    true
}

// ---------- 병합 규칙 (원본 upsert 의미) ----------
// 북마크 동일성: url+folder+browser+profile. 제목은 새 값 우선(비면 유지),
// 방문수/마지막 방문은 최댓값(재가져오기 이중 합산 방지), 추가일은 가장 이른 값.
fn upsert_bookmarks(store: &mut Store, items: Vec<Bookmark>, now: i64) -> (usize, usize, usize) {
    let mut index: HashMap<(String, String, String, String), usize> = HashMap::new();
    for (i, b) in store.bookmarks.iter().enumerate() {
        index.insert(
            (
                b.url.clone(),
                b.folder.clone(),
                b.browser.clone(),
                b.profile.clone(),
            ),
            i,
        );
    }
    let (mut added, mut merged, mut skipped) = (0usize, 0usize, 0usize);
    for mut item in items {
        item.url = item.url.trim().to_string();
        if !usable_bookmark_url(&item.url) {
            skipped += 1;
            continue;
        }
        item.folder = item.folder.trim().to_string();
        item.tags = clean_tags(item.tags);
        let key = (
            item.url.clone(),
            item.folder.clone(),
            item.browser.clone(),
            item.profile.clone(),
        );
        if let Some(&i) = index.get(&key) {
            let e = &mut store.bookmarks[i];
            if !item.title.trim().is_empty() {
                e.title = item.title.trim().to_string();
            }
            for t in item.tags {
                if !e.tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                    e.tags.push(t);
                }
            }
            if e.notes.is_empty() {
                e.notes = item.notes;
            }
            e.visit_count = e.visit_count.max(item.visit_count.max(0));
            e.last_visit = e.last_visit.max(item.last_visit.max(0));
            if item.added_at > 0 && (e.added_at == 0 || item.added_at < e.added_at) {
                e.added_at = item.added_at;
            }
            e.updated_at = now;
            merged += 1;
        } else {
            item.id = store.next_id;
            store.next_id += 1;
            if item.created_at == 0 {
                item.created_at = now;
            }
            item.updated_at = now;
            index.insert(key, store.bookmarks.len());
            store.bookmarks.push(item);
            added += 1;
        }
    }
    (added, merged, skipped)
}

fn upsert_history(store: &mut Store, items: Vec<HistoryItem>) -> (usize, usize) {
    let mut index: HashMap<(String, String, String), usize> = HashMap::new();
    for (i, h) in store.history.iter().enumerate() {
        index.insert((h.url.clone(), h.browser.clone(), h.profile.clone()), i);
    }
    let (mut added, mut merged) = (0usize, 0usize);
    for mut item in items {
        item.url = item.url.trim().to_string();
        if !usable_history_url(&item.url) {
            continue;
        }
        let key = (item.url.clone(), item.browser.clone(), item.profile.clone());
        if let Some(&i) = index.get(&key) {
            let e = &mut store.history[i];
            if !item.title.trim().is_empty() {
                e.title = item.title.trim().to_string();
            }
            e.visit_count = e.visit_count.max(item.visit_count.max(0));
            e.last_visit = e.last_visit.max(item.last_visit.max(0));
            merged += 1;
        } else {
            item.id = store.next_id;
            store.next_id += 1;
            index.insert(key, store.history.len());
            store.history.push(item);
            added += 1;
        }
    }
    (added, merged)
}

/// 북마크 방문 정보를 같은 출처 방문기록으로 보강.
fn enrich_from_history(store: &mut Store) {
    let map: HashMap<(String, String, String), (i64, i64)> = store
        .history
        .iter()
        .map(|h| {
            (
                (h.url.clone(), h.browser.clone(), h.profile.clone()),
                (h.visit_count, h.last_visit),
            )
        })
        .collect();
    for b in store.bookmarks.iter_mut() {
        if let Some((count, last)) = map.get(&(b.url.clone(), b.browser.clone(), b.profile.clone()))
        {
            b.visit_count = b.visit_count.max(*count);
            b.last_visit = b.last_visit.max(*last);
        }
    }
}

// ---------- 프로필 탐색 ----------
fn is_file(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.is_file()).unwrap_or(false)
}
fn is_dir(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.is_dir()).unwrap_or(false)
}

struct Candidate {
    browser: &'static str,
    rel: &'static str,
    kind: &'static str,
}

fn candidates() -> Vec<Candidate> {
    let c = |browser, rel| Candidate {
        browser,
        rel,
        kind: "chromium",
    };
    let f = |browser, rel| Candidate {
        browser,
        rel,
        kind: "firefox",
    };
    vec![
        c("Chrome", ".config/google-chrome"),
        c("Chrome", ".config/google-chrome-beta"),
        c("Chrome", ".config/google-chrome-unstable"),
        c("Chromium", ".config/chromium"),
        c("Chromium", ".config/chromium-browser"),
        c("Chromium", ".config/ungoogled-chromium"),
        c("Brave", ".config/BraveSoftware/Brave-Browser"),
        c("Brave", ".config/BraveSoftware/Brave-Browser-Beta"),
        c("Brave", ".config/BraveSoftware/Brave-Browser-Nightly"),
        c("Edge", ".config/microsoft-edge"),
        c("Edge", ".config/microsoft-edge-beta"),
        c("Edge", ".config/microsoft-edge-dev"),
        c("Vivaldi", ".config/vivaldi"),
        c("Vivaldi", ".config/vivaldi-snapshot"),
        c("Opera", ".config/opera"),
        c("Opera", ".config/opera-gx"),
        c("Thorium", ".config/thorium"),
        c("Thorium", ".config/Thorium"),
        c("Yandex", ".config/yandex/browser"),
        c("Chromium", "snap/chromium/common/chromium"),
        c("Brave", "snap/brave/common/BraveSoftware/Brave-Browser"),
        c("Opera", "snap/opera/common/.config/opera"),
        c("Chrome", ".var/app/com.google.Chrome/config/google-chrome"),
        c("Chromium", ".var/app/org.chromium.Chromium/config/chromium"),
        c(
            "Brave",
            ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
        ),
        c("Edge", ".var/app/com.microsoft.Edge/config/microsoft-edge"),
        c("Vivaldi", ".var/app/com.vivaldi.Vivaldi/config/vivaldi"),
        c("Thorium", ".var/app/org.chromium.Thorium/config/thorium"),
        f("Firefox", ".mozilla/firefox"),
        f("Firefox", "snap/firefox/common/.mozilla/firefox"),
        f("Firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox"),
        f("LibreWolf", ".librewolf"),
        f(
            "LibreWolf",
            ".var/app/io.gitlab.librewolf-community/.librewolf",
        ),
        f("Waterfox", ".waterfox"),
        f("Floorp", ".floorp"),
        f("Zen", ".zen"),
    ]
}

fn profile_display_name(dir: &Path, root: &Path) -> String {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let parent = dir
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if dir == root {
        if parent.is_empty() {
            "Default".into()
        } else {
            format!("Default ({parent})")
        }
    } else if parent.is_empty() || name.is_empty() {
        if name.is_empty() {
            "Default".into()
        } else {
            name
        }
    } else {
        format!("{name} ({parent})")
    }
}

fn add_chromium_profile(browser: &str, dir: &Path, root: &Path, out: &mut Vec<BrowserProfile>) {
    let has_bookmarks = is_file(&dir.join("Bookmarks"));
    let has_history = is_file(&dir.join("History"));
    if !has_bookmarks && !has_history {
        return;
    }
    out.push(BrowserProfile {
        browser: browser.to_string(),
        profile: profile_display_name(dir, root),
        path: dir.to_string_lossy().to_string(),
        kind: "chromium".into(),
        has_bookmarks,
        has_history,
    });
}

fn scan_chromium_root(browser: &str, root: &Path, out: &mut Vec<BrowserProfile>) {
    if !is_dir(root) {
        return;
    }
    add_chromium_profile(browser, root, root, out);
    if let Ok(entries) = std::fs::read_dir(root) {
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| is_dir(p))
            .collect();
        dirs.sort();
        for dir in dirs {
            add_chromium_profile(browser, &dir, root, out);
        }
    }
}

fn add_firefox_profile(browser: &str, dir: &Path, out: &mut Vec<BrowserProfile>) {
    if !is_file(&dir.join("places.sqlite")) {
        return;
    }
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Firefox profile".into());
    out.push(BrowserProfile {
        browser: browser.to_string(),
        profile: name,
        path: dir.to_string_lossy().to_string(),
        kind: "firefox".into(),
        has_bookmarks: true,
        has_history: true,
    });
}

fn scan_firefox_root(browser: &str, root: &Path, out: &mut Vec<BrowserProfile>) {
    if !is_dir(root) {
        return;
    }
    if let Ok(raw) = std::fs::read_to_string(root.join("profiles.ini")) {
        let mut in_profile = false;
        let mut rel: Option<String> = None;
        let mut is_relative = true;
        for line in raw.lines() {
            let line = line.trim();
            if line.starts_with('[') && line.ends_with(']') {
                if in_profile {
                    if let Some(r) = rel.take() {
                        if !r.is_empty() {
                            let resolved = if is_relative {
                                root.join(&r)
                            } else {
                                PathBuf::from(&r)
                            };
                            add_firefox_profile(browser, &resolved, out);
                        }
                    }
                }
                in_profile = line.starts_with("[Profile");
                rel = None;
                is_relative = true;
                continue;
            }
            if in_profile {
                if let Some((key, val)) = line.split_once('=') {
                    match key.trim() {
                        "Path" => rel = Some(val.trim().to_string()),
                        "IsRelative" => is_relative = val.trim() != "0",
                        _ => {}
                    }
                }
            }
        }
        if in_profile {
            if let Some(r) = rel.take() {
                if !r.is_empty() {
                    let resolved = if is_relative {
                        root.join(&r)
                    } else {
                        PathBuf::from(&r)
                    };
                    add_firefox_profile(browser, &resolved, out);
                }
            }
        }
    }
    fn walk(
        browser: &str,
        dir: &Path,
        depth: usize,
        visited: &mut HashSet<PathBuf>,
        out: &mut Vec<BrowserProfile>,
    ) {
        if depth > 4 {
            return;
        }
        let real = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if !visited.insert(real) {
            return;
        }
        if is_file(&dir.join("places.sqlite")) {
            add_firefox_profile(browser, dir, out);
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let p = entry.path();
                if is_dir(&p) {
                    walk(browser, &p, depth + 1, visited, out);
                }
            }
        }
    }
    let mut visited = HashSet::new();
    walk(browser, root, 0, &mut visited, out);
}

fn scan_profiles_blocking() -> Vec<BrowserProfile> {
    let home = home_dir();
    let mut out: Vec<BrowserProfile> = Vec::new();
    for cand in candidates() {
        let root = home.join(cand.rel);
        if cand.kind == "firefox" {
            scan_firefox_root(cand.browser, &root, &mut out);
        } else {
            scan_chromium_root(cand.browser, &root, &mut out);
        }
    }
    out.sort_by(|a, b| {
        a.browser
            .cmp(&b.browser)
            .then(a.profile.cmp(&b.profile))
            .then(a.path.cmp(&b.path))
    });
    let mut seen: HashSet<String> = HashSet::new();
    out.retain(|p| {
        let key = std::fs::canonicalize(&p.path)
            .map(|c| c.to_string_lossy().to_string())
            .unwrap_or_else(|_| p.path.clone());
        seen.insert(key)
    });
    // 네이티브/flatpak/snap이 같이 있으면 이름이 겹쳐 병합 키가 합쳐지므로
    // 충돌할 때만 경로를 붙여 구분한다.
    let mut counts: HashMap<(String, String), usize> = HashMap::new();
    for p in &out {
        *counts
            .entry((p.browser.clone(), p.profile.clone()))
            .or_insert(0) += 1;
    }
    for p in &mut out {
        if counts
            .get(&(p.browser.clone(), p.profile.clone()))
            .copied()
            .unwrap_or(0)
            > 1
        {
            let rel = Path::new(&p.path)
                .strip_prefix(&home)
                .map(|r| r.to_string_lossy().to_string())
                .unwrap_or_else(|_| p.path.clone());
            p.profile = format!("{} [{}]", p.profile, rel);
        }
    }
    out
}

fn resolve_profiles(paths: &[String]) -> Vec<BrowserProfile> {
    let scanned = scan_profiles_blocking();
    if paths.is_empty() {
        return scanned;
    }
    let mut out = Vec::new();
    for path in paths {
        if let Some(p) = scanned.iter().find(|p| &p.path == path) {
            out.push(p.clone());
            continue;
        }
        let dir = PathBuf::from(path);
        if is_file(&dir.join("places.sqlite")) {
            add_firefox_profile("Firefox", &dir, &mut out);
        } else {
            add_chromium_profile("Chromium", &dir, &dir, &mut out);
        }
    }
    out
}

// ---------- 프로필 파싱 ----------
fn chromium_time(raw: i64) -> i64 {
    if raw <= 0 {
        return 0;
    }
    let secs = raw / 1_000_000 - 11_644_473_600;
    if secs < 0 {
        0
    } else {
        secs
    }
}
fn firefox_time(raw: i64) -> i64 {
    if raw <= 0 {
        0
    } else {
        raw / 1_000_000
    }
}

fn walk_chrome_bookmarks(
    node: &serde_json::Value,
    folder: &str,
    browser: &str,
    profile: &str,
    out: &mut Vec<Bookmark>,
) {
    let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("");
    match node.get("type").and_then(|v| v.as_str()).unwrap_or("") {
        "url" => {
            if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
                if usable_bookmark_url(url) {
                    let added_raw = match node.get("date_added") {
                        Some(serde_json::Value::String(s)) => s.parse::<i64>().unwrap_or(0),
                        Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0),
                        _ => 0,
                    };
                    out.push(Bookmark {
                        url: url.trim().to_string(),
                        title: name.to_string(),
                        folder: folder.to_string(),
                        browser: browser.to_string(),
                        profile: profile.to_string(),
                        added_at: chromium_time(added_raw),
                        ..Default::default()
                    });
                }
            }
        }
        "folder" => {
            let current = if folder.is_empty() {
                name.to_string()
            } else if name.is_empty() {
                folder.to_string()
            } else {
                format!("{folder} > {name}")
            };
            if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
                for child in children {
                    walk_chrome_bookmarks(child, &current, browser, profile, out);
                }
            }
        }
        _ => {}
    }
}

fn parse_chromium_bookmarks_json(
    raw: &str,
    browser: &str,
    profile: &str,
) -> Result<Vec<Bookmark>, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("bookmark JSON error: {e}"))?;
    let roots = parsed
        .get("roots")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "bookmark JSON has no roots".to_string())?;
    let mut keys: Vec<&String> = roots.keys().collect();
    keys.sort_by_key(|k| match k.as_str() {
        "bookmark_bar" => (0, String::new()),
        "other" => (1, String::new()),
        "synced" => (2, String::new()),
        other => (3, other.to_string()),
    });
    let mut out = Vec::new();
    for key in keys {
        if key == "sync_transaction_version" || key == "meta_info" {
            continue;
        }
        let node = &roots[key];
        let label = node
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(key.as_str());
        let prefix = if key == "synced" {
            format!("Synced > {label}")
        } else {
            label.to_string()
        };
        if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
            for child in children {
                walk_chrome_bookmarks(child, &prefix, browser, profile, &mut out);
            }
        }
    }
    Ok(out)
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// 잠긴 브라우저 DB를 임시 폴더로 복사(-wal 포함, -shm 제외)해 읽기 전용으로 연다.
/// 원본 파일은 절대 수정하지 않는다. 반환 경로들은 사용 후 지워야 한다.
fn open_browser_db_copy(path: &Path) -> Result<(Connection, Vec<PathBuf>), String> {
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let base = std::env::temp_dir().join(format!("bufflobookmark-{}-{}", std::process::id(), seq));
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(PathBuf::from(format!("{}{}", base.display(), suffix)));
    }
    let mut copied: Vec<PathBuf> = Vec::new();
    let mut copy_ok = true;
    for suffix in ["", "-wal"] {
        let src = PathBuf::from(format!("{}{}", path.display(), suffix));
        if suffix.is_empty() || is_file(&src) {
            let dst = PathBuf::from(format!("{}{}", base.display(), suffix));
            match std::fs::copy(&src, &dst) {
                Ok(_) => copied.push(dst),
                Err(_) => {
                    copy_ok = false;
                    break;
                }
            }
        }
    }
    let target = if copy_ok { base } else { path.to_path_buf() };
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    match Connection::open_with_flags(&target, flags) {
        Ok(conn) => {
            let _ = conn.busy_timeout(std::time::Duration::from_millis(5000));
            Ok((conn, copied))
        }
        Err(e) => {
            for f in &copied {
                let _ = std::fs::remove_file(f);
            }
            Err(format!("{}: {e}", path.display()))
        }
    }
}

fn cleanup_temp(files: &[PathBuf]) {
    for f in files {
        let _ = std::fs::remove_file(f);
    }
    // 복사본을 열 때 SQLite가 만든 -shm/-wal 잔재도 정리
    for f in files {
        for suffix in ["-shm", "-wal"] {
            let _ = std::fs::remove_file(PathBuf::from(format!("{}{}", f.display(), suffix)));
        }
    }
}

fn table_columns(conn: &Connection, table: &str) -> HashSet<String> {
    let mut cols = HashSet::new();
    if !table.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return cols;
    }
    if let Ok(mut stmt) = conn.prepare(&format!("PRAGMA table_info({table})")) {
        if let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(1)) {
            for name in rows.flatten() {
                cols.insert(name);
            }
        }
    }
    cols
}

fn query_url_rows(conn: &Connection, sql: &str) -> Result<Vec<(String, String, i64, i64)>, String> {
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn parse_chromium_history(
    profile: &BrowserProfile,
    warnings: &mut Vec<String>,
) -> Vec<HistoryItem> {
    let file = PathBuf::from(&profile.path).join("History");
    if !is_file(&file) {
        return Vec::new();
    }
    let (conn, temps) = match open_browser_db_copy(&file) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!("{} history: {e}", profile.profile));
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    let cols = table_columns(&conn, "urls");
    if !cols.contains("url") {
        warnings.push(format!(
            "{}: History DB schema not recognized",
            profile.profile
        ));
    } else {
        let title = if cols.contains("title") {
            "COALESCE(title,'')"
        } else {
            "''"
        };
        let count = if cols.contains("visit_count") {
            "COALESCE(visit_count,0)"
        } else {
            "0"
        };
        let last = if cols.contains("last_visit_time") {
            "COALESCE(last_visit_time,0)"
        } else {
            "0"
        };
        let sql = format!("SELECT url, {title}, {count}, {last} FROM urls WHERE url <> ''");
        match query_url_rows(&conn, &sql) {
            Ok(rows) => {
                for (url, title, count, last) in rows {
                    if usable_history_url(&url) {
                        out.push(HistoryItem {
                            url: url.trim().to_string(),
                            title,
                            browser: profile.browser.clone(),
                            profile: profile.profile.clone(),
                            visit_count: count.max(0),
                            last_visit: chromium_time(last),
                            ..Default::default()
                        });
                    }
                }
            }
            Err(e) => warnings.push(format!("{} history query failed: {e}", profile.profile)),
        }
    }
    drop(conn);
    cleanup_temp(&temps);
    out
}

fn firefox_folder_path(
    parent: Option<i64>,
    folders: &HashMap<i64, (Option<i64>, String)>,
) -> Option<String> {
    const SKIP: [&str; 10] = [
        "root",
        "places root",
        "bookmarks menu",
        "toolbar",
        "unfiled bookmarks",
        "mobile bookmarks",
        "menu",
        "unfiled",
        "mobile",
        "",
    ];
    let mut parts: Vec<String> = Vec::new();
    let mut current = parent;
    for _ in 0..40 {
        let Some(id) = current else { break };
        let Some((next_parent, title)) = folders.get(&id) else {
            break;
        };
        if title.trim().eq_ignore_ascii_case("tags") {
            let parent_title = next_parent
                .and_then(|pid| folders.get(&pid))
                .map(|(_, t)| t.trim().to_lowercase());
            if matches!(
                parent_title.as_deref(),
                None | Some("") | Some("root") | Some("places root")
            ) {
                return None; // 태그 루트 아래는 실제 북마크 복사본이라 제외
            }
        }
        if !SKIP.contains(&title.trim().to_lowercase().as_str()) {
            parts.push(title.clone());
        }
        current = *next_parent;
    }
    parts.reverse();
    Some(parts.join(" > "))
}

fn parse_firefox(
    profile: &BrowserProfile,
    warnings: &mut Vec<String>,
) -> (Vec<Bookmark>, Vec<HistoryItem>) {
    let file = PathBuf::from(&profile.path).join("places.sqlite");
    if !is_file(&file) {
        warnings.push(format!("{}: places.sqlite not found", profile.profile));
        return (Vec::new(), Vec::new());
    }
    let (conn, temps) = match open_browser_db_copy(&file) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!("{}: {e}", profile.profile));
            return (Vec::new(), Vec::new());
        }
    };
    let mut bookmarks = Vec::new();
    let mut history = Vec::new();
    let place_cols = table_columns(&conn, "moz_places");
    if !place_cols.contains("url") {
        warnings.push(format!("{}: moz_places.url not found", profile.profile));
        drop(conn);
        cleanup_temp(&temps);
        return (bookmarks, history);
    }
    {
        let title = if place_cols.contains("title") {
            "COALESCE(title,'')"
        } else {
            "''"
        };
        let count = if place_cols.contains("visit_count") {
            "COALESCE(visit_count,0)"
        } else {
            "0"
        };
        let last = if place_cols.contains("last_visit_date") {
            "COALESCE(last_visit_date,0)"
        } else {
            "0"
        };
        let hidden = if place_cols.contains("hidden") {
            " AND COALESCE(hidden,0) = 0"
        } else {
            ""
        };
        let sql = format!(
            "SELECT url, {title}, {count}, {last} FROM moz_places \
                           WHERE url <> ''{hidden} AND ({count} > 0 OR {last} > 0)"
        );
        match query_url_rows(&conn, &sql) {
            Ok(rows) => {
                for (url, title, count, last) in rows {
                    if usable_history_url(&url) {
                        history.push(HistoryItem {
                            url: url.trim().to_string(),
                            title,
                            browser: profile.browser.clone(),
                            profile: profile.profile.clone(),
                            visit_count: count.max(0),
                            last_visit: firefox_time(last),
                            ..Default::default()
                        });
                    }
                }
            }
            Err(e) => warnings.push(format!("{} history query failed: {e}", profile.profile)),
        }
    }
    let bm_cols = table_columns(&conn, "moz_bookmarks");
    if bm_cols.contains("type") && bm_cols.contains("parent") && bm_cols.contains("fk") {
        let mut folders: HashMap<i64, (Option<i64>, String)> = HashMap::new();
        if let Ok(mut stmt) =
            conn.prepare("SELECT id, parent, COALESCE(title,'') FROM moz_bookmarks WHERE type = 2")
        {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, String>(2)?,
                ))
            }) {
                for (id, parent, title) in rows.flatten() {
                    folders.insert(id, (parent, title));
                }
            }
        }
        let date = if bm_cols.contains("dateAdded") {
            "COALESCE(b.dateAdded,0)"
        } else {
            "0"
        };
        let count = if place_cols.contains("visit_count") {
            "COALESCE(p.visit_count,0)"
        } else {
            "0"
        };
        let last = if place_cols.contains("last_visit_date") {
            "COALESCE(p.last_visit_date,0)"
        } else {
            "0"
        };
        let sql = format!(
            "SELECT COALESCE(b.title,''), {date}, b.parent, p.url, {count}, {last} \
                           FROM moz_bookmarks b JOIN moz_places p ON p.id = b.fk WHERE b.type = 1"
        );
        match conn.prepare(&sql) {
            Ok(mut stmt) => {
                match stmt.query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                    ))
                }) {
                    Ok(rows) => {
                        for row in rows.flatten() {
                            let (title, added, parent, url, count, last) = row;
                            if usable_bookmark_url(&url) {
                                if let Some(folder) = firefox_folder_path(parent, &folders) {
                                    bookmarks.push(Bookmark {
                                        url: url.trim().to_string(),
                                        title,
                                        folder,
                                        browser: profile.browser.clone(),
                                        profile: profile.profile.clone(),
                                        added_at: firefox_time(added),
                                        visit_count: count.max(0),
                                        last_visit: firefox_time(last),
                                        ..Default::default()
                                    });
                                }
                            }
                        }
                    }
                    Err(e) => {
                        warnings.push(format!("{} bookmark query failed: {e}", profile.profile))
                    }
                }
            }
            Err(e) => warnings.push(format!("{} bookmark query failed: {e}", profile.profile)),
        }
    } else {
        warnings.push(format!(
            "{}: moz_bookmarks schema not recognized",
            profile.profile
        ));
    }
    drop(conn);
    cleanup_temp(&temps);
    (bookmarks, history)
}

fn collect_profile(
    profile: &BrowserProfile,
    warnings: &mut Vec<String>,
) -> (Vec<Bookmark>, Vec<HistoryItem>) {
    if profile.kind == "firefox" {
        return parse_firefox(profile, warnings);
    }
    let mut bookmarks = Vec::new();
    let file = PathBuf::from(&profile.path).join("Bookmarks");
    if is_file(&file) {
        match std::fs::read_to_string(&file) {
            Ok(raw) => {
                match parse_chromium_bookmarks_json(&raw, &profile.browser, &profile.profile) {
                    Ok(items) => bookmarks = items,
                    Err(e) => warnings.push(format!("{} {e}", profile.profile)),
                }
            }
            Err(e) => warnings.push(format!(
                "{} bookmark file read failed: {e}",
                profile.profile
            )),
        }
    }
    let history = parse_chromium_history(profile, warnings);
    (bookmarks, history)
}

// ---------- 백업 / 복원 / 중복 병합 ----------
fn stamp_string() -> String {
    // 로컬 시각 파일명. date 명령이 없으면 unix 초.
    if let Ok(out) = std::process::Command::new("date")
        .arg("+%Y%m%d-%H%M%S")
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    }
    now_secs().to_string()
}

fn write_backup(store: &Store, kind: &str) -> Result<BackupInfo, String> {
    let dir = backups_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("backup folder: {e}"))?;
    let now = now_secs();
    let data = BackupFile {
        version: 1,
        created_at: now,
        kind: kind.to_string(),
        bookmarks: store.bookmarks.clone(),
        history: store.history.clone(),
    };
    let mut path = dir.join(format!("bookmarks-backup-{}-{}.json", stamp_string(), kind));
    let mut suffix = 1;
    while path.exists() {
        suffix += 1;
        path = dir.join(format!(
            "bookmarks-backup-{}-{}-{}.json",
            stamp_string(),
            kind,
            suffix
        ));
    }
    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("backup write: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(BackupInfo {
        id: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        created_at: now,
        kind: kind.to_string(),
        path: path.to_string_lossy().to_string(),
        bookmark_count: data.bookmarks.len(),
        history_count: data.history.len(),
        exists: true,
    })
}

fn list_backups_blocking() -> Result<Vec<BackupInfo>, String> {
    let dir = backups_dir();
    let mut out: Vec<BackupInfo> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("bookmarks-backup-") || !name.ends_with(".json") {
                continue;
            }
            let (mut created_at, mut kind) = (0i64, String::new());
            let (mut bc, mut hc) = (0usize, 0usize);
            if let Ok(raw) = std::fs::read_to_string(&path) {
                if let Ok(data) = serde_json::from_str::<BackupFile>(&raw) {
                    created_at = data.created_at;
                    kind = data.kind;
                    bc = data.bookmarks.len();
                    hc = data.history.len();
                }
            }
            if kind.is_empty() {
                // 파일명에서 종류 추정: bookmarks-backup-<stamp>-<kind>.json
                let stem = name.trim_end_matches(".json");
                kind = stem.rsplit('-').next().unwrap_or("manual").to_string();
            }
            out.push(BackupInfo {
                id: name,
                created_at,
                kind,
                path: path.to_string_lossy().to_string(),
                bookmark_count: bc,
                history_count: hc,
                exists: true,
            });
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.id.cmp(&a.id)));
    out.truncate(100);
    Ok(out)
}

/// 중복 판정용 주소 키. 같은 페이지인데 표기만 다른 경우를 하나로 본다:
/// http/https 동일, 호스트 대소문자·www. 무시, 기본 포트(80/443) 무시,
/// 끝 슬래시 무시, #부분 무시, 추적 파라미터(utm_*·fbclid·gclid 등) 무시,
/// 나머지 쿼리는 순서 무시. 경로 대소문자와 실제 쿼리 값은 구분한다.
fn dedup_key(raw: &str) -> String {
    let u = raw.trim();
    let (scheme, rest) = match u.split_once("://") {
        Some((s, r)) => (s.to_ascii_lowercase(), r),
        None => return u.to_ascii_lowercase(),
    };
    if scheme != "http" && scheme != "https" {
        return u.to_string();
    }
    let rest = rest.split('#').next().unwrap_or(rest);
    let (authority, path_query) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    // userinfo 제거, 호스트 소문자, www. 제거, 기본 포트 제거
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h, p),
        _ => (hostport, ""),
    };
    let mut host = host.to_ascii_lowercase();
    if let Some(h) = host.strip_prefix("www.") {
        host = h.to_string();
    }
    let port = if port == "80" || port == "443" {
        ""
    } else {
        port
    };
    let (path, query) = match path_query.split_once('?') {
        Some((p, q)) => (p, q),
        None => (path_query, ""),
    };
    let path = path.trim_end_matches('/');
    let mut params: Vec<&str> = query
        .split('&')
        .filter(|kv| {
            if kv.is_empty() {
                return false;
            }
            let name = kv.split('=').next().unwrap_or("").to_ascii_lowercase();
            !(name.starts_with("utm_")
                || matches!(
                    name.as_str(),
                    "fbclid"
                        | "gclid"
                        | "dclid"
                        | "msclkid"
                        | "mc_cid"
                        | "mc_eid"
                        | "igshid"
                        | "yclid"
                        | "_hsenc"
                        | "_hsmi"
                        | "vero_id"
                ))
        })
        .collect();
    params.sort_unstable();
    let mut key = format!("{host}");
    if !port.is_empty() {
        key.push(':');
        key.push_str(port);
    }
    key.push_str(path);
    if !params.is_empty() {
        key.push('?');
        key.push_str(&params.join("&"));
    }
    key
}

/// 남길 주소 선호도: https > 추적 파라미터 없음 > 짧은 주소.
fn url_preference(url: &str) -> (bool, bool, std::cmp::Reverse<usize>) {
    let lower = url.to_ascii_lowercase();
    (
        lower.starts_with("https://"),
        !lower.contains("utm_") && !lower.contains("fbclid") && !lower.contains("gclid"),
        std::cmp::Reverse(url.len()),
    )
}

/// 같은 페이지 북마크 병합(dedup_key 기준). 남길 행: 폴더 있음 > https 주소 >
/// 방문수 > 마지막 방문 > 제목 길이. 방문수는 합산, 태그·메모는 합치고,
/// 폴더가 비면 다른 행 폴더를 가져오고, 추가일은 가장 이른 값.
fn dedup_store(store: &mut Store, now: i64) -> (usize, usize) {
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, b) in store.bookmarks.iter().enumerate() {
        groups.entry(dedup_key(&b.url)).or_default().push(i);
    }
    let dup_groups: Vec<Vec<usize>> = groups.into_values().filter(|v| v.len() > 1).collect();
    let group_count = dup_groups.len();
    if group_count == 0 {
        return (0, 0);
    }
    let mut remove: HashSet<i64> = HashSet::new();
    for idxs in &dup_groups {
        let keep_idx = *idxs
            .iter()
            .max_by(|&&a, &&b| {
                let (x, y) = (&store.bookmarks[a], &store.bookmarks[b]);
                (!x.folder.is_empty())
                    .cmp(&!y.folder.is_empty())
                    .then(url_preference(&x.url).cmp(&url_preference(&y.url)))
                    .then(x.visit_count.cmp(&y.visit_count))
                    .then(x.last_visit.cmp(&y.last_visit))
                    .then(x.title.len().cmp(&y.title.len()))
            })
            .unwrap();
        let visit_sum: i64 = idxs
            .iter()
            .map(|&i| store.bookmarks[i].visit_count.max(0))
            .sum();
        let last_visit = idxs
            .iter()
            .map(|&i| store.bookmarks[i].last_visit)
            .max()
            .unwrap_or(0);
        let added_at = idxs
            .iter()
            .map(|&i| store.bookmarks[i].added_at)
            .filter(|v| *v > 0)
            .min()
            .unwrap_or(0);
        let mut tags: Vec<String> = Vec::new();
        for &i in idxs {
            tags.extend(store.bookmarks[i].tags.clone());
        }
        let title = if store.bookmarks[keep_idx].title.is_empty() {
            idxs.iter()
                .map(|&i| store.bookmarks[i].title.clone())
                .find(|t| !t.is_empty())
                .unwrap_or_default()
        } else {
            store.bookmarks[keep_idx].title.clone()
        };
        // 메모는 서로 다른 것만 줄바꿈으로 합친다(하나만 남기면 정보가 사라진다).
        let mut note_parts: Vec<String> = Vec::new();
        for &i in idxs {
            let n = store.bookmarks[i].notes.trim().to_string();
            if !n.is_empty() && !note_parts.contains(&n) {
                note_parts.push(n);
            }
        }
        let notes = note_parts.join("\n");
        // 남길 행 폴더가 비어 있으면 다른 행의 폴더를 가져온다.
        let folder = if store.bookmarks[keep_idx].folder.is_empty() {
            idxs.iter()
                .map(|&i| store.bookmarks[i].folder.clone())
                .find(|f| !f.is_empty())
                .unwrap_or_default()
        } else {
            store.bookmarks[keep_idx].folder.clone()
        };
        // 주소는 가장 깨끗한 표기(https·추적 파라미터 없음·짧은 것)로 통일한다.
        let best_url = idxs
            .iter()
            .map(|&i| store.bookmarks[i].url.clone())
            .max_by(|a, b| url_preference(a).cmp(&url_preference(b)))
            .unwrap_or_default();
        for &i in idxs {
            if i != keep_idx {
                remove.insert(store.bookmarks[i].id);
            }
        }
        let keep = &mut store.bookmarks[keep_idx];
        keep.url = best_url;
        keep.folder = folder;
        keep.title = title;
        keep.notes = notes;
        keep.tags = clean_tags(tags);
        keep.visit_count = visit_sum;
        keep.last_visit = last_visit;
        keep.added_at = added_at;
        keep.updated_at = now;
    }
    let before = store.bookmarks.len();
    store.bookmarks.retain(|b| !remove.contains(&b.id));
    (group_count, before - store.bookmarks.len())
}

// ---------- HTML 내보내기/가져오기 ----------
fn html_escape(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn html_unescape(v: &str) -> String {
    v.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[derive(Default)]
struct FolderNode {
    links: Vec<(String, String, i64)>,
    children: BTreeMap<String, FolderNode>,
}
fn insert_folder_path(root: &mut FolderNode, folder: &str, title: &str, url: &str, added: i64) {
    let mut node = root;
    for part in folder.split(" > ") {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        node = node.children.entry(part.to_string()).or_default();
    }
    node.links.push((title.to_string(), url.to_string(), added));
}
fn write_folder_node(out: &mut String, node: &FolderNode, depth: usize) {
    let indent = "    ".repeat(depth);
    for (name, child) in &node.children {
        out.push_str(&format!(
            "{indent}<DT><H3>{}</H3>\n{indent}<DL><p>\n",
            html_escape(name)
        ));
        write_folder_node(out, child, depth + 1);
        out.push_str(&format!("{indent}</DL><p>\n"));
    }
    for (title, url, added) in &node.links {
        let label = if title.is_empty() { url } else { title };
        out.push_str(&format!(
            "{indent}<DT><A HREF=\"{}\" ADD_DATE=\"{}\">{}</A>\n",
            html_escape(url),
            (*added).max(0),
            html_escape(label)
        ));
    }
}
fn bookmarks_to_html(items: &[Bookmark]) -> String {
    let mut root = FolderNode::default();
    for item in items {
        let added = if item.added_at > 0 {
            item.added_at
        } else {
            item.created_at
        };
        insert_folder_path(&mut root, &item.folder, &item.title, &item.url, added);
    }
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
        <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
        <TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
    );
    write_folder_node(&mut out, &root, 1);
    out.push_str("</DL><p>\n");
    out
}

/// Netscape 북마크 HTML 파싱: <H3> 폴더, <DL>/</DL> 깊이, <A HREF=..>제목</A>.
fn parse_bookmarks_html(raw: &str) -> Vec<Bookmark> {
    let lower = raw.to_lowercase();
    let bytes = raw.as_bytes();
    let mut out: Vec<Bookmark> = Vec::new();
    let mut folder_stack: Vec<String> = Vec::new();
    let mut pending_folder: Option<String> = None;
    let mut i = 0usize;
    while i < raw.len() {
        let Some(rel) = lower[i..].find('<') else {
            break;
        };
        let start = i + rel;
        let Some(rel_end) = lower[start..].find('>') else {
            break;
        };
        let end = start + rel_end;
        let tag = &lower[start + 1..end];
        let tag_name: String = tag
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '/')
            .collect();
        match tag_name.as_str() {
            "h3" => {
                if let Some(close) = lower[end..].find("</h3>") {
                    pending_folder = Some(html_unescape(raw[end + 1..end + close].trim()));
                    i = end + close + 5;
                    continue;
                }
            }
            "dl" => {
                folder_stack.push(pending_folder.take().unwrap_or_default());
            }
            "/dl" => {
                folder_stack.pop();
            }
            "a" => {
                let attrs = &raw[start + 1..end];
                if let Some(href) = attr_value(attrs, "href") {
                    let title = match lower[end..].find("</a>") {
                        Some(close) => html_unescape(raw[end + 1..end + close].trim()),
                        None => String::new(),
                    };
                    let added = attr_value(attrs, "add_date")
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    let folder = folder_stack
                        .iter()
                        .filter(|f| !f.is_empty())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" > ");
                    if usable_bookmark_url(&href) {
                        out.push(Bookmark {
                            url: href,
                            title,
                            folder,
                            added_at: added.max(0),
                            browser: "HTML".into(),
                            profile: "import".into(),
                            ..Default::default()
                        });
                    }
                }
            }
            _ => {}
        }
        i = end + 1;
        let _ = bytes;
    }
    out
}

fn attr_value(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_lowercase();
    let mut search_from = 0usize;
    while let Some(rel) = lower[search_from..].find(name) {
        let pos = search_from + rel;
        let before_ok = pos == 0 || !lower.as_bytes()[pos - 1].is_ascii_alphanumeric();
        let after = pos + name.len();
        let rest = attrs[after..].trim_start();
        if before_ok && rest.starts_with('=') {
            let rest = rest[1..].trim_start();
            if let Some(stripped) = rest.strip_prefix('"') {
                if let Some(end) = stripped.find('"') {
                    return Some(html_unescape(&stripped[..end]));
                }
            } else if let Some(stripped) = rest.strip_prefix('\'') {
                if let Some(end) = stripped.find('\'') {
                    return Some(html_unescape(&stripped[..end]));
                }
            } else {
                let v: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
                if !v.is_empty() {
                    return Some(html_unescape(&v));
                }
            }
        }
        search_from = pos + name.len();
    }
    None
}

fn expand_home(path: &str) -> PathBuf {
    let p = path.trim();
    if p == "~" {
        return home_dir();
    }
    if let Some(rest) = p.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(p)
}

// ---------- Tauri 명령 ----------
#[tauri::command]
fn list_bookmarks() -> Result<ListResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let store = load_store()?;
    let mut folders: BTreeMap<String, usize> = BTreeMap::new();
    let mut tags: BTreeMap<String, usize> = BTreeMap::new();
    let mut sources: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    for b in &store.bookmarks {
        *folders.entry(b.folder.clone()).or_insert(0) += 1;
        for t in &b.tags {
            *tags.entry(t.clone()).or_insert(0) += 1;
        }
        sources
            .entry((b.browser.clone(), b.profile.clone()))
            .or_insert((0, 0))
            .0 += 1;
    }
    for h in &store.history {
        sources
            .entry((h.browser.clone(), h.profile.clone()))
            .or_insert((0, 0))
            .1 += 1;
    }
    Ok(ListResult {
        total: store.bookmarks.len(),
        history_total: store.history.len(),
        items: store.bookmarks,
        history: store.history,
        folders: folders.into_iter().collect(),
        tags: tags.into_iter().collect(),
        sources: sources
            .into_iter()
            .map(|((b, p), (bc, hc))| (b, p, bc, hc))
            .collect(),
        data_path: data_path().to_string_lossy().to_string(),
        backup_dir: backups_dir().to_string_lossy().to_string(),
        settings: store.settings,
    })
}

#[tauri::command]
fn save_bookmark(
    id: Option<i64>,
    url: String,
    title: String,
    folder: String,
    tags: Vec<String>,
    notes: String,
) -> Result<Bookmark, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let url = normalize_url(&url)?;
    let folder = folder.trim().to_string();
    let mut store = load_store()?;
    // 같은 출처 안에서 url+folder 중복 거부 (다른 브라우저에서 온 같은 항목은 별개)
    let self_source = id
        .and_then(|eid| store.bookmarks.iter().find(|b| b.id == eid))
        .map(|b| (b.browser.clone(), b.profile.clone()))
        .unwrap_or_default();
    if store.bookmarks.iter().any(|b| {
        b.url == url
            && b.folder == folder
            && b.browser == self_source.0
            && b.profile == self_source.1
            && Some(b.id) != id
    }) {
        return Err("A bookmark with the same URL and folder already exists".into());
    }
    let now = now_secs();
    let saved = match id {
        Some(existing) => {
            let b = store
                .bookmarks
                .iter_mut()
                .find(|b| b.id == existing)
                .ok_or("Bookmark not found; refresh the list")?;
            b.url = url;
            b.title = title.trim().to_string();
            b.folder = folder;
            b.tags = clean_tags(tags);
            b.notes = notes.trim().to_string();
            b.updated_at = now;
            b.clone()
        }
        None => {
            let b = Bookmark {
                id: store.next_id,
                url,
                title: title.trim().to_string(),
                folder,
                tags: clean_tags(tags),
                notes: notes.trim().to_string(),
                created_at: now,
                updated_at: now,
                ..Default::default()
            };
            store.next_id += 1;
            store.bookmarks.push(b.clone());
            b
        }
    };
    save_store(&store)?;
    Ok(saved)
}

#[tauri::command]
fn delete_bookmark(id: i64) -> Result<bool, String> {
    delete_items("bookmarks".into(), vec![id]).map(|n| n > 0)
}

/// kind: "bookmarks" | "history"
#[tauri::command]
fn delete_items(kind: String, ids: Vec<i64>) -> Result<usize, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    if ids.is_empty() {
        return Ok(0);
    }
    let set: HashSet<i64> = ids.into_iter().collect();
    let mut store = load_store()?;
    let before = if kind == "history" {
        store.history.len()
    } else {
        store.bookmarks.len()
    };
    if kind == "history" {
        store.history.retain(|h| !set.contains(&h.id));
    } else {
        store.bookmarks.retain(|b| !set.contains(&b.id));
    }
    let after = if kind == "history" {
        store.history.len()
    } else {
        store.bookmarks.len()
    };
    if after != before {
        save_store(&store)?;
    }
    Ok(before - after)
}

#[tauri::command]
fn open_url(id: i64, url: String, kind: String) -> Result<String, String> {
    let url = normalize_url(&url)?;
    std::process::Command::new("xdg-open")
        .arg(&url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("xdg-open failed: {e}"))?;
    if id > 0 {
        if let Ok(_g) = LOCK.lock() {
            if let Ok(mut store) = load_store() {
                let now = now_secs();
                if kind == "history" {
                    if let Some(h) = store.history.iter_mut().find(|h| h.id == id) {
                        h.visit_count += 1;
                        h.last_visit = now;
                    }
                } else if let Some(b) = store.bookmarks.iter_mut().find(|b| b.id == id) {
                    b.visit_count += 1;
                    b.last_visit = now;
                }
                let _ = save_store(&store);
            }
        }
    }
    Ok(url)
}

/// 폴더를 기본 파일관리자로 연다. 파일 경로를 받으면 그 파일이 있는 폴더를 연다.
/// (백업 폴더 열기, 내보낸 폴더 열기용 — 주소 열기는 open_url이 기본 브라우저로 연다.)
#[tauri::command]
fn open_folder(path: String) -> Result<String, String> {
    let p = expand_home(&path);
    let dir = if p.is_dir() {
        p
    } else if let Some(parent) = p.parent() {
        if parent.as_os_str().is_empty() {
            return Err(format!("Folder not found: {path}"));
        }
        parent.to_path_buf()
    } else {
        return Err(format!("Folder not found: {path}"));
    };
    if !dir.is_dir() {
        return Err(format!("Folder not found: {}", dir.display()));
    }
    std::process::Command::new("xdg-open")
        .arg(&dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("xdg-open failed: {e}"))?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn scan_profiles() -> Result<Vec<BrowserProfile>, String> {
    tauri::async_runtime::spawn_blocking(scan_profiles_blocking)
        .await
        .map_err(|e| e.to_string())
}

/// paths가 비면 찾은 모든 프로필에서 가져온다. 프로필 파일은 읽기만 한다.
#[tauri::command]
async fn import_profiles(paths: Vec<String>) -> Result<ProfileImportResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profiles = resolve_profiles(&paths);
        if profiles.is_empty() {
            return Err("No browser profile found. Run profile scan first.".to_string());
        }
        let mut warnings: Vec<String> = Vec::new();
        let mut all_bookmarks: Vec<Bookmark> = Vec::new();
        let mut all_history: Vec<HistoryItem> = Vec::new();
        let results: Vec<_> = std::thread::scope(|sc| {
            let handles: Vec<_> = profiles
                .iter()
                .map(|profile| {
                    sc.spawn(move || {
                        let mut w = Vec::new();
                        let r = collect_profile(profile, &mut w);
                        (r, w)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_default())
                .collect()
        });
        for ((bookmarks, history), w) in results {
            all_bookmarks.extend(bookmarks);
            all_history.extend(history);
            warnings.extend(w);
        }
        let bookmarks_found = all_bookmarks.len();
        let history_found = all_history.len();
        let _g = LOCK.lock().map_err(|e| e.to_string())?;
        let mut store = load_store()?;
        let now = now_secs();
        let (b_added, b_merged, _) = upsert_bookmarks(&mut store, all_bookmarks, now);
        let (h_added, h_merged) = upsert_history(&mut store, all_history);
        enrich_from_history(&mut store);
        save_store(&store)?;
        Ok(ProfileImportResult {
            profiles: profiles.len(),
            bookmarks_found,
            bookmarks_upserted: b_added + b_merged,
            history_found,
            history_upserted: h_added + h_merged,
            warnings,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn dedup_bookmarks() -> Result<DedupResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let mut urls: HashMap<String, usize> = HashMap::new();
    for b in &store.bookmarks {
        *urls.entry(dedup_key(&b.url)).or_insert(0) += 1;
    }
    let has_dup = urls.values().any(|n| *n > 1);
    // 병합은 폴더/출처 구분을 지우는 작업이라 정리 전 안전 백업을 먼저 남긴다.
    let safety = if has_dup {
        write_backup(&store, "pre-dedup")?.path
    } else {
        String::new()
    };
    let (groups, removed) = dedup_store(&mut store, now_secs());
    if removed > 0 {
        save_store(&store)?;
    }
    Ok(DedupResult {
        groups,
        removed,
        safety_backup_path: safety,
    })
}

#[tauri::command]
fn backup_now() -> Result<BackupInfo, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let info = write_backup(&store, "manual")?;
    store.settings.last_backup_at = info.created_at;
    save_store(&store)?;
    Ok(info)
}

#[tauri::command]
fn list_backups() -> Result<Vec<BackupInfo>, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    list_backups_blocking()
}

/// mode: "merge"(병합, 기본·안전) | "replace"(교체, 복원 전 자동 안전 백업)
#[tauri::command]
fn restore_backup(id: String, mode: String) -> Result<RestoreResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    if id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err("Invalid backup id".into());
    }
    let path = backups_dir().join(&id);
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("backup read failed ({}): {e}", path.display()))?;
    let data: BackupFile =
        serde_json::from_str(&raw).map_err(|e| format!("backup format error: {e}"))?;
    let mut store = load_store()?;
    let replace = mode == "replace";
    let mut safety = String::new();
    if replace {
        safety = write_backup(&store, "pre-restore")?.path;
        let settings = store.settings.clone();
        store = Store {
            settings,
            ..Store::default()
        };
    }
    let now = now_secs();
    let (ba, bm, _) = upsert_bookmarks(&mut store, data.bookmarks, now);
    let (ha, hm) = upsert_history(&mut store, data.history);
    enrich_from_history(&mut store);
    save_store(&store)?;
    Ok(RestoreResult {
        mode: if replace {
            "replace".into()
        } else {
            "merge".into()
        },
        bookmarks: ba + bm,
        history: ha + hm,
        safety_backup_path: safety,
    })
}

#[tauri::command]
fn save_settings(backup_interval: String) -> Result<Settings, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let interval = match backup_interval.as_str() {
        "hourly" | "daily" | "weekly" => backup_interval,
        _ => "off".to_string(),
    };
    let mut store = load_store()?;
    store.settings.backup_interval = interval;
    save_store(&store)?;
    Ok(store.settings)
}

#[tauri::command]
fn maybe_auto_backup() -> Result<Option<BackupInfo>, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let period = match store.settings.backup_interval.as_str() {
        "hourly" => 3600i64,
        "daily" => 86_400,
        "weekly" => 604_800,
        _ => return Ok(None),
    };
    let now = now_secs();
    if store.settings.last_backup_at > 0 && now - store.settings.last_backup_at < period {
        return Ok(None);
    }
    if store.bookmarks.is_empty() && store.history.is_empty() {
        return Ok(None);
    }
    let info = write_backup(&store, "auto")?;
    store.settings.last_backup_at = info.created_at;
    save_store(&store)?;
    Ok(Some(info))
}

/// format: "html" | "json". dest_path가 비면 ~/Downloads 날짜 파일명,
/// 폴더면 그 안에, 파일 경로면 그대로.
/// sources가 None이면 전체, Some이면 그 출처(브라우저·프로필)만 내보낸다.
/// 수동 항목은 browser="" 이다. HTML은 북마크만, JSON은 include_history일 때
/// 선택한 출처의 방문기록도 함께 넣는다.
#[tauri::command]
fn export_file(
    format: String,
    dest_path: String,
    sources: Option<Vec<SourceSel>>,
    include_history: Option<bool>,
) -> Result<ExportResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    if let Some(list) = &sources {
        if list.is_empty() {
            return Err("Select at least one source".into());
        }
    }
    let store = load_store()?;
    let bookmarks: Vec<Bookmark> = store
        .bookmarks
        .iter()
        .filter(|b| source_selected(&sources, &b.browser, &b.profile))
        .cloned()
        .collect();
    let history: Vec<HistoryItem> = if include_history.unwrap_or(true) {
        store
            .history
            .iter()
            .filter(|h| source_selected(&sources, &h.browser, &h.profile))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let is_html = format != "json";
    let ext = if is_html { "html" } else { "json" };
    let filename = format!(
        "bufflobookmark-export{}-{}.{ext}",
        export_slug(&sources),
        stamp_string()
    );
    let dest = if dest_path.trim().is_empty() {
        let downloads = home_dir().join("Downloads");
        let dir = if downloads.exists() {
            downloads
        } else {
            home_dir()
        };
        dir.join(&filename)
    } else {
        let p = expand_home(&dest_path);
        if is_dir(&p) {
            p.join(&filename)
        } else if p
            .extension()
            .map(|e| e.to_string_lossy().eq_ignore_ascii_case(ext))
            .unwrap_or(false)
        {
            p
        } else {
            // 확장자가 없거나 형식이 다르면 맞는 확장자를 붙인다
            // (HTML로 내보냈는데 .json 파일이 생기는 혼란 방지).
            let mut s = p.into_os_string();
            s.push(format!(".{ext}"));
            PathBuf::from(s)
        }
    };
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("export folder: {e}"))?;
        }
    }
    let (content, count, history_count) = if is_html {
        (bookmarks_to_html(&bookmarks), bookmarks.len(), 0)
    } else {
        let data = BackupFile {
            version: 1,
            created_at: now_secs(),
            kind: "export".into(),
            bookmarks: bookmarks.clone(),
            history: history.clone(),
        };
        (
            serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?,
            bookmarks.len(),
            history.len(),
        )
    };
    std::fs::write(&dest, content).map_err(|e| format!("export write: {e}"))?;
    Ok(ExportResult {
        path: dest.to_string_lossy().to_string(),
        count,
        history_count,
    })
}

/// 받는 형식: 이 앱 내보내기/백업({bookmarks,history}), 단순 배열,
/// BuffloBox 백업({bookmarks:[...]}), Chromium Bookmarks 파일({roots:{...}}).
/// mode: "merge"(기본) | "replace"(교체, 안전 백업 먼저)
#[tauri::command]
fn import_json(content: String, mode: String) -> Result<ImportResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let (incoming_b, incoming_h): (Vec<Bookmark>, Vec<HistoryItem>) =
        if let Ok(items) = parse_chromium_bookmarks_json(&content, "Chromium", "file") {
            (items, Vec::new())
        } else if let Ok(data) = serde_json::from_str::<BackupFile>(&content) {
            if data.bookmarks.is_empty() && data.history.is_empty() {
                // Store 형식({next_id,bookmarks,...})도 BackupFile로 읽힌다.
                // 둘 다 비면 단순 배열 시도.
                match serde_json::from_str::<Vec<Bookmark>>(&content) {
                    Ok(items) => (items, Vec::new()),
                    Err(_) => (data.bookmarks, data.history),
                }
            } else {
                (data.bookmarks, data.history)
            }
        } else {
            let items: Vec<Bookmark> = serde_json::from_str(&content)
                .map_err(|e| format!("Import JSON parse error: {e}"))?;
            (items, Vec::new())
        };
    apply_import(incoming_b, incoming_h, &mode)
}

#[tauri::command]
fn import_html(content: String, mode: String) -> Result<ImportResult, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let items = parse_bookmarks_html(&content);
    if items.is_empty() {
        return Err("No bookmarks found in this HTML file".into());
    }
    apply_import(items, Vec::new(), &mode)
}

fn apply_import(
    incoming_b: Vec<Bookmark>,
    incoming_h: Vec<HistoryItem>,
    mode: &str,
) -> Result<ImportResult, String> {
    let mut store = load_store()?;
    if mode == "replace" {
        write_backup(&store, "pre-restore")?;
        let settings = store.settings.clone();
        store = Store {
            settings,
            ..Store::default()
        };
    }
    let now = now_secs();
    // 수동/파일 항목은 URL 규칙을 적용해 스킴 없는 주소를 보정하고 위험한 스킴을 거른다.
    // 브라우저에서 온 항목(browser 있음)은 원본 URL을 그대로 둔다.
    let mut prepared: Vec<Bookmark> = Vec::new();
    let mut skipped = 0usize;
    for mut item in incoming_b {
        if item.browser.is_empty() {
            match normalize_url(&item.url) {
                Ok(u) => item.url = u,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            }
        }
        prepared.push(item);
    }
    let (added, merged, skipped2) = upsert_bookmarks(&mut store, prepared, now);
    let (h_added, h_merged) = upsert_history(&mut store, incoming_h);
    enrich_from_history(&mut store);
    save_store(&store)?;
    Ok(ImportResult {
        added,
        merged,
        skipped: skipped + skipped2,
        total: store.bookmarks.len(),
        history_added: h_added,
        history_merged: h_merged,
        history_total: store.history.len(),
    })
}

#[derive(Serialize)]
struct LinkStatus {
    url: String,
    status: u16,
}
#[tauri::command]
async fn check_links(urls: Vec<String>) -> Result<Vec<LinkStatus>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let urls: Vec<String> = urls.into_iter().take(2000).collect();
        let mut out: Vec<LinkStatus> = Vec::new();
        for chunk in urls.chunks(16) {
            let part: Vec<LinkStatus> = std::thread::scope(|sc| {
                let hs: Vec<_> = chunk
                    .iter()
                    .map(|u| {
                        sc.spawn(move || {
                            let status = std::process::Command::new("curl")
                                .args([
                                    "-s",
                                    "-o",
                                    "/dev/null",
                                    "-w",
                                    "%{http_code}",
                                    "-I",
                                    "-L",
                                    "--max-time",
                                    "8",
                                    "--",
                                    u.as_str(),
                                ])
                                .output()
                                .ok()
                                .and_then(|o| {
                                    String::from_utf8_lossy(&o.stdout)
                                        .trim()
                                        .parse::<u16>()
                                        .ok()
                                })
                                .unwrap_or(0);
                            LinkStatus {
                                url: u.clone(),
                                status,
                            }
                        })
                    })
                    .collect();
                hs.into_iter()
                    .map(|h| {
                        h.join().unwrap_or(LinkStatus {
                            url: String::new(),
                            status: 0,
                        })
                    })
                    .collect()
            });
            out.extend(part);
        }
        out
    })
    .await
    .map_err(|e| e.to_string())
}
#[derive(Serialize)]
struct Meta {
    title: String,
    description: String,
}
#[tauri::command]
async fn fetch_meta(url: String) -> Result<Meta, String> {
    let url = normalize_url(&url)?;
    tauri::async_runtime::spawn_blocking(move || {
        let out = std::process::Command::new("curl")
            .args([
                "-sL",
                "--max-time",
                "10",
                "--max-filesize",
                "524288",
                "--",
                url.as_str(),
            ])
            .output()
            .map_err(|e| e.to_string())?;
        let html = String::from_utf8_lossy(&out.stdout).to_string();
        let grab = |pat: &str| -> String {
            let low = html.to_lowercase();
            if let Some(i) = low.find(pat) {
                let rest = &html[i + pat.len()..];
                if let Some(j) = rest.find('<') {
                    return html_unescape(rest[..j].trim());
                }
            }
            String::new()
        };
        let title = grab("<title>");
        let mut desc = String::new();
        if let Some(i) = html.to_lowercase().find("name=\"description\"") {
            let seg = &html[i..html.len().min(i + 400)];
            if let Some(c) = seg.to_lowercase().find("content=\"") {
                let rest = &seg[c + 9..];
                if let Some(j) = rest.find('"') {
                    desc = html_unescape(&rest[..j]);
                }
            }
        }
        Ok(Meta {
            title,
            description: desc,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn bulk_update(
    ids: Vec<i64>,
    folder: Option<String>,
    tags: Option<Vec<String>>,
    url_from: Option<String>,
    url_to: Option<String>,
) -> Result<usize, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let set: HashSet<i64> = ids.into_iter().collect();
    let mut n = 0;
    for b in store.bookmarks.iter_mut().filter(|b| set.contains(&b.id)) {
        if let Some(f) = &folder {
            b.folder = f.clone();
        }
        if let Some(t) = &tags {
            b.tags = clean_tags(t.clone());
        }
        if let (Some(from), Some(to)) = (&url_from, &url_to) {
            if !from.is_empty() {
                b.url = b.url.replace(from.as_str(), to.as_str());
            }
        }
        b.updated_at = now_secs();
        n += 1;
    }
    if n > 0 {
        save_store(&store)?;
    }
    Ok(n)
}
#[tauri::command]
fn export_text(filename: String, content: String) -> Result<String, String> {
    let name = filename
        .rsplit('/')
        .next()
        .unwrap_or("bookmarks.txt")
        .to_string();
    let dir = home_dir().join("Downloads");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&name);
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
#[tauri::command]
fn compress_backup() -> Result<String, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let store = load_store()?;
    let info = write_backup(&store, "manual")?;
    let gz = format!("{}.gz", info.path);
    let st = std::process::Command::new("gzip")
        .args(["-kf", "--", &info.path])
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        return Err("gzip failed".into());
    }
    Ok(gz)
}
#[tauri::command]
fn sync_backup(dir: String) -> Result<String, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let dest = expand_home(dir.trim());
    if dir.trim().is_empty() {
        return Err("동기화 폴더 경로를 입력하세요".into());
    }
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let store = load_store()?;
    let info = write_backup(&store, "manual")?;
    let target = dest.join(format!("bookmarks-backup-{}.json", stamp_string()));
    std::fs::copy(&info.path, &target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

// ---------- v12: 페이지 아카이브·전문검색·읽기목록·썸네일·브라우저 확장 ----------
fn archive_dir() -> PathBuf { data_dir().join("archive") }
fn thumbs_dir() -> PathBuf { data_dir().join("thumbs") }
fn archive_path(id: i64) -> PathBuf { archive_dir().join(format!("{id}.txt")) }

/// HTML에서 본문 텍스트만 뽑는다(script/style/nav 등 제거, 태그 제거, 엔티티 복원).
fn html_to_text(html: &str) -> String {
    let mut s = html.to_string();
    for tag in ["script", "style", "noscript", "svg", "nav", "footer", "header", "aside", "form"] {
        loop {
            let low = s.to_lowercase();
            let open = format!("<{tag}");
            let Some(i) = low.find(&open) else { break };
            let close = format!("</{tag}>");
            let end = low[i..].find(&close).map(|j| i + j + close.len()).unwrap_or(s.len());
            s.replace_range(i..end, " ");
        }
    }
    // 블록 태그는 줄바꿈으로
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut tag = String::new();
            for c2 in chars.by_ref() {
                if c2 == '>' { break; }
                if tag.len() < 64 { tag.push(c2); }
            }
            let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
            if ["p","div","br","li","tr","h1","h2","h3","h4","article","section","blockquote"].contains(&name.as_str()) {
                out.push('\n');
            } else { out.push(' '); }
        } else { out.push(c); }
    }
    let out = html_unescape(&out);
    // 공백·빈 줄 정리
    let mut lines: Vec<String> = Vec::new();
    for line in out.lines() {
        let l = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.chars().count() >= 2 { lines.push(l); }
    }
    lines.join("\n")
}

fn og_image(html: &str, base: &str) -> String {
    let low = html.to_lowercase();
    for key in ["property=\"og:image\"", "name=\"twitter:image\"", "property='og:image'"] {
        if let Some(i) = low.find(key) {
            let seg = &html[i..html.len().min(i + 600)];
            let seglow = seg.to_lowercase();
            if let Some(c) = seglow.find("content=\"").or_else(|| seglow.find("content='")) {
                let rest = &seg[c + 9..];
                let q = seg.as_bytes()[c + 8] as char;
                if let Some(j) = rest.find(q) {
                    let u = html_unescape(rest[..j].trim());
                    if u.starts_with("http://") || u.starts_with("https://") { return u; }
                    if let Some(stripped) = u.strip_prefix("//") { return format!("https://{stripped}"); }
                    if u.starts_with('/') {
                        if let Some(p) = base.find("://") {
                            let host = base[p + 3..].split('/').next().unwrap_or("");
                            return format!("{}://{}{}", &base[..p], host, u);
                        }
                    }
                }
            }
        }
    }
    String::new()
}

fn curl_bytes(url: &str, max_secs: &str, max_bytes: &str) -> Result<Vec<u8>, String> {
    let out = std::process::Command::new("curl")
        .args(["-sL", "--compressed", "--max-time", max_secs, "--max-filesize", max_bytes,
               "-A", "Mozilla/5.0 (X11; Linux x86_64) OMA-Bookmark/0.12", "--", url])
        .output().map_err(|e| format!("curl 실행 실패: {e}"))?;
    if out.stdout.is_empty() { return Err("페이지를 가져오지 못했어요 (연결 실패 또는 빈 응답)".into()); }
    Ok(out.stdout)
}

/// 썸네일: ① 헤드리스 크로미엄 스크린샷 ② 실패하면 og:image 다운로드. 성공 시 확장자 반환.
fn capture_thumb_file(id: i64, url: &str, html: Option<&str>) -> Option<String> {
    let dir = thumbs_dir();
    std::fs::create_dir_all(&dir).ok()?;
    for old in ["png", "jpg", "jpeg", "webp"] { let _ = std::fs::remove_file(dir.join(format!("{id}.{old}"))); }
    let png = dir.join(format!("{id}.png"));
    for bin in ["chromium", "chromium-browser", "google-chrome", "chrome", "google-chrome-stable", "brave", "microsoft-edge"] {
        let ok = std::process::Command::new(bin)
            .args(["--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars",
                   "--window-size=960,600", "--virtual-time-budget=8000",
                   &format!("--screenshot={}", png.display()), "--", url])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().map(|s| s.success()).unwrap_or(false);
        if ok && std::fs::metadata(&png).map(|m| m.len() > 2000).unwrap_or(false) {
            return Some("png".into());
        }
        let _ = std::fs::remove_file(&png);
    }
    if let Some(html) = html {
        let img = og_image(html, url);
        if !img.is_empty() {
            if let Ok(bytes) = curl_bytes(&img, "10", "3145728") {
                let ext = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) { "png" }
                    else if bytes.starts_with(&[0xFF, 0xD8]) { "jpg" }
                    else if bytes.len() > 12 && &bytes[8..12] == b"WEBP" { "webp" } else { "" };
                if !ext.is_empty() && bytes.len() > 500 {
                    let p = dir.join(format!("{id}.{ext}"));
                    if std::fs::write(&p, &bytes).is_ok() { return Some(ext.into()); }
                }
            }
        }
    }
    None
}

#[derive(Serialize)]
struct ArchiveResult { id: i64, chars: usize, title: String, thumb: bool, path: String }

#[tauri::command]
async fn archive_bookmark(id: i64) -> Result<ArchiveResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let url = {
            let store = load_store()?;
            store.bookmarks.iter().find(|b| b.id == id).map(|b| b.url.clone())
                .ok_or_else(|| "북마크를 찾지 못했어요".to_string())?
        };
        let url = normalize_url(&url)?;
        let bytes = curl_bytes(&url, "20", "4194304")?;
        let html = String::from_utf8_lossy(&bytes).to_string();
        let text = html_to_text(&html);
        if text.chars().count() < 40 {
            return Err("본문을 뽑지 못했어요 (자바스크립트 전용 페이지일 수 있어요)".into());
        }
        let title = {
            let low = html.to_lowercase();
            low.find("<title").and_then(|i| html[i..].find('>').map(|j| i + j + 1))
                .and_then(|i| html[i..].to_lowercase().find("</title>").map(|j| html_unescape(html[i..i + j].trim())))
                .unwrap_or_default()
        };
        std::fs::create_dir_all(archive_dir()).map_err(|e| e.to_string())?;
        let path = archive_path(id);
        let tmp = archive_dir().join(format!("{id}.txt.tmp"));
        std::fs::write(&tmp, &text).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        { use std::os::unix::fs::PermissionsExt;
          let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)); }
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        let thumb = capture_thumb_file(id, &url, Some(&html)).is_some();
        let chars = text.chars().count();
        let _g = LOCK.lock().map_err(|e| e.to_string())?;
        let mut store = load_store()?;
        if let Some(b) = store.bookmarks.iter_mut().find(|b| b.id == id) {
            b.archived_at = now_secs();
            b.archive_chars = chars as i64;
            if thumb { b.thumb_at = now_secs(); }
            if b.title.trim().is_empty() && !title.is_empty() { b.title = title.clone(); }
            if b.read_state.is_empty() { b.read_state = "unread".into(); }
        }
        save_store(&store)?;
        Ok(ArchiveResult { id, chars, title, thumb, path: path.to_string_lossy().to_string() })
    }).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
struct ArchiveText { id: i64, text: String, chars: usize, archived_at: i64 }

#[tauri::command]
fn get_archive(id: i64) -> Result<ArchiveText, String> {
    let store = load_store()?;
    let b = store.bookmarks.iter().find(|b| b.id == id).ok_or("북마크를 찾지 못했어요")?;
    let raw = std::fs::read_to_string(archive_path(id))
        .map_err(|_| "아직 아카이브가 없어요. 먼저 본문 저장을 눌러 주세요.".to_string())?;
    let chars = raw.chars().count();
    let text: String = raw.chars().take(300_000).collect();
    Ok(ArchiveText { id, text, chars, archived_at: b.archived_at })
}

#[tauri::command]
fn delete_archive(ids: Vec<i64>) -> Result<usize, String> {
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let set: HashSet<i64> = ids.into_iter().collect();
    let mut n = 0;
    for b in store.bookmarks.iter_mut().filter(|b| set.contains(&b.id)) {
        if std::fs::remove_file(archive_path(b.id)).is_ok() { n += 1; }
        b.archived_at = 0; b.archive_chars = 0;
    }
    save_store(&store)?;
    Ok(n)
}

#[derive(Serialize)]
struct FullTextHit { id: i64, title: String, url: String, count: usize, snippet: String }

/// 아카이브 본문 전문 검색(병렬 최대 16, 결과 최대 200).
#[tauri::command]
async fn search_fulltext(query: String) -> Result<Vec<FullTextHit>, String> {
    let q = query.trim().to_lowercase();
    if q.chars().count() < 2 { return Err("검색어를 2자 이상 입력해 주세요".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let store = load_store()?;
        let targets: Vec<(i64, String, String)> = store.bookmarks.iter()
            .filter(|b| b.archived_at > 0)
            .map(|b| (b.id, b.title.clone(), b.url.clone())).collect();
        let mut hits: Vec<FullTextHit> = Vec::new();
        for chunk in targets.chunks(16) {
            let part: Vec<FullTextHit> = std::thread::scope(|sc| {
                let hs: Vec<_> = chunk.iter().map(|(id, title, url)| {
                    let q = &q;
                    sc.spawn(move || {
                        let raw = std::fs::read_to_string(archive_path(*id)).ok()?;
                        let low = raw.to_lowercase();
                        let count = low.matches(q.as_str()).count();
                        if count == 0 { return None; }
                        let pos = low.find(q.as_str()).unwrap_or(0);
                        let start = raw.char_indices().take_while(|(i, _)| *i < pos).last().map(|(i, _)| i).unwrap_or(0);
                        let from = raw[..start].chars().rev().take(60).map(|c| c.len_utf8()).sum::<usize>();
                        let snippet: String = raw[start.saturating_sub(from)..].chars().take(180).collect();
                        Some(FullTextHit { id: *id, title: title.clone(), url: url.clone(), count,
                                           snippet: snippet.replace('\n', " ") })
                    })
                }).collect();
                hs.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
            });
            hits.extend(part);
            if hits.len() >= 200 { break; }
        }
        hits.sort_by(|a, b| b.count.cmp(&a.count));
        hits.truncate(200);
        Ok(hits)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_read_state(ids: Vec<i64>, state: String) -> Result<usize, String> {
    if !["", "unread", "reading", "read"].contains(&state.as_str()) {
        return Err("읽기 상태 값이 올바르지 않아요".into());
    }
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let set: HashSet<i64> = ids.into_iter().collect();
    let mut n = 0;
    for b in store.bookmarks.iter_mut().filter(|b| set.contains(&b.id)) {
        b.read_state = state.clone(); n += 1;
    }
    if n > 0 { save_store(&store)?; }
    Ok(n)
}

#[tauri::command]
async fn capture_thumb(id: i64) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let url = {
            let store = load_store()?;
            store.bookmarks.iter().find(|b| b.id == id).map(|b| b.url.clone())
                .ok_or_else(|| "북마크를 찾지 못했어요".to_string())?
        };
        let url = normalize_url(&url)?;
        let html = curl_bytes(&url, "15", "2097152").ok()
            .map(|b| String::from_utf8_lossy(&b).to_string());
        let ok = capture_thumb_file(id, &url, html.as_deref()).is_some();
        if ok {
            let _g = LOCK.lock().map_err(|e| e.to_string())?;
            let mut store = load_store()?;
            if let Some(b) = store.bookmarks.iter_mut().find(|b| b.id == id) { b.thumb_at = now_secs(); }
            save_store(&store)?;
        }
        Ok(ok)
    }).await.map_err(|e| e.to_string())?
}

/// 썸네일을 data URI로(없으면 빈 문자열). 목록에서 지연 로딩한다.
#[tauri::command]
fn get_thumb(id: i64) -> Result<String, String> {
    for (ext, mime) in [("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("webp", "image/webp")] {
        let p = thumbs_dir().join(format!("{id}.{ext}"));
        if let Ok(bytes) = std::fs::read(&p) {
            if bytes.len() > 4_000_000 { return Ok(String::new()); }
            return Ok(format!("data:{mime};base64,{}", base64_encode(&bytes)));
        }
    }
    Ok(String::new())
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        out.push(T[(b[0] >> 2) as usize] as char);
        out.push(T[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if c.len() > 1 { T[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if c.len() > 2 { T[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}

// 브라우저 확장 수신: 사용자가 켤 때만 127.0.0.1:18765에서 듣는다(기본 꺼짐).
static EXT_SERVER: Mutex<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>> = Mutex::new(None);
const EXT_PORT: u16 = 18765;

#[tauri::command]
fn extension_server(on: bool) -> Result<String, String> {
    let mut slot = EXT_SERVER.lock().map_err(|e| e.to_string())?;
    if !on {
        if let Some(flag) = slot.take() {
            flag.store(false, Ordering::SeqCst);
            let _ = std::net::TcpStream::connect(("127.0.0.1", EXT_PORT));
        }
        return Ok("확장 수신을 껐어요".into());
    }
    if slot.is_some() { return Ok(format!("이미 켜져 있어요 (127.0.0.1:{EXT_PORT})")); }
    let listener = std::net::TcpListener::bind(("127.0.0.1", EXT_PORT))
        .map_err(|e| format!("포트 {EXT_PORT}를 열지 못했어요: {e}"))?;
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    *slot = Some(flag.clone());
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for stream in listener.incoming() {
            if !flag.load(Ordering::SeqCst) { break; }
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
            let mut buf = vec![0u8; 65536];
            let mut n = 0usize;
            loop {
                match s.read(&mut buf[n..]) {
                    Ok(0) => break,
                    Ok(k) => { n += k; if n >= buf.len() { break; }
                               let t = String::from_utf8_lossy(&buf[..n]);
                               if let Some(h) = t.find("\r\n\r\n") {
                                   let clen = t[..h].to_lowercase().lines()
                                       .find_map(|l| l.strip_prefix("content-length:"))
                                       .and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
                                   if n >= h + 4 + clen { break; }
                               } }
                    Err(_) => break,
                }
            }
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let head = req.split("\r\n\r\n").next().unwrap_or("").to_lowercase();
            let from_ext = head.contains("origin: chrome-extension://")
                || head.contains("origin: moz-extension://")
                || head.contains("x-oma-bookmark: 1");
            let mut reply = |code: &str, body: &str| {
                let _ = s.write_all(format!("HTTP/1.1 {code}\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, X-OMA-Bookmark\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            };
            if req.starts_with("OPTIONS") { reply("204 No Content", ""); continue; }
            if !req.starts_with("POST /save") || !from_ext {
                reply("403 Forbidden", "{\"ok\":false,\"error\":\"extension only\"}"); continue;
            }
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            #[derive(Deserialize, Default)]
            struct SaveReq { #[serde(default)] url: String, #[serde(default)] title: String,
                             #[serde(default)] tags: Vec<String>, #[serde(default)] notes: String,
                             #[serde(default)] read_later: bool }
            let parsed: Result<SaveReq, _> = serde_json::from_str(body);
            match parsed {
                Ok(r) => match normalize_url(&r.url) {
                    Ok(url) => {
                        let saved = (|| -> Result<i64, String> {
                            let _g = LOCK.lock().map_err(|e| e.to_string())?;
                            let mut store = load_store()?;
                            let now = now_secs();
                            if let Some(b) = store.bookmarks.iter_mut().find(|b| b.url == url) {
                                if b.title.trim().is_empty() { b.title = r.title.clone(); }
                                if r.read_later && b.read_state.is_empty() { b.read_state = "unread".into(); }
                                let id = b.id; save_store(&store)?; return Ok(id);
                            }
                            let id = store.next_id; store.next_id += 1;
                            store.bookmarks.push(Bookmark {
                                id, url, title: r.title, tags: clean_tags(r.tags), notes: r.notes,
                                created_at: now, updated_at: now, added_at: now,
                                browser: "Extension".into(),
                                read_state: if r.read_later { "unread".into() } else { String::new() },
                                ..Default::default()
                            });
                            save_store(&store)?;
                            Ok(id)
                        })();
                        match saved {
                            Ok(id) => reply("200 OK", &format!("{{\"ok\":true,\"id\":{id}}}")),
                            Err(e) => reply("500 Internal Server Error",
                                &format!("{{\"ok\":false,\"error\":{}}}", serde_json::to_string(&e).unwrap_or_default())),
                        }
                    }
                    Err(e) => reply("400 Bad Request",
                        &format!("{{\"ok\":false,\"error\":{}}}", serde_json::to_string(&e).unwrap_or_default())),
                },
                Err(_) => reply("400 Bad Request", "{\"ok\":false,\"error\":\"bad json\"}"),
            }
        }
    });
    Ok(format!("확장 수신 켜짐 — 127.0.0.1:{EXT_PORT} (이 컴퓨터 안에서만, 앱을 닫으면 꺼져요)"))
}

/// 확장 폴더를 ~/Downloads/omabookmark-extension 으로 내보낸다(설치 안내 포함).
#[tauri::command]
fn export_extension() -> Result<String, String> {
    let dir = home_dir().join("Downloads/omabookmark-extension");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, content) in [
        ("manifest.json", include_str!("../../extension/manifest.json")),
        ("popup.html", include_str!("../../extension/popup.html")),
        ("popup.js", include_str!("../../extension/popup.js")),
        ("background.js", include_str!("../../extension/background.js")),
        ("설치안내.txt", include_str!("../../extension/설치안내.txt")),
    ] {
        std::fs::write(dir.join(name), content).map_err(|e| e.to_string())?;
    }
    Ok(dir.to_string_lossy().to_string())
}

/// 확장이 내려받은 omabookmark-save*.json(최신)을 가져온다.
#[tauri::command]
fn import_extension_download() -> Result<String, String> {
    let dl = home_dir().join("Downloads");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for e in std::fs::read_dir(&dl).map_err(|e| e.to_string())?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("omabookmark-save") && name.ends_with(".json") {
            if let Ok(m) = e.metadata().and_then(|m| m.modified()) {
                if best.as_ref().map(|(t, _)| m > *t).unwrap_or(true) { best = Some((m, e.path())); }
            }
        }
    }
    let (_, path) = best.ok_or("Downloads에 omabookmark-save*.json이 없어요")?;
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    #[derive(Deserialize, Default)]
    struct One { #[serde(default)] url: String, #[serde(default)] title: String,
                 #[serde(default)] tags: Vec<String>, #[serde(default)] notes: String,
                 #[serde(default)] read_later: bool }
    let items: Vec<One> = serde_json::from_str::<Vec<One>>(&content)
        .or_else(|_| serde_json::from_str::<One>(&content).map(|o| vec![o]))
        .map_err(|e| format!("확장 파일 파싱 실패: {e}"))?;
    let _g = LOCK.lock().map_err(|e| e.to_string())?;
    let mut store = load_store()?;
    let now = now_secs();
    let mut added = 0;
    for r in items {
        let Ok(url) = normalize_url(&r.url) else { continue };
        if store.bookmarks.iter().any(|b| b.url == url) { continue; }
        let id = store.next_id; store.next_id += 1;
        store.bookmarks.push(Bookmark {
            id, url, title: r.title, tags: clean_tags(r.tags), notes: r.notes,
            created_at: now, updated_at: now, added_at: now, browser: "Extension".into(),
            read_state: if r.read_later { "unread".into() } else { String::new() },
            ..Default::default()
        });
        added += 1;
    }
    save_store(&store)?;
    Ok(format!("{}에서 {added}개 가져왔어요", path.display()))
}


pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_bookmarks,
            save_bookmark,
            delete_bookmark,
            delete_items,
            open_url,
            open_folder,
            scan_profiles,
            import_profiles,
            dedup_bookmarks,
            backup_now,
            list_backups,
            restore_backup,
            save_settings,
            maybe_auto_backup,
            export_file,
            import_json,
            import_html,
            check_links,
            fetch_meta,
            bulk_update,
            export_text,
            compress_backup,
            sync_backup,
            archive_bookmark,
            get_archive,
            delete_archive,
            search_fulltext,
            set_read_state,
            capture_thumb,
            get_thumb,
            extension_server,
            export_extension,
            import_extension_download
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-Bookmark");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_adds_https_and_rejects_other_schemes() {
        assert_eq!(normalize_url("example.com").unwrap(), "https://example.com");
        assert_eq!(
            normalize_url("localhost:8080/x").unwrap(),
            "https://localhost:8080/x"
        );
        assert!(normalize_url("javascript:alert(1)").is_err());
        assert!(normalize_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn chromium_bookmarks_parse_folders_and_time() {
        let raw = r#"{"roots":{"bookmark_bar":{"name":"Bookmarks Bar","type":"folder","children":[
          {"name":"Dev","type":"folder","children":[
            {"name":"Rust","type":"url","url":"https://rust-lang.org","date_added":"13350000000000000"}]},
          {"name":"News","type":"url","url":"https://example.com"}]},
          "other":{"name":"Other","type":"folder","children":[]}}}"#;
        let items = parse_chromium_bookmarks_json(raw, "Chrome", "Default").unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].folder, "Bookmarks Bar > Dev");
        assert!(items[0].added_at > 1_700_000_000);
        assert_eq!(items[1].folder, "Bookmarks Bar");
    }

    #[test]
    fn upsert_merges_same_source_only() {
        let mut store = Store::default();
        let mk = |browser: &str, visits: i64| Bookmark {
            url: "https://a.b".into(),
            folder: "F".into(),
            browser: browser.into(),
            profile: "P".into(),
            visit_count: visits,
            ..Default::default()
        };
        let (a, m, _) = upsert_bookmarks(&mut store, vec![mk("Chrome", 3)], 100);
        assert_eq!((a, m), (1, 0));
        let (a, m, _) = upsert_bookmarks(&mut store, vec![mk("Chrome", 2)], 200);
        assert_eq!((a, m), (0, 1));
        assert_eq!(store.bookmarks[0].visit_count, 3); // 최댓값 유지
        let (a, _, _) = upsert_bookmarks(&mut store, vec![mk("Firefox", 1)], 300);
        assert_eq!(a, 1); // 다른 출처는 별개
        assert_eq!(store.bookmarks.len(), 2);
    }

    #[test]
    fn dedup_merges_same_url_and_sums_visits() {
        let mut store = Store::default();
        store.bookmarks = vec![
            Bookmark {
                id: 1,
                url: "https://a.b".into(),
                folder: "".into(),
                visit_count: 5,
                tags: vec!["x".into()],
                ..Default::default()
            },
            Bookmark {
                id: 2,
                url: "https://a.b".into(),
                folder: "Dev".into(),
                visit_count: 2,
                tags: vec!["y".into()],
                ..Default::default()
            },
            Bookmark {
                id: 3,
                url: "https://c.d".into(),
                ..Default::default()
            },
        ];
        let (groups, removed) = dedup_store(&mut store, 100);
        assert_eq!((groups, removed), (1, 1));
        assert_eq!(store.bookmarks.len(), 2);
        let kept = store
            .bookmarks
            .iter()
            .find(|b| b.url == "https://a.b")
            .unwrap();
        assert_eq!(kept.folder, "Dev");
        assert_eq!(kept.visit_count, 7);
        assert_eq!(kept.tags.len(), 2);
    }

    #[test]
    fn dedup_key_treats_same_page_variants_as_one() {
        let k = dedup_key("https://example.com/page");
        assert_eq!(k, dedup_key("http://www.example.com/page/"));
        assert_eq!(k, dedup_key("HTTPS://WWW.EXAMPLE.COM:443/page#section"));
        assert_eq!(
            k,
            dedup_key("https://example.com/page?utm_source=news&fbclid=abc")
        );
        assert_eq!(
            dedup_key("https://example.com/p?b=2&a=1"),
            dedup_key("https://example.com/p?a=1&b=2&utm_medium=x")
        );
        // 실제 다른 페이지는 구분한다
        assert_ne!(k, dedup_key("https://example.com/other"));
        assert_ne!(k, dedup_key("https://example.com/page?x=1"));
        assert_ne!(k, dedup_key("https://sub.example.com/page"));
        assert_ne!(
            dedup_key("https://example.com:8443/page"),
            dedup_key("https://example.com/page")
        );
    }

    #[test]
    fn dedup_merges_www_http_tracking_variants() {
        let mut store = Store::default();
        store.bookmarks = vec![
            Bookmark {
                id: 1,
                url: "http://www.example.com/page/?utm_source=x".into(),
                notes: "first".into(),
                visit_count: 2,
                ..Default::default()
            },
            Bookmark {
                id: 2,
                url: "https://example.com/page".into(),
                folder: "Dev".into(),
                notes: "second".into(),
                visit_count: 3,
                ..Default::default()
            },
        ];
        let (groups, removed) = dedup_store(&mut store, 100);
        assert_eq!((groups, removed), (1, 1));
        assert_eq!(store.bookmarks.len(), 1);
        let kept = &store.bookmarks[0];
        assert_eq!(kept.url, "https://example.com/page");
        assert_eq!(kept.folder, "Dev");
        assert_eq!(kept.visit_count, 5);
        assert!(kept.notes.contains("first") && kept.notes.contains("second"));
    }

    #[test]
    fn html_roundtrip() {
        let items = vec![
            Bookmark {
                url: "https://a.b/?x=1&y=2".into(),
                title: "A & B".into(),
                folder: "Dev > Rust".into(),
                added_at: 1700000000,
                ..Default::default()
            },
            Bookmark {
                url: "https://c.d".into(),
                title: "C".into(),
                ..Default::default()
            },
        ];
        let html = bookmarks_to_html(&items);
        let back = parse_bookmarks_html(&html);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].url, "https://a.b/?x=1&y=2");
        assert_eq!(back[0].title, "A & B");
        assert_eq!(back[0].folder, "Dev > Rust");
        assert_eq!(back[0].added_at, 1700000000);
    }

    #[test]
    fn v1_store_shape_still_loads() {
        let v1 = r#"{"version":1,"next_id":2,"bookmarks":[
          {"id":1,"url":"https://a.b","title":"A","folder":"F","tags":["t"],
           "notes":"","created_at":1,"updated_at":2,"visit_count":0,"last_visit":0}]}"#;
        let s: Store = serde_json::from_str(v1).unwrap();
        assert_eq!(s.bookmarks.len(), 1);
        assert!(s.history.is_empty());
        assert_eq!(s.settings.backup_interval, "off");
    }

    #[test]
    fn html_to_text_strips_script_and_tags() {
        let html = "<html><head><title>T</title><style>x{}</style></head><body><nav>메뉴</nav><article><h1>제목</h1><p>본문 &amp; 내용입니다.</p><script>alert(1)</script><p>둘째 문단</p></article></body></html>";
        let t = html_to_text(html);
        assert!(t.contains("제목") && t.contains("본문 & 내용입니다.") && t.contains("둘째 문단"));
        assert!(!t.contains("alert") && !t.contains("메뉴"));
    }

    #[test]
    fn og_image_and_base64() {
        let html = r#"<meta property="og:image" content="/img/a.png">"#;
        assert_eq!(og_image(html, "https://example.com/p"), "https://example.com/img/a.png");
        assert_eq!(base64_encode(b"hello"), "aGVsbG8=");
        assert_eq!(base64_encode(b"h"), "aA==");
    }

    #[test]
    fn v11_store_shape_still_loads_v12_fields_default() {
        let v11 = r#"{"version":1,"next_id":2,"bookmarks":[
          {"id":1,"url":"https://a.b","title":"A","added_at":5}]}"#;
        let s: Store = serde_json::from_str(v11).unwrap();
        assert_eq!(s.bookmarks[0].read_state, "");
        assert_eq!(s.bookmarks[0].archived_at, 0);
    }

    #[test]
    fn export_source_filter_and_slug() {
        let sel = Some(vec![SourceSel {
            browser: "Chrome".into(),
            profile: "Default".into(),
        }]);
        assert!(source_selected(&sel, "Chrome", "Default"));
        assert!(!source_selected(&sel, "Firefox", "Default"));
        assert!(!source_selected(&sel, "", ""));
        assert!(source_selected(&None, "Firefox", "x"));
        assert_eq!(export_slug(&sel), "-chrome-default");
        assert_eq!(export_slug(&None), "");
        let manual = Some(vec![SourceSel {
            browser: "".into(),
            profile: "".into(),
        }]);
        assert!(source_selected(&manual, "", ""));
        assert_eq!(export_slug(&manual), "-manual");
        let two = Some(vec![
            SourceSel {
                browser: "Chrome".into(),
                profile: "Default".into(),
            },
            SourceSel {
                browser: "Firefox".into(),
                profile: "p".into(),
            },
        ]);
        assert_eq!(export_slug(&two), "-selected");
    }
}
