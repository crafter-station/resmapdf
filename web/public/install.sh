#!/bin/sh
set -eu

REPO="crafter-station/resmapdf"
INSTALL_DIR="${RESMA_INSTALL_DIR:-$HOME/.local/bin}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "resma install: missing required command: $1" >&2
    exit 1
  fi
}

need_cmd curl
need_cmd tar
need_cmd mktemp

OS="$(uname -s)"
ARCH="$(uname -m)"

case "${OS}" in
  Darwin) OS_PART="apple-darwin" ;;
  Linux) OS_PART="unknown-linux-gnu" ;;
  *)
    echo "resma install: unsupported OS: ${OS}" >&2
    exit 1
    ;;
esac

case "${ARCH}" in
  arm64|aarch64) ARCH_PART="aarch64" ;;
  x86_64|amd64) ARCH_PART="x86_64" ;;
  *)
    echo "resma install: unsupported architecture: ${ARCH}" >&2
    exit 1
    ;;
esac

TARGET="${ARCH_PART}-${OS_PART}"

if [ -n "${RESMA_VERSION:-}" ]; then
  TAG="${RESMA_VERSION}"
else
  TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"
  if [ -z "${TAG}" ]; then
    echo "resma install: could not resolve latest release tag from GitHub" >&2
    exit 1
  fi
fi

ASSET="resma-${TAG}-${TARGET}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT INT TERM

echo "Downloading resma ${TAG} (${TARGET})..."
curl -fsSL "${BASE_URL}/${ASSET}" -o "${TMP_DIR}/${ASSET}"
curl -fsSL "${BASE_URL}/checksums.txt" -o "${TMP_DIR}/checksums.txt"

EXPECTED="$(awk -v name="${ASSET}" '$2 == name { print $1 }' "${TMP_DIR}/checksums.txt" | head -n 1)"
if [ -z "${EXPECTED}" ]; then
  echo "resma install: checksum entry not found for ${ASSET}" >&2
  exit 1
fi

if command -v shasum >/dev/null 2>&1; then
  ACTUAL="$(shasum -a 256 "${TMP_DIR}/${ASSET}" | awk '{ print $1 }')"
elif command -v sha256sum >/dev/null 2>&1; then
  ACTUAL="$(sha256sum "${TMP_DIR}/${ASSET}" | awk '{ print $1 }')"
else
  echo "resma install: neither shasum nor sha256sum found to verify download" >&2
  exit 1
fi

if [ "${ACTUAL}" != "${EXPECTED}" ]; then
  echo "resma install: SHA-256 mismatch for ${ASSET}" >&2
  echo "  expected: ${EXPECTED}" >&2
  echo "  actual:   ${ACTUAL}" >&2
  exit 1
fi

tar -xzf "${TMP_DIR}/${ASSET}" -C "${TMP_DIR}"
mkdir -p "${INSTALL_DIR}"
install -m 755 "${TMP_DIR}/resma" "${INSTALL_DIR}/resma"

echo "Installed resma ${TAG} to ${INSTALL_DIR}/resma"
echo "Run 'resma setup' once to download the pinned Apache-2.0 PDFium library."

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *) echo "Add ${INSTALL_DIR} to your PATH to invoke 'resma' directly." ;;
esac
