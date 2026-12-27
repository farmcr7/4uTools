// Private, unsigned evidence only. Never copy the local path of a compiler or user profile.
import {
  readFileSync,
  readdirSync,
  writeFileSync,
  mkdirSync,
  existsSync,
} from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const command = (name, ...args) =>
  execFileSync(name, args, { encoding: "utf8" }).trim();
const record = (path) => {
  const data = readFileSync(path);
  return {
    bytes: data.length,
    sha256: createHash("sha256").update(data).digest("hex"),
  };
};
export function writeReview(dir, formats) {
  const version = JSON.parse(readFileSync("package.json")).version;
  assert.match(version, /^\d+\.\d+\.\d+$/);
  const review = join(dir, "review");
  mkdirSync(review, { recursive: true });
  const windows = process.platform === "win32";
  const binary = windows ? "fourutools.exe" : "fourutools";
  const inputs = Object.fromEntries(
    [
      "package-lock.json",
      "src-tauri/Cargo.lock",
      "src-tauri/tauri.conf.json",
      "src-tauri/tauri.review.conf.json",
      "docs/licenses/clearance.json",
      "docs/licenses/native.json",
      "LICENSE",
      "src-tauri/target/release/review/RUNTIME-NOTICES.txt",
    ].map((p) => [p, record(p)]),
  );
  const tools = {};
  const sdk = join(
    command("rustc", "--print", "sysroot"),
    "share/doc/rust/COPYRIGHT-library.html",
  );
  if (existsSync(sdk)) {
    tools.rustCopyright = record(sdk);
    writeFileSync(
      join(review, "COPYRIGHT-library-" + tools.rustCopyright.sha256 + ".html"),
      readFileSync(sdk),
    );
  }
  const packages = {};
  const native = JSON.parse(readFileSync("docs/licenses/native.json"));
  assert.ok(formats.length);
  for (const fmt of formats) {
    assert.ok(["deb", "nsis", "msi"].includes(fmt));
    const folder = join(dir, "bundle", fmt);
    const files = readdirSync(folder).filter(
      (f) =>
        f.includes("_" + version + "_") &&
        f.endsWith(fmt === "nsis" ? "-setup.exe" : "." + fmt),
    );
    assert.equal(files.length, 1, "Expected exactly one current " + fmt);
    packages[files[0]] = record(join(folder, files[0]));
    for (const entry of Object.values(native)) {
      if (entry.format !== fmt) continue;
      for (const [rel, expected] of Object.entries(entry.inputs)) {
        assert.ok(
          /^[A-Za-z0-9._/-]+$/.test(rel) &&
            !rel.includes("..") &&
            !rel.startsWith("/"),
        );
        tools[rel] = record(join(process.env.LOCALAPPDATA, "tauri", rel));
        assert.equal(
          tools[rel].sha256,
          expected,
          "Review new bundler input " + rel,
        );
      }
    }
  }
  if (!windows) {
    tools.needed = Array.from(
      command("readelf", "-d", join(dir, binary)).matchAll(
        /NEEDED.*\[(.+?)\]/g,
      ),
      (m) => m[1],
    ).sort();
    assert.ok(tools.needed.length);
    console.log("Linux dynamic dependencies", tools.needed.join(" "));
  }
  const manifest = {
    version,
    distribution: "blocked",
    revision: command("git", "rev-parse", "HEAD"),
    dirty: !!command("git", "status", "--porcelain"),
    node: process.version,
    rust: command("rustc", "-Vv"),
    inputs,
    tools,
    binary: record(join(dir, binary)),
    packages,
  };
  const path = join(review, "manifest-" + version + ".json");
  writeFileSync(path, JSON.stringify(manifest, null, 2) + "\n");
  assert.deepEqual(JSON.parse(readFileSync(path)), manifest);
  console.log("Private manifest SHA256", record(path).sha256);
}
