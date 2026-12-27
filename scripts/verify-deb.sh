#!/usr/bin/env bash
# Inspect and launch the extracted Linux package on disposable hosted runners only.
set -eEuo pipefail
trap 'echo "Debian verification failed on line $LINENO" >&2' ERR
[[ "$GITHUB_ACTIONS" == true && "$QA_RUNNER" == github-hosted && "$RUNNER_OS" == Linux ]]
shopt -s nullglob
packages=(src-tauri/target/release/bundle/deb/*.deb)
[[ "${#packages[@]}" == 1 ]]
deb="${packages[0]}"
sha256sum "$deb"
stat -c '%s bytes %n' "$deb"
[[ "$(dpkg-deb -f "$deb" Architecture)" == amd64 ]]
[[ "$(dpkg-deb -f "$deb" Version)" == "$(node -p "require('./package.json').version")" ]]
package="$(dpkg-deb -f "$deb" Package)"
echo "Checking package $package"
case "$package" in
  4utools|4u-tools|fourutools) ;;
  *) echo "Unexpected Debian package name" >&2; exit 1 ;;
esac
work="$(mktemp -d "$RUNNER_TEMP/desktop.XXXXXXXX")"
dpkg-deb -x "$deb" "$work/root"
license="$(find "$work/root" -type f -name LICENSE.txt -print -quit)"
test -n "$license"
cmp LICENSE "$license"
notices="$(find "$work/root" -type f -name THIRD-PARTY-NOTICES.txt -print -quit)"
cmp src-tauri/target/release/review/RUNTIME-NOTICES.txt "$notices"
app="$work/root/usr/bin/fourutools"
test -x "$app"
deps="$(dpkg-deb -f "$deb" Depends)"
[[ "$deps" == *libwebkit2gtk-4.1* && "$deps" == *libgtk-3* ]]
[[ -z "$(find "$work/root" -type l -print -quit)" ]]
while IFS= read -r -d '' item; do
  case "${item#"$work/root"}" in
    /usr/bin/fourutools|/usr/share/applications/*.desktop|/usr/share/icons/*.png|/usr/lib/*/LICENSE.txt|/usr/lib/*/THIRD-PARTY-NOTICES.txt) ;;
    *) echo "Unexpected package content under ${item#"$work/root"}"; exit 1 ;;
  esac
done < <(find "$work/root" -type f -print0)
ldd "$app" > "$work/links"
if grep -q 'not found' "$work/links"; then exit 1; fi
# Restrict machine-wide installation to a disposable push runner on the suite branch.
if [[ "$GITHUB_EVENT_NAME" == push && "$GITHUB_REF" == refs/heads/codex/r1-device-suite ]]; then
  ! dpkg-query -W "$package" >/dev/null 2>&1 || exit 1
  sudo apt-get -y --no-remove install "./$deb"
  cmp "$app" /usr/bin/fourutools
  [[ ! -e /usr/lib/4uTools/gstreamer-1.0/libgsttauriasset.so ]]
  sudo dpkg --remove "$package"
  [[ ! -e /usr/bin/fourutools ]]
  echo 'Clean Debian installation and removal verified.'
  # Same-payload fixture, not evidence of an earlier app's migration.
  dpkg-deb -R "$deb" "$work/prior"
  sed -i 's/^Version:.*/Version: 0.8.9/' "$work/prior/DEBIAN/control"
  dpkg-deb --root-owner-group -b "$work/prior" "$work/prior.deb"
  sudo apt-get -y --no-remove install "$work/prior.deb"
  [[ "$(dpkg-query -W -f='${Version}' "$package")" == 0.8.9 ]]
  sudo apt-get -y --no-remove install "./$deb"
  sudo dpkg --refuse-downgrade -i "$work/prior.deb"
  [[ "$(dpkg-query -W -f='${Version}' "$package")" == "$(dpkg-deb -f "$deb" Version)" ]]
  echo 'Same-payload Debian upgrade and explicit dpkg downgrade refusal verified.'
  [[ "$(dpkg-query -W -f='${Status}' "$package")" == 'install ok installed' ]]
  cmp "$app" /usr/bin/fourutools
  cmp LICENSE "${license#"$work/root"}"
  cmp src-tauri/target/release/review/RUNTIME-NOTICES.txt "${notices#"$work/root"}"
  app=/usr/bin/fourutools
fi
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
    if db.execute("PRAGMA user_version").fetchone() != (3,):
        raise SystemExit("Incorrect database version")
    if db.execute("PRAGMA integrity_check").fetchone() != ("ok",):
        raise SystemExit("Database integrity failed")
PY
kill -0 "$pid"
kill "$pid"
wait "$pid" || [[ "$?" == 143 ]]
trap - EXIT
echo 'Debian payload extracted. Visible desktop window and SQLite schema verified.'
if [[ "$app" == /usr/bin/fourutools ]]; then
  digest="$(sha256sum "$db")"
  sudo dpkg --remove "$package"
  [[ ! -e "$app" && "$(sha256sum "$db")" == "$digest" ]]
  echo 'Debian package installed, launched and removed. Metadata retained.'
fi
