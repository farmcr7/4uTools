// Browser-only IPC contract fixtures. The real-device Rust probes are separate.
// Nothing in this module is included in the application or the offline checks.
export async function exerciseConnected(catalogs, waitFor, frameReady) {
  let step = "bootstrap",
    lang = "en";
  const report = (result) =>
    fetch("/done/" + parent.location.search.slice(1) + "/" + result, {
      method: "POST",
    });
  const text = () => document.querySelector("article")?.innerText || "";
  const has = (key) => text().includes(catalogs[lang][key]);
  const check = (condition) => {
    if (!condition) throw Error(step);
  };
  async function until(label, condition) {
    step = label;
    await waitFor(() => (condition() ? "" : label));
  }
  const click = (key) => {
    const button = [...document.querySelectorAll("article button")].find(
      (b) => b.innerText.trim() === catalogs[lang][key] && !b.disabled,
    );
    check(button);
    button.click();
  };
  const navigate = async (name) => {
    step = "navigate-" + name;
    const title = catalogs[lang]["nav." + name];
    const button = [...document.querySelectorAll("nav button")].find(
      (b) => b.textContent.trim() === title,
    );
    check(button);
    button.click();
    await until(step, () => document.querySelector("h1")?.innerText === title);
  };
  const device = (id, generation, state = "authorized") => ({
    deviceId: id,
    sessionGeneration: generation,
    state,
    freshness: "current",
    model: "Fixture " + id,
    serial: "fixture",
    usb: true,
  });
  const tool = {
    name: "adb",
    path: "fixture/adb",
    hash: "1".repeat(64),
    source: "fixture",
    license: "fixture",
    signed: null,
    companions: {},
    version: "fixture",
  };
  const entry = (key, name, copy = false) => ({
    name,
    key,
    copy,
    size: 0,
    dir: true,
  });
  const row = (name) => [
    { name, system: false, version: "173", source: "test.store" },
  ];
  const resumed = sessionStorage.getItem("saved-tool") === "yes";
  const delayed = Promise.withResolvers();
  const calls = [];
  let devices = [device("A", 1)],
    trusted = resumed,
    detected = true,
    mode = "late",
    portable = "ok",
    approvals = 0;
  let illegal = false,
    verified = 0;
  window.__TAURI_INTERNALS__ = {
    transformCallback: () => 1,
    async invoke(cmd, args) {
      if (cmd === "plugin:event|listen") return 1;
      if (cmd === "history") return [];
      if (cmd === "settings")
        return { platform: "windows", tools: trusted ? [tool] : [] };
      if (cmd === "preference") return null;
      if (cmd === "list_devices")
        return {
          adbServer: "available",
          observation: "fresh",
          adbExecutableFound: detected,
          devices,
        };
      if (cmd === "candidate") return tool;
      if (cmd === "approve" && args.tool.hash === tool.hash) {
        trusted = true;
        approvals++;
        return tool;
      }
      if (cmd === "verify_tool") {
        verified++;
        return trusted;
      }
      if (cmd === "portable_roots") {
        if (portable === "error") throw "unsupported";
        return {
          rows: portable === "lost" ? [] : [entry("d", "USB fixture")],
          write: false,
        };
      }
      if (cmd === "operate") {
        const { kind, target, data } = args.request;
        if (kind === "portableBrowse" && !target) {
          calls.push("mtp" + data.keys.length);
          if (portable === "denied") throw "restricted";
          if (data.keys.join("/") === "d")
            return {
              rows: portable === "locked" ? [] : [entry("s", "Internal")],
              write: false,
            };
          if (data.keys.join("/") === "d/s")
            return { rows: [entry("f", "Camera fixture", true)], write: false };
        }
        const match = devices.find(
          (d) =>
            d.deviceId === target?.deviceId &&
            d.sessionGeneration === target?.sessionGeneration,
        );
        if (
          trusted &&
          match?.state === "authorized" &&
          !args.request.confirmed
        ) {
          calls.push(kind + target.deviceId + target.sessionGeneration);
          if (kind === "facts")
            return { model: "Connected fixture", api: "34" };
          if (kind === "browse" && data.path === "")
            return [{ path: "Shared fixture", dir: true, size: 0 }];
          if (kind === "packages") {
            if (mode === "late") return delayed.promise;
            if (mode === "empty") return [];
            if (mode === "error") throw "execution";
            if (mode === "changed") throw "integrity";
            return row("fixture." + target.deviceId + target.sessionGeneration);
          }
        }
      }
      illegal = true;
      throw "invalid";
    },
  };
  const refresh = () =>
    document.querySelector("header .actions button").click();
  const count = (k) => calls.filter((v) => v === k).length;
  try {
    await frameReady(resumed);
    if (resumed) {
      lang = "ar";
      mode = "ok";
      await until(
        "approved-startup",
        () =>
          text().includes("Connected fixture") &&
          document.documentElement.dir === "rtl",
      );
      check(count("factsA1") === 1 && !has("setupAdb") && !approvals);
      await navigate("apps");
      await until("trusted-inventory", () => text().includes("fixture.A1"));
      check(
        count("packagesA1") === 1 && verified === 1 && !approvals && !illegal,
      );
      await report("PASS_" + innerWidth);
      return;
    }
    await until(
      "discover",
      () => has("setupAdb") && text().includes("Fixture A"),
    );
    await navigate("files");
    await until("automatic-storage", () => text().includes("Camera fixture"));
    check(text().includes("USB fixture") && text().includes("Internal"));
    check(
      count("mtp1") === 1 && count("mtp2") === 1 && !calls.includes("browseA1"),
    );
    for (const [state, label] of [
      ["locked", "noStorage"],
      ["denied", "portableDenied"],
      ["lost", "noPortable"],
      ["error", "portableUnavailable"],
    ]) {
      portable = state;
      click("checkPortable");
      await until(state, () => has(label));
      check(!text().includes("Camera fixture"));
    }
    check(count("mtp2") === 1);
    await navigate("apps");
    await until("unapproved", () => has("setupAdb"));
    check(!count("packagesA1") && !approvals);
    detected = false;
    refresh();
    await until("missing", () => has("error.adbExecutableMissing"));
    detected = true;
    refresh();
    await until("detected", () => has("setupAdb"));
    click("detect");
    await until(
      "exact-tool",
      () => text().includes(tool.path) && text().includes(tool.hash),
    );
    check(!approvals);
    click("approve");
    await until(
      "pending",
      () => has("loadingPackages") && count("packagesA1") === 1,
    );
    await navigate("history");
    await navigate("apps");
    await until("rejoin", () => has("loadingPackages"));
    check(approvals === 1 && count("packagesA1") === 1);
    mode = "ok";
    devices = [device("A", 1), device("B", 2)];
    refresh();
    const picker = document.querySelector("header select");
    await until("multiple", () => picker.options.length === 3);
    picker.value = "B";
    picker.dispatchEvent(new Event("change", { bubbles: true }));
    await until("switch", () => text().includes("fixture.B2"));
    delayed.resolve(row("fixture.old"));
    await new Promise((r) => setTimeout(r, 60));
    check(
      !text().includes("fixture.old") &&
        text().includes("test.store") &&
        text().includes("173"),
    );
    check(count("packagesA1") === 1 && count("packagesB2") === 1);
    for (const state of ["offline", "unauthorized", "disconnected"]) {
      devices = [device("B", 2, state)];
      refresh();
      await until(state, () => has("device." + state));
      check(!text().includes("fixture.B2"));
    }
    devices = [device("B", 3)];
    refresh();
    await until("new-generation", () => text().includes("fixture.B3"));
    check(count("packagesB3") === 1 && !text().includes("fixture.B2"));
    devices = [{ ...device("B", 3), freshness: "last_known" }];
    refresh();
    await until("last-known", () => has("device.lastKnownDescription"));
    check(!text().includes("fixture.B3"));
    devices = [];
    refresh();
    await until("empty-server", () => has("noAdbDevice"));
    devices = [device("B", 3, "disconnected"), device("C", 3)];
    refresh();
    await until("reconnect", () => text().includes("fixture.C3"));
    check(approvals === 1);
    mode = "empty";
    click("refresh");
    await until("empty", () => has("noPackages"));
    mode = "error";
    click("refresh");
    await until("error", () => has("execution"));
    check(!has("noPackages"));
    portable = "ok";
    await navigate("files");
    await until(
      "both-transports",
      () =>
        text().includes("Shared fixture") && text().includes("Camera fixture"),
    );
    await navigate("backup");
    await until(
      "backup",
      () => text().includes("Shared fixture") && count("browseC3") === 2,
    );
    await navigate("overview");
    await until("facts", () => text().includes("Connected fixture"));
    await navigate("diagnostics");
    await until("diagnostics", () => text().includes("Connected fixture"));
    await navigate("screen");
    await until("screen", () => count("factsC3") === 3 && !has("loadingFacts"));
    mode = "ok";
    await navigate("apps");
    await until("return", () => text().includes("fixture.C3"));
    const reads = calls.length;
    document.querySelector("header .actions button:last-child").click();
    lang = "ar";
    await until(
      "rtl",
      () => document.documentElement.dir === "rtl" && has("inventoryTitle"),
    );
    check(text().includes("fixture.C3") && calls.length === reads);
    mode = "changed";
    click("refresh");
    await until("integrity", () => has("integrity"));
    check(!text().includes("fixture.C3") && !illegal);
    sessionStorage.setItem("saved-tool", "yes");
    location.reload();
  } catch {
    await report("FAILED_connected-" + step);
  }
}
