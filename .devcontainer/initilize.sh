#!/usr/bin/env bash
# Runs on the HOST before the devcontainer starts (initializeCommand).
# Guarantees that every bind-mount source exists so Docker never rejects the
# container configuration due to a missing path.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Compose mounts a named volume over <repo>/target. If the host path is
# missing, Docker creates the mountpoint as root; pre-create it as the host
# user instead so host tooling can write to target/.
mkdir -p "${repo_root}/target"

# Ensure bind-mount sources exist on host
mkdir -p "${HOME}/.ssh"
chmod 700 "${HOME}/.ssh"
touch "${HOME}/.gitconfig"

# Start host ADB so container can reach it via ANDROID_ADB_SERVER_ADDRESS
adb start-server 2>/dev/null || true
