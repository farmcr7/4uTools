import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../src/locales/", import.meta.url);
const english = JSON.parse(readFileSync(fileURLToPath(new URL("en.json", root)), "utf8"));
const arabic = JSON.parse(readFileSync(fileURLToPath(new URL("ar.json", root)), "utf8"));

const enKeys = Object.keys(english).sort();
const arKeys = Object.keys(arabic).sort();
const missing = enKeys.filter((key) => !(key in arabic));
const extra = arKeys.filter((key) => !(key in english));
const empty = arKeys.filter((key) => typeof arabic[key] !== "string" || arabic[key].trim() === "");
const placeholderPattern = /\{([a-zA-Z0-9_]+)\}/g;
const placeholderMismatches = enKeys.filter((key) => {
  const expected = [...english[key].matchAll(placeholderPattern)].map((match) => match[1]).sort().join(",");
  const actual = [...(arabic[key] ?? "").matchAll(placeholderPattern)].map((match) => match[1]).sort().join(",");
  return expected !== actual;
});

if (missing.length || extra.length || empty.length || placeholderMismatches.length) {
  console.error("Locale resource validation failed.");
  if (missing.length) console.error(`Missing Arabic keys: ${missing.join(", ")}`);
  if (extra.length) console.error(`Unexpected Arabic keys: ${extra.join(", ")}`);
  if (empty.length) console.error(`Empty/invalid Arabic values: ${empty.join(", ")}`);
  if (placeholderMismatches.length) console.error(`Placeholder mismatch: ${placeholderMismatches.join(", ")}`);
  process.exitCode = 1;
} else {
  console.log(`Locale resources are complete (${enKeys.length} matching keys; placeholders match).`);
}
