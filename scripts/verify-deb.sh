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
license="$(find "$work/root" -type f -name LICENSE.txt -print -quit)"
test -n "$license"
cmp LICENSE "$license"
app="$work/root/usr/bin/fourutools"
test -x "$app"
export XDG_DATA_HOME="$work/data"
export XDG_CONFIG_HOME="$work/config"
export XDG_CACHE_HOME="$work/cache"
export GDK_BACKEND=x11
export XDG_CURRENT_DESKTOP=GNOME
export LIBGL_ALWAYS_SOFTWARE=1
dbus-update-activation-environment DISPLAY XAUTHORITY XDG_CURRENT_DESKTOP GDK_BACKEND
"$app" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
db="$XDG_DATA_HOME/com.fourutools.desktop/metadata.sqlite3"
# The native window can appear before Tauri's setup hook commits the schema.
visible() {
  xdotool search --all --onlyvisible --pid "$pid" --name '^4uTools$' >/dev/null
}
for i in {1..60}; do
  kill -0 "$pid" || { echo "Desktop process exited before setup"; exit 1; }
  if [[ -s "$db" ]] && visible; then
    break
  fi
  sleep 1
done
if [[ ! -s "$db" ]]; then
  echo "Missing or empty database in isolated data directory"
  exit 1
fi
visible || { echo "Expected a visible 4uTools window owned by the launched process"; exit 1; }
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
