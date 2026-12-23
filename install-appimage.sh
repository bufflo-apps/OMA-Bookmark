#!/usr/bin/env bash
# OMA-Bookmark AppImage를 사용자 계정에 설치합니다 (sudo 불필요).
#   설치 위치 : ~/.local/opt/bufflobookmark/OMA-Bookmark.AppImage
#   실행 명령 : bufflobookmark  (~/.local/bin/bufflobookmark 심볼릭 링크)
#   앱 메뉴   : ~/.local/share/applications/bufflobookmark.desktop + 아이콘
# 사용법:
#   ./install-appimage.sh [AppImage 경로] [--no-default]
#   ./install-appimage.sh --uninstall       설치한 것만 제거 (북마크 데이터는 안 지움)
set -euo pipefail
cd "$(dirname "$0")"

OPT_DIR="$HOME/.local/opt/bufflobookmark"
BIN_LINK="$HOME/.local/bin/bufflobookmark"
DESKTOP="$HOME/.local/share/applications/bufflobookmark.desktop"
ICON_BASE="$HOME/.local/share/icons/hicolor"
ICON_SIZES="32 128 256 512"

ensure_hicolor_index_theme() {
  mkdir -p "$ICON_BASE"
  [ -f "$ICON_BASE/index.theme" ] && return 0
  if [ -f /usr/share/icons/hicolor/index.theme ]; then
    install -m 644 /usr/share/icons/hicolor/index.theme "$ICON_BASE/index.theme"
    return 0
  fi
  cat > "$ICON_BASE/index.theme" <<'EOF'
[Icon Theme]
Name=Hicolor
Comment=Fallback icon theme
Hidden=true
Directories=32x32/apps,128x128/apps,256x256/apps,512x512/apps

[32x32/apps]
Size=32
Context=Applications
Type=Fixed

[128x128/apps]
Size=128
Context=Applications
Type=Fixed

[256x256/apps]
Size=256
Context=Applications
Type=Fixed

[512x512/apps]
Size=512
Context=Applications
Type=Fixed
EOF
  chmod 644 "$ICON_BASE/index.theme"
}

refresh_desktop_and_icon_cache() {
  ensure_hicolor_index_theme
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
  fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f "$ICON_BASE" 2>/dev/null || true
  fi
}

if [ "${1:-}" = "--uninstall" ]; then
  rm -rf "$OPT_DIR" "$BIN_LINK" "$DESKTOP"
  for size in $ICON_SIZES; do
    rm -f "$ICON_BASE/${size}x${size}/apps/bufflobookmark.png"
  done
  refresh_desktop_and_icon_cache
  echo "제거했습니다. 북마크 데이터(~/.local/share/bufflobookmark)는 그대로 뒀습니다."
  exit 0
fi

APPIMAGE=""
for arg in "$@"; do
  case "$arg" in
    --no-default) ;;
    *) APPIMAGE="$arg" ;;
  esac
done

if [ -z "$APPIMAGE" ]; then
  # 빌드 결과에서 최신 OMA-Bookmark AppImage 찾기 (공유 target 폴더 포함)
  for dir in "${CARGO_TARGET_DIR:-}" "$HOME/.cache/cargo-target" "src-tauri/target" "target"; do
    [ -n "$dir" ] || continue
    found="$(ls -t "$dir"/release/bundle/appimage/OMA-Bookmark_*.AppImage 2>/dev/null | head -1 || true)"
    if [ -n "$found" ] && [ -f "$found" ]; then APPIMAGE="$found"; break; fi
  done
fi
if [ -z "$APPIMAGE" ] || [ ! -f "$APPIMAGE" ]; then
  echo "OMA-Bookmark AppImage를 못 찾았습니다. 먼저 ./build-appimage.sh --install-deps --install 을 실행하세요." >&2
  exit 1
fi
case "$(basename "$APPIMAGE")" in
  OMA-Bookmark.AppImage|OMA-Bookmark_*.AppImage) ;;
  *) echo "오류: OMA-Bookmark AppImage가 아닙니다: $APPIMAGE" >&2; exit 1 ;;
esac

mkdir -p "$OPT_DIR" "$HOME/.local/bin" "$HOME/.local/share/applications"
install -m 755 "$APPIMAGE" "$OPT_DIR/OMA-Bookmark.AppImage"
ln -sfn "$OPT_DIR/OMA-Bookmark.AppImage" "$BIN_LINK"
for size in $ICON_SIZES; do
  mkdir -p "$ICON_BASE/${size}x${size}/apps"
  install -m 644 "src-tauri/icons/${size}x${size}.png" "$ICON_BASE/${size}x${size}/apps/bufflobookmark.png"
done
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=OMA-Bookmark
Comment=Import, back up, export and clean browser bookmarks and history
Exec=$OPT_DIR/OMA-Bookmark.AppImage
Icon=bufflobookmark
Terminal=false
Categories=Network;Utility;
StartupWMClass=com.bufflo.bufflobookmark
EOF
chmod 644 "$DESKTOP"
refresh_desktop_and_icon_cache
echo "설치 완료: $OPT_DIR/OMA-Bookmark.AppImage"
echo "실행: bufflobookmark  (또는 앱 메뉴에서 OMA-Bookmark)"
