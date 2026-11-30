#!/bin/sh
set -eu

INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${VERSION:-}"

die() { echo "error: $*" >&2; exit 1; }

if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL "$1"; }
    fetch_to() { curl -fL --retry 3 --retry-delay 1 -o "$2" "$1"; }
    latest_tag() {
        curl -fsSLI "https://github.com/magomedcoder/tester/releases/latest" \
            | tr -d '\r' \
            | awk 'tolower($1)=="location:" { print $2; exit }' \
            | sed 's|.*/||'
    }
elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -qO- "$1"; }
    fetch_to() { wget -qO "$2" "$1"; }
    latest_tag() {
        wget -qS --spider "https://github.com/magomedcoder/tester/releases/latest" 2>&1 \
            | awk 'tolower($1)=="location:" { print $2; exit }' \
            | tr -d '\r' \
            | sed 's|.*/||'
    }
else
    die "curl or wget is required"
fi
command -v tar >/dev/null 2>&1 || die "tar is required"

case "$(uname -s)" in
    Linux)  OS=linux ;;
    Darwin) OS=darwin ;;
    *)      die "unsupported OS: $(uname -s)" ;;
esac

case "$(uname -m)" in
    x86_64)        ARCH=x86_64 ;;
    aarch64|arm64) ARCH=aarch64 ;;
    *)             die "unsupported architecture: $(uname -m)" ;;
esac

if [ "$OS" = linux ]; then
    if [ -e /lib/ld-musl-x86_64.so.1 ] || [ -e /lib/ld-musl-aarch64.so.1 ] \
        || { command -v ldd >/dev/null 2>&1 && ldd --version 2>&1 | grep -qi musl; }; then
        TARGET="${ARCH}-unknown-linux-musl"
        FALLBACK="${ARCH}-unknown-linux-gnu"
    else
        TARGET="${ARCH}-unknown-linux-gnu"
        FALLBACK=""
    fi
else
    TARGET="${ARCH}-apple-darwin"
    FALLBACK=""
fi

if [ -z "$VERSION" ]; then
    VERSION="$(latest_tag)"
fi
[ -n "$VERSION" ] || die "could not resolve latest release (set VERSION=vX.Y.Z)"
case "$VERSION" in
    v*) ;;
    *) VERSION="v${VERSION}" ;;
esac

echo "Platform: ${TARGET}"
echo "Version:  ${VERSION}"

download() {
    asset="tester-${VERSION}-$1.tar.gz"
    url="https://github.com/magomedcoder/tester/releases/download/${VERSION}/${asset}"
    echo "Downloading ${asset}..."
    fetch_to "$url" "${TMP}/${asset}"
}

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

if ! download "$TARGET"; then
    if [ -n "$FALLBACK" ]; then
        echo "warning: ${TARGET} asset missing, trying ${FALLBACK}"
        TARGET="$FALLBACK"
        download "$TARGET" || die "download failed"
    else
        die "download failed"
    fi
fi

tar -xzf "${TMP}/tester-${VERSION}-${TARGET}.tar.gz" -C "$TMP" \
    || die "could not extract archive"
BIN="${TMP}/tester"
[ -f "$BIN" ] || die "tester binary not found in archive"

mkdir -p "$INSTALL_DIR"
[ -w "$INSTALL_DIR" ] || die "${INSTALL_DIR} is not writable (set INSTALL_DIR)"
cp "$BIN" "${INSTALL_DIR}/tester"
chmod +x "${INSTALL_DIR}/tester"
echo "Installed: ${INSTALL_DIR}/tester"

case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *) echo "warning: ${INSTALL_DIR} is not in PATH — add: export PATH=\"${INSTALL_DIR}:\$PATH\"" ;;
esac

echo
echo "Run 'tester --help' to get started."
echo "Run 'tester completions bash|zsh|fish' for shell completions."
