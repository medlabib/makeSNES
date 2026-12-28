#!/usr/bin/env bash
set -euo pipefail

# Check and install each required dependency independently (Ubuntu/Debian)
MISSING_PKGS=()
if ! command -v ca65 >/dev/null 2>&1 || ! command -v ld65 >/dev/null 2>&1; then
  MISSING_PKGS+=(cc65)
fi
if ! command -v xvfb-run >/dev/null 2>&1; then
  MISSING_PKGS+=(xvfb)
fi
if ! ldconfig -p 2>/dev/null | grep -q 'libSDL2-2\.0\.so\.0'; then
  MISSING_PKGS+=(libsdl2-2.0-0)
fi
for tool_pkg in curl:curl unzip:unzip jq:jq; do
  tool="${tool_pkg%%:*}"
  pkg="${tool_pkg##*:}"
  if ! command -v "${tool}" >/dev/null 2>&1; then
    MISSING_PKGS+=("${pkg}")
  fi
done

if [[ ${#MISSING_PKGS[@]} -gt 0 ]]; then
  sudo apt-get update -qq
  sudo apt-get install -y "${MISSING_PKGS[@]}"
fi

# Download Mesen 2.1.1 (Linux x64) into ~/tools/mesen with SHA-256 verification
MESEN_DIR="${HOME}/tools/mesen"
MESEN_SHA256="7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9"
if [[ ! -x "${MESEN_DIR}/Mesen" ]]; then
  mkdir -p "${MESEN_DIR}"
  TMP_ZIP="$(mktemp --suffix=.zip)"
  trap 'rm -f "${TMP_ZIP:-}"' EXIT
  curl -fsSL -o "${TMP_ZIP}" \
    "https://github.com/SourMesen/Mesen2/releases/download/2.1.1/Mesen_2.1.1_Linux_x64.zip"
  echo "${MESEN_SHA256}  ${TMP_ZIP}" | sha256sum -c -
  unzip -o -q "${TMP_ZIP}" -d "${MESEN_DIR}"
  chmod +x "${MESEN_DIR}/Mesen"
fi

echo "ca65:  $(ca65 --version 2>&1 | head -1)"
echo "ld65:  $(ld65 --version 2>&1 | head -1)"
echo "sdl2:  $(ldconfig -p 2>/dev/null | grep -m1 'libSDL2-2\.0\.so\.0' | awk '{print $NF}')"
echo "mesen: ${MESEN_DIR}/Mesen"
