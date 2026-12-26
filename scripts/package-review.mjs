import { writeReview } from "./review-manifest.mjs";
// Path privacy for release builds. Never publish from this helper.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";

const home = homedir();
const args = process.argv.slice(2);
const target = args.indexOf("--target");
const windows = process.platform === "win32";
assert.ok(home.length > 2 && !home.includes("\x1f"));
assert.ok(
  !process.env.CARGO_TARGET_DIR && !process.env.CARGO_BUILD_TARGET,
  "Use the standard review target directory",
);
assert.ok(
  !process.env.RUSTFLAGS && !process.env.CARGO_ENCODED_RUSTFLAGS,
  "Review inherited compiler options before packaging",
);
const dir = join(
  "src-tauri/target",
  target === -1 ? "" : args[target + 1],
  "release",
);
const bundles = args.indexOf("--bundles");
assert.ok(bundles >= 0, "Select the review formats explicitly");
const formats = args[bundles + 1].split(",");
if (windows) {
  // Select the reviewed compiler even on images with another NSIS on PATH.
  // Tauri provisions its pinned cache on the first run if detection fails.
  const tools = join(process.env.LOCALAPPDATA, "tauri");
  if (formats.includes("nsis"))
    process.env.NSIS_PATH = join(tools, "NSIS-3.13");
  const native = JSON.parse(readFileSync("docs/licenses/native.json"));
  for (const entry of Object.values(native)) {
    if (!formats.includes(entry.format)) continue;
    for (const [rel, expected] of Object.entries(entry.inputs)) {
      assert.ok(
        /^[A-Za-z0-9._/-]+$/.test(rel) &&
          !rel.includes("..") &&
          !rel.startsWith("/"),
      );
      const path = join(tools, rel);
      if (existsSync(path))
        assert.equal(
          createHash("sha256").update(readFileSync(path)).digest("hex"),
          expected,
          "Changed local installer tool",
        );
    }
  }
}
const flags = [
  ...new Set([home, home.replaceAll("\\", "/"), process.cwd()]),
].map((p) => "--remap-path-prefix=" + p + "=/build");
execFileSync(
  process.execPath,
  [
    "node_modules/@tauri-apps/cli/tauri.js",
    "build",
    "--config",
    "src-tauri/tauri.review.conf.json",
    ...args,
  ],
  {
    stdio: "inherit",
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") },
  },
);
const exe = readFileSync(join(dir, windows ? "fourutools.exe" : "fourutools"));
for (const path of [home, home.replaceAll("\\", "/"), process.cwd()]) {
  for (const encoding of ["utf8", "utf16le"]) {
    assert.ok(
      !exe.includes(Buffer.from(path, encoding)),
      "Local build path in executable. Reject this package.",
    );
  }
}
if (windows) {
  assert.ok(
    !readdirSync(dir).some((f) => f.toLowerCase().endsWith(".dll")),
    "Unexpected release DLL. Reject this package.",
  );
}
console.log("No literal builder home or workspace path found in executable.");
if (process.platform === "linux") {
  assert.equal(args[bundles + 1], "deb");
  execFileSync("bash", ["scripts/prepare-deb.sh", dir], { stdio: "inherit" });
}
writeReview(dir, formats);
