// Generates a path-free inventory. Include build and optional packages for review.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
const rows = new Map();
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
  for (const p of packages) {
    if (p.source)
      rows.set("cargo/" + p.name + "@" + p.version, p.license || "REVIEW");
  }
}
const { packages } = JSON.parse(readFileSync("package-lock.json", "utf8"));
for (const [path, p] of Object.entries(packages)) {
  if (path)
    rows.set(
      "npm/" + path.split("node_modules/").at(-1) + "@" + p.version,
      p.license || "REVIEW",
    );
}
const sorted = Object.fromEntries(
  [...rows].sort(([a], [b]) => (a < b ? -1 : 1)),
);
writeFileSync("docs/dependencies.json", JSON.stringify(sorted, null, 2) + "\n");
console.log(rows.size, "locked packages;", [...new Set(rows.values())].sort());
