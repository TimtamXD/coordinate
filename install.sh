#!/bin/sh
# why: one command install, from a prebuilt release when there is one, otherwise from source
set -eu

REPOSITORY="timmytamz/coordinate"
INSTALL_FOLDER="${COORDINATE_INSTALL_FOLDER:-$HOME/.local/bin}"
SOURCE_FOLDER="${COORDINATE_SOURCE_FOLDER:-$HOME/.coordinate/source}"

say() { printf '%s\n' "$*"; }
has() { command -v "$1" >/dev/null 2>&1; }

release_asset_name() {
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) echo "coordinate-linux-x64" ;;
    Linux-aarch64 | Linux-arm64) echo "coordinate-linux-arm64" ;;
    Darwin-arm64) echo "coordinate-macos-arm64" ;;
    Darwin-x86_64) echo "coordinate-macos-x64" ;;
    *) echo "" ;;
  esac
}

install_from_release() {
  asset="$(release_asset_name)"
  [ -n "$asset" ] || return 1
  url="https://github.com/$REPOSITORY/releases/latest/download/$asset"
  say "Downloading Coordinate…"
  curl -fsSL "$url" -o "$INSTALL_FOLDER/coordinate" 2>/dev/null || return 1
  chmod +x "$INSTALL_FOLDER/coordinate"
}

install_from_source() {
  say "No ready-made download for this computer, so building Coordinate from source (a few minutes, once)."
  has git || { say "Please install git first, then run this again."; exit 1; }
  has npm || { say "Please install Node.js (https://nodejs.org) first, then run this again."; exit 1; }
  if ! has cargo; then
    say "Installing Rust…"
    curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null
    . "$HOME/.cargo/env"
  fi
  if [ -d "$SOURCE_FOLDER/.git" ]; then
    git -C "$SOURCE_FOLDER" pull --ff-only --quiet
  else
    git clone --quiet --depth 1 "https://github.com/$REPOSITORY.git" "$SOURCE_FOLDER"
  fi
  (cd "$SOURCE_FOLDER/web" && npm ci --silent && npm run build --silent)
  (cd "$SOURCE_FOLDER/server" && cargo build --release --quiet)
  cp "$SOURCE_FOLDER/server/target/release/coordinate" "$INSTALL_FOLDER/coordinate"
}

mkdir -p "$INSTALL_FOLDER"
install_from_release || install_from_source

say ""
say "Coordinate is installed. Start it any time with:"
say "  coordinate"
case ":$PATH:" in
  *":$INSTALL_FOLDER:"*) ;;
  *) say "(First add $INSTALL_FOLDER to your PATH, or run $INSTALL_FOLDER/coordinate)" ;;
esac
