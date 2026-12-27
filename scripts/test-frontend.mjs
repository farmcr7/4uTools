import { exerciseConnected } from "./test-workspaces.mjs";
// Six isolated offline frames use no IPC stubs, no phone,
// no developer profile. Exercise offline states, navigation and language changes.
import { randomUUID } from "node:crypto";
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
// The first React commit can precede the locale effect. A visible button
// alone cannot establish direction, persistence or a complete navigation tree.
function missingLocale(doc, storage, lang) {
  if (doc.querySelectorAll("nav button").length !== 10) return "navigation";
  if (!doc.querySelector("h1")) return "heading";
  if (doc.documentElement.lang !== lang) return "language";
  if (doc.documentElement.dir !== (lang === "ar" ? "rtl" : "ltr"))
    return "direction";
  if (storage.getItem("4utools.locale") !== lang) return "persistence";
  return "";
}
async function waitFor(
  probe,
  clock = () => performance.now(),
  pause = () => new Promise((resolve) => setTimeout(resolve, 16)),
) {
  const deadline = clock() + 10000;
  for (;;) {
    const missing = probe();
    if (!missing) return;
    if (clock() >= deadline) throw Error(missing);
    await pause();
  }
}
// Regression: a complete nav can render before either effect, and missing
// persistence must fail within the deadline even if all labels are visible.
const root = { lang: "en", dir: "" };
const doc = {
  querySelectorAll: () => Array(10),
  querySelector: () => ({}),
  documentElement: root,
};
let elapsed = 0;
const probe = () =>
  missingLocale(doc, { getItem: () => (elapsed >= 3000 ? "en" : null) }, "en");
assert.equal(probe(), "direction");
root.dir = "ltr";
assert.equal(probe(), "persistence");
await waitFor(
  probe,
  () => elapsed,
  async () => {
    elapsed += 1000;
  },
);
assert.equal(elapsed, 3000);
await assert.rejects(
  waitFor(
    () => "persistence",
    () => elapsed,
    async () => {
      elapsed += 1000;
    },
  ),
  /persistence/,
);

// Launching a cold browser and running the assertions have separate bounds.
// Reload must happen after the frame loads and within the original test budget.
async function frameReady(resumed) {
  if (document.readyState !== "complete")
    await new Promise((resolve) =>
      window.addEventListener("load", resolve, { once: true }),
    );
  const phase = resumed ? "reload" : "start";
  const response = await fetch(
    "/phase/" + parent.location.search.slice(1) + "/" + phase,
    { method: "POST" },
  );
  if (response.status !== 204) throw Error(phase);
}

