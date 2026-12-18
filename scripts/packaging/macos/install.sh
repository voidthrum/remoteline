#!/bin/sh
# Installs RemoteLine on a Mac for the person who runs it. No Apple account, no
# administrator password.
#
#   curl -fsSL https://raw.githubusercontent.com/VoidThrum/remoteline/main/scripts/packaging/macos/install.sh | sh
#   sh install.sh [--version 0.9.15]     install or update
#   sh install.sh --strict               refuse to install unless GitHub confirms where
#                                        the file was built (needs the `gh` command)
#   sh install.sh --uninstall            remove the app and its login item
#
# What it does: downloads the release with curl (a file fetched this way has no
# quarantine mark, so Gatekeeper does not stop it), checks its SHA-256 against
# the release's SHA256SUMS, puts RemoteLine.app in ~/Applications, checks its ad-hoc
# signature (made when it was built), and starts it at each login with a
# launchd agent. Nothing outside your home folder is touched.
#
# The checksum comes from the same release as the file: it catches a damaged
# download, not a release someone else replaced. With the GitHub CLI (`gh`)
# installed, the script also checks where the file was built; without it, it
# says so, and --strict refuses to go on. There is no signature of ours to check
# yet (the release signing key does not exist).
#
# For tests: REMOTELINE_FROM=<folder with the .tar.gz and SHA256SUMS> installs from
# there; REMOTELINE_APP_DIR sets where the app goes; REMOTELINE_NO_LAUNCHD=1 leaves
# launchd alone.
set -eu

REPO="VoidThrum/remoteline"
LABEL="io.github.voidthrum.remoteline"
APP_DIR="${REMOTELINE_APP_DIR:-$HOME/Applications}"
APP="$APP_DIR/RemoteLine.app"
PLIST="$HOME/Library/LaunchAgents/$LABEL.plist"
LOG="$HOME/Library/Logs/RemoteLine.log"

say() { printf '%s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

stop_agent() {
    [ "${REMOTELINE_NO_LAUNCHD:-}" = 1 ] && return 0
    launchctl bootout "gui/$(id -u)/$LABEL" >/dev/null 2>&1 || true
}

uninstall() {
    stop_agent
    rm -f "$PLIST"
    rm -rf "$APP"
    say "RemoteLine removed. Its settings stay in your home folder."
    say "Take the permissions back in System Settings, Privacy & Security."
    exit 0
}

version=""
strict=0
while [ $# -gt 0 ]; do
    case "$1" in
        --uninstall) uninstall ;;
        --strict) strict=1 ;;
        --version) [ $# -ge 2 ] || die "--version needs a number"; version="$2"; shift ;;
        -h|--help) say "usage: install.sh [--version N] [--uninstall]"; exit 0 ;;
        *) die "unknown option $1" ;;
    esac
    shift
done

[ "$(uname -s)" = Darwin ] || die "this installs RemoteLine on macOS only"
for tool in curl tar shasum codesign xattr; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is missing"
done
major="$(sw_vers -productVersion | cut -d. -f1)"
minor="$(sw_vers -productVersion | cut -d. -f2)"
if [ "$major" -lt 12 ] || { [ "$major" -eq 12 ] && [ "$minor" -lt 3 ]; }; then
    die "macOS 12.3 or newer is needed (this is $(sw_vers -productVersion))"
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT INT TERM

case "$(uname -m)" in
    arm64) archs="arm64 x86_64" ;;  # x86_64 runs under Rosetta when there is no native build
    x86_64) archs="x86_64" ;;
    *) die "unknown processor $(uname -m)" ;;
esac

if [ -n "${REMOTELINE_FROM:-}" ]; then
    src="$REMOTELINE_FROM"
    archive=""
    for arch in $archs; do
        found="$(ls "$src"/remoteline_*_macos_"$arch".tar.gz 2>/dev/null | head -1 || true)"
        if [ -n "$found" ]; then archive="$(basename "$found")"; break; fi
    done
    [ -n "$archive" ] || die "no macOS package in $src"
    cp "$src/$archive" "$src/SHA256SUMS" "$work/"
