#!/usr/bin/env bash
# Runs inside the container as postCreateCommand (see devcontainer.json).
set -euo pipefail


# Start host ADB so container can reach it via ANDROID_ADB_SERVER_ADDRESS
adb start-server 2>/dev/null || true