async function exercise(catalogs, missingLocale, waitFor, frameReady) {
  const report = (result) =>
    fetch("/done/" + parent.location.search.slice(1) + "/" + result, {
      method: "POST",
    });
  const ready = async (stage, probe) => {
    await waitFor(() => {
      const reason = probe();
      step = stage + "-" + (reason || "assertions");
      return reason;
    });
  };
  function luminance(rgb) {
    const [r, g, b] = rgb
      .match(/\d+/g)
      .slice(0, 3)
      .map((n) => {
        const v = Number(n) / 255;
        return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
      });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  function textContrast(el) {
    let parent = el;
    while (
      parent &&
      getComputedStyle(parent).backgroundColor === "rgba(0, 0, 0, 0)"
    )
      parent = parent.parentElement;
    const bg = luminance(
      getComputedStyle(parent || document.documentElement).backgroundColor,
    );
    const fg = luminance(getComputedStyle(el).color);
    return (Math.max(bg, fg) + 0.05) / (Math.min(bg, fg) + 0.05);
  }
  let step = "startup";
  const check = (cond) => {
    if (!cond) throw Error(step);
  };
  try {
    const resumed = sessionStorage.getItem("reload") === "ar";
    await frameReady(resumed);
    await ready(resumed ? "reload-ar" : "startup", () =>
      missingLocale(document, localStorage, resumed ? "ar" : "en"),
    );
    for (const lang of resumed ? ["ar", "en"] : ["en", "ar"]) {
      if (document.documentElement.lang !== lang) {
        step = "switch-" + lang;
        document.querySelector("header .actions button:last-child").click();
        await ready(step, () => missingLocale(document, localStorage, lang));
      }
      if (!resumed && lang === "ar") {
        sessionStorage.setItem("reload", lang);
        location.reload();
        return;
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
        const style = getComputedStyle(buttons[index]);
        check(
          style.outlineStyle !== "none" && parseFloat(style.outlineWidth) >= 2,
        );
      }
      for (const [index, page] of pages.entries()) {
        step = lang + "-" + page;
        const button = buttons[index];
        check(button.textContent.trim() === words["nav." + page]);
        button.click();
        await ready(step, () =>
          button.getAttribute("aria-current") !== "page"
            ? "selection"
            : document.querySelector("h1")?.textContent !== words["nav." + page]
              ? "heading"
              : "",
        );
        check(button.getAttribute("aria-current") === "page");
        check(
          document.querySelector("h1").textContent === words["nav." + page],
        );
        check(document.documentElement.scrollWidth <= innerWidth + 1);
        for (const control of document.querySelectorAll(
          "main button, main select, main input, main textarea",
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
          control.focus();
          check(document.activeElement === control);
          const box = control.getBoundingClientRect();
          check(
            box.left >= -1 && box.right <= innerWidth + 1 && box.height > 0,
          );
          check(
            control.tabIndex >= 0 && control.getBoundingClientRect().width > 0,
          );
        }
        const root = document.documentElement;
        const previous = root.getAttribute("data-theme");
        for (const theme of ["light", "dark"]) {
          root.setAttribute("data-theme", theme);
          for (const el of document.querySelectorAll(
            "nav button, main :is(button:enabled, h1, h2, p, label, small, li)",
          )) {
            if (!el.textContent.trim() || !el.getClientRects().length) continue;
            const ratio = textContrast(el);
            step = [
              lang,
              page,
              theme,
              el.tagName,
              Math.round(ratio * 100),
            ].join("-");
            check(ratio >= 4.5);
          }
        }
        if (previous === null) root.removeAttribute("data-theme");
        else root.setAttribute("data-theme", previous);
        step = lang + "-" + page;
        if (page === "settings")
          check(document.body.textContent.includes(words.channel));
        if (page === "screen")
          check(document.body.textContent.includes(words.inspectRecording));
        if (page === "wireless")
          check(document.body.textContent.includes(words.wireStep2));
      }
    }
    check(resumed);
    await report("PASS_" + innerWidth);
  } catch {
    await report("FAILED_" + step);
  }
}
const html = readFileSync("dist/index.html", "utf8").replace(
  "</body>",
  "<script type=module>(" +
    exercise.toString() +
    ")(" +
    JSON.stringify(catalogs).replaceAll("<", "\\u003c") +
    "," +
    missingLocale.toString() +
    "," +
    waitFor.toString() +
    "," +
    frameReady.toString() +
    ")</script></body>",
);
// A seventh isolated profile exercises IPC contracts with synthetic data.
const connected = readFileSync("dist/index.html", "utf8").replace(
  "<head>",
  "<head><script>(" +
    exerciseConnected.toString() +
    ")(" +
    JSON.stringify(catalogs).replaceAll("<", "\\u003c") +
    "," +
    waitFor.toString() +
    "," +
    frameReady.toString() +
    ")</script>",
);
function resultGate(schedule = setTimeout, cancel = clearTimeout) {
  const { promise, resolve } = Promise.withResolvers();
  let phase = "launch";
  const expired = () => finish("FAILED_deadline-" + phase);
  let timer = schedule(expired, 30000);
  function finish(value) {
    if (phase === "closed") return;
    cancel(timer);
    resolve(value.startsWith("PASS_") && phase !== "reload"
      ? "FAILED_missing-reload" : value);
    phase = "closed";
  }
  function advance(next) {
    if (next === "frame" && phase === "launch") phase = next;
    else if (next === "start" && phase === "frame") {
      cancel(timer);
      phase = next;
      timer = schedule(expired, 35000);
    } else if (next === "reload" && phase === "start") phase = next;
    else finish("FAILED_phase-" + next);
  }
  return { id: randomUUID(), advance, finish, promise };
}

// A reload cannot grant extra time. A late success cannot hide a timeout.
const timers = new Map();
const testGate = resultGate(
  (fn, ms) => timers.set(ms, fn) && ms,
  (id) => timers.delete(id),
);
testGate.advance("frame");
const launch = timers.get(30000);
assert.ok(launch);
testGate.advance("start");
assert.ok(!timers.has(30000));
const deadline = timers.get(35000);
testGate.advance("reload");
assert.equal(timers.get(35000), deadline);
deadline();
testGate.finish("PASS_760");
assert.equal(await testGate.promise, "FAILED_deadline-reload");
assert.equal(timers.size, 0);
const incomplete = resultGate();
incomplete.advance("frame");
incomplete.advance("start");
incomplete.finish("PASS_760");
assert.equal(await incomplete.promise, "FAILED_missing-reload");

// Hold only the outer load event. The async result script does not block
// DOMContentLoaded, frame startup, or the real navigation on reload.
let gate;
const server = createServer(async (req, res) => {
  const viewport = req.url.match(/^\/frame\/(\d{3,4})\/(\d{3})\?([a-f0-9-]+)$/);
  const phase = req.url.match(/^\/phase\/([a-f0-9-]+)\/(start|reload)$/);
  if (req.method === "POST" && phase && phase[1] === gate?.id) {
    gate.advance(phase[2]);
    res.writeHead(204).end();
    return;
  }
  const done = req.url.match(
    /^\/done\/([a-f0-9-]+)\/((?:PASS|FAILED)_[\w-]+)$/,
  );
  if (req.method === "POST" && done && done[1] === gate?.id) {
    gate.finish(done[2]);
    res.writeHead(204).end();
    return;
  }
  if (gate && req.url === "/result/" + gate.id) {
    res.setHeader("Content-Type", "text/javascript");
    const value = await gate.promise;
    return res.end(
      "document.body.textContent=" + JSON.stringify("FRONTEND_CHECK_" + value),
    );
  }
  if (viewport && viewport[3] === gate?.id) {
    gate.advance("frame");
    res.setHeader("Content-Type", "text/html; charset=utf-8");
    return res.end(
      '<!doctype html><body><iframe style="border:0" width="' +
        viewport[1] +
        '" height="' +
        viewport[2] +
        '" src="' +
        (viewport[1] === "1000" ? "/connected" : "/") +
        '"></iframe><script async src="/result/' +
        viewport[3] +
        '"></script></body>',
    );
  }
  if (req.url === "/connected") {
    res.setHeader("Content-Type", "text/html; charset=utf-8");
    return res.end(connected);
  }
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
  for (const width of [760, 1220, 814, 610, 507, 380, 1000]) {
    const scale =
      width === 610 || width === 380
        ? 2
        : width === 814 || width === 507
          ? 1.5
          : 1;
    const dir = mkdtempSync(join(tmpdir(), "fourutools-ui-"));
    gate = resultGate();
    try {
      const child = spawn(
        binary,
        [
          "--headless",
          "--disable-gpu",
          "--no-first-run",
          "--disable-background-networking",
          "--disable-background-timer-throttling",
          "--disable-renderer-backgrounding",
          "--disable-backgrounding-occluded-windows",
          "--disable-extensions",
          "--user-data-dir=" + dir,
          "--window-size=1440,940",
          "--force-device-scale-factor=" + scale,
          "--screen-info={1920x1080}",
          "--dump-dom",
          "http://127.0.0.1:" +
            server.address().port +
            "/frame/" +
            width +
            "/" +
            Math.ceil(800 / scale) +
            "?" +
            gate.id,
        ],
        {
          timeout: 75000,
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
      gate.finish("FAILED_browser_closed");
      const result = await gate.promise;
      assert.equal(code, 0, width + "px process exit " + code + " " + result);
      assert.equal(result, "PASS_" + width);
      assert.ok(
        out.includes("<body>FRONTEND_CHECK_PASS_" + width + "</body>"),
        out.match(/FRONTEND_CHECK_(?:PASS|FAILED)_[\w-]+/)?.[0] ||
          "No UI result",
      );
      if (width === 1000)
        console.log(
          "Connected IPC fixtures passed: trust, portable tree, navigation, session changes, failure states and RTL",
        );
      else
        console.log(
          width,
          "CSS px, scale " +
            scale +
            ", 10 offline workspaces, English → Arabic → reload → English passed",
        );
    } finally {
      gate.finish("FAILED_browser_closed");
      gate = undefined;
      rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
    }
  }
} finally {
  server.close();
}
