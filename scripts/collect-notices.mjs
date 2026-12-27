// Local release-review aid. Do not distribute without resolving the review list.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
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
for (const key of roots.keys())
  if (!Object.hasOwn(inventory, key))
    throw new Error("Unreviewed new package: " + key);
const notices = [],
  review = [],
  supplemental = [],
  missing = [];
const sources = JSON.parse(readFileSync("docs/licenses/sources.json", "utf8"));
const reviewed = new Map([
  ["cargo/alloc-stdlib@0.3.0", "alloc-stdlib"],
  ["cargo/dlopen2@0.8.2", "dlopen2"],
  ["cargo/dlopen2_derive@0.4.3", "dlopen2"],
  ["cargo/webview2-com@0.39.1", "webview2-rs"],
  ["cargo/webview2-com-sys@0.39.1", "webview2-rs"],
  ["cargo/webview2-com-macros@0.8.1", "webview2-rs"],
  ["npm/fsevents@2.3.3", "fsevents"],
]);
function supplement(id) {
  const key = reviewed.get(id);
  if (key) {
    const body = readFileSync(
      "docs/licenses/" + key + ".txt",
      "utf8",
    ).replaceAll("\r\n", "\n");
    const { source, otherSource, blob } = sources[key];
    const gitBlob = createHash("sha1")
      .update("blob " + Buffer.byteLength(body) + "\0")
      .update(body)
      .digest("hex");
    if (gitBlob !== blob) throw Error("Changed supplemental notice for " + id);
    return [source, otherSource, body].filter(Boolean).join("\n");
  }
  // These are reference texts pending review, never a distribution decision.
  if (id === "cargo/selectors@0.41.0") {
    const header = readFileSync(join(roots.get(id), "lib.rs"), "utf8").split(
      "*/",
    )[0];
    if (!header.includes("mozilla.org/MPL/2.0/"))
      throw Error("Review selectors license");
    return (
      header +
      "*/\n" +
      readFileSync(join(roots.get("cargo/cssparser@0.38.0"), "LICENSE"), "utf8")
    );
  }
  if (id === "cargo/libappindicator-sys@0.10.0") {
    const parent = roots.get("cargo/libappindicator@0.10.0");
    const rev = (root) =>
      JSON.parse(readFileSync(join(root, ".cargo_vcs_info.json"), "utf8")).git
        .sha1;
    if (rev(parent) !== rev(roots.get(id)))
      throw Error("Check libappindicator revision");
    return (
      "Shared repository at " +
      rev(parent) +
      "\n" +
      ["LICENSE-APACHE", "LICENSE-MIT"]
        .map((name) => readFileSync(join(parent, name), "utf8"))
        .join("\n")
    );
  }
  for (const [prefix, version, parent] of [
    ["npm/@esbuild/", "0.28.2", "npm/esbuild"],
    ["npm/@rollup/rollup-", "4.71.1", "npm/rollup"],
    ["npm/@tauri-apps/cli-", "2.13.1", "npm/@tauri-apps/cli"],
  ]) {
    const sibling = parent + "@" + version;
    if (
      id.startsWith(prefix) &&
      id.endsWith("@" + version) &&
      inventory[sibling] === inventory[id]
    ) {
      return (
        "Optional build tool variant. See " +
        sibling +
        " notices and review the platform binary separately."
      );
    }
  }
}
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
  if (!files.length) {
    const extra = supplement(id);
    if (extra) supplemental.push(id + " | " + license + "\n\n" + extra);
    else missing.push(id);
    review.push(
      id +
        " | " +
        license +
        " | " +
        (extra ? "supplemental reference" : "missing"),
    );
  }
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
writeFileSync(
  join(dir, "SUPPLEMENTAL-REFERENCES.txt"),
  supplemental.join("\n\n--------\n\n"),
);
console.log({
  documents: notices.length,
  packagesWithoutLocalNotice: review.length,
  supplementalReferences: supplemental.length,
  missing,
});
if (missing.length) process.exitCode = 1;
const candidates = new Set(
  Object.values(
    JSON.parse(readFileSync("docs/runtime-candidates.json", "utf8")),
  ).flat(),
);
// Include both target graphs. Keep build-tool and missing-package diagnostic
// lists outside the review installers. No registry paths or machine data.
const selected = [...notices, ...supplemental].filter((doc) =>
  candidates.has(doc.split(" | ")[0]),
);
const covered = new Set(selected.map((doc) => doc.split(" | ")[0]));
const sourceIndex = [...candidates].sort().map((id) => {
  if (!covered.has(id) || !inventory[id])
    throw Error("Missing runtime notice for " + id);
  const pkg = id.slice(id.indexOf("/") + 1),
    separator = pkg.lastIndexOf("@");
  const name = pkg.slice(0, separator),
    version = pkg.slice(separator + 1);
  const url = id.startsWith("cargo/")
    ? "https://crates.io/api/v1/crates/" + name + "/" + version + "/download"
    : "https://www.npmjs.com/package/" + name + "/v/" + version;
  return id + "  " + url;
});
const extraTexts = [];
for (const [component, relative] of [
  ["cargo/regex-syntax@0.8.12", "src/unicode_tables/LICENSE-UNICODE"],
  [
    "cargo/rfd@0.18.0",
    "src/backend/xdg_desktop_portal/window_identifier/LICENSE",
  ],
  ["cargo/wayland-protocols@0.32.13", "protocols/COPYING"],
  ["cargo/option-ext@0.2.0", "Cargo.toml.orig"],
  ["cargo/option-ext@0.2.0", "src/lib.rs"],
  ["cargo/option-ext@0.2.0", "src/impl.rs"],
]) {
  const body = readFileSync(join(roots.get(component), relative), "utf8");
  extraTexts.push(component + " | " + relative + "\n\n" + body);
}
for (const [name, sha] of [
  [
    "LICENSE",
    "0af8f1b807512aae39c2ac1aa4d0cae65cabecb6fd554b8439a5162a0d6eca55",
  ],
  [
    "NOTICE",
    "106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90",
  ],
]) {
  const doc = readFileSync("docs/licenses/webview2-sdk-" + name + ".txt");
  if (createHash("sha256").update(doc).digest("hex") !== sha)
    throw Error("Changed SDK text");
  extraTexts.push(
    "Microsoft.Web.WebView2 1.0.3800.47 | " +
      name +
      "\n\n" +
      doc.toString("utf8"),
  );
}
const loader = readFileSync(
  join(
    roots.get("cargo/webview2-com-sys@0.39.1"),
    "x64/WebView2LoaderStatic.lib",
  ),
);
if (
  createHash("sha256").update(loader).digest("hex") !==
  "89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8"
)
  throw Error("Unexpected WebView2 loader");
