#!/usr/bin/env bash
# Runs website/public/install.sh from the working tree in clean containers and checks the result.
#
# Usage: scripts/check-install-script.sh <version>
#
# <version> is a published release, such as 0.1.0 or 0.1.0-rc.1; the script installs it with
# TYPREST_VERSION set, downloading from GitHub. In debian:stable-slim (dash, curl added) and alpine
# (BusyBox ash and wget only), as root and as a normal user, it checks:
#   - the install lands in /usr/local/bin (root) or ~/.local/bin (user) and `typrest --version`
#     prints the release's version, and running the script again upgrades in place;
#   - TYPREST_INSTALL_DIR changes the folder;
#   - a tampered archive fails the checksum and installs nothing;
#   - an unsupported architecture stops with a message.
#
# Environment:
#   CONTAINER_ENGINE  docker (default) or podman
set -euo pipefail

ENGINE="${CONTAINER_ENGINE:-docker}"
IMAGES=(debian:stable-slim alpine:latest)

VERSION="${1:-}"
VERSION="${VERSION#v}"
if [[ -z "$VERSION" ]]; then
    echo "usage: $0 <version>   (for example 0.1.0-rc.1)" >&2
    exit 2
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

# Everything the container sees lives in WORK_DIR, so no repository file is mounted or relabeled.
cp "$REPO_ROOT/website/public/install.sh" "$WORK_DIR/install.sh"
mkdir "$WORK_DIR/tamper" "$WORK_DIR/arch"

# A downloader wrapper that corrupts the archive after a real download.
cat >"$WORK_DIR/tamper/downloader" <<'EOF'
#!/bin/sh
real="/usr/bin/$(basename "$0")"
"$real" "$@" || exit
for arg in "$@"; do
    case "$arg" in */typrest.tar.gz) [ -f "$arg" ] && printf 'x' >>"$arg" ;; esac
done
EOF

# A uname that reports an arm64 machine.
cat >"$WORK_DIR/arch/uname" <<'EOF'
#!/bin/sh
case "${1:-}" in -m) echo aarch64 ;; *) echo Linux ;; esac
EOF

# The checks, run as root inside each container.
cat >"$WORK_DIR/run.sh" <<'EOF'
#!/bin/sh
set -eu
version="$1"
want="typrest ${version%%-*}"
log=/tmp/install.log

pass() { echo "PASS: $*"; }
fail() { echo "--- install output ---" >&2; cat "$log" >&2 || true; echo "FAIL: $*" >&2; exit 1; }

if command -v apt-get >/dev/null 2>&1; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null
    apt-get install -y -qq --no-install-recommends curl ca-certificates >/dev/null
    useradd -m tester
else
    adduser -D tester
    if command -v curl >/dev/null 2>&1; then fail "alpine should have no curl"; fi
fi

# Wrap only the downloader this image has, so the script still picks the same one.
mkdir -m 755 /tmp/tamper
for tool in curl wget; do
    if [ -x "/usr/bin/$tool" ]; then ln -s /check/tamper/downloader "/tmp/tamper/$tool"; break; fi
done

# as_user <command>: runs a shell command as the normal user, with a login HOME.
as_user() { su tester -s /bin/sh -c "cd && $1"; }

# 1. Root installs into /usr/local/bin.
TYPREST_VERSION="$version" sh /check/install.sh >"$log" 2>&1 || fail "root install failed"
[ "$(/usr/local/bin/typrest --version)" = "$want" ] || fail "root: wrong version"
[ "$(stat -c %a /usr/local/bin/typrest)" = 755 ] || fail "root: mode is not 755"
grep -q "Installed $want to /usr/local/bin/typrest" "$log" || fail "root: no success message"
if grep -q 'not on your PATH' "$log"; then fail "root: /usr/local/bin reported off PATH"; fi
pass "root install into /usr/local/bin"

# 2. A normal user installs into ~/.local/bin and is told to update PATH.
as_user "TYPREST_VERSION=$version sh /check/install.sh" >"$log" 2>&1 || fail "user install failed"
[ "$(as_user '.local/bin/typrest --version')" = "$want" ] || fail "user: wrong version"
grep -q 'is not on your PATH' "$log" || fail "user: no PATH hint"
grep -q 'export PATH="/home/tester/.local/bin:$PATH"' "$log" || fail "user: wrong PATH line"
pass "user install into ~/.local/bin, with the PATH hint"

# 3. Running it again replaces the binary.
as_user "TYPREST_VERSION=v$version sh /check/install.sh" >"$log" 2>&1 || fail "user reinstall failed"
[ "$(as_user '.local/bin/typrest --version')" = "$want" ] || fail "reinstall: wrong version"
[ -z "$(find /home/tester/.local/bin -name '.typrest.install.*')" ] || fail "reinstall: staged file left"
pass "running again upgrades in place"

# 4. TYPREST_INSTALL_DIR chooses the folder.
as_user "TYPREST_VERSION=$version TYPREST_INSTALL_DIR=/home/tester/tools/bin sh /check/install.sh" \
    >"$log" 2>&1 || fail "custom folder install failed"
[ "$(as_user 'tools/bin/typrest --version')" = "$want" ] || fail "custom folder: wrong version"
pass "TYPREST_INSTALL_DIR"

# 5. A tampered archive stops the install.
if as_user "PATH=/tmp/tamper:\$PATH TYPREST_VERSION=$version TYPREST_INSTALL_DIR=/home/tester/tampered sh /check/install.sh" \
    >"$log" 2>&1; then
    fail "tampered archive was installed"
fi
grep -q 'checksum mismatch' "$log" || fail "tampered: no checksum message"
[ ! -e /home/tester/tampered/typrest ] || fail "tampered: typrest was written"
pass "a tampered archive is refused"

# 6. Another architecture stops with a pointer to the install page.
if PATH="/check/arch:$PATH" TYPREST_VERSION="$version" TYPREST_INSTALL_DIR=/tmp/arm \
    sh /check/install.sh >"$log" 2>&1; then
    fail "aarch64 install succeeded"
fi
grep -q 'no Typrest program for aarch64' "$log" || fail "aarch64: no message"
[ ! -e /tmp/arm ] || fail "aarch64: install folder was created"
pass "an unsupported architecture is refused"
EOF

chmod -R a+rX "$WORK_DIR"
chmod a+x "$WORK_DIR/run.sh" "$WORK_DIR/tamper/downloader" "$WORK_DIR/arch/uname"

for image in "${IMAGES[@]}"; do
    echo "==> $image: installing $VERSION"
    "$ENGINE" run --rm --pull=always -v "$WORK_DIR:/check:ro,z" "$image" sh /check/run.sh "$VERSION"
done

echo "PASS: install script check completed for $VERSION"
