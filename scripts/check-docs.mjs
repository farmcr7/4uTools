// Check repository-local Markdown links without requesting any external URL.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { posix as path } from "node:path";
const files = new Set(
  execFileSync("git", ["ls-files", "-z"], { encoding: "utf8" })
    .split("\0")
    .filter(Boolean),
);
const docs = [...files].filter((f) => f.endsWith(".md"));
const read = (f) =>
  readFileSync(f, "utf8").replace(/^\x60\x60\x60[^]*?^\x60\x60\x60/gm, "");
let count = 0;
for (const file of docs) {
  for (const [, url] of read(file).matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^https?:\/\//i.test(url)) continue;
    const [rel, fragment] = url.split("#").map(decodeURIComponent);
    const target = rel ? path.join(path.dirname(file), rel) : file;
    assert.ok(
      files.has(target),
      file + " links to missing or untracked " + target,
    );
    if (fragment && target.endsWith(".md")) {
      const anchors = [...read(target).matchAll(/^#+\s+(.+)$/gm)].map(([, s]) =>
        s
          .toLowerCase()
          .trim()
          .replace(/[^\p{Letter}\p{Number} _-]/gu, "")
          .replaceAll(" ", "-"),
      );
      assert.ok(
        anchors.includes(fragment),
        file + " links to missing heading " + url,
      );
    }
    count++;
  }
}
console.log(
  "Checked",
  count,
  "local references in",
  docs.length,
  "tracked Markdown documents.",
);