for (const [component, sha] of [
  [
    "nsis-tauri-utils",
    "29ac80422dbee6104256b5ce1d45950511fc2a17536f230936daf4c6ac05be39",
  ],
  ["nsis", "388357c1215ff403c5ebde3a5ecd273e68f8b79a579996775245d1ee65442aba"],
  ["wix", "4004370957cfc16afa52582f0cbd56c98a2f00846d6dadc51c7c7ab0500c0000"],
]) {
  const doc = readFileSync("docs/licenses/installer-" + component + ".txt");
  if (createHash("sha256").update(doc).digest("hex") !== sha)
    throw Error("Changed installer notice " + component);
  extraTexts.push("Installer | " + component + "\n\n" + doc.toString("utf8"));
}
const amalgamation = readFileSync(
  join(roots.get("cargo/libsqlite3-sys@0.41.0"), "sqlite3", "sqlite3.c"),
);
if (
  createHash("sha256").update(amalgamation).digest("hex") !==
  "d16663a4682aed21b2e595c68d94758b94c1efba655636093cf18f12b4c1df5a"
)
  throw Error("Changed SQLite amalgamation");
const header = amalgamation
  .subarray(0, 4096)
  .toString("utf8")
  .match(/\/\*\r?\n\*\* 2001 September 15[\s\S]*?\*\//)?.[0];
if (!header?.includes("author disclaims copyright"))
  throw Error("Missing SQLite dedication");
extraTexts.push(
  "SQLite 3.55.0 | https://www.sqlite.org/copyright.html\n\n" + header,
);
const payload = [
  "4uTools development evaluation — third-party references",
  "This review set covers possible Windows and Linux runtime components. Entries may include alternatives or dependencies absent from a given build. Third-party terms remain separate. Distribution review is pending.",
  "Versioned source references (including MPL 2.0 option-ext)\n" +
    sourceIndex.join("\n"),
  ...selected,
  ...extraTexts,
]
  .join("\n\n--------\n\n")
  .replaceAll("\r\n", "\n");
writeFileSync(join(dir, "RUNTIME-NOTICES.txt"), payload);
console.log(
  "Runtime notice versions",
  covered.size,
  "SHA256",
  createHash("sha256").update(payload).digest("hex"),
);
const unresolved = review.filter((row) => candidates.has(row.split(" | ")[0]));
writeFileSync(join(dir, "RUNTIME-REVIEW.txt"), unresolved.join("\n") + "\n");
console.log(
  "Runtime candidates with supplemental references or missing notice",
  unresolved.length,
);
execFileSync(
  process.execPath,
  ["scripts/clearance.mjs", ...process.argv.slice(2)],
  { stdio: "inherit" },
);
