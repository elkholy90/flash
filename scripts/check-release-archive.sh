#!/bin/sh
# Fail the release when an archive does not ship flash-upgrade.
set -eu
archive=${1:?archive path}
case "$archive" in
  *.zip)
    if ! unzip -Z1 "$archive" | grep -qx 'flash-upgrade.exe'; then
      echo "missing flash-upgrade.exe in $archive" >&2
      exit 1
    fi
    ;;
  *.tar.gz)
    if ! tar -tzf "$archive" | grep -qx 'flash-upgrade'; then
      echo "missing flash-upgrade in $archive" >&2
      exit 1
    fi
    ;;
  *)
    echo "unknown archive type: $archive" >&2
    exit 1
    ;;
esac
