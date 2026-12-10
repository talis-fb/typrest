#!/bin/sh
# Typrest installer for Linux x86_64 (and WSL).
#
#   curl -fsSL https://typrest.talison.dev/install.sh | sh
#
# Downloads the static typrest binary from GitHub Releases, checks its SHA-256, and installs it.
# It never calls sudo, never edits shell profile files, and sends nothing besides the downloads.
#
# Environment:
#   TYPREST_VERSION      version to install, such as 0.1.0 or 0.1.0-rc.1 (default: latest release)
#   TYPREST_INSTALL_DIR  folder to install into (default: ~/.local/bin, or /usr/local/bin as root)
#
# Uninstall with `rm ~/.local/bin/typrest`; upgrade by running the script again.
# Source: https://github.com/talis-fb/typrest/blob/main/website/public/install.sh

set -eu

REPO_URL="https://github.com/talis-fb/typrest"
INSTALL_PAGE_URL="https://typrest.talison.dev/docs/start-here/install/"
QUICK_START_URL="https://typrest.talison.dev/docs/start-here/quick-start/"

TMP_DIR=""

say() {
    printf '%s\n' "$*"
}

fail() {
    printf 'typrest install: %s\n' "$*" >&2
    exit 1
}

cleanup() {
    if [ -n "$TMP_DIR" ]; then
        rm -rf "$TMP_DIR"
    fi
}

check_platform() {
    os="$(uname -s)"
    arch="$(uname -m)"
    if [ "$os" != "Linux" ]; then
        fail "this script installs the Linux program, and this system is $os.
Use Docker or Cargo instead: $INSTALL_PAGE_URL"
    fi
    case "$arch" in
        x86_64 | amd64) ;;
        *)
            fail "there is no Typrest program for $arch yet, only for x86_64.
Use Docker or Cargo instead: $INSTALL_PAGE_URL"
            ;;
    esac
}

check_tools() {
    if command -v curl >/dev/null 2>&1; then
        DOWNLOADER=curl
    elif command -v wget >/dev/null 2>&1; then
        DOWNLOADER=wget
    else
        DOWNLOADER=""
    fi
    if command -v sha256sum >/dev/null 2>&1; then
        HASHER=sha256sum
    elif command -v shasum >/dev/null 2>&1; then
        HASHER=shasum
    else
        HASHER=""
    fi

    missing=""
    [ -n "$DOWNLOADER" ] || missing="$missing curl-or-wget"
    [ -n "$HASHER" ] || missing="$missing sha256sum-or-shasum"
    for tool in tar gzip mktemp; do
        command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
    done
    if [ -n "$missing" ]; then
        fail "these programs are needed and missing:$missing"
    fi
}

# download <url> <file>
download() {
    case "$1" in
        https://*) ;;
        *) fail "refusing to download over a connection other than HTTPS: $1" ;;
    esac
    if [ "$DOWNLOADER" = curl ]; then
        curl --proto '=https' --tlsv1.2 -fsSL -o "$2" "$1"
    else
        wget -q -O "$2" "$1"
    fi
}

# sha256_of <file>: prints the file's SHA-256 in lowercase hex.
sha256_of() {
    if [ "$HASHER" = sha256sum ]; then
        hash_line="$(sha256sum "$1")"
    else
        hash_line="$(shasum -a 256 "$1")"
    fi
    printf '%s\n' "${hash_line%% *}"
}

# Sets ARCHIVE_URL, VERSION_LABEL, and DOWNLOAD_HINT from TYPREST_VERSION.
choose_release() {
    version="${TYPREST_VERSION:-}"
    version="${version#v}"
    if [ -z "$version" ]; then
        ARCHIVE_URL="$REPO_URL/releases/latest/download/typrest-x86_64-linux.tar.gz"
        VERSION_LABEL="the latest release"
        DOWNLOAD_HINT="Check your connection, or set TYPREST_VERSION to install a specific release."
        return
    fi
    case "$version" in
        *[!0-9A-Za-z.+-]*) fail "TYPREST_VERSION is not a version number: $version" ;;
    esac
    ARCHIVE_URL="$REPO_URL/releases/download/v$version/typrest-v$version-x86_64-linux.tar.gz"
    VERSION_LABEL="version $version"
    DOWNLOAD_HINT="Check your connection, and that $version is a published release."
}

