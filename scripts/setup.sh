#!/usr/bin/env sh
# Configure the locally installed Flash memory server for detected MCP clients.
# Usage: curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/setup.sh | sh
# Flags: curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/setup.sh | sh -s -- --dry-run
set -eu

REPO="${FLASH_REPO:-elkholy90/flash}"
if [ -z "$REPO" ]; then
  echo "flash: no release source configured. Set FLASH_REPO to the owner/repo that publishes the flash-mcp-* release assets, for example FLASH_REPO=elkholy90/flash." >&2
  exit 1
fi
INIT_URL="${FLASH_INIT_URL:-https://raw.githubusercontent.com/${REPO}/main/packages/flash-init/bin/init.js}"
INSTALL_DIR="${FLASH_INSTALL_DIR:-$HOME/.local/bin}"
INIT_VERSION="${FLASH_INIT_VERSION:-0.1.0}"
CACHE_DIR="${FLASH_SETUP_CACHE_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/flash/setup}"

fail() { printf '%s\n' "flash setup: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || fail "requires $1"; }

need curl
need node

binary="${FLASH_MCP_PATH:-$INSTALL_DIR/flash-mcp}"
[ -x "$binary" ] || fail "flash-mcp is not installed at $binary; install it first with https://github.com/${REPO}#install"

mkdir -p "$CACHE_DIR"
init_path="$CACHE_DIR/flash-init.js"
staged_init="$(mktemp "$CACHE_DIR/.flash-init.XXXXXX")"
cleanup() { rm -f "$staged_init"; }
trap cleanup EXIT HUP INT TERM

printf '%s\n' "Starting the Flash setup wizard..."
curl --fail --location --silent --show-error "$INIT_URL" --output "$staged_init"
chmod 600 "$staged_init"
mv -f "$staged_init" "$init_path"

if [ "${FLASH_SETUP_YES:-}" = "1" ] && [ "$#" -eq 0 ]; then
  set -- --all --yes
fi

if [ "$#" -eq 0 ]; then
  [ -r /dev/tty ] || fail "run this from an interactive terminal, or use --dry-run, --client <name>, or --all --yes"
  FLASH_MCP_PATH="$binary" FLASH_INIT_VERSION="$INIT_VERSION" node "$init_path" --interactive </dev/tty
else
  FLASH_MCP_PATH="$binary" FLASH_INIT_VERSION="$INIT_VERSION" node "$init_path" "$@"
fi
