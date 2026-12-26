#!/usr/bin/env bash
# Disposable GitHub-hosted AVD only. Nothing here is bundled or uploaded.
set -euo pipefail
[[ "$GITHUB_ACTIONS" == true && "$QA_RUNNER" == github-hosted ]]
[[ "$FOURUTOOLS_TEST_EMULATOR" == emulator-5584 ]]
export ADB="$ANDROID_HOME/platform-tools/adb"
echo "$FOURUTOOLS_TEST_ADB_SHA256  $ADB" | sha256sum --check --status
target="$FOURUTOOLS_TEST_EMULATOR"
verify_target() {
  [[ "$("$ADB" -s "$target" emu avd name | head -n 1 | tr -d '\r')" == fourutoolsQA ]]
  [[ "$("$ADB" -s "$target" shell getprop ro.boot.qemu | tr -d '\r')" == 1 ||
     "$("$ADB" -s "$target" shell getprop ro.kernel.qemu | tr -d '\r')" == 1 ]]
}
verify_target
work="$(mktemp -d "$RUNNER_TEMP/screen.XXXXXXXX")"
repo="$PWD"
cd "$work"
# Digest from Genymobile/scrcpy at v5.0.1, doc/linux.md.
archive=scrcpy-linux-x86_64-v5.0.1
curl --fail --location --silent --show-error --retry 2 --max-time 120 \
  --proto '=https' --proto-redir '=https' \
  "https://github.com/Genymobile/scrcpy/releases/download/v5.0.1/$archive.tar.gz" -o upstream.tar.gz
echo '9f969d30cc574816077edecda65719c1c70b0aee1df1ba5fa00779ac07b8fd6e  upstream.tar.gz' | sha256sum --check
# Materialize only the expected client and server, as new regular files.
python3 - <<'PY'
import tarfile
from pathlib import PurePosixPath
with tarfile.open("upstream.tar.gz","r:gz") as archive:
    for name in ("scrcpy","scrcpy-server"):
        items=[m for m in archive if PurePosixPath(m.name).name==name and m.isfile()]
        if len(items)!=1 or not 0 < items[0].size <= 128*1024*1024:
            raise ValueError("Unexpected upstream layout")
        with open(name,"xb") as f:
            f.write(archive.extractfile(items[0]).read())
PY
chmod 700 scrcpy
export FOURUTOOLS_SCRCPY_PATH="$work/scrcpy"
export FOURUTOOLS_TEST_SCRCPY_SHA256="$(sha256sum scrcpy | cut -d' ' -f1)"
export FOURUTOOLS_TEST_SERVER_SHA256="$(sha256sum scrcpy-server | cut -d' ' -f1)"
verify_target
(cd "$repo" && cargo test --locked --manifest-path src-tauri/Cargo.toml --lib hosted_screen_adapter -- --ignored)
# Decode both streams. Stream headers alone do not prove that frames arrived.
for stream in v a; do
  frames="$(ffprobe -v error -select_streams "$stream:0" -count_frames \
    -show_entries stream=nb_read_frames -of csv=p=0 test.mkv)"
  [[ "$frames" =~ ^[1-9][0-9]*$ ]]
  echo "Decoded $frames frames for $stream"
done
# This hosted runner and its temporary directory are disposed after the job.