# Sets INSTALL_DIR from TYPREST_INSTALL_DIR, or the default for the current user.
choose_install_dir() {
    if [ -n "${TYPREST_INSTALL_DIR:-}" ]; then
        INSTALL_DIR="$TYPREST_INSTALL_DIR"
    elif [ "$(id -u)" = 0 ]; then
        INSTALL_DIR="/usr/local/bin"
    elif [ -n "${HOME:-}" ]; then
        INSTALL_DIR="$HOME/.local/bin"
    else
        fail "HOME is not set; set TYPREST_INSTALL_DIR to the folder to install into"
    fi
    case "$INSTALL_DIR" in
        /*) ;;
        *) fail "TYPREST_INSTALL_DIR must be an absolute path: $INSTALL_DIR" ;;
    esac
}

main() {
    check_platform
    check_tools
    choose_release
    choose_install_dir

    TMP_DIR="$(mktemp -d)"
    trap cleanup EXIT
    trap 'exit 1' HUP INT TERM

    archive="$TMP_DIR/typrest.tar.gz"
    say "Downloading Typrest ($VERSION_LABEL) from GitHub..."
    if ! download "$ARCHIVE_URL" "$archive"; then
        fail "could not download $ARCHIVE_URL
$DOWNLOAD_HINT"
    fi
    if ! download "$ARCHIVE_URL.sha256" "$archive.sha256"; then
        fail "could not download $ARCHIVE_URL.sha256"
    fi

    # Compare the hash itself, so the file name written in the .sha256 file does not matter.
    read -r expected _rest <"$archive.sha256" || true
    actual="$(sha256_of "$archive")"
    case "$expected" in
        "" | *[!0-9a-f]*) fail "the downloaded .sha256 file is not a SHA-256 checksum" ;;
    esac
    if [ "$expected" != "$actual" ]; then
        fail "checksum mismatch: expected $expected, got $actual. Nothing was installed."
    fi
    say "Checksum verified."

    mkdir "$TMP_DIR/extract"
    tar -xzf "$archive" -C "$TMP_DIR/extract" typrest
    if [ ! -f "$TMP_DIR/extract/typrest" ]; then
        fail "the downloaded archive does not contain typrest"
    fi

    if ! mkdir -p "$INSTALL_DIR"; then
        fail "could not create $INSTALL_DIR; set TYPREST_INSTALL_DIR to a folder you can write to"
    fi
    # Copy next to the target, then rename: this replaces a running typrest without an error.
    staged="$INSTALL_DIR/.typrest.install.$$"
    if ! cp "$TMP_DIR/extract/typrest" "$staged"; then
        rm -f "$staged"
        fail "could not write to $INSTALL_DIR; set TYPREST_INSTALL_DIR to a folder you can write to"
    fi
    chmod 755 "$staged"
    mv -f "$staged" "$INSTALL_DIR/typrest"

    installed_version="$("$INSTALL_DIR/typrest" --version)"
    say "Installed $installed_version to $INSTALL_DIR/typrest"

    case ":${PATH:-}:" in
        *":$INSTALL_DIR:"*)
            found="$(command -v typrest || true)"
            if [ -n "$found" ] && [ "$found" != "$INSTALL_DIR/typrest" ]; then
                say ""
                say "Note: your shell runs $found first, not the one just installed."
            fi
            ;;
        *)
            say ""
            say "$INSTALL_DIR is not on your PATH. Add this line to your shell's startup file,"
            say "such as ~/.profile or ~/.bashrc, then open a new terminal:"
            say ""
            say "    export PATH=\"$INSTALL_DIR:\$PATH\""
            ;;
    esac

    say ""
    say "Next, create a project and render your first PDF: $QUICK_START_URL"
}

main "$@"
