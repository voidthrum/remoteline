#!/usr/bin/env bash
# Lays out the files of the Linux package under a staging root.
#
# Usage: stage.sh <cargo target dir> <destdir> [<ffmpeg prefix with share/licenses>]
set -euo pipefail

TARGET="$1"; DEST="$2"; FFMPEG_PREFIX="${3:-}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOST="$ROOT/scripts/linux-host"

install -Dm755 "$TARGET/release/remoteline" "$DEST/usr/bin/remoteline"
install -Dm755 "$TARGET/release/remoteline-helper" "$DEST/usr/bin/remoteline-helper"
install -Dm755 "$HERE/start-session" "$DEST/usr/lib/remoteline/start-session"
install -Dm644 "$HERE/remoteline.service" "$DEST/usr/lib/systemd/user/remoteline.service"
install -Dm644 "$HERE/remoteline-system.service" "$DEST/usr/lib/systemd/system/remoteline-system.service"
install -Dm644 "$HERE/remoteline.sysusers" "$DEST/usr/lib/sysusers.d/remoteline.conf"
# Remote keyboard and mouse through /dev/uinput.
install -Dm644 "$HOST/60-remoteline-input.rules" "$DEST/usr/lib/udev/rules.d/60-remoteline-input.rules"
install -Dm644 "$HOST/60-remoteline.conf" "$DEST/usr/lib/modules-load.d/remoteline.conf"
# Screen capture on Wayland without the portal's prompt, see
# docs/linux-capture-service.md.
install -Dm644 "$HOST/remoteline-capture.service" "$DEST/usr/lib/systemd/system/remoteline-capture.service"
# ufw knows it by name: `ufw allow remoteline`. Not opened by itself.
install -Dm644 "$HERE/ufw-profile" "$DEST/etc/ufw/applications.d/remoteline"
# Newer versions come with the system's updates (make-apt.sh writes the list).
# Both under /etc: they stay together when the package is removed, and go
# together when it is purged.
install -Dm644 "$HERE/remoteline.sources" "$DEST/etc/apt/sources.list.d/remoteline.sources"
install -Dm644 "$HERE/remoteline-archive.asc" "$DEST/etc/apt/keyrings/remoteline.asc"
install -Dm644 "$ROOT/approval-helper/remoteline-helper.desktop" "$DEST/etc/xdg/autostart/remoteline.desktop"
install -Dm644 "$ROOT/approval-helper/remoteline.desktop" "$DEST/usr/share/applications/remoteline.desktop"
install -Dm644 "$ROOT/approval-helper/qml/icons/icon.png" "$DEST/usr/share/icons/hicolor/256x256/apps/remoteline.png"

DOC="$DEST/usr/share/doc/remoteline"
install -Dm644 "$ROOT/LICENSE" "$DOC/copyright"
install -Dm644 "$ROOT/scripts/packaging/THIRD-PARTY-NOTICES.md" "$DOC/THIRD-PARTY-NOTICES.md"
if [[ -n "$FFMPEG_PREFIX" && -d "$FFMPEG_PREFIX/share/licenses" ]]; then
    mkdir -p "$DOC/bundled"
    cp -r "$FFMPEG_PREFIX/share/licenses/." "$DOC/bundled/"
fi
chmod -R go-w "$DEST"
