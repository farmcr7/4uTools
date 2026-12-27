import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../src/locales/", import.meta.url);
const english = JSON.parse(
  readFileSync(fileURLToPath(new URL("en.json", root)), "utf8"),
);
const arabic = JSON.parse(
  readFileSync(fileURLToPath(new URL("ar.json", root)), "utf8"),
);

const enKeys = Object.keys(english).sort();
const arKeys = Object.keys(arabic).sort();
const missing = enKeys.filter((key) => !(key in arabic));
const extra = arKeys.filter((key) => !(key in english));
const empty = enKeys.filter((key) =>
  [english, arabic].some(
    (catalog) => typeof catalog[key] !== "string" || !catalog[key].trim(),
  ),
);
for (const name of ["App", "Managers", "workspace"]) {
  const code = readFileSync(
    new URL("../src/" + name + ".tsx", import.meta.url),
    "utf8",
  );
  for (const [, key] of code.matchAll(/\bl\(\s*"([^"]+)"\s*\)/g))
    if (!Object.hasOwn(english, key))
      throw new Error("Unknown key in " + name + ": " + key);
}
const placeholderPattern = /\{([a-zA-Z0-9_]+)\}/g;
const placeholderMismatches = enKeys.filter((key) => {
  const expected = [...english[key].matchAll(placeholderPattern)]
    .map((match) => match[1])
    .sort()
    .join(",");
  const actual = [...(arabic[key] ?? "").matchAll(placeholderPattern)]
    .map((match) => match[1])
    .sort()
    .join(",");
  return expected !== actual;
});

if (
  missing.length ||
  extra.length ||
  empty.length ||
  placeholderMismatches.length
) {
  console.error("Locale resource validation failed.");
  if (missing.length)
    console.error(`Missing Arabic keys: ${missing.join(", ")}`);
  if (extra.length)
    console.error(`Unexpected Arabic keys: ${extra.join(", ")}`);
  if (empty.length)
    console.error(`Empty/invalid translations: ${empty.join(", ")}`);
  if (placeholderMismatches.length)
    console.error(`Placeholder mismatch: ${placeholderMismatches.join(", ")}`);
  process.exitCode = 1;
} else {
  console.log(
    `Locale resources are complete (${enKeys.length} matching keys; placeholders match).`,
  );
}
