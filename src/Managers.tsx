import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import {
  useWorkspace,
  Mtp,
  NeedDevice,
  FactsGrid,
  hasApproval,
  ToolSetup,
} from "./workspace";
import { formatNumber } from "./localization";
type FileRow = {
  path: string;
  dir: boolean;
  size: number;
  conflict?: boolean;
  alternative?: string | null;
};
type Plan = {
  items: FileRow[];
  token: string;
  mode: string;
  root: string;
  remote: string;
};
export function Files({ backup }: { backup: boolean }) {
  const { ready, l, locale, run } = useWorkspace();
  const [path, setPath] = useState(""),
    [files, list] = useState<FileRow[]>(),
    [inspected, showBackup] = useState<FileRow[]>(),
    [selected, select] = useState<string[]>([]),
    [plan, preview] = useState<Plan>(),
    [retryMode, retry] = useState<string>(),
    [policy, choosePolicy] = useState(""),
    [receipt, record] = useState<{ count: number; skipped: number }>(),
    [busy, wait] = useState(false);
  useEffect(() => {
    if (!plan) return;
    return () => {
      void invoke("discard_plan", { token: plan.token }).catch(() => {
        /* Backend expiry still applies on shutdown. */
      });
    };
  }, [plan]);
  async function browse(folder: string) {
    retry(undefined);
    wait(true);
    const rows = await run<FileRow[]>("browse", { path: folder });
    if (rows) {
      setPath(folder);
      select([]);
      list(
        rows.sort(
          (a, b) =>
            Number(b.dir) - Number(a.dir) ||
            a.path.localeCompare(b.path, locale),
        ),
      );
    }
    wait(false);
  }
  async function prepare(mode: string) {
    wait(true);
    retry(undefined);
    choosePolicy("");
    record(undefined);
    preview(await run<Plan>("plan", { path, mode, selected }));
    wait(false);
  }
  async function apply() {
    if (!plan) return;
    wait(true);
    const result = await run<{ count: number; skipped: number }>(
      "apply",
      { mode: plan.mode, token: plan.token, policy },
      l(plan.mode) +
        "\n" +
        plan.root +
        "\n" +
        plan.remote +
        "\n" +
        l("transferWarn"),
    );
    preview(undefined);
    if (result) {
      record(result);
      await browse(path);
    } else retry(plan.mode);
    wait(false);
  }
  const conflict = plan?.items.some((e) => e.conflict);
  return (
    <>
      {!backup && <Mtp />}
      {backup && (
        <section>
          <div className="split">
            <h2>{l("inspectBackup")}</h2>
            <button
              disabled={busy}
              onClick={async () => {
                wait(true);
                showBackup(undefined);
                const result = await run<{ items: FileRow[] }>("inspectBackup");
                showBackup(result?.items);
                wait(false);
              }}
            >
              {l("chooseBackup")}
            </button>
          </div>
          {inspected && (
            <>
              <p role="status">
                {l("backupChecked")} · {formatNumber(locale, inspected.length)}
              </p>
              <div className="scroll">
                {inspected.map((e) => (
                  <div key={e.path} className="row split">
                    <bdi>{e.path}</bdi>
                    <span>
                      {e.dir ? l("directory") : formatNumber(locale, e.size)}
                    </span>
                  </div>
                ))}
              </div>
            </>
          )}
        </section>
      )}
      {!ready ? (
        <NeedDevice />
      ) : (
        <section>
          <p>{l(backup ? "backupNote" : "storageNote")}</p>
          {busy && <p role="status">{l("running")}</p>}
          {receipt && (
            <p className="notice" role="status">
              {l("itemCount")} · {formatNumber(locale, receipt.count)} —{" "}
              {l("skipped")} · {formatNumber(locale, receipt.skipped)}
            </p>
          )}
          {plan ? (
            <>
              <h2>
                {l(plan.mode)} · {formatNumber(locale, plan.items.length)}
              </h2>
              <code>
                {plan.root} {["pull", "backup"].includes(plan.mode) ? "←" : "→"}{" "}
                {plan.remote}
              </code>
              <div className="scroll">
                {plan.items.map((e) => (
                  <div className="split row" key={e.path}>
                    <bdi>{e.path}</bdi>
                    {e.conflict && policy === "keepBoth" && (
                      <bdi>→ {e.alternative}</bdi>
                    )}
                    <strong>
                      {e.conflict
                        ? l("exists")
                        : e.dir
                          ? l("directory")
                          : formatNumber(locale, e.size)}
                    </strong>
                  </div>
                ))}
              </div>
              {conflict && (
                <fieldset disabled={busy}>
                  <legend>{l("resolve")}</legend>
                  {["skipExisting", "keepBoth", "overwrite"].map((k) => (
                    <label key={k} className="tool">
                      <input
                        type="radio"
                        name="policy"
                        value={k}
                        checked={policy === k}
                        disabled={
                          k === "keepBoth" &&
                          plan.items.some((i) => i.conflict && !i.alternative)
                        }
                        onChange={() => choosePolicy(k)}
                      />
                      {l(k)}
                    </label>
                  ))}
                </fieldset>
              )}
              <div className="actions">
                <button disabled={busy} onClick={() => preview(undefined)}>
                  {l("cancel")}
                </button>
                <button
                  className="primary"
                  disabled={busy || (conflict && !policy)}
                  onClick={apply}
                >
                  {l("apply")}
                </button>
              </div>
            </>
          ) : (
            <>
              {retryMode && (
                <div className="notice">
                  <p>{l("retryNote")}</p>
                  <button disabled={busy} onClick={() => prepare(retryMode)}>
                    {l("retryPreview")} · {l(retryMode)}
                  </button>
                </div>
              )}
              <div className="actions">
                <button disabled={busy} onClick={() => browse(path)}>
                  {l(files ? "refresh" : "browse")}
                </button>
                {path && (
                  <button
                    disabled={busy}
                    onClick={() =>
                      browse(path.split("/").slice(0, -1).join("/"))
                    }
                  >
                    {l("back")}
                  </button>
                )}
                {(!backup ? ["push", "folder"] : ["restore"]).map((k) => (
                  <button key={k} disabled={busy} onClick={() => prepare(k)}>
                    {l(k)}
                  </button>
                ))}
                <button
                  className="primary"
                  disabled={!selected.length || busy}
                  onClick={() => prepare(backup ? "backup" : "pull")}
                >
                  {l(backup ? "backup" : "pull")} (
                  {formatNumber(locale, selected.length)})
                </button>
              </div>
              <code>/sdcard/{path}</code>
              {files && (
                <div className="scroll">
                  <table>
                    <thead>
                      <tr>
                        <th>
                          <input
                            type="checkbox"
                            aria-label={l("all")}
                            disabled={busy || !files.length}
                            checked={
                              !!files.length && selected.length === files.length
                            }
                            onChange={(e) =>
                              select(
                                e.target.checked
                                  ? files.map((f) => f.path)
                                  : [],
                              )
                            }
                          />
                        </th>
                        <th>{l("name")}</th>
                        <th>{l("bytes")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {files.map((f) => {
                        const name = f.path.split("/").at(-1);
                        return (
                          <tr key={f.path}>
                            <td>
                              <input
                                type="checkbox"
                                disabled={busy}
                                aria-label={name}
                                checked={selected.includes(f.path)}
                                onChange={(e) =>
                                  select(
                                    e.target.checked
                                      ? [...selected, f.path]
                                      : selected.filter((v) => v !== f.path),
                                  )
                                }
                              />
                            </td>
                            <td>
                              {f.dir ? (
                                <button
                                  className="link"
                                  disabled={busy}
                                  onClick={() => browse(f.path)}
                                >
                                  ▰ <bdi>{name}</bdi>
                                </button>
                              ) : (
                                <bdi>{name}</bdi>
                              )}
                            </td>
                            <td>
                              {f.dir ? "—" : formatNumber(locale, f.size)}
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                  {!files.length && <p>{l("empty")}</p>}
                </div>
              )}
            </>
          )}
        </section>
      )}
    </>
  );
}
type AppRow = {
  name: string;
  system: boolean;
  version?: string;
  source?: string;
};
type Details = {
  disabled: boolean;
  label: string | null;
  versionName: string | null;
  targetSdk: string | null;
};
export function Apps() {
  const { l, run, settings } = useWorkspace();
  const canInstall = hasApproval(settings, "aapt2");
  const [items, set] = useState<AppRow[]>(),
    [search, query] = useState(""),
    [filter, change] = useState("all"),
    [reverse, sort] = useState(false),
    [focus, show] = useState<AppRow>(),
    [details, info] = useState<Details>(),
    [busy, wait] = useState(false);
  async function load() {
    wait(true);
    show(undefined);
    info(undefined);
    set(await run<AppRow[]>("packages"));
    wait(false);
  }
  async function inspect(row: AppRow) {
    wait(true);
    show(row);
    info(undefined);
    info(await run<Details>("details", { name: row.name }));
    wait(false);
  }
  async function action(kind: string) {
    const update = kind === "update";
    const name = kind === "install" ? "" : focus?.name;
    wait(true);
    const ok = await run(
      update ? "install" : kind,
      { name, update, version: focus?.version },
      l(kind) + " " + (name || "") + "\n" + l("danger"),
    );
    if (ok !== undefined) await load();
    else {
      set(undefined);
      show(undefined);
      info(undefined);
    }
    wait(false);
  }
  const rows = items
    ?.filter(
      (p) =>
        p.name.toLowerCase().includes(search.toLowerCase()) &&
        (filter === "all" || p.system === (filter === "system")),
    )
    .sort((a, b) => a.name.localeCompare(b.name) * (reverse ? -1 : 1));
  return (
    <section>
      <p>{l("appsNote")}</p>
      {busy && <p role="status">{l("running")}</p>}
      {!canInstall && <ToolSetup name="aapt2" />}
      <div className="actions">
        <button disabled={busy} onClick={load}>
          {l("packages")}
        </button>
        <button
          className="primary"
          disabled={busy || !canInstall}
          onClick={() => action("install")}
        >
          {l("install")}
        </button>
        <input
          type="search"
          value={search}
          placeholder={l("search")}
          aria-label={l("search")}
          onChange={(e) => query(e.target.value)}
        />
        <select
          aria-label={l("nav.apps")}
          value={filter}
          onChange={(e) => change(e.target.value)}
        >
          {["all", "user", "system"].map((k) => (
            <option key={k} value={k}>
              {l(k)}
            </option>
          ))}
        </select>
      </div>
      {focus && details && (
        <div className="notice">
          <strong dir="ltr">{focus.name}</strong>
          <FactsGrid
            data={{
              label: details.label,
              versionName: details.versionName,
              targetSdk: details.targetSdk,
            }}
          />
          {!focus.system && (
            <div className="actions">
              {[
                "update",
                details.disabled ? "enable" : "disable",
                "uninstall",
              ].map((k) => (
                <button
                  className={k === "uninstall" ? "danger" : ""}
                  disabled={busy || (k === "update" && !canInstall)}
                  key={k}
                  onClick={() => action(k)}
                >
                  {l(k)}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
      {rows && (
        <div className="scroll">
          <table>
            <thead>
              <tr>
                <th>
                  <button className="link" onClick={() => sort(!reverse)}>
                    {l("name")} {reverse ? "↓" : "↑"}
                  </button>
                </th>
                <th>{l("code")}</th>
                <th>{l("source")}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((p) => (
                <tr key={p.name}>
                  <td>
                    <button
                      className="link"
                      disabled={busy}
                      onClick={() => inspect(p)}
                    >
                      <bdi>{p.name}</bdi>
                    </button>
                    <small>{l(p.system ? "system" : "user")}</small>
                  </td>
                  <td>{p.version || "—"}</td>
                  <td>{p.source || "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {!rows.length && <p>{l("empty")}</p>}
        </div>
      )}
    </section>
  );
}
