#!/usr/bin/env bash
# Runs inside the container as postStartCommand (see devcontainer.json).
# Fallback for runtimes that ignore the feature entrypoint: start dockerd if it
# is not already running (needs root, hence sudo). Also warn when the host
# pcscd socket is missing. Idempotent.
set -euo pipefail

# ── dockerd ───────────────────────────────────────────────────────────────────
# The docker-in-docker feature's entrypoint normally starts dockerd before the
# compose command runs. Start it here when the runtime ignored that entrypoint.
if command -v dockerd >/dev/null 2>&1; then
  if ! pgrep -x dockerd >/dev/null 2>&1; then
    # The redirection must happen inside the root shell: /var/log is not
    # writable by vscode.
    sudo sh -c 'nohup dockerd >/var/log/dockerd.log 2>&1 &'

    for _ in $(seq 1 30); do
      [ -S /var/run/docker.sock ] && break
      sleep 1
    done
  fi
else
  echo "WARN: dockerd not installed; skipping Docker-in-Docker fallback"
fi
