#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="${WULFPERL_SKWIR_SRC:-$ROOT/vendor/skwir}"
TARGET_DIR="${WULFPERL_TARGET_DIR:-$SRC/target}"
DIST_DIR="${WULFPERL_DIST_DIR:-$ROOT/dist}"
DISPLAY_NAME="Wulfperl"
BUNDLE_ID="org.venire.wulfperl"
ICON_NAME="wulfperl"
APP_NAME="${DISPLAY_NAME}.app"
APP_DIR="$DIST_DIR/$APP_NAME"

if [[ -n "${WULFPERL_ICON_SVG:-}" ]]; then
  ICON_SVG="$WULFPERL_ICON_SVG"
elif [[ -f "$ROOT/assets/branding/wulfperl/wulfperl-icon.svg" ]]; then
  ICON_SVG="$ROOT/assets/branding/wulfperl/wulfperl-icon.svg"
else
  ICON_SVG="$SRC/crates/ui/assets/org.skwir.skwir.svg"
fi

if [[ -n "${WULFPERL_VERSION:-}" ]]; then
  VERSION="$WULFPERL_VERSION"
else
  VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' "$SRC/Cargo.toml" | head -n 1)"
fi
if [[ -z "$VERSION" ]]; then
  echo "Failed to determine Wulfperl version" >&2
  exit 1
fi

DMG_NAME="${WULFPERL_DMG_NAME:-${DISPLAY_NAME}-${VERSION}-macOS-arm64.dmg}"
DMG_PATH="$DIST_DIR/$DMG_NAME"
CARGO_PROFILE="${WULFPERL_CARGO_PROFILE:-dist}"
BIN_DIR="$TARGET_DIR/$CARGO_PROFILE"
SIGN_IDENTITY="${WULFPERL_SIGN_IDENTITY:--}"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"
STAGE_DIR="$(mktemp -d /tmp/wulfperl-dmg-stage.XXXXXX)"
trap 'rm -rf "$STAGE_DIR"' EXIT

WORKERS=(
  skwir-archive-worker
  skwir-heif-worker
  skwir-pdf-worker
  skwir-djvu-worker
  skwir-model-worker
  skwir-git-worker
  skwir-math-worker
  skwir-module-worker
  skwir-tree-sitter-worker
  skwir-print-worker
)

if [[ "${WULFPERL_SKIP_BUILD:-0}" != "1" ]]; then
  PKGS=(-p skwir)
  for w in "${WORKERS[@]}"; do
    PKGS+=(-p "$w")
  done
  echo "==> Building $DISPLAY_NAME v$VERSION (profile=$CARGO_PROFILE, locked, bundled-sqlite, macOS>=$MACOSX_DEPLOYMENT_TARGET) -> $TARGET_DIR"
  CARGO_TARGET_DIR="$TARGET_DIR" cargo build --profile "$CARGO_PROFILE" --locked \
    --features skwir/bundled-sqlite \
    --manifest-path "$SRC/Cargo.toml" \
    "${PKGS[@]}"
fi

for binary in skwir "${WORKERS[@]}"; do
  [[ -x "$BIN_DIR/$binary" ]] || { echo "Missing binary: $BIN_DIR/$binary" >&2; exit 1; }
done

echo "==> Assembling $APP_DIR"
rm -rf "$APP_DIR" "$DMG_PATH"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

licenses="$APP_DIR/Contents/Resources/licenses/skwir"
mkdir -p "$licenses"
cp "$SRC/LICENSE" "$SRC/vendor/zed/LICENSE-APACHE" \
  "$SRC/tools/package/notices/macos/skwir/THIRD-PARTY-NOTICES" "$licenses/"
cp "$SRC/crates/ptilo-dictionary/LICENSE" "$licenses/LICENSE-ptilo-dictionary"

cp "$BIN_DIR/skwir" "$APP_DIR/Contents/MacOS/skwir"
chmod +x "$APP_DIR/Contents/MacOS/skwir"
for w in "${WORKERS[@]}"; do
  cp "$BIN_DIR/$w" "$APP_DIR/Contents/MacOS/$w"
  chmod +x "$APP_DIR/Contents/MacOS/$w"
done

[[ -f "$ICON_SVG" ]] || { echo "Missing icon SVG: $ICON_SVG" >&2; exit 1; }
command -v rsvg-convert >/dev/null || { echo "Missing rsvg-convert" >&2; exit 1; }

echo "==> Generating ${ICON_NAME}.icns from $ICON_SVG"
mkdir -p "$STAGE_DIR/icon"
python3 - "$ICON_SVG" "$STAGE_DIR/icon/macos.svg" << 'PY'
import base64
from pathlib import Path
import sys

