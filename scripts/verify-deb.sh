#!/usr/bin/env bash
# Inspect and launch the extracted Linux package without a system installation.
set -euo pipefail
[[ "$GITHUB_ACTIONS" == true && "$QA_RUNNER" == github-hosted && "$RUNNER_OS" == Linux ]]
shopt -s nullglob
packages=(src-tauri/target/release/bundle/deb/*.deb)
[[ "${#packages[@]}" == 1 ]]
deb="${packages[0]}"
[[ "$(dpkg-deb -f "$deb" Architecture)" == amd64 ]]
work="$(mktemp -d "$RUNNER_TEMP/desktop.XXXXXXXX")"
dpkg-deb -x "$deb" "$work/root"
app="$work/root/usr/bin/fourutools"
test -x "$app"
export XDG_DATA_HOME="$work/data"
export XDG_CONFIG_HOME="$work/config"
export XDG_CACHE_HOME="$work/cache"
export GDK_BACKEND=x11
export LIBGL_ALWAYS_SOFTWARE=1
"$app" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
timeout 60s xdotool search --sync --all --onlyvisible --pid "$pid" --name '^4uTools$' >/dev/null
db="$XDG_DATA_HOME/com.fourutools.desktop/metadata.sqlite3"
test -s "$db"
python3 - "$db" <<'PY'
import sqlite3, sys
with sqlite3.connect("file:"+sys.argv[1]+"?mode=ro", uri=True) as db:
    if db.execute("PRAGMA user_version").fetchone() != (2,):
        raise SystemExit("Incorrect database version")
    if db.execute("PRAGMA integrity_check").fetchone() != ("ok",):
        raise SystemExit("Database integrity failed")
PY
kill -0 "$pid"
echo 'Debian payload extracted. Visible desktop window and SQLite schema verified.'
