// Local release-review aid. Do not distribute without resolving the review list.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const inventory = JSON.parse(readFileSync("docs/dependencies.json", "utf8"));
const roots = new Map();
for (const platform of ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"]) {
  const { packages } = JSON.parse(
    execFileSync(
      "cargo",
      [
        "metadata",
        "--locked",
        "--format-version",
        "1",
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
      roots.set("cargo/" + p.name + "@" + p.version, dirname(p.manifest_path));
  }
}
const { packages } = JSON.parse(readFileSync("package-lock.json", "utf8"));
for (const [path, p] of Object.entries(packages)) {
  if (
    !path ||
    path.split("/").includes("..") ||
    !path.startsWith("node_modules/")
  )
    continue;
  roots.set(
    "npm/" + path.split("node_modules/").at(-1) + "@" + p.version,
    path,
  );
}
const notices = [],
  review = [];
for (const [id, license] of Object.entries(inventory)) {
  const root = roots.get(id);
  if (!root) throw new Error("Refresh the dependency inventory first");
  let files;
  try {
    files = readdirSync(root, { withFileTypes: true })
      .filter(
        (f) =>
          f.isFile() &&
          /^(license|licence|notice|copyright|copying)([-._].*)?$/i.test(
            f.name,
          ),
      )
      .map((f) => f.name)
      .sort();
  } catch (e) {
    if (e.code !== "ENOENT") throw e;
    files = [];
  }
  if (!files.length) review.push(id + " | " + license);
  for (const file of files) {
    const body = readFileSync(join(root, file), "utf8");
    if (body.includes("\0"))
      throw new Error("Unexpected binary license in " + id);
    notices.push([id + " | " + license + " | " + file, body].join("\n\n"));
  }
}
const dir = "src-tauri/target/release/review";
mkdirSync(dir, { recursive: true });
writeFileSync(
  join(dir, "THIRD-PARTY-NOTICES.txt"),
  notices.join("\n\n--------\n\n"),
);
writeFileSync(join(dir, "REVIEW-REQUIRED.txt"), review.join("\n") + "\n");
console.log({
  documents: notices.length,
  packagesWithoutLocalNotice: review.length,
});
