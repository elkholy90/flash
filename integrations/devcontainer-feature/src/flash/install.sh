#!/bin/sh
set -eu

VERSION="${VERSION:-0.1.0}"
ARCH="$(uname -m)"

case "${ARCH}" in
  x86_64|amd64)
    TARGET="x86_64-unknown-linux-gnu"
    ;;
  aarch64|arm64)
    TARGET="aarch64-unknown-linux-gnu"
    ;;
  *)
    echo "Unsupported architecture: ${ARCH}" >&2
    exit 1
    ;;
esac

ASSET="flash-mcp-${TARGET}.tar.gz"

REPO="${FLASH_REPO:-elkholy90/flash}"
if [ "${VERSION}" = "latest" ]; then
  BASE_URL="https://github.com/${REPO}/releases/latest/download"
else
  TAG="v${VERSION#v}"
  BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

curl -fsSL -o "${TMP_DIR}/${ASSET}" "${BASE_URL}/${ASSET}"
curl -fsSL -o "${TMP_DIR}/${ASSET}.sha256" "${BASE_URL}/${ASSET}.sha256"

(
  cd "${TMP_DIR}"
  EXPECTED="$(awk '{print $1}' "${ASSET}.sha256")"
  ACTUAL="$(sha256sum "${ASSET}" | awk '{print $1}')"
  if [ "${EXPECTED}" != "${ACTUAL}" ]; then
    echo "SHA-256 verification failed for ${ASSET}" >&2
    exit 1
  fi
  tar -xzf "${ASSET}"
)

for bin in flash flash-mcp flash-hook; do
  if [ -f "${TMP_DIR}/${bin}" ]; then
    install -m 0755 "${TMP_DIR}/${bin}" "/usr/local/bin/${bin}"
  fi
done

echo "Installed Flash (${VERSION}) for ${TARGET}"
