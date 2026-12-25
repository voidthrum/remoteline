#!/usr/bin/env bash
# The package brings updates in through apt: installs the .deb in a bare
# container (as root), makes a "next release" of it with make-apt.sh and a key
# of its own, laid out as on GitHub, and upgrades to it with the installed
# source file. Then what must not work: another key, a changed list.
#
# usage: test-apt.sh <dir with remoteline_*.deb>
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIR="$(readlink -f "${1:?usage: test-apt.sh <dir with the .deb>}")"
fail() { echo "apt: FAILED: $*" >&2; exit 1; }
SOURCE=/etc/apt/sources.list.d/remoteline.sources
KEY=/etc/apt/keyrings/remoteline.asc

export DEBIAN_FRONTEND=noninteractive
for _ in 1 2 3 4 5; do apt-get -o Acquire::Retries=5 update -qq && break; sleep 20; done
WORK="$(mktemp -d)"; chmod 755 "$WORK"
cp "$DIR"/remoteline_*.deb "$WORK/"
apt-get install -y --no-install-recommends apt-utils gpg gpg-agent gpgv dpkg-dev "$WORK"/*.deb >"$WORK/apt.log" 2>&1 || { tail -40 "$WORK/apt.log"; fail "does not install"; }
cmp "$KEY" "$HERE/remoteline-archive.asc" || fail "the package's key"
grep -qx 'URIs: https://github.com/VoidThrum/remoteline/releases/' "$SOURCE" || fail "the package's source"
grep -q " $SOURCE " <<<"$(dpkg-query -W -f '${Conffiles}\n' remoteline)" || fail "the source is not kept as the admin leaves it"

new_key() { # <name>: its secret on stdout, its public key in $WORK/<name>.asc
    local home="$WORK/$1.home"; mkdir -m 700 "$home"
    gpg --homedir "$home" --batch --quiet --passphrase '' --quick-gen-key "$1" ed25519 sign never 2>/dev/null
    gpg --homedir "$home" --armor --export > "$WORK/$1.asc"
    gpg --homedir "$home" --batch --armor --export-secret-keys
    gpgconf --homedir "$home" --kill all
}
MINE="$(new_key mine)"; OTHER="$(new_key other)"

# The next release, as GitHub shows it.
SITE="$WORK/releases"; LATEST="$SITE/latest/download"
mkdir -p "$LATEST" "$SITE/download/v99.0.0" "$WORK/next"
dpkg-deb -R "$WORK"/remoteline_*.deb "$WORK/next"
sed -i 's/^Version: .*/Version: 99.0.0/' "$WORK/next/DEBIAN/control"
dpkg-deb --build --root-owner-group "$WORK/next" "$LATEST/remoteline_99.0.0_amd64.deb" >/dev/null || fail "no next version"
APT_SIGNING_KEY="$MINE" bash "$HERE/make-apt.sh" "$LATEST" "$WORK/other.asc" >/dev/null 2>&1 && fail "signs with a key the package does not know"
[[ -e "$LATEST/InRelease" ]] && fail "a list signed with the wrong key is left"
APT_SIGNING_KEY="$MINE" bash "$HERE/make-apt.sh" "$LATEST" "$WORK/mine.asc" >"$WORK/make.log" 2>&1 || { cat "$WORK/make.log"; fail "no list"; }
mv "$LATEST"/*.deb "$SITE/download/v99.0.0/"

cp "$SOURCE" "$WORK/source"
sed -i "s#^URIs: .*#URIs: file:$SITE/#" "$SOURCE"
cp "$WORK/mine.asc" "$KEY"
only=(-o Dir::Etc::sourcelist="$SOURCE" -o Dir::Etc::sourceparts=-)
update() { rm -rf /var/lib/apt/lists/*; apt-get update "${only[@]}" >"$WORK/update.log" 2>&1; ! grep -qE '^(E|W|Err)' "$WORK/update.log"; }
# (Not through a pipe: grep -q ends early, and pipefail makes that a "no".)
offered() { grep -q 'Candidate: 99.0.0' <<<"$(apt-cache "${only[@]}" policy remoteline)"; }

cp "$WORK/other.asc" "$KEY"
update && fail "a list of another key is taken"
offered && fail "a package of another key is offered"
cp "$WORK/mine.asc" "$KEY"
cp "$LATEST/Packages.gz" "$WORK/good.gz"; cp "$LATEST/Packages" "$WORK/good"
sed -i 's/^Description: /Description: x/' "$LATEST/Packages"; gzip -9nkf "$LATEST/Packages"
update && fail "a changed list is taken"
offered && fail "a package of a changed list is offered"
cp "$WORK/good" "$LATEST/Packages"; cp "$WORK/good.gz" "$LATEST/Packages.gz"

update || { cat "$WORK/update.log"; fail "the list is refused"; }
offered || fail "the next version is not offered"
apt-get "${only[@]}" -o Dpkg::Options::=--force-confold --no-install-recommends -y upgrade >"$WORK/apt.log" 2>&1 || { tail -40 "$WORK/apt.log"; fail "does not upgrade"; }
[[ "$(dpkg-query -W -f '${Version}' remoteline)" == 99.0.0 ]] || { cat "$WORK/apt.log"; fail "still the old version"; }
grep -q "^URIs: file:" "$SOURCE" || fail "the upgrade wrote over the admin's source"

# Turned off by the admin.
sed -i 's/^Enabled: yes/Enabled: no/' "$SOURCE"
update || { cat "$WORK/update.log"; fail "turned off, apt complains"; }
compgen -G '/var/lib/apt/lists/*Packages*' >/dev/null && fail "read although turned off"
apt-get purge -y remoteline >/dev/null 2>&1 || fail "does not purge"
[[ -e "$SOURCE" || -e "$KEY" ]] && fail "purge left the source"
. /etc/os-release
echo "apt: OK on $PRETTY_NAME"