else
    if [ -z "$version" ]; then
        version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
            | sed -n 's/.*"tag_name"[^"]*"v\{0,1\}\([^"]*\)".*/\1/p' | head -1)"
        [ -n "$version" ] || die "could not find the latest version"
    fi
    version="${version#v}"
    base="https://github.com/$REPO/releases/download/v$version"
    curl -fsSL -o "$work/SHA256SUMS" "$base/SHA256SUMS" || die "no release $version"
    archive=""
    for arch in $archs; do
        name="remoteline_${version}_macos_${arch}.tar.gz"
        if grep -q "  $name\$" "$work/SHA256SUMS"; then archive="$name"; break; fi
    done
    [ -n "$archive" ] || die "release $version has no macOS package"
    say "Downloading $archive"
    curl -fSL --progress-bar -o "$work/$archive" "$base/$archive"
fi

want="$(grep "  $archive\$" "$work/SHA256SUMS" | cut -d' ' -f1)"
have="$(shasum -a 256 "$work/$archive" | cut -d' ' -f1)"
[ -n "$want" ] && [ "$want" = "$have" ] || die "the checksum of $archive does not match: not installed"
say "Checksum matches."

if [ -z "${REMOTELINE_FROM:-}" ]; then
    if command -v gh >/dev/null 2>&1; then
        if gh attestation verify "$work/$archive" --repo "$REPO" >/dev/null 2>&1; then
            say "GitHub confirms the file was built from this repository."
        else
            die "GitHub could not confirm where the file was built: not installed"
        fi
    elif [ "$strict" = 1 ]; then
        die "--strict needs the GitHub CLI (gh) to check where the file was built"
    else
        say "Warning: where the file was built was not checked (install gh for that, or use --strict)."
    fi
fi

tar -C "$work" -xzf "$work/$archive"
[ -x "$work/RemoteLine.app/Contents/MacOS/remoteline" ] || die "the package has no program in it"

stop_agent
mkdir -p "$APP_DIR"
rm -rf "$APP"
mv "$work/RemoteLine.app" "$APP"
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true
# The package was signed ad hoc when it was built. One whose signature does not
# hold is not signed again here: signing it would vouch for nothing.
if ! codesign --verify --strict "$APP" >/dev/null 2>&1; then
    rm -rf "$APP"
    die "the signature of the package does not hold: not installed"
fi

if [ "${REMOTELINE_NO_LAUNCHD:-}" != 1 ]; then
    mkdir -p "$HOME/Library/LaunchAgents" "$HOME/Library/Logs"
    cat > "$PLIST" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>$LABEL</string>
    <key>ProgramArguments</key>
    <array>
        <string>$APP/Contents/MacOS/remoteline</string>
        <string>--cli</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>ThrottleInterval</key>
    <integer>5</integer>
    <key>StandardOutPath</key>
    <string>$LOG</string>
    <key>StandardErrorPath</key>
    <string>$LOG</string>
</dict>
</plist>
PLIST
    chmod 644 "$PLIST"
    launchctl bootstrap "gui/$(id -u)" "$PLIST" 2>/dev/null \
        || launchctl load -w "$PLIST" \
        || say "RemoteLine is installed but launchd would not start it: log out and in again."
fi

say ""
say "RemoteLine is installed in $APP"
say ""
say "Two permissions are needed, in System Settings, Privacy & Security:"
say "  Screen & System Audio Recording: allow RemoteLine, so that it can show the screen"
say "  Accessibility: allow RemoteLine, so that a viewer can use the mouse and keyboard"
say "macOS asks for the first when RemoteLine first captures. The second you add by hand"
say "(the + button, then $APP). Allow them, then log out and in, or run:"
say "  launchctl kickstart -k gui/\$(id -u)/$LABEL"
say ""
say "Commands:  \"$APP/Contents/MacOS/remoteline\" status    (remoteline --help lists them)"
say "Log:       $LOG"
say "Remove:    sh install.sh --uninstall"
say ""
say "This copy is not signed by Apple. It is signed on this Mac only, so after an"
say "update macOS may ask for both permissions again."
