#!/bin/sh

set -eu

die() {
    echo "error: $*" >&2
    exit 1
}

command -v tar >/dev/null 2>&1 || die "'tar' is required"

tag_from_latest_url() {
    case "$1" in
        */releases/tag/*)
            tag=${1##*/releases/tag/}
            tag=${tag%%[/?#]*}
            [ -n "$tag" ] || return 1
            printf '%s\n' "$tag"
            ;;
        *)
            return 1
            ;;
    esac
}

if command -v curl >/dev/null 2>&1; then
    http_download() {
        curl -fsSL --retry 3 --retry-delay 1 -o "$2" "$1"
    }
    latest_tag() {
        url="$(curl -fsSL -o /dev/null -w '%{url_effective}' \
            "https://github.com/magomedcoder/haratsan/releases/latest")" || return 1
        tag_from_latest_url "$url"
    }
elif command -v wget >/dev/null 2>&1; then
    http_download() {
        wget -qO "$2" "$1"
    }
    latest_tag() {
        loc="$(wget -qS --spider --max-redirect=0 \
            "https://github.com/magomedcoder/haratsan/releases/latest" 2>&1 \
            | awk 'tolower($1)=="location:" { print $2; exit }' \
            | tr -d '\r')" || true
        tag_from_latest_url "$loc"
    }
else
    die "curl or wget is required"
fi

case "$(uname -s)" in
    Linux)
        case "$(uname -m)" in
            x86_64)        arch=x86_64 ;;
            aarch64|arm64) arch=aarch64 ;;
            *)             die "unsupported Linux architecture: $(uname -m)" ;;
        esac
        target="${arch}-unknown-linux-musl"
        fallback="${arch}-unknown-linux-gnu"
        ;;
    Darwin)
        case "$(uname -m)" in
            x86_64)        arch=x86_64 ;;
            arm64|aarch64) arch=aarch64 ;;
            *)             die "unsupported macOS architecture: $(uname -m)" ;;
        esac
        target="${arch}-apple-darwin"
        fallback=
        ;;
    *)
        die "unsupported OS: $(uname -s) (Linux and macOS only)"
        ;;
esac

version="$(latest_tag)" || die "could not resolve latest release"
case "$version" in
    v*) ;;
    *) version="v${version}" ;;
esac

echo "Platform: ${target}"
echo "Version:  ${version}"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

download() {
    asset="haratsan-${version}-$1.tar.gz"
    echo "Downloading ${asset}..."
    http_download \
        "https://github.com/magomedcoder/haratsan/releases/download/${version}/${asset}" \
        "${tmp}/${asset}"
}

if ! download "$target"; then
    if [ -n "$fallback" ]; then
        echo "warning: ${target} asset missing, trying ${fallback}"
        target="$fallback"
        download "$target" || die "download failed"
    else
        die "download failed"
    fi
fi

tar -xzf "${tmp}/haratsan-${version}-${target}.tar.gz" -C "$tmp" \
    || die "could not extract archive"
[ -f "${tmp}/haratsan" ] || die "haratsan binary not found in archive"

mkdir -p "$HOME/.local/bin"
[ -w "$HOME/.local/bin" ] || die "$HOME/.local/bin is not writable"
cp "${tmp}/haratsan" "$HOME/.local/bin/haratsan"
chmod +x "$HOME/.local/bin/haratsan"
echo "Installed: $HOME/.local/bin/haratsan"

case ":${PATH}:" in
    *":$HOME/.local/bin:"*) ;;
    *)
        echo "warning: $HOME/.local/bin is not in PATH - add:"
        echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
        ;;
esac

echo
echo "Run 'haratsan --help' to get started."
echo "Run 'haratsan completions bash|zsh|fish' for shell completions."
