// Opt-in Android SDK integration probe. Never accepts physical or network targets.
// Uses only a fresh random package on a disposable emulator named fourutoolsQA.
import { execFileSync } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import {
  mkdtempSync,
  copyFileSync,
  constants,
  readFileSync,
  writeFileSync,
  readdirSync,
  unlinkSync,
  rmdirSync,
} from "node:fs";
import { basename, join } from "node:path";
import { tmpdir } from "node:os";

const sdk = process.env.ANDROID_HOME;
const target = process.env.FOURUTOOLS_TEST_EMULATOR;
const buildOnly = process.argv.includes("--build-only");
const keepApks = process.argv.includes("--keep-apks");
if (keepApks && !buildOnly)
  throw Error("Use --keep-apks only with --build-only");
if (!sdk || (!buildOnly && !/^emulator-\d+$/.test(target || "")))
  throw Error("Select the disposable emulator only");
const suffix = process.platform === "win32" ? ".exe" : "";
const platform = join(sdk, "platforms", "android-36", "android.jar");
const build = join(sdk, "build-tools", "36.0.0");
const adb = join(sdk, "platform-tools", "adb" + suffix);
const aapt = join(build, "aapt2" + suffix);
for (const [file, expected] of [
  [adb, process.env.FOURUTOOLS_TEST_ADB_SHA256],
  [aapt, process.env.FOURUTOOLS_TEST_AAPT_SHA256],
]) {
  if (
    createHash("sha256").update(readFileSync(file)).digest("hex") !==
    expected?.toLowerCase()
  )
    throw Error("Check SDK digests");
}
const run = (bin, args, env = process.env) =>
  execFileSync(bin, args, {
    encoding: "utf8",
    env,
    windowsHide: true,
    timeout: 60000,
    stdio: ["ignore", "pipe", "pipe"],
  }).trim();
const device = (...args) => run(adb, ["-s", target, ...args]);
const shell = (...args) => device("shell", ...args);
function guard() {
  if (
    shell("getprop", "ro.kernel.qemu") !== "1" &&
    shell("getprop", "ro.boot.qemu") !== "1"
  )
    throw Error("Emulator required");
  if (device("emu", "avd", "name").split(/\r?\n/)[0] !== "fourutoolsQA")
    throw Error("Unexpected AVD");
}
if (!buildOnly) guard();
const name = "org.fourutools.probe.p" + randomBytes(8).toString("hex");
const dir = mkdtempSync(join(tmpdir(), "fourutools-fixture-"));
const key = join(dir, "test.p12");
const env = { ...process.env, LAB_PASSWORD: randomBytes(24).toString("hex") };
function packageFile(version, split = false) {
  const manifest = join(dir, "AndroidManifest.xml");
  const file = join(dir, "v" + version + (split ? "-split" : "") + ".apk");
  const xml =
    '<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="' +
    name +
    '" android:versionCode="' +
    version +
    '" android:versionName="' +
    version +
    '.0" ' +
    (split ? 'split="config.en"' : "") +
    '><uses-sdk android:minSdkVersion="26" android:targetSdkVersion="34"/><application android:hasCode="false" android:label="4uTools QA"/></manifest>';
  writeFileSync(manifest, xml);
  run(aapt, ["link", "-I", platform, "--manifest", manifest, "-o", file]);
  const signer = ["-jar", join(build, "lib", "apksigner.jar")];
  run(
    "java",
    [...signer, "sign", "--ks", key, "--ks-pass", "env:LAB_PASSWORD", file],
    env,
  );
  run("java", [...signer, "verify", file]);
  if (
    !run(aapt, ["dump", "badging", file]).startsWith(
      "package: name='" + name + "' versionCode='" + version + "'",
    )
  )
    throw Error("AAPT2 identity mismatch");
  return file;
}
const list = (flag) =>
  shell("pm", "list", "packages", "--user", "0", flag, name);
function install(version, ...files) {
  guard();
  const result = device(
    files.length === 1 ? "install" : "install-multiple",
    "--user",
    "0",
    version === 1 ? "-R" : "-r",
    ...files,
  );
  if (!result.split(/\r?\n/).some((line) => line.trim() === "Success"))
    throw Error("Package installer did not confirm success");
  const row = shell(
    "pm",
    "list",
    "packages",
    "--user",
    "0",
    "-3",
    "-i",
    "--show-versioncode",
    name,
  );
  if (
    !row.includes("package:" + name + " ") ||
    !row.includes("versionCode:" + version)
  )
    throw Error("Inventory mismatch");
  console.log(
    "Verified package version",
    version,
    "with",
    files.length,
    "APK(s)",
  );
}
try {
  if (!buildOnly && (list("-3") || list("-s")))
    throw Error("Unexpected existing package");
  run(
    "keytool",
    [
      "-genkeypair",
      "-alias",
      "qa",
      "-keystore",
      key,
      "-storepass:env",
      "LAB_PASSWORD",
      "-keyalg",
      "RSA",
      "-keysize",
      "2048",
      "-validity",
      "2",
      "-dname",
      "CN=4uTools Test",
    ],
    env,
  );
  const base = packageFile(1),
    update = packageFile(2),
    splitBase = packageFile(3),
    split = packageFile(3, true);
  console.log("Generated and signature-checked all APK fixtures");
  if (keepApks) {
    // For manual desktop prompts only. Do not retain the keystore or password.
    const dest = mkdtempSync(join(tmpdir(), "fourutools-manual-"));
    for (const file of [base, update, splitBase, split]) {
      copyFileSync(file, join(dest, basename(file)), constants.COPYFILE_EXCL);
    }
    console.log(
      "Four QA APKs in the OS temporary directory under",
      basename(dest),
    );
  }
  if (!buildOnly)
    try {
      guard();
      let rejected = false;
      try {
        device("install", "--user", "0", "-R", split);
      } catch (error) {
        // Connection errors, timeouts and installer denial are not evidence of split validation.
        rejected =
          error.status > 0 &&
          /INSTALL_(?:FAILED_INVALID_APK|FAILED_MISSING_SPLIT|PARSE_FAILED_BAD_MANIFEST)|[Mm]issing base APK/.test(
            String(error.stdout) + String(error.stderr),
          );
      }
      if (!rejected || list("-3"))
        throw Error("Split without base was not conclusively rejected");
      console.log("Verified incomplete split rejection");
      install(1, base);
      install(2, update);
      for (const [cmd, flag] of [
        ["disable-user", "-d"],
        ["enable", "-e"],
      ]) {
        guard();
        if (
          !shell("pm", cmd, "--user", "0", name).includes("new state:") ||
          list(flag) !== "package:" + name
        )
          throw Error("State mismatch");
        console.log("Verified", cmd);
      }
      install(3, splitBase, split);
      if (shell("pm", "path", name).split(/\r?\n/).length !== 2)
        throw Error("Missing installed split");
    } finally {
      guard();
      if (list("-3") === "package:" + name) {
        if (
          shell("pm", "uninstall", "--user", "0", name) !== "Success" ||
          list("-3")
        )
          throw Error("Fixture uninstall failed");
        console.log("Verified user uninstall");
      }
    }
} finally {
  // Only files created under the freshly allocated private fixture directory.
  for (const f of readdirSync(dir)) {
    if (
      /^(test\.p12|AndroidManifest\.xml|v\d+(-split)?\.apk(\.idsig)?)$/.test(f)
    )
      unlinkSync(join(dir, f));
  }
  rmdirSync(dir);
}
