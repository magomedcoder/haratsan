#!/usr/bin/env bash

set -euo pipefail
cd "$(dirname "$0")"

host="$(rustc -vV | awk '/^host: / { print $2 }')"
case "$host" in
  *-linux-gnu)
    command -v pkg-config >/dev/null || {
      echo "pkg-config is required to build Haratsan on Linux" >&2
      exit 1
    }
    pkg-config --exists alsa || {
      echo "ALSA development files are required (libasound2-dev)" >&2
      exit 1
    }
    ;;
esac

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
