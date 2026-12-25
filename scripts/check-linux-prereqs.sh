#!/usr/bin/env bash
set -uo pipefail

missing_commands=()
for command_name in rustc cargo node npm pkg-config; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    missing_commands+=("$command_name")
  fi
done

missing_modules=()
if command -v pkg-config >/dev/null 2>&1; then
  for module in webkit2gtk-4.1 gtk+-3.0; do
    if ! pkg-config --exists "$module"; then
      missing_modules+=("$module")
    fi
  done
fi

if ((${#missing_commands[@]} == 0 && ${#missing_modules[@]} == 0)); then
  printf 'Linux development prerequisites detected. This does not verify a package build.\n'
  exit 0
fi

printf 'Missing required development commands: %s\n' "${missing_commands[*]:-none}"
printf 'Missing pkg-config modules: %s\n' "${missing_modules[*]:-none}"
printf 'For Debian/Ubuntu, install the current Tauri prerequisites, including: build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev.\n'
printf 'Other distributions use different package names; see https://v2.tauri.app/start/prerequisites/.\n'
exit 1
