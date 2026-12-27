// Check the local Windows evidence against the documented build. This command
// never signs, installs or publishes anything. Run at the repository root.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const read = (file) => readFileSync(file, "utf8");
const manifest = (file) => JSON.parse(read(file));
const npm = manifest("package.json");
const npmLock = manifest("package-lock.json");
const tauri = manifest("src-tauri/tauri.conf.json");
const cargo = JSON.parse(
  execFileSync(
    "cargo",
    [
      "metadata",
      "--locked",
      "--format-version",
      "1",
      "--no-deps",
      "--manifest-path",
      "src-tauri/Cargo.toml",
    ],
    { encoding: "utf8" },
  ),
).packages.find((p) => p.name === "fourutools");

assert.equal(tauri.bundle.windows.allowDowngrades, false);
assert.equal(tauri.bundle.windows.webviewInstallMode.type, "skip");
assert.equal(tauri.bundle.windows.nsis.compression, "zlib");
const version = npm.version;
for (const id of [
  npm.license,
  npmLock.packages[""].license,
  tauri.bundle.license,
  cargo?.license,
]) {
  assert.equal(id, "MIT", "Inconsistent first-party license");
}
assert.ok(read("LICENSE").includes(tauri.bundle.copyright));
assert.equal(tauri.bundle.resources["../LICENSE"], "LICENSE.txt");
assert.match(version, /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/);
for (const v of [
  npmLock.version,
  npmLock.packages[""].version,
  tauri.version,
  cargo?.version,
]) {
  assert.equal(v, version, "Inconsistent release version");
}
const release = read("docs/release.md");
assert.ok(release.startsWith("# " + version + " "));
const revision = release.match(/code revision ([0-9a-f]{40}) /)?.[1];
assert.ok(revision, "Missing build revision");
// Reject stale release notes when tracked application inputs have changed.
execFileSync("git", [
  "diff",
  "--quiet",
  revision,
  "--",
  "src",
  "LICENSE",
  "src-tauri",
  "package.json",
  "package-lock.json",
  "index.html",
  "tsconfig.json",
  "vite.config.ts",
  "scripts/check-locales.mjs",
  "scripts/inventory.mjs",
  "scripts/package-review.mjs",
  "scripts/prepare-deb.sh",
  "scripts/review-manifest.mjs",
  "scripts/native-gate.mjs",
  "scripts/collect-notices.mjs",
  "scripts/clearance.mjs",
  "docs/dependencies.json",
  "docs/runtime-candidates.json",
  "docs/licenses",
]);
const resources = manifest("src-tauri/tauri.review.conf.json").bundle.resources;
const notice = "target/release/review/RUNTIME-NOTICES.txt";
assert.equal(resources[notice], "THIRD-PARTY-NOTICES.txt");
const reference = readFileSync(join("src-tauri", notice));
assert.ok(
  release.includes(createHash("sha256").update(reference).digest("hex")),
  "Runtime notice digest mismatch",
);
const root = "src-tauri/target/x86_64-pc-windows-msvc/release";
const manifestPath = join(root, "review", "manifest-" + version + ".json");
const evidence = manifest(manifestPath);
assert.equal(evidence.revision, revision);
assert.equal(evidence.version, version);
assert.equal(evidence.dirty, false);
assert.equal(evidence.distribution, "blocked");
function measured(path) {
  const bytes = readFileSync(path);
  return {
    bytes: bytes.length,
    sha256: createHash("sha256").update(bytes).digest("hex"),
  };
}
assert.ok(release.includes(measured(manifestPath).sha256), "Stale manifest");
assert.deepEqual(evidence.binary, measured(join(root, "fourutools.exe")));
for (const path of [
  "package-lock.json",
  "src-tauri/Cargo.lock",
  "src-tauri/tauri.conf.json",
  "src-tauri/tauri.review.conf.json",
  "docs/licenses/clearance.json",
  "docs/licenses/native.json",
  "LICENSE",
  "src-tauri/" + notice,
]) {
  assert.deepEqual(evidence.inputs[path], measured(path), path);
}
const files = [
  "nsis/4uTools_" + version + "_x64-setup.exe",
  "msi/4uTools_" + version + "_x64_en-US.msi",
];
for (const file of files) {
  const path = join(
    "src-tauri/target/x86_64-pc-windows-msvc/release/bundle",
    file,
  );
  if (file.endsWith(".msi")) {
    execFileSync(
      "pwsh.exe",
      [
        "-NoProfile",
        "-NonInteractive",
        "-File",
        "scripts/check-msi.ps1",
        "-Path",
        path,
      ],
      { stdio: "inherit" },
    );
  }
  assert.deepEqual(evidence.packages[file.split("/")[1]], measured(path));
  const data = readFileSync(path);
  const digest = createHash("sha256").update(data).digest("hex");
  const expected = ["", file, data.length, "`" + digest + "`", ""]
    .join(" | ")
    .trim();
  assert.ok(
    release.split(/\r?\n/).includes(expected),
    "Verify local file and recorded digest for " + file,
  );
  console.log(file, data.length, digest);
}
console.log("Recorded evaluation files match", revision);
console.log(
  "Separate signature, license, hardware and approval checks are required.",
);