src = Path(sys.argv[1])
dst = Path(sys.argv[2])
data = base64.b64encode(src.read_bytes()).decode("ascii")
dst.write_text(
    f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <filter id="dock-shadow" x="-12%" y="-10%" width="124%" height="126%">
      <feDropShadow dx="0" dy="12" stdDeviation="16" flood-color="#000000" flood-opacity="0.24"/>
    </filter>
    <clipPath id="squircle">
      <rect x="100" y="100" width="824" height="824" rx="185" ry="185"/>
    </clipPath>
  </defs>
  <rect x="100" y="100" width="824" height="824" rx="185" ry="185" fill="#F4F1EC" filter="url(#dock-shadow)"/>
  <image href="data:image/svg+xml;base64,{data}" x="100" y="100" width="824" height="824" clip-path="url(#squircle)"/>
  <rect x="100.75" y="100.75" width="822.5" height="822.5" rx="184.25" ry="184.25" fill="none" stroke="#000000" stroke-opacity="0.06" stroke-width="1.5"/>
</svg>
''',
    encoding="utf-8",
)
PY
for side in 16 32 64 128 256 512 1024; do
  rsvg-convert -w "$side" -h "$side" -o "$STAGE_DIR/icon/$side.png" "$STAGE_DIR/icon/macos.svg"
done
python3 - "$STAGE_DIR/icon" "$APP_DIR/Contents/Resources/${ICON_NAME}.icns" << 'PY'
from pathlib import Path
import struct
import sys

work = Path(sys.argv[1])
out = Path(sys.argv[2])
types = [
    ("icp4", 16), ("icp5", 32), ("icp6", 64),
    ("ic07", 128), ("ic08", 256), ("ic09", 512), ("ic10", 1024),
    ("ic11", 32), ("ic12", 64), ("ic13", 256), ("ic14", 512),
]
body = b"".join(
    kind.encode("ascii") + struct.pack(">I", 8 + len(png)) + png
    for kind, png in ((k, (work / f"{s}.png").read_bytes()) for k, s in types)
)
out.write_bytes(b"icns" + struct.pack(">I", 8 + len(body)) + body)
PY

echo "==> Writing Info.plist ($DISPLAY_NAME v$VERSION / $BUNDLE_ID)"
python3 "$SRC/tools/package/macos-plist.py" "$APP_DIR" "$VERSION"
python3 - "$APP_DIR" "$DISPLAY_NAME" "$BUNDLE_ID" "$ICON_NAME" "$VERSION" << 'PY'
from pathlib import Path
import plistlib
import sys

app, display_name, bundle_id, icon_name, version = sys.argv[1:6]
plist_path = Path(app) / "Contents" / "Info.plist"
info = plistlib.loads(plist_path.read_bytes())
info["CFBundleName"] = display_name
info["CFBundleDisplayName"] = display_name
info["CFBundleIdentifier"] = bundle_id
info["CFBundleIconFile"] = icon_name
info["CFBundleShortVersionString"] = version
info["CFBundleVersion"] = version
plist_path.write_bytes(plistlib.dumps(info))

for strings_path in sorted((Path(app) / "Contents" / "Resources").glob("*.lproj/InfoPlist.strings")):
    strings_path.write_text(
        f'CFBundleName = "{display_name}";\nCFBundleDisplayName = "{display_name}";\n',
        encoding="utf-8",
    )
PY

if [[ "$SIGN_IDENTITY" == "-" ]]; then
  echo "==> Ad-hoc code signing"
  codesign --force --deep --sign - "$APP_DIR"
else
  echo "==> Code signing with $SIGN_IDENTITY"
  SIGN_ARGS=(--force --sign "$SIGN_IDENTITY")
  if [[ "$SIGN_IDENTITY" != "Developer ID Application:"* ]]; then
    SIGN_ARGS+=(--timestamp=none)
  fi
  for w in "${WORKERS[@]}"; do
    codesign "${SIGN_ARGS[@]}" "$APP_DIR/Contents/MacOS/$w"
  done
  codesign "${SIGN_ARGS[@]}" "$APP_DIR"
fi
codesign --verify --deep --strict "$APP_DIR"

echo "==> Creating DMG at $DMG_PATH"
mkdir -p "$DIST_DIR"
cp -R "$APP_DIR" "$STAGE_DIR/$APP_NAME"
ln -s /Applications "$STAGE_DIR/Applications"
hdiutil create \
  -volname "$DISPLAY_NAME" \
  -srcfolder "$STAGE_DIR" \
  -ov \
  -format UDZO \
  "$DMG_PATH"

echo "==> Done: $DMG_PATH"
ls -lh "$DMG_PATH"
