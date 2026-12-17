#!/bin/sh
# macOS Cargo runner: wraps the `sudoku` GUI binary in a `.app` bundle under
# `target/<profile>/Sudoku.app` so macOS LaunchServices, Stage Manager,
# Mission Control, Cmd+Tab, and the Dock resolve `Info.plist` and
# `AppIcon.icns`. Test binaries and CLI examples pass straight through.
set -eu

bin="$1"
shift

case "$(basename "$bin")" in
    sudoku) ;;
    *) exec "$bin" "$@" ;;
esac

repo_root="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)"
bin_dir="$(CDPATH= cd -- "$(dirname "$bin")" && pwd)"
app="$bin_dir/Sudoku.app"
macos_dir="$app/Contents/MacOS"
resources_dir="$app/Contents/Resources"
plist="$app/Contents/Info.plist"
icon_src="$repo_root/assets/app-icon.icns"
icon_dst="$resources_dir/AppIcon.icns"

mkdir -p "$macos_dir" "$resources_dir"

bundle_changed=0

if [ -f "$icon_src" ]; then
    if [ ! -f "$icon_dst" ] || [ "$icon_src" -nt "$icon_dst" ]; then
        cp -f "$icon_src" "$icon_dst"
        bundle_changed=1
    fi
fi

if [ ! -f "$plist" ]; then
    cat > "$plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Sudoku</string>
  <key>CFBundleDisplayName</key><string>Sudoku</string>
  <key>CFBundleIdentifier</key><string>io.github.sqhh99.sudoku</string>
  <key>CFBundleExecutable</key><string>sudoku</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>10.15</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.puzzle-games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
EOF
    bundle_changed=1
fi

# Instant copy-on-write clone on APFS, with regular copy fallback.
cp -c -f "$bin" "$macos_dir/sudoku" 2>/dev/null || cp -f "$bin" "$macos_dir/sudoku"

# Ad-hoc sign the bundle so macOS WindowManager / LaunchServices accept it cleanly.
codesign --force --sign - "$app" >/dev/null 2>&1 || true

if [ "$bundle_changed" -eq 1 ]; then
    lsreg="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
    if [ -x "$lsreg" ]; then
        "$lsreg" -f "$app" >/dev/null 2>&1 || true
    fi
fi

exec "$macos_dir/sudoku" "$@"
