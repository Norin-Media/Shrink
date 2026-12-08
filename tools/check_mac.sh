#!/usr/bin/env bash
set -euo pipefail
[[ $# -eq 1 && -f "$1" ]]
work="$(mktemp -d)"
work="$(cd "$work" && pwd -P)"
volume="$work/volume"
mkdir "$volume"
hdiutil attach -nobrowse -readonly -mountpoint "$volume" "$1"
app="$volume/Shrink.app"
bin="$app/Contents/MacOS"
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  hdiutil detach "$volume"
  if [[ -d "$volume" ]]; then rmdir "$volume"; fi
  rmdir "$work"
}
trap cleanup EXIT
codesign --verify --deep --strict "$app"
lipo "$bin/shrink" -verify_arch arm64
"$bin/shrink" &
pid=$!
swift - "$pid" <<'SWIFT'
import CoreGraphics
import Foundation
let pid = Int(CommandLine.arguments[1])!
for _ in 0..<30 {
    let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String:Any]] ?? []
    if windows.contains(where: { $0[kCGWindowOwnerPID as String] as? Int == pid && $0[kCGWindowLayer as String] as? Int == 0 }) {
        print("Shrink opened a window from the DMG")
        exit(0)
    }
    Thread.sleep(forTimeInterval: 1)
}
exit(1)
SWIFT
python3 tools/check_automation.py "$bin/shrink" src-tauri/target/test-videos/formats/camera.mp4
SHRINK_TEST_BIN_DIR="$bin" cargo test --locked --release --manifest-path src-tauri/Cargo.toml --test packaged -- --nocapture
