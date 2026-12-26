// Compare locked bytes and reviewed terms. Generation only writes an ignored
// proposal. It cannot change a tracking decision or grant permission.
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
const read = (file) => readFileSync(file, "utf8").replaceAll("\r\n", "\n");
const json = (file) => JSON.parse(read(file));
const digest = (body) => createHash("sha256").update(body).digest("hex");
const target = json("docs/dependencies.json");
const graphs = json("docs/runtime-candidates.json");
const dir = "src-tauri/target/release/review/";
const material = read(dir + "RUNTIME-NOTICES.txt");
const parts = material.split("\n\n--------\n\n");
const rows = {};
function terms(expression) {
  switch (expression) {
    case "(MIT OR Apache-2.0) AND Unicode-3.0":
      return "MIT AND Unicode-3.0";
    case "BSD-3-Clause/MIT":
      return "BSD-3-Clause";
    case "CC0-1.0 OR MIT-0 OR Apache-2.0":
      return "CC0-1.0";
    case "BSD-3-Clause AND MIT":
    case "Apache-2.0 AND MIT":
    case "Apache-2.0 WITH LLVM-exception":
      return expression;
    case "MIT":
    case "Apache-2.0":
    case "Unicode-3.0":
    case "BSD-3-Clause":
    case "ISC":
    case "MPL-2.0":
    case "Zlib":
      return expression;
    default:
      if (
        !expression.includes(" AND ") &&
        expression.split(/\s*(?:\/| OR )\s*/).includes("MIT")
      )
        return "MIT";
  }
  throw Error("Manual license mapping required: " + expression);
}
const markers = {
  MIT: /permission is hereby granted/i,
  "Apache-2.0": /Apache License/i,
  "Unicode-3.0": /unicode,? inc|unicode license/i,
  "BSD-3-Clause": /redistribution and use/i,
  ISC: /permission to use, copy/i,
  "MPL-2.0": /mozilla public license/i,
  Zlib: /origin of this software/i,
  "CC0-1.0": /CC0 1.0/i,
};
function add(id, license, source, integrity) {
  assert.ok(integrity && source.startsWith("https://"), id);
  if (target[id]) assert.equal(license, target[id], id);
  const scope = Object.keys(graphs).filter((platform) =>
    graphs[platform].includes(id),
  );
  const decision = scope.length
    ? "include-notices"
    : target[id]
      ? "exclude-build-or-optional"
      : "exclude-other-target";
  const chosen = terms(license);
  let evidence = "locked metadata and target graphs";
  if (scope.length) {
    const text = parts.filter((p) => p.startsWith(id + " | ")).join("\n");
    for (const grant of chosen.split(" AND ")) {
      assert.ok(
        markers[grant]?.test(text.slice(text.indexOf("\n"))),
        "Review text missing for " + id + " " + grant,
      );
    }
    evidence = "sha256:" + digest(text);
  }
  const record = {
    source,
    integrity,
    license,
    chosen,
    scope,
    decision,
    evidence,
  };
  if (rows[id]) assert.deepEqual(rows[id], record);
  rows[id] = record;
}
const checksums = new Map();
for (const stanza of read("src-tauri/Cargo.lock").split("[[package]]")) {
  const get = (k) =>
    stanza.match(new RegExp("^" + k + ' = "([^"]+)"', "m"))?.[1];
  if (get("source")) {
    assert.equal(
      get("source"),
      "registry+https://github.com/rust-lang/crates.io-index",
    );
    checksums.set(get("name") + "@" + get("version"), get("checksum"));
  }
}
const meta = JSON.parse(
  execFileSync(
    "cargo",
    [
      "metadata",
      "--format-version",
      "1",
      "--locked",
      "--manifest-path",
      "src-tauri/Cargo.toml",
    ],
    { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
  ),
);
for (const p of meta.packages) {
  if (!p.source) continue;
  const key = p.name + "@" + p.version;
  assert.match(checksums.get(key), /^[a-f0-9]{64}$/);
  add(
    "cargo/" + key,
    p.license,
    "https://crates.io/api/v1/crates/" + p.name + "/" + p.version + "/download",
    "sha256:" + checksums.get(key),
  );
}
assert.equal(Object.keys(rows).length, checksums.size);
for (const [path, p] of Object.entries(json("package-lock.json").packages)) {
  if (!path) continue;
  assert.match(p.resolved, /^https:\/\/registry\.npmjs\.org\//);
  assert.match(p.integrity, /^sha512-/);
  add(
    "npm/" + path.split("node_modules/").at(-1) + "@" + p.version,
    p.license,
    p.resolved,
    p.integrity,
  );
}
for (const id of [...Object.keys(target), ...Object.values(graphs).flat()])
  assert.ok(rows[id], id);
const expected = Object.fromEntries(
  Object.keys(rows)
    .sort()
    .map((key) => [key, rows[key]]),
);
const output = JSON.stringify(expected, null, 2) + "\n";
if (process.argv.includes("--proposal")) {
  assert.ok(
    !process.argv.includes("--release"),
    "Cannot release from a proposal",
  );
  writeFileSync(dir + "clearance-proposal.json", output);
  console.log("Review proposal only", Object.keys(rows).length);
  process.exit(0);
}
assert.equal(
  digest(read("docs/licenses/clearance.json")),
  digest(output),
  "Unreviewed lock, license, scope or notice change",
);
console.log(
  "Checked per-version evidence",
  Object.keys(rows).length,
  "entries. See docs/notices.md for conditions.",
);
if (process.argv.includes("--release")) {
  const native = json("docs/licenses/native.json");
  assert.deepEqual(Object.keys(native).sort(), [
    "Android tools",
    "Compiler runtimes",
    "NSIS",
    "NSIS plugin",
    "SQLite",
    "System libraries",
    "WebView2LoaderStatic.lib",
    "WiX",
  ]);
  const external = new Set(["Android tools", "System libraries"]);
  for (const [name, entry] of Object.entries(native)) {
    assert.equal(
      entry.status === "external",
      external.has(name),
      "Review bundling scope for " + name,
    );
    assert.ok(
      entry.component &&
        entry.conditions &&
        entry.source?.startsWith("https://"),
    );
  }
  const pending = Object.entries(native).filter(
    ([, v]) => !["external", "conditional", "approved"].includes(v.status),
  );
  if (
    pending.length ||
    Object.values(native).some((entry) => entry.status === "conditional")
  ) {
    console.error(
      "Release blocked by unresolved native evidence",
      Object.keys(native).filter(
        (key) => !["external", "approved"].includes(native[key].status),
      ),
    );
    process.exitCode = 1;
  } else {
    // All three private artifacts must be available together to the reviewer.
    const expectedFiles = ["setup.exe", "installer.msi", "desktop.deb"];
    const actual = Object.fromEntries(
      expectedFiles.map((name) => [
        name,
        digest(readFileSync(dir + "final/" + name)),
      ]),
    );
    for (const entry of Object.values(native)) {
      for (const key of ["reviewer", "evidence"])
        assert.ok(
          typeof entry[key] === "string" && entry[key].trim().length > 0,
          "Missing native review record",
        );
      assert.deepEqual(
        entry.artifacts,
        actual,
        "Review does not cover these exact packages",
      );
      assert.equal(
        entry.notices,
        digest(material),
        "Review does not cover these notices",
      );
    }
  }
}
