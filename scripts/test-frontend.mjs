// Load the actual production UI in an isolated browser. No IPC stubs, no phone,
// no developer profile. Exercise offline states, navigation and language changes.
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { readFileSync, mkdtempSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";
const catalogs = Object.fromEntries(
  ["en", "ar"].map((l) => [
    l,
    JSON.parse(readFileSync("src/locales/" + l + ".json", "utf8")),
  ]),
);
const binary =
  process.platform === "win32"
    ? [
        process.env.ProgramFiles + "\\Google\\Chrome\\Application\\chrome.exe",
        process.env["ProgramFiles(x86)"] +
          "\\Microsoft\\Edge\\Application\\msedge.exe",
      ].find(existsSync)
    : "/usr/bin/google-chrome";
assert.ok(binary && existsSync(binary), "Chrome or Edge required");
async function exercise(catalogs) {
  const wait = () => new Promise((resolve) => setTimeout(resolve, 65));
  let step = "startup";
  const check = (cond) => {
    if (!cond) throw Error(step);
  };
  try {
    for (let i = 0; i < 30 && !document.querySelector("nav button"); i++)
      await wait();
    for (const lang of ["en", "ar", "en"]) {
      if (document.documentElement.lang !== lang) {
        step = "switch-" + lang;
        document.querySelector("header .actions button:last-child").click();
        await wait();
      }
      const words = catalogs[lang];
      check(
        document.documentElement.lang === lang &&
          document.documentElement.dir === (lang === "ar" ? "rtl" : "ltr"),
      );
      check(localStorage.getItem("4utools.locale") === lang);
      const pages = [
        "overview",
        "files",
        "backup",
        "apps",
        "screen",
        "diagnostics",
        "wireless",
        "history",
        "settings",
        "about",
      ];
      const buttons = [...document.querySelectorAll("nav button")];
      check(buttons.length === pages.length);
      step = "navigation-" + lang;
      buttons[0].focus();
      for (const [key, index] of [
        [lang === "ar" ? "ArrowLeft" : "ArrowRight", 1],
        ["End", 9],
        ["Home", 0],
        ["ArrowUp", 9],
        ["ArrowDown", 0],
      ]) {
        document.activeElement.dispatchEvent(
          new KeyboardEvent("keydown", {
            key,
            bubbles: true,
            cancelable: true,
          }),
        );
        check(document.activeElement === buttons[index]);
      }
      for (const [index, page] of pages.entries()) {
        step = lang + "-" + page;
        const button = buttons[index];
        check(button.textContent.trim() === words["nav." + page]);
        button.click();
        await wait();
        check(button.getAttribute("aria-current") === "page");
        check(
          document.querySelector("h1").textContent === words["nav." + page],
        );
        check(document.documentElement.scrollWidth <= innerWidth + 1);
        for (const control of document.querySelectorAll(
          "main button, main select, main input",
        )) {
          check(
            control.getAttribute("aria-label") ||
              control.closest("label") ||
              control.textContent.trim(),
          );
        }
        for (const control of document.querySelectorAll(
          "main button:enabled, main select:enabled, main input:enabled, main textarea:enabled",
        )) {
          check(
            control.tabIndex >= 0 && control.getBoundingClientRect().width > 0,
          );
        }
        if (page === "settings")
          check(document.body.textContent.includes(words.channel));
        if (page === "screen")
          check(document.body.textContent.includes(words.inspectRecording));
        if (page === "wireless")
          check(document.body.textContent.includes(words.wireStep2));
      }
    }
    document.body.textContent = "FRONTEND_CHECK_PASS";
  } catch {
    document.body.textContent = "FRONTEND_CHECK_FAILED_" + step;
  }
}
const html = readFileSync("dist/index.html", "utf8").replace(
  "</body>",
  "<script type=module>(" +
    exercise.toString() +
    ")(" +
    JSON.stringify(catalogs).replaceAll("<", "\\u003c") +
    ")</script></body>",
);
const server = createServer((req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html; charset=utf-8");
    return res.end(html);
  }
  if (
    /^\/assets\/[\w-]+\.(js|css)$/.test(req.url) &&
    existsSync("dist" + req.url)
  ) {
    res.setHeader(
      "Content-Type",
      req.url.endsWith(".js") ? "text/javascript" : "text/css",
    );
    return res.end(readFileSync("dist" + req.url));
  }
  res.writeHead(404).end();
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
try {
  for (const width of [760, 1220, 814, 610, 507, 380]) {
    const dir = mkdtempSync(join(tmpdir(), "fourutools-ui-"));
    try {
      const child = spawn(
        binary,
        [
          "--headless",
          "--disable-gpu",
          "--no-first-run",
          "--disable-background-networking",
          "--disable-extensions",
          "--user-data-dir=" + dir,
          "--window-size=" + width + ",800",
          "--screen-info={1920x1080}",
          "--virtual-time-budget=9000",
          "--dump-dom",
          "http://127.0.0.1:" + server.address().port + "/",
        ],
        {
          timeout: 45000,
          windowsHide: true,
          stdio: ["ignore", "pipe", "ignore"],
        },
      );
      let out = "";
      child.stdout.on("data", (v) => {
        out += v;
      });
      const code = await new Promise((ok, fail) => {
        child.once("close", ok);
        child.once("error", fail);
      });
      assert.equal(code, 0);
      assert.ok(
        out.includes("<body>FRONTEND_CHECK_PASS</body>"),
        out.match(/FRONTEND_CHECK_FAILED_[\w-]+/)?.[0] || "No UI result",
      );
      console.log(
        width,
        "px, 10 offline workspaces, English → Arabic → English passed",
      );
    } finally {
      rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
    }
  }
} finally {
  server.close();
}
