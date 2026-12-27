#!/usr/bin/env bash
# Tauri CLI 2.13.1 unconditionally includes a prebuilt asset:// playback
# plug-in. Screen Studio uses external scrcpy and never consumes this ABI.
set -eEuo pipefail
trap 'echo "Debian payload preparation failed on line $LINENO" >&2' ERR
release="$1"
version="$(node -p "require('./package.json').version")"
deb="$release/bundle/deb/4uTools_${version}_amd64.deb"
[[ -f "$deb" && ! -L "$deb" ]]
[[ "$(dpkg-deb -f "$deb" Version)" == "$version" ]]
mkdir -p "$release/review"
work="$(mktemp -d "$release/review/debian.XXXXXXXX")"
dpkg-deb -R "$deb" "$work/root"
root="$work/root"
[[ -z "$(find "$root" ! -type d ! -type f -print -quit)" ]]
plugin=usr/lib/4uTools/gstreamer-1.0/libgsttauriasset.so
# Report only the paths of generated package members, never host paths.
(cd "$root" && find usr -type f -print | sort)
[[ -s "$root/$plugin" ]]
# Reject extra data, maintainer scripts and links before any hosted install.
check_tree() {
  local tree="$1"
  [[ -z "$(find "$tree" ! -type d ! -type f -print -quit)" ]] || return 1
  [[ -z "$(find "$tree" -type f \( -links +1 -o -perm /6000 \) -print -quit)" ]] || return 1
  local expected=(
    DEBIAN/control DEBIAN/md5sums usr/bin/fourutools
    usr/lib/4uTools/LICENSE.txt usr/lib/4uTools/THIRD-PARTY-NOTICES.txt
    usr/share/applications/4uTools.desktop usr/share/icons/hicolor/64x64/apps/fourutools.png
  )
  diff -q <(printf '%s\0' "${expected[@]}" | LC_ALL=C sort -z) \
    <(find "$tree" -type f -printf '%P\0' | LC_ALL=C sort -z)
}
echo "Excluded Tauri playback plug-in SHA256 $(sha256sum "$root/$plugin" | cut -d' ' -f1)"
(cd "$root" && md5sum --strict --quiet -c DEBIAN/md5sums)
mv "$root/$plugin" "$work/excluded-plugin"
rmdir "$root/usr/lib/4uTools/gstreamer-1.0"
(cd "$root" && find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums)
size="$(du -sk --apparent-size "$root/usr" | cut -f1)"
sed -i "s/^Installed-Size:.*/Installed-Size: $size/" "$root/DEBIAN/control"
dpkg-deb --root-owner-group -b "$root" "$work/review.deb"
dpkg-deb -R "$work/review.deb" "$work/verify"
check_tree "$work/verify"
# Exercise the refusal paths only on an isolated empty copy of the layout.
probe="$work/probe"
cp -a "$work/verify" "$probe"
touch "$probe/DEBIAN/postinst"
if check_tree "$probe" >/dev/null; then exit 1; fi
mv "$probe/DEBIAN/postinst" "$probe/usr/share/applications/extra.desktop"
if check_tree "$probe" >/dev/null; then exit 1; fi
echo 'Exact Debian file list and negative controls passed.'
(cd "$work/verify" && md5sum --strict --quiet -c DEBIAN/md5sums)
[[ ! -e "$work/verify/$plugin" ]]
cmp "$root/usr/bin/fourutools" "$work/verify/usr/bin/fourutools"
# Preserve the original generated package privately. Only the rebuilt one is reviewed.
mv "$deb" "$work/unapproved-original"
mv "$work/review.deb" "$deb"
