import { checkRelease } from "./native-gate.mjs";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
// In-memory negative controls only. Never write review evidence or packages.
const files = Object.fromEntries(
  [
    ["setup.exe", "4d5a"],
    ["installer.msi", "d0cf11e0a1b11ae1"],
    ["desktop.deb", "213c617263683e0a64656269616e2d62696e617279"],
  ].map(([key, hex]) => [
    key,
    Buffer.concat([Buffer.from(hex, "hex"), Buffer.alloc(5000)]),
  ]),
);
const records = JSON.parse(readFileSync("docs/licenses/native.json", "utf8"));
for (const r of Object.values(records)) {
  if (r.status !== "external") r.status = "approved";
  Object.assign(r, {
    reviewer: "unit test",
    evidence: "unit test",
    notices: sha("fixture"),
    artifacts: Object.fromEntries(
      Object.entries(files).map(([k, b]) => [k, sha(b)]),
    ),
  });
}
const run = (r, load = (k) => files[k]) => checkRelease(r, "fixture", load);
run(records);
for (const [name, entry] of Object.entries(records)) {
  if (!entry.inputs) continue;
  for (const patch of [{ format: undefined }, { format: "deb" }, { inputs: {} }]) {
    assert.throws(() => run({ ...records, [name]: { ...entry, ...patch } }));
  }
  for (const path of Object.keys(entry.inputs)) {
    const drift = structuredClone(records);
    drift[name].inputs[path] = "TBD";
    assert.throws(() => run(drift));
    delete drift[name].inputs[path];
    assert.throws(() => run(drift));
  }
}
assert.throws(() => run({}));
assert.throws(() => run(records, () => Buffer.alloc(0)));
assert.throws(() => run(records, () => files["setup.exe"]));
for (const key of Object.keys(records)) {
  const r = structuredClone(records);
  delete r[key];
  assert.throws(() => run(r));
  for (const patch of [
    { reviewer: " " },
    { evidence: "TBD" },
    { source: "file:///local" },
    { status: "conditional" },
    { status: "external" === records[key].status ? "approved" : "external" },
    { artifacts: {} },
    { notices: "wrong" },
  ]) {
    assert.throws(() =>
      run({ ...records, [key]: { ...records[key], ...patch } }),
    );
  }
}
assert.throws(() =>
  run(records, (k) => Buffer.concat([files[k], Buffer.of(1)])),
);
console.log(
  "Native scope, decisions, notices and package substitution controls passed.",
);
