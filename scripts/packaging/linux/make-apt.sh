#!/usr/bin/env bash
# Writes what apt reads (Packages, Packages.gz, InRelease) beside the .deb of a
# release. All of them are files of that release on GitHub: apt finds the list
# under releases/latest/download/ and the package under releases/download/v<version>/,
# so a list read before a newer release still leads to its package.
# (remoteline.sources, which the package installs, points there.)
#
# Usage: make-apt.sh <dir with remoteline_*.deb> [<public key>]
# Env: APT_SIGNING_KEY  the private OpenPGP key, armored. It must be the one of
#      the public key (default: remoteline-archive.asc, which the package installs).
# Needs apt-ftparchive (apt-utils), dpkg-deb, gpg, gpgv.
set -euo pipefail

DIR="$(cd "$1" && pwd)"
PUBLIC="$(readlink -f "${2:-$(dirname "${BASH_SOURCE[0]}")/remoteline-archive.asc}")"
[[ -n "${APT_SIGNING_KEY:-}" ]] || { echo "error: APT_SIGNING_KEY is not set" >&2; exit 1; }
shopt -s nullglob
DEBS=("$DIR"/remoteline_*.deb)
[[ ${#DEBS[@]} -eq 1 ]] || { echo "error: exactly one remoteline_*.deb expected in $DIR" >&2; exit 1; }
VERSION="$(dpkg-deb -f "${DEBS[0]}" Version)"
ARCH="$(dpkg-deb -f "${DEBS[0]}" Architecture)"

umask 077
WORK="$(mktemp -d)"
export GNUPGHOME="$WORK/gnupg"
trap 'gpgconf --kill all 2>/dev/null || true; rm -rf "$WORK"' EXIT
mkdir "$GNUPGHOME" "$WORK/list"

fingerprint() { sed -n 's/^fpr:*\([0-9A-F]*\):$/\1/p' | head -1; }
EXPECTED="$(gpg --batch --with-colons --show-keys "$PUBLIC" 2>/dev/null | fingerprint)"
gpg --batch --quiet --import <<<"$APT_SIGNING_KEY"
ACTUAL="$(gpg --batch --with-colons --list-secret-keys | fingerprint)"
if [[ -z "$EXPECTED" || "$ACTUAL" != "$EXPECTED" ]]; then
    echo "error: APT_SIGNING_KEY is not the key of $PUBLIC" >&2
    exit 1
fi

cd "$WORK/list"
mkdir -p "download/v$VERSION"
cp "${DEBS[0]}" "download/v$VERSION/"
apt-ftparchive packages download > "$WORK/Packages"
rm -r download; mv "$WORK/Packages" .
gzip -9nk Packages
# (Codename: where apt was told to look, or it warns at every update.)
apt-ftparchive -o APT::FTPArchive::Release::Origin=RemoteLine \
    -o APT::FTPArchive::Release::Codename=latest/download \
    -o APT::FTPArchive::Release::Label=RemoteLine \
    -o APT::FTPArchive::Release::Suite=stable \
    -o APT::FTPArchive::Release::Version="$VERSION" \
    -o APT::FTPArchive::Release::Architectures="$ARCH" \
    release . > "$WORK/Release"
gpg --batch --quiet --pinentry-mode loopback --passphrase '' --digest-algo SHA512 \
    --local-user "$ACTUAL" --clearsign -o InRelease "$WORK/Release"

# As who installs it will see it: with the public key alone.
gpg --batch --dearmor < "$PUBLIC" > "$WORK/public.gpg"
gpgv --keyring "$WORK/public.gpg" --output /dev/null InRelease
install -m644 Packages Packages.gz InRelease "$DIR/"
cat Packages
