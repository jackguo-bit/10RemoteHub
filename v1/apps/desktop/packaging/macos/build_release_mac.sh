#!/bin/zsh -l
# Compile the 10RemoteHub macOS release for Apple silicon and Intel (no signing or packaging;
# build_setup_pkg.sh packages each architecture afterwards).
#
# Usage: v1/apps/desktop/packaging/macos/build_release_mac.sh [targets...]
#   default targets: aarch64-apple-darwin x86_64-apple-darwin
#
# Local paths are remapped out of the binaries (home directory -> /home, repository -> /src) so a
# published build carries no user name or folder layout of the build machine.
set -euo pipefail
V1_DIR="$(cd "$(dirname "$0")/../../../.." && pwd)"
TARGETS=("$@")
(( ${#TARGETS} )) || TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
TAURI_TARGET_DIR="${CARGO_TARGET_DIR:-${V1_DIR}/apps/desktop/src-tauri/target}"
WORKSPACE_TARGET_DIR="${CARGO_TARGET_DIR:-${V1_DIR}/target}"

unset RUSTFLAGS
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${HOME}=/home"$'\x1f'"--remap-path-prefix=${V1_DIR}=/src"$'\x1f'"--remap-path-prefix=${WORKSPACE_TARGET_DIR}=/target"

cd "${V1_DIR}"
for T in "${TARGETS[@]}"; do
  echo "==> ${T}"
  # Two commands: a --bin filter would also apply to remotehub-cli and skip its binary.
  cargo build --release --target "${T}" -p remotehub-hal-macos --bin remotehub-mac-helper
  cargo build --release --target "${T}" -p remotehub-cli
  (cd apps/desktop && pnpm tauri build --target "${T}" --bundles app)
  for b in "${TAURI_TARGET_DIR}/${T}/release/10RemoteHub" "${WORKSPACE_TARGET_DIR}/${T}/release/remotehub-mac-helper" \
           "${WORKSPACE_TARGET_DIR}/${T}/release/10remotehub-cli"; do
    if strings -a "${b}" | grep -qE "${HOME}|${V1_DIR}|${WORKSPACE_TARGET_DIR}"; then
      echo "ERROR: ${b} still contains a local path" >&2
      exit 1
    fi
  done
  ls -d "${TAURI_TARGET_DIR}/${T}/release/bundle/macos/10RemoteHub.app"
done
echo BUILD_DONE
