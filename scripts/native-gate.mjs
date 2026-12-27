import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const external = ["Android tools", "System libraries"];
const native = [
  "Compiler runtimes",
  "NSIS",
  "NSIS plugin",
  "SQLite",
  "WebView2LoaderStatic.lib",
  "WiX",
];
const digest = (bytes) => createHash("sha256").update(bytes).digest("hex");
const required = (value) =>
  typeof value === "string" && value.trim().length > 0;
const formats = {
  "setup.exe": "4d5a",
  "installer.msi": "d0cf11e0a1b11ae1",
  "desktop.deb": "213c617263683e0a64656269616e2d62696e617279",
};
// Removing a format or input must not silently disable cache verification.
const installers = {
  NSIS: ["nsis", "NSIS-3.13/makensis.exe", "NSIS-3.13/Bin/makensis.exe"],
  "NSIS plugin": [
    "nsis",
    "NSIS-plugins/nsis_tauri_utils-0.6.1/Plugins/x86-unicode/nsis_tauri_utils.dll",
  ],
  WiX: ["msi", "WixTools-3.14.1/candle.exe", "WixTools-3.14.1/light.exe"],
};
export function checkScope(records) {
  assert.deepEqual(
    Object.keys(records).sort(),
    [...external, ...native].sort(),
    "Incomplete native inventory",
  );
  for (const [name, r] of Object.entries(records)) {
    if (Object.hasOwn(installers, name)) {
      const [format, ...paths] = installers[name];
      assert.equal(r.format, format, "Wrong installer format for " + name);
      assert.deepEqual(Object.keys(r.inputs ?? {}).sort(), paths.sort());
      for (const path of paths) assert.match(r.inputs[path], /^[a-f0-9]{64}$/);
    } else {
      assert.equal(r.format, undefined);
      assert.equal(r.inputs, undefined);
    }
    assert.equal(
      r.status === "external",
      external.includes(name),
      "Changed distribution scope for " + name,
    );
    assert.ok(
      required(r.component) &&
        required(r.conditions) &&
        new URL(r.source).protocol === "https:",
      "Missing terms for " + name,
    );
  }
}
export function checkRelease(records, notices, load) {
  checkScope(records);
  const pending = native.filter((name) => records[name].status !== "approved");
  assert.equal(
    pending.length,
    0,
    "Release blocked by unresolved native evidence — " + pending.join(", "),
  );
  assert.ok(required(notices), "Missing runtime notices");
  for (const r of Object.values(records)) {
    for (const key of ["reviewer", "evidence"])
      assert.ok(
        required(r[key]) &&
          !/^(?:pending|todo|unknown|n\/a|tbd)$/i.test(r[key].trim()),
        "Missing native review record",
      );
    assert.equal(r.notices, digest(notices), "Notice digest mismatch");
  }
  const artifacts = {};
  for (const [name, header] of Object.entries(formats)) {
    const bytes = load(name);
    assert.ok(
      bytes.length > 4096 &&
        bytes.subarray(0, header.length / 2).toString("hex") === header,
      "Missing or invalid package " + name,
    );
    artifacts[name] = digest(bytes);
  }
  for (const r of Object.values(records))
    assert.deepEqual(
      r.artifacts,
      artifacts,
      "Review does not cover these exact packages",
    );
}
