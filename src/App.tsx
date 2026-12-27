import { useState, useEffect, useRef, useCallback } from "react";
import { version } from "../package.json";
import licenseText from "../LICENSE?raw";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  applyLocale,
  formatDate,
  formatNumber,
  hasMessageKey,
  loadLocale,
  saveLocale,
  t,
} from "./localization";
import {
  Context,
  NeedDevice,
  Preferences,
  Mtp,
  hasApproval,
  FactsGrid,
  Screen,
  Recordings,
  Wireless,
  Diagnostics,
  type Device,
  type Settings,
  type Facts,
  type Entry,
} from "./workspace";
import { issueOf, readOnce, selection, useDeviceRead } from "./queries";
import { compareSessions } from "./compare";
import { Files, Apps } from "./Managers";
type Snapshot = {
  adbServer: string;
  adbExecutableFound: boolean;
  observation: string;
  error?: { messageKey: string };
  devices: Device[];
};
type Progress = { id: string; done: number; total: number };
const icons: Record<string, string> = {
  overview: "M7 3h10v18H7z M11 18h2",
  files: "M3 6h7l2 2h9v12H3z M3 11h18",
  backup: "M6 17H4V5h16v12h-2 M12 21V10m-4 4 4-4 4 4",
  apps: "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
  screen: "M3 4h18v13H3z M12 17v4 M8 21h8",
  diagnostics: "M2 12h5l3-8 4 16 3-8h5",
  wireless: "M2 8q10-9 20 0 M5 12q7-6 14 0 M9 16q3-3 6 0 M12 20h.1",
  history: "M4 9a9 9 0 1 1 0 7 M4 4v5h5 M12 7v6l4 2",
  settings: "M3 6h18 M3 12h18 M3 18h18 M7 4v4 M17 10v4 M10 16v4",
  about: "M12 3a9 9 0 1 0 .1 0 M12 11v6 M12 7v.5",
};
function Icon({ name }: { name: string }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24">
      <path d={icons[name]} />
    </svg>
  );
}
export default function App() {
  const [snapshot, snap] = useState<Snapshot>(),
    [selected, select] = useState(""),
    [page, setPage] = useState("overview"),
    [locale, language] = useState(loadLocale),
    [settings, configure] = useState<Settings>({ tools: [], platform: "" }),
    [busy, spin] = useState(false),
    [seen, time] = useState<Date>(),
    [show, reveal] = useState(false);
  const [message, notify] = useState(""),
    [error, fail] = useState(""),
    [jobs, history] = useState<Entry[]>([]),
    [backupsOnly, filterHistory] = useState(false),
    [backupJobs, backupHistory] = useState<Entry[]>([]),
    [progress, tick] = useState<Progress>(),
    [trustIssue, setTrustIssue] = useState(false),
    [discovered, setDiscovered] = useState(false),
    [configured, setConfigured] = useState(false);
  const invalidate = useCallback(() => setTrustIssue(true), []);
  const settingsSequence = useRef(0);
  const historySequence = useRef(0);
  const refreshing = useRef(false);
  // A late settings response must never undo a newer explicit choice.
  const languageChosen = useRef(false);
  const [savingLanguage, setSavingLanguage] = useState(false);
  const stopComparing = useRef(false);
  const [comparing, compareBusy] = useState(false);
  const [comparison, compare] = useState<
    { target: Device; data?: Facts; issue?: string }[]
  >([]);
  async function compareDevices(targets: Device[]) {
    if (comparing) return;
    compareBusy(true);
    const list = targets.slice(0, 8);
    compare(list.map((target) => ({ target })));
    try {
      stopComparing.current = false;
      await compareSessions(
        list,
        ({ deviceId, sessionGeneration }) =>
          readOnce<Facts>("operate", {
            request: {
              kind: "facts",
              target: { deviceId, sessionGeneration },
              data: {},
            },
          }),
        (item) =>
          compare((rows) =>
            rows.map((row) => (row.target === item.target ? item : row)),
          ),
        () => stopComparing.current,
      );
    } finally {
      compareBusy(false);
    }
  }
  const l = (k: string) => t(locale, hasMessageKey(k) ? k : "error.generic");
  const call = useCallback(
    async <T,>(cmd: string, args?: Record<string, unknown>) => {
      try {
        return await invoke<T>(cmd, args);
      } catch (e) {
        fail(typeof e === "string" ? e : "error.generic");
      }
    },
    [],
  );
  const reload = useCallback(async () => {
    const sequence = ++settingsSequence.current;
    const v = await call<Settings>("settings");
    let invalid = false;
    if (v && hasApproval(v, "adb")) {
      try {
        invalid = !(await readOnce<boolean>("verify_tool", { name: "adb" }));
      } catch {
        invalid = true;
      }
    }
    if (sequence !== settingsSequence.current) return;
    setConfigured(true);
    setTrustIssue(!v || invalid);
    if (v) {
      configure(v);
      if (v.locale && !languageChosen.current) language(v.locale);
    }
  }, [call]);
  const loadHistory = useCallback(async () => {
    const sequence = ++historySequence.current;
    const h = await call<Entry[]>("history");
    if (h && sequence === historySequence.current) history(h);
  }, [call]);
  useEffect(() => {
    if (!backupsOnly) return;
    let current = true;
    void call<Entry[]>("history", { backups: true }).then((h) => {
      if (current && h) backupHistory(h);
    });
    return () => {
      current = false;
    };
  }, [jobs, backupsOnly, call]);
  const visibleJobs = backupsOnly ? backupJobs : jobs;
  const refresh = useCallback(
    async (manual = false) => {
      if (refreshing.current) return;
      refreshing.current = true;
      if (manual) spin(true);
      const next = await call<Snapshot>("list_devices");
      if (next) {
        snap(next);
        if (next.observation === "fresh") time(new Date());
        select((id) => selection(id, next.devices));
      } else snap(undefined);
      setDiscovered(true);
      refreshing.current = false;
      spin(false);
    },
    [call],
  );
  useEffect(() => {
    void reload();
    void refresh();
    void loadHistory();
    const timer = setInterval(() => refresh(), 4000);
    const events = [
      listen("job", loadHistory),
      listen("portable-wait", () => fail("portableWait")),
      listen<Progress>("progress", (e) => tick(e.payload)),
    ].map((sub) =>
      sub.catch(() => {
        fail("error.generic");
        return () => {};
      }),
    );
    return () => {
      clearInterval(timer);
      events.forEach((un) => void un.then((fn) => fn()));
    };
  }, [refresh, reload, loadHistory]);
  useEffect(() => {
    applyLocale(locale);
    saveLocale(locale);
  }, [locale]);
  useEffect(() => {
    document.documentElement.dataset.theme = settings.theme || "system";
  }, [settings.theme]);
  const device = snapshot?.devices.find((d) => d.deviceId === selected);
  const key = JSON.stringify([
    selected,
    device?.sessionGeneration,
    device?.freshness,
    device?.state,
  ]);
  const ready =
    device?.state === "authorized" && device.freshness === "current";

  const active = jobs.filter((e) =>
    ["queued", "running", "verifying"].includes(e.status),
  );
  const approved = !trustIssue && hasApproval(settings, "adb");
  const target =
    ready && approved && device
      ? {
          deviceId: device.deviceId,
          sessionGeneration: device.sessionGeneration,
        }
      : undefined;
  const factsQuery = useDeviceRead<Facts>(
    "facts",
    ["overview", "screen", "diagnostics"].includes(page) ? target : undefined,
    invalidate,
    page,
  );
  const facts = factsQuery.data ?? {};
  const factsStatus = factsQuery.loading ? (
    <p role="status">{l("loadingFacts")}</p>
  ) : factsQuery.issue ? (
    <div className="notice" role="alert">
      {l(factsQuery.issue)}
      <button onClick={factsQuery.refresh}>{l("refresh")}</button>
    </div>
  ) : null;
  const scope = page + key;
  const activeScope = useRef({ scope });
  if (activeScope.current.scope !== scope) activeScope.current = { scope };
  const view = activeScope.current;
  useEffect(() => {
    fail("");
    notify("");
    reveal(false);
  }, [scope]);
  const run = async <T,>(kind: string, data: object = {}, warning?: string) => {
    const target = device
      ? {
          deviceId: device.deviceId,
          sessionGeneration: device.sessionGeneration,
        }
      : undefined;
    const host = [
      "connect",
      "pair",
      "inspectRecording",
      "inspectBackup",
      "portableImport",
      "portableBrowse",
      "portableGet",
      "portablePut",
      "portableFolder",
    ].includes(kind);
    fail("");
    notify("");
    let result: T | undefined;
    try {
      result = await invoke<T>("operate", {
        request: {
          kind,
          data,
          target: host ? undefined : target,
          confirmed: !!warning,
        },
      });
      if (activeScope.current === view && result !== undefined && warning)
        notify("done");
    } catch (e) {
      if (activeScope.current === view) fail(issueOf(e));
    }
    await loadHistory();
    return result;
  };

  const online = snapshot?.observation === "fresh";
  const changeLanguage = async () => {
    const next = locale === "ar" ? "en" : "ar";
    languageChosen.current = true;
    language(next);
    setSavingLanguage(true);
    try {
      await call("preference", { key: "locale", value: next });
    } finally {
      setSavingLanguage(false);
    }
  };
  const activity = (e: Entry) => (
    <div className="split row" key={e.id}>
      <div>
        <strong>{l(e.kind)}</strong>
        <small>
          {formatDate(locale, new Date(e.created * 1000))} ·{" "}
          {new Date(e.created * 1000).toLocaleTimeString(locale)} ·{" "}
          {e.id.slice(0, 8)}
        </small>
        {e.count != null && (
          <small>
            {l(
              e.status === "portablePartial" ? "portableVerified" : "itemCount",
            )}{" "}
            · {formatNumber(locale, e.count)}
          </small>
        )}
        {e.issue && e.issue !== e.status && <small>{l(e.issue)}</small>}
      </div>
      <span>{l(e.status)}</span>
      {["queued", "running", "verifying"].includes(e.status) && (
        <>
          {progress?.id === e.id && progress.total > 0 && (
            <span dir="ltr">
              {formatNumber(locale, progress.done)} /{" "}
              {formatNumber(locale, progress.total)}
            </span>
          )}
          <progress
            aria-label={l(e.kind)}
            value={
              progress?.id === e.id && progress.total
                ? progress.done
                : undefined
            }
            max={progress?.total || 1}
          />
          <button onClick={() => call("cancel", { id: e.id })}>
            {l("cancel")}
          </button>
        </>
      )}
    </div>
  );
  const candidates =
    snapshot?.devices.filter(
      (d) => d.state === "authorized" && d.freshness === "current",
    ) || [];
  const first = settings.platform && !settings.welcome && !approved && !device;
  const overview = (
    <>
      {approved && (candidates.length > 1 || comparison.length > 0) && (
        <section>
          <div className="split">
            <h2>{l("compare")}</h2>
            {comparing && (
              <button
                onClick={() => {
                  stopComparing.current = true;
                }}
              >
                {l("stopComparison")}
              </button>
            )}
            <button
              disabled={
                comparing || candidates.length < 2 || candidates.length > 8
              }
              onClick={() => compareDevices(candidates)}
            >
              {l("refresh")}
            </button>
          </div>
          <p>{l("compareHelp")}</p>
          {comparison.map(({ target, data, issue }) => {
            const current = candidates.some(
              (d) =>
                d.deviceId === target.deviceId &&
                d.sessionGeneration === target.sessionGeneration,
            );
            return (
              <div key={target.deviceId} className="row split">
                <button
                  disabled={!current}
                  onClick={() => select(target.deviceId)}
                >
                  <bdi>
                    {target.model || target.product || l("format.deviceName")}
                  </bdi>{" "}
                  · #{target.sessionGeneration} · {target.transportId || "—"}
                </button>
                <span>
                  {!current
                    ? l("stale")
                    : issue
                      ? l(issue)
                      : data
                        ? [
                            ["android", data.android],
                            ["battery", data.battery],
                            ["available", data.available],
                          ]
                            .map(
                              ([k, v]) =>
                                l(String(k)) +
                                " " +
                                (typeof v === "number"
                                  ? formatNumber(locale, v)
                                  : (v ?? "—")),
                            )
                            .join(" · ")
                        : l("queued")}
                </span>
              </div>
            );
          })}
        </section>
      )}
      {device && (
        <section>
          <div className="split">
            <div>
              <h2>
                <bdi>
                  {device.model || device.product || l("format.deviceName")}
                </bdi>
              </h2>
              <p>
                {l(
                  device.freshness === "current"
                    ? "device." + device.state
                    : "device.lastKnownDescription",
                )}
              </p>
            </div>
            <button onClick={() => reveal(!show)}>
              {l(show ? "hide" : "show")}
            </button>
          </div>
          <FactsGrid
            data={{
              "device.id": show ? device.serial : "••••••",
              transport: device.usb
                ? "USB"
                : l(
                    device.serial.includes(":") ||
                      device.serial.includes("._adb-")
                      ? "wireless"
                      : "wired",
                  ),
              "device.transportId": device.transportId ?? null,
              session: device.sessionGeneration,
              compat: l("unknown"),
              product: device.product ?? null,
              seen: seen?.toLocaleString(locale) ?? null,
            }}
          />
        </section>
      )}
      {!ready || !approved ? (
        <NeedDevice />
      ) : (
        <section>
          <div className="split">
            <h2>{l("facts")}</h2>
            <button disabled={factsQuery.loading} onClick={factsQuery.refresh}>
              {l("refresh")}
            </button>
          </div>
          {factsStatus}
          <FactsGrid data={facts} />
        </section>
      )}
      <Mtp summary />
      {first && (
        <details>
          <summary>{l("intro")}</summary>
          <p>{l("description")}</p>
          <ol>
            {["welcomeUsb", "welcomeAdb", "welcomeTrust"].map((k) => (
              <li key={k}>{l(k)}</li>
            ))}
          </ol>
          <p>{l("privacy")}</p>
          <button
            onClick={async () => {
              await call("preference", { key: "welcome", value: "done" });
              await reload();
              setPage("settings");
            }}
          >
            {l("start")}
          </button>
        </details>
      )}
    </>
  );
  return (
    <Context.Provider
      value={{
        l,
        locale,
        settings,
        device,
        server: snapshot?.adbServer,
        ready: !!target,
        target,
        invalidate,
        trustIssue,
        approved,
        detected: snapshot?.adbExecutableFound,
        discovering: !configured || !discovered,
        multiple:
          (snapshot?.devices.filter(
            (d) => d.freshness === "current" && d.state !== "disconnected",
          ).length ?? 0) > 1,
        run,
        call,
        reload,
        setPage,
      }}
    >
      <aside>
        <div className="brand" dir="ltr">
          <i>4</i>4uTools
        </div>
        <nav aria-label={l("navigation")}>
          {Object.keys(icons).map((k) => (
            <button
              key={k}
              aria-current={page === k ? "page" : undefined}
              onKeyDown={(e) => {
                const buttons = Array.from(
                  e.currentTarget.parentElement!.querySelectorAll("button"),
                );
                const index = buttons.indexOf(e.currentTarget);
                const right = locale === "ar" ? -1 : 1;
                const change: Record<string, number> = {
                  ArrowDown: 1,
                  ArrowUp: -1,
                  ArrowRight: right,
                  ArrowLeft: -right,
                  Home: -index,
                  End: buttons.length - 1 - index,
                };
                if (Object.hasOwn(change, e.key)) {
                  e.preventDefault();
                  buttons[
                    (index + change[e.key] + buttons.length) % buttons.length
                  ].focus();
                }
              }}
              onClick={() => {
                setPage(k);
                requestAnimationFrame(() =>
                  document.getElementById("workspace-title")?.focus(),
                );
              }}
            >
              <Icon name={k} />
              {l("nav." + k)}
              {k === "history" && active.length > 0 && (
                <b>{formatNumber(locale, active.length)}</b>
              )}
            </button>
          ))}
        </nav>
        <footer>
          <span className={online ? "led" : "led off"} />
          {l(online ? "ready" : "waiting")}
          <small>{l("local")}</small>
        </footer>
      </aside>
      <main>
        <header>
          <label>
            {l("device.active")}{" "}
            <select value={selected} onChange={(e) => select(e.target.value)}>
              <option value="">{l("device.noneSelected")}</option>
              {snapshot?.devices.map((d) => (
                <option key={d.deviceId} value={d.deviceId}>
                  {d.model || d.product || l("format.deviceName")} · #
                  {formatNumber(locale, d.sessionGeneration)} ·{" "}
                  {d.transportId || "—"} ·{" "}
                  {l(
                    d.freshness === "current"
                      ? "short." + d.state
                      : "device.lastKnown",
                  )}
                </option>
              ))}
            </select>
          </label>
          <div className="actions">
            <button disabled={busy} onClick={() => refresh(true)}>
              {l(busy ? "action.scanning" : "refresh")}
            </button>
            <button disabled={savingLanguage} onClick={changeLanguage}>
              {l(locale === "ar" ? "language.english" : "language.arabic")}
            </button>
          </div>
        </header>
        <article>
          <h1 id="workspace-title" tabIndex={-1}>
            {l("nav." + page)}
          </h1>
          {snapshot?.error && (
            <div role="alert" className="notice">
              {l(snapshot.error.messageKey)}
            </div>
          )}
          {(error || message) && (
            <div
              role={error ? "alert" : "status"}
              className={"split notice " + (error ? "warn" : "")}
            >
              <span>{l(error || message)}</span>
              <button
                aria-label={l("close")}
                onClick={() => {
                  fail("");
                  notify("");
                }}
              >
                ×
              </button>
            </div>
          )}
          {active.length > 0 && (page !== "history" || backupsOnly) && (
            <section aria-live="polite">{active.map(activity)}</section>
          )}
          <div
            key={page === "files" || page === "overview" ? page : scope}
            className="workspace"
          >
            {page === "overview" ? (
              overview
            ) : page === "settings" ? (
              <Preferences />
            ) : page === "wireless" ? (
              <Wireless />
            ) : page === "history" ? (
              <section>
                <p>{l("historyNote")}</p>
                <label>
                  <input
                    type="checkbox"
                    checked={backupsOnly}
                    onChange={(e) => filterHistory(e.target.checked)}
                  />
                  {l("backupHistory")}
                </label>
                {visibleJobs.length ? visibleJobs.map(activity) : l("idle")}
              </section>
            ) : page === "about" ? (
              <section>
                <h2 dir="ltr">4uTools · {version}</h2>
                <details>
                  <summary>{l("projectLicense")}</summary>
                  <pre lang="en" dir="ltr">
                    {licenseText}
                  </pre>
                  <p>{l("externalTerms")}</p>
                </details>
                {[
                  "aboutNote",
                  "privacy",
                  "toolsInfo",
                  "adbHelp",
                  "linuxUsb",
                  "linux",
                ].map((k) => (
                  <p key={k}>{l(k)}</p>
                ))}
                <code>
                  developer.android.com/tools · github.com/Genymobile/scrcpy
                </code>
                <h2>{l("evidenceTitle")}</h2>
                <p>{l("evidenceNote")}</p>
                {settings.evidence?.map((e, i) => (
                  <div className="row split" key={i}>
                    <div>
                      <strong>{l(e.capability)}</strong>
                      <small dir="ltr">
                        {e.manufacturer} {e.model} · Android {e.android} ·{" "}
                        {e.transport} · {e.environment}
                      </small>
                    </div>
                    <span>{l("level." + e.level)}</span>
                  </div>
                ))}
              </section>
            ) : page === "files" || page === "backup" ? (
              <>
                {page === "files" && <Mtp />}
                <Files key={key} backup={page === "backup"} />
              </>
            ) : page === "diagnostics" ? (
              <>
                {factsStatus}
                {factsQuery.data && (
                  <section>
                    <FactsGrid data={facts} />
                  </section>
                )}
                <Diagnostics facts={facts} />
              </>
            ) : page === "screen" ? (
              <>
                {factsStatus}
                {!target ? (
                  <NeedDevice />
                ) : (
                  factsQuery.data && (
                    <Screen facts={facts} refresh={factsQuery.refresh} />
                  )
                )}
                <Recordings />
              </>
            ) : !target ? (
              <NeedDevice />
            ) : (
              <Apps />
            )}
          </div>
        </article>
      </main>
    </Context.Provider>
  );
}
