// Generates a path-free inventory. Include build and optional packages for review.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
const rows = new Map();
const targets = {};
for (const platform of ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"]) {
  const { packages } = JSON.parse(
    execFileSync(
      "cargo",
      [
        "metadata",
        "--format-version",
        "1",
        "--locked",
        "--manifest-path",
        "src-tauri/Cargo.toml",
        "--filter-platform",
        platform,
      ],
      { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
    ),
  );
  const tree = execFileSync(
    "cargo",
    [
      "tree",
      "--locked",
      "--manifest-path",
      "src-tauri/Cargo.toml",
      "--target",
      platform,
      "--edges",
      "normal,no-proc-macro",
      "--prefix",
      "none",
      "--format",
      "{p}",
    ],
    { encoding: "utf8", maxBuffer: 16 * 1024 * 1024 },
  );
  const candidates = new Set();
  for (const line of tree.trim().split(/\r?\n/)) {
    const parts = line.match(/^(\S+) v(\S+)/);
    if (!parts) throw new Error("Unrecognized package graph line");
    if (parts[1] !== "fourutools")
      candidates.add("cargo/" + parts[1] + "@" + parts[2]);
  }
  targets[platform] = [...candidates].sort();
  for (const p of packages) {
    if (p.source)
      rows.set("cargo/" + p.name + "@" + p.version, p.license || "REVIEW");
  }
}
const { packages } = JSON.parse(readFileSync("package-lock.json", "utf8"));
const frontend = new Set();
for (const [path, p] of Object.entries(packages)) {
  if (path && !p.dev)
    frontend.add("npm/" + path.split("node_modules/").at(-1) + "@" + p.version);
  if (path)
    rows.set(
      "npm/" + path.split("node_modules/").at(-1) + "@" + p.version,
      p.license || "REVIEW",
    );
}
const sorted = Object.fromEntries(
  [...rows].sort(([a], [b]) => (a < b ? -1 : 1)),
);
targets.frontend = [...frontend].sort();
for (const candidate of Object.values(targets).flat())
  if (!rows.has(candidate))
    throw new Error("Candidate missing from inventory: " + candidate);
for (const [file, contents] of [
  ["docs/dependencies.json", sorted],
  ["docs/runtime-candidates.json", targets],
]) {
  const expected = JSON.stringify(contents, null, 2) + "\n";
  if (process.argv.includes("--check")) {
    if (readFileSync(file, "utf8").replaceAll("\r\n", "\n") !== expected)
      throw new Error("Stale inventory: " + file);
  } else writeFileSync(file, expected);
}
for (const [name, items] of Object.entries(targets))
  console.log(
    name,
    items.length,
    items.filter((key) => rows.get(key).includes("MPL")),
  );
console.log(rows.size, "locked packages;", [...new Set(rows.values())].sort());
