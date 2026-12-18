#!/usr/bin/env bash
# Builds RemoteLine.app from a release build and packs it for scripts/packaging/macos/install.sh.
#
# Usage: make-app.sh <cargo target dir> <out dir>
#
# The app is signed ad hoc (`codesign --sign -`): free, no Apple account. Apple Silicon
# refuses a program with no signature at all; an ad-hoc one runs. macOS does not
# know who made it, so a copy downloaded with a browser is stopped by Gatekeeper;
# install.sh fetches it with curl, which leaves no quarantine mark.
# Writes in <out dir>: RemoteLine.app, remoteline_<version>_macos_<arch>.tar.gz, SHA256SUMS.
set -euo pipefail

TARGET="$1"; OUT="$2"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
IDENTIFIER=io.github.voidthrum.remoteline

version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
test -n "$version"
case "$(uname -m)" in
    arm64|aarch64) arch=arm64 ;;
    x86_64) arch=x86_64 ;;
    *) echo "unknown architecture $(uname -m)" >&2; exit 1 ;;
esac

APP="$OUT/RemoteLine.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m755 "$TARGET/release/remoteline" "$APP/Contents/MacOS/remoteline"
sed "s/@VERSION@/$version/g" "$HERE/Info.plist.in" > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
install -m644 "$ROOT/LICENSE" "$APP/Contents/Resources/LICENSE"
install -m644 "$ROOT/scripts/packaging/THIRD-PARTY-NOTICES.md" "$APP/Contents/Resources/THIRD-PARTY-NOTICES.md"

codesign --force --sign - --identifier "$IDENTIFIER" "$APP"
codesign --verify --strict --verbose=2 "$APP"

archive="remoteline_${version}_macos_${arch}.tar.gz"
rm -f "$OUT/$archive" "$OUT/SHA256SUMS"
tar -C "$OUT" -czf "$OUT/$archive" RemoteLine.app
(cd "$OUT" && shasum -a 256 "$archive" > SHA256SUMS)
echo "$OUT/$archive"
