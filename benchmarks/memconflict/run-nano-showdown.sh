#!/bin/sh
set -eu

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/../.." && pwd)"

if [ -n "${PYTHON_BIN:-}" ]; then
    VENV="$PYTHON_BIN"
elif [ -x "/opt/homebrew/bin/python3.14" ]; then
    VENV="/opt/homebrew/bin/python3.14"
else
    VENV="python3"
fi

exec "$VENV" "$SCRIPT_DIR/run_nano_showdown.py" "$@"
