// Tauri patches the first bundle token while packaging, then restores the
// input executable. Predict only that exact change in an in-memory copy.
// https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle.rs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const [, , format, file] = process.argv;
assert.ok(format === "msi" || format === "nsis");
const data = readFileSync(file);
const marker = "__TAURI_BUNDLE_TYPE_VAR_";
const original = marker + "UNK";
const at = data.indexOf(original);
assert.ok(at >= 0 && at === data.lastIndexOf(original), "Unexpected Tauri bundle marker");
data.write(marker + (format === "msi" ? "MSI" : "NSS"), at, "ascii");
console.log(createHash("sha256").update(data).digest("hex"));
