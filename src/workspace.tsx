import { createContext, useContext, useState } from "react";
import { formatNumber, type Locale } from "./localization";
export type Tool = {
  name: string;
  path: string;
  hash: string;
  source: string;
  license: string;
  signed: boolean | null;
  companions: Record<string, string>;
  version: string;
};
export type Settings = {
  evidence?: {
    manufacturer: string;
    model: string;
    android: string;
    transport: string;
    capability: string;
    level: string;
    environment: string;
  }[];
  tools: Tool[];
  theme?: string;
  channel?: string;
  locale?: Locale;
  welcome?: string;
  backup?: string;
  platform: string;
};
export type Device = {
  deviceId: string;
  serial: string;
  sessionGeneration: number;
  state: string;
  freshness: string;
  model?: string;
  product?: string;
  transportId?: string;
  usb: boolean;
};
export type Facts = Record<string, string | number | null>;
export type Entry = {
  issue?: string | null;
  count?: number | null;
  id: string;
  kind: string;
  status: string;
  created: number;
};
export type Workspace = {
  l: (key: string) => string;
  locale: Locale;
  settings: Settings;
  device?: Device;
  ready: boolean;
  server?: string;
  run: <T>(
    kind: string,
    data?: object,
    prompt?: string,
  ) => Promise<T | undefined>;
  call: <T>(
    cmd: string,
    args?: Record<string, unknown>,
  ) => Promise<T | undefined>;
  reload: () => Promise<void>;
  setPage: (v: string) => void;
};
export const Context = createContext<Workspace | null>(null);
export function useWorkspace() {
  return useContext(Context)!;
}
export function FactsGrid({ data }: { data: Facts }) {
  const { l, locale } = useWorkspace();
  return (
    <dl>
      {Object.entries(data).map(([k, v]) => (
        <div key={k}>
          <dt>{l(k)}</dt>
          <dd dir="auto">
            {v == null
              ? l("device.notReported")
              : typeof v === "number"
                ? ["charge", "health"].includes(k)
                  ? l(
                      v >= 2 && v <= (k === "health" ? 7 : 5)
                        ? k + v
                        : "unknown",
                    )
                  : formatNumber(locale, v)
                : v}
          </dd>
        </div>
      ))}
    </dl>
  );
}
export function NeedDevice() {
  const { l, device, settings, setPage } = useWorkspace();
  return (
    <section>
      <h2>
        {device
          ? device.state === "authorized" && device.freshness === "current"
            ? l("setupAdb")
            : l(
                device.freshness === "current"
                  ? "device." + device.state
                  : "device.lastKnown",
              )
          : l("device.waiting")}
      </h2>
      <p>{l("adbHelp")}</p>
      <p>{l("linuxUsb")}</p>
      {settings.platform === "linux" && <p>{l("linux")}</p>}
      <button className="primary" onClick={() => setPage("settings")}>
        {l("nav.settings")}
      </button>
    </section>
  );
}
type PortableEntry = {
  name: string;
  key: string;
  dir: boolean;
  copy: boolean;
  size: number;
};
type PortablePage = { rows: PortableEntry[]; write: boolean };
export function Mtp() {
  const { l, call, locale, run } = useWorkspace();
  const [destination, setDestination] = useState("");
  const [pending, setPending] = useState(false);
  const [count, setCount] = useState<number>();
  const [page, setList] = useState<PortablePage>();
  const [trail, setTrail] = useState<PortableEntry[]>([]);
  const [keepBoth, keep] = useState(false);
  async function browse(next: PortableEntry[]) {
    setPending(true);
    try {
      const data = await run<PortablePage>("portableBrowse", {
        keys: next.map((n) => n.key),
      });
      setList(data);
      setTrail(data ? next : []);
    } finally {
      setPending(false);
    }
  }
  async function transfer(action: string, next = trail) {
    setPending(true);
    setDestination("");
    try {
      const result = await run<{ destination: string }>(
        action,
        { keys: next.map((n) => n.key), keepBoth },
        l("portableTreeWarn"),
      );
      if (result) setDestination(result.destination);
      else {
        setList(undefined);
        setTrail([]);
      }
    } finally {
      setPending(false);
    }
  }
  return (
    <section aria-busy={pending}>
      <div>
        <h2>{l("mtpTitle")}</h2>
        <p>{l("mtpHelp")}</p>
        <p>{l("portableWarn")}</p>
        {destination && <code dir="auto">{destination}</code>}
      </div>
      <div className="actions">
        <button
          disabled={pending}
          onClick={async () => {
            setPending(true);
            try {
              setCount(await call<number>("portable_count"));
            } finally {
              setPending(false);
            }
          }}
        >
          {l("checkPortable")}
        </button>
        {count !== undefined && (
          <span role="status">
            {l("portable")} · {formatNumber(locale, count)}
          </span>
        )}
        <button
          disabled={pending}
          onClick={async () => {
            setPending(true);
            setDestination("");
            const result = await run<{ destination: string }>(
              "portableImport",
              {},
              l("portableWarn"),
            );
            setDestination(result?.destination || "");
            setPending(false);
          }}
        >
          {l("portableImport")}
        </button>
        <button disabled={pending} onClick={() => call("open_mtp")}>
          {l("mtp")}
        </button>
        <button disabled={pending} onClick={() => browse([])}>
          {l("portableBrowse")}
        </button>
      </div>
      {pending && <p role="status">{l("running")}</p>}
      {page && (
        <>
          <p>{l("portableTreeWarn")}</p>
          <div className="actions">
            <button
              disabled={pending || !trail.length}
              onClick={() => browse(trail.slice(0, -1))}
            >
              {l("portableUp")}
            </button>
            <button disabled={pending} onClick={() => browse(trail)}>
              {l("portableRefresh")}
            </button>
            <bdi>{trail.map((n) => n.name).join(" / ")}</bdi>
          </div>
          {trail.length >= 2 &&
            (page.write ? (
              <div className="actions">
                {["portablePut", "portableFolder"].map((k) => (
                  <button
                    key={k}
                    disabled={pending}
                    onClick={() => transfer(k)}
                  >
                    {l(k)}
                  </button>
                ))}
              </div>
            ) : (
              <p>{l("portableRead")}</p>
            ))}
          {page.rows.some((n) => n.copy) && (
            <label>
              <input
                type="checkbox"
                checked={keepBoth}
                disabled={pending}
                onChange={(e) => keep(e.target.checked)}
              />
              {l("portableKeep")}
            </label>
          )}
          {!page.rows.length && <p role="status">{l("portableEmpty")}</p>}
          {page.rows.map((n) => (
            <div key={n.key} className="row split">
              {n.dir ? (
                <button
                  disabled={pending}
                  onClick={() => browse([...trail, n])}
                >
                  <bdi>{n.name}</bdi>
                </button>
              ) : (
                <span>
                  <bdi>{n.name}</bdi> · {formatNumber(locale, n.size)} B
                </span>
              )}
              {n.copy && (
                <button
                  disabled={pending}
                  aria-label={l("portableGet") + " " + n.name}
                  onClick={() => transfer("portableGet", [...trail, n])}
                >
                  {l("portableGet")}
                </button>
              )}
            </div>
          ))}
        </>
      )}
    </section>
  );
}
function Evidence({ tool }: { tool: Tool }) {
  const { l } = useWorkspace();
  return (
    <>
      <p>
        {l(
          !tool.source
            ? "renew"
            : tool.signed == null
              ? "noSignature"
              : tool.signed
                ? "signed"
                : "untrusted",
        )}
      </p>
      <code>
        {tool.path}
        {"\nSHA-256  "}
        {tool.hash}
        {"\n"}
        {tool.source}
        {" · "}
        {tool.license}
        {Object.entries(tool.companions).map(([name, hash]) => (
          <div key={name}>
            <bdi>{name}</bdi> {hash}
          </div>
        ))}
      </code>
    </>
  );
}
export function Preferences() {
  const { l, settings, call, reload } = useWorkspace();
  const [candidate, set] = useState<Tool>();
  const [checked, mark] = useState<Tool>();
  const [checking, verify] = useState("");
  async function select(name: string, custom: boolean) {
    set(await call<Tool>("candidate", { name, custom }));
  }
  async function trust() {
    if (!candidate) return;
    await call("approve", { tool: candidate });
    set(undefined);
    await reload();
  }
  async function save(key: string, value: string) {
    await call("preference", { key, value });
    await reload();
  }
  return (
    <>
      <section>
        <div className="split">
          <label>
            {l("theme")}{" "}
            <select
              value={settings.theme || "system"}
              onChange={(e) => save("theme", e.target.value)}
            >
              {["system", "light", "dark"].map((k) => (
                <option key={k} value={k}>
                  {l(k)}
                </option>
              ))}
            </select>
          </label>
          <button onClick={() => save("backup", "")}>{l("change")}</button>
        </div>
        <p>
          {l("backupPath")} · <bdi>{settings.backup || l("chooseEach")}</bdi>
        </p>
        <label>
          {l("channel")}{" "}
          <select
            value={settings.channel || "stable"}
            onChange={(e) => save("channel", e.target.value)}
          >
            <option value="stable">{l("stable")}</option>
            <option value="preview">{l("previewChannel")}</option>
          </select>
        </label>
        <p>{l("manualUpdate")}</p>
        <code dir="ltr">
          https://github.com/farmcr7/4uTools/releases
          {settings.channel === "preview" ? "" : "/latest"}
        </code>
      </section>
      <section>
        <h2>{l("tools")}</h2>
        <p>{l("toolsInfo")}</p>
        <p>{l("trust")}</p>
        {["adb", "fastboot", "aapt2", "scrcpy"].map((name) => {
          const tool = settings.tools.find((t) => t.name === name);
          return (
            <div key={name} className="tool">
              <div className="split">
                <strong dir="ltr">{name}</strong>
                <div className="actions">
                  {tool && (
                    <button
                      onClick={async () => {
                        await call("revoke", { name });
                        await reload();
                      }}
                    >
                      {l("revoke")}
                    </button>
                  )}
                  <button onClick={() => select(name, false)}>
                    {l("detect")}
                  </button>
                  <button onClick={() => select(name, true)}>
                    {l("choose")}
                  </button>
                </div>
              </div>
              {tool && (
                <>
                  {tool.source && (
                    <div className="actions">
                      <button
                        disabled={!!checking}
                        onClick={async () => {
                          verify(name);
                          mark(undefined);
                          if (await call<boolean>("verify_tool", { name }))
                            mark(tool);
                          verify("");
                        }}
                      >
                        {l(checking === name ? "running" : "verifyTool")}
                      </button>
                      {checked === tool && (
                        <span role="status">{l("verifiedTool")}</span>
                      )}
                    </div>
                  )}
                  {!tool.source && <p role="status">{l("renew")}</p>}
                  <details>
                    <summary dir="ltr">{tool.version}</summary>
                    <Evidence tool={tool} />
                  </details>
                </>
              )}
              {candidate?.name === name && (
                <div className="notice">
                  <Evidence tool={candidate} />
                  <button className="primary" onClick={trust}>
                    {l("approve")}
                  </button>
                </div>
              )}
            </div>
          );
        })}
      </section>
      <section>
        <p>{l("privacy")}</p>
      </section>
    </>
  );
}
export function hasApproval(settings: Settings, name: string) {
  return settings.tools.some((t) => t.name === name && !!t.source);
}
export function ToolSetup({ name }: { name: string }) {
  const { l, setPage } = useWorkspace();
  return (
    <div className="notice split">
      <span>
        <bdi>{name}</bdi> · {l("missing")}
      </span>
      <button onClick={() => setPage("settings")}>{l("nav.settings")}</button>
    </div>
  );
}
export function Wireless() {
  const { l, device, run, settings, server, ready } = useWorkspace();
  const approved = hasApproval(settings, "adb");
  const canConnect = approved && server === "available";
  const [wireBusy, setWireBusy] = useState(false);
  const [stage, setStage] = useState("");
  const [endpoint, set] = useState(""),
    [code, setCode] = useState("");
  async function act(kind: string, ip = endpoint) {
    const data = kind === "pair" ? { endpoint: ip, code } : { endpoint: ip };
    setCode("");
    setWireBusy(true);
    const result = await run(kind, data, l(kind) + " · " + ip);
    setStage(
      result === undefined
        ? "wireRetry"
        : kind === "pair"
          ? "pairedNext"
          : kind === "connect"
            ? "connectedNext"
            : "disconnectedNext",
    );
    if (result !== undefined) set("");
    setWireBusy(false);
  }
  return (
    <section>
      <p>{l("wireHelp")}</p>
      <ol>
        {["wireStep1", "wireStep2", "wireStep3"].map((step) => (
          <li key={step}>{l(step)}</li>
        ))}
      </ol>
      {(wireBusy || stage) && (
        <p className="notice" role="status">
          {l(wireBusy ? "running" : stage)}
        </p>
      )}
      {!approved && <ToolSetup name="adb" />}
      {device?.state === "authorized" &&
        device.freshness === "current" &&
        device.serial.includes("._adb-") && <p>{l("mdnsHelp")}</p>}
      <div className="actions">
        <label>
          {l("endpoint")}
          <input
            dir="ltr"
            value={endpoint}
            onChange={(e) => set(e.target.value.trim())}
            placeholder={l("endpointExample")}
          />
        </label>
        <label>
          {l("pairCode")}
          <input
            type="password"
            autoComplete="off"
            maxLength={6}
            inputMode="numeric"
            value={code}
            onChange={(e) => setCode(e.target.value)}
          />
        </label>
        <button
          disabled={
            wireBusy || !canConnect || !endpoint || !/^\d{6}$/.test(code)
          }
          onClick={() => act("pair")}
        >
          {l("pair")}
        </button>
        <button
          className="primary"
          disabled={wireBusy || !canConnect || !endpoint}
          onClick={() => act("connect")}
        >
          {l("connect")}
        </button>
      </div>
      {device?.serial.includes(":") && ready && (
        <div className="tool">
          <bdi>••••••</bdi>{" "}
          <button
            disabled={wireBusy || !canConnect}
            onClick={() => act("disconnect", device.serial)}
          >
            {l("disconnect")}
          </button>
        </div>
      )}
    </section>
  );
}
export function Screen({ facts }: { facts: Facts }) {
  const { l, run, settings } = useWorkspace();
  const approved = hasApproval(settings, "scrcpy");
  const api = Number(facts.api);
  const canMirror = api >= 21;
  const canAudio = api >= 30;
  const [saved, save] = useState("");
  const [mirroring, setMirroring] = useState(false);
  const [data, set] = useState<Record<string, string | boolean>>({
    size: "1080",
    fps: "30",
    rate: "8M",
    duration: "0",
  });
  return (
    <section>
      <h2>scrcpy</h2>
      <p>{l("screenNote")}</p>
      {!approved && <ToolSetup name="scrcpy" />}
      {!canMirror && (
        <div className="notice split">
          <span>{l(facts.api ? "unsupported" : "needsApi")}</span>
          <button onClick={() => run("facts")}>{l("refresh")}</button>
        </div>
      )}
      <div className="actions">
        {Object.entries({
          size: ["720", "1080", "1440", "1920"],
          fps: ["24", "30", "60"],
          rate: ["2M", "4M", "8M", "16M"],
          duration: ["0", "60", "300", "900", "1800"],
        }).map(([k, opts]) => (
          <label key={k}>
            {l(k)}
            <select
              value={String(data[k])}
              onChange={(e) => set({ ...data, [k]: e.target.value })}
            >
              {opts.map((v) => (
                <option key={v} value={v}>
                  {k === "duration" && v === "0" ? l("manualStop") : v}
                </option>
              ))}
            </select>
          </label>
        ))}
      </div>
      {["full", "audio", "control", "record"].map((k) => (
        <label className="tool" key={k}>
          <input
            type="checkbox"
            disabled={k === "audio" && !canAudio}
            checked={!!data[k] && (k !== "audio" || canAudio)}
            onChange={(e) => set({ ...data, [k]: e.target.checked })}
          />
          {l(k)}
        </label>
      ))}
      <button
        className="primary"
        disabled={mirroring || !approved || !canMirror}
        onClick={async () => {
          setMirroring(true);
          save("");
          save(
            (await run<string>(
              "mirror",
              { ...data, audio: canAudio && !!data.audio },
              l("screenNote"),
            )) || "",
          );
          setMirroring(false);
        }}
      >
        {l(mirroring ? "running" : "mirror")}
      </button>
      <code>{saved}</code>
    </section>
  );
}
export function Recordings() {
  const { run, l, locale } = useWorkspace();
  const [item, setItem] = useState<{ size: number; sha256: string }>();
  const [busy, setBusy] = useState(false);
  return (
    <section>
      <h2>{l("recordings")}</h2>
      <p>{l("inspectMediaHint")}</p>
      <button
        disabled={busy}
        onClick={async () => {
          setBusy(true);
          setItem(undefined);
          setItem(
            await run<{ size: number; sha256: string }>("inspectRecording"),
          );
          setBusy(false);
        }}
      >
        {l(busy ? "running" : "inspectRecording")}
      </button>
      {item && (
        <div role="status">
          <p>
            {l("bytes")} · {formatNumber(locale, item.size)}
          </p>
          <code dir="ltr">SHA-256 · {item.sha256}</code>
        </div>
      )}
    </section>
  );
}
export function Diagnostics({ facts }: { facts: Facts }) {
  const { l, device, server, run, call, ready } = useWorkspace();
  const [logs, set] = useState(""),
    [id, show] = useState(false),
    [details, includeFacts] = useState(false),
    [include, add] = useState(false),
    [saved, result] = useState("");
  const preview = JSON.stringify(
    {
      format: "4uTools/1",
      server,
      authorization: device?.freshness === "current" ? device.state : undefined,
      freshness: device?.freshness,
      facts: details ? facts : undefined,
      serial: id ? device?.serial : undefined,
      logs: include ? logs : undefined,
    },
    null,
    2,
  );
  return (
    <section>
      {!ready && <p>{l("offlineReport")}</p>}
      <p>{l("privacyWarn")}</p>
      <div className="actions">
        <button
          disabled={!ready}
          onClick={async () => {
            const capture = await run<string>("logs", {}, l("privacyWarn"));
            if (capture !== undefined) {
              add(false);
              set(capture);
            }
          }}
        >
          {l("logs")}
        </button>
        <button
          disabled={!ready}
          onClick={async () =>
            result(
              (await run<string>("screenshot", {}, l("privacyWarn"))) || "",
            )
          }
        >
          {l("screenshot")}
        </button>
      </div>
      {logs !== "" && (
        <>
          <textarea
            aria-label={l("logs")}
            dir="auto"
            rows={8}
            value={logs}
            onChange={(e) => {
              add(false);
              set(e.target.value);
            }}
          />
          <label>
            <input
              type="checkbox"
              checked={include}
              onChange={(e) => add(e.target.checked)}
            />
            {l("includeLogs")}
          </label>
        </>
      )}
      <label>
        <input
          type="checkbox"
          checked={details}
          onChange={(e) => includeFacts(e.target.checked)}
        />
        {l("includeFacts")}
      </label>
      <label>
        <input
          type="checkbox"
          disabled={!device}
          checked={id}
          onChange={(e) => show(e.target.checked)}
        />
        {l("includeId")}
      </label>
      <h2>{l("preview")}</h2>
      <pre>{preview}</pre>
      <button
        className="primary"
        onClick={async () =>
          result((await call<string>("export_report", { preview })) || "")
        }
      >
        {l("export")}
      </button>
      <code>{saved}</code>
    </section>
  );
}
