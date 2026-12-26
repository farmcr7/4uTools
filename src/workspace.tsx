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
  ask: (prompt: string) => Promise<boolean>;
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
                  ? l(k + v)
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
export function Mtp() {
  const { l, call, locale } = useWorkspace();
  const [count, setCount] = useState<number>();
  return (
    <section className="split">
      <div>
        <h2>USB · MTP</h2>
        <p>{l("mtpHelp")}</p>
      </div>
      <div className="actions">
        <button
          onClick={async () => setCount(await call<number>("portable_count"))}
        >
          {l("checkPortable")}
        </button>
        {count !== undefined && (
          <span role="status">
            {l("portable")} · {formatNumber(locale, count)}
          </span>
        )}
        <button onClick={() => call("open_mtp")}>{l("mtp")}</button>
      </div>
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
export function Wireless() {
  const { l, device, run } = useWorkspace();
  const [endpoint, set] = useState(""),
    [code, setCode] = useState("");
  async function act(kind: string, ip = endpoint) {
    const data = kind === "pair" ? { endpoint: ip, code } : { endpoint: ip };
    setCode("");
    await run(kind, data, l(kind) + " · " + ip);
  }
  return (
    <section>
      <p>{l("wireHelp")}</p>
      <div className="actions">
        <label>
          {l("endpoint")}
          <input
            dir="ltr"
            value={endpoint}
            onChange={(e) => set(e.target.value.trim())}
            placeholder="192.168.1.2:37001"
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
          disabled={!endpoint || code.length !== 6}
          onClick={() => act("pair")}
        >
          {l("pair")}
        </button>
        <button
          className="primary"
          disabled={!endpoint}
          onClick={() => act("connect")}
        >
          {l("connect")}
        </button>
      </div>
      {device?.serial.includes(":") && device.state === "authorized" && (
        <div className="tool">
          <bdi>{device.serial}</bdi>{" "}
          <button onClick={() => act("disconnect", device.serial)}>
            {l("disconnect")}
          </button>
        </div>
      )}
    </section>
  );
}
export function Screen() {
  const { l, run } = useWorkspace();
  const [data, set] = useState<Record<string, string | boolean>>({
    size: "1080",
    fps: "30",
    rate: "8M",
  });
  return (
    <section>
      <h2>scrcpy</h2>
      <p>{l("screenNote")}</p>
      <div className="actions">
        {Object.entries({
          size: ["720", "1080", "1440", "1920"],
          fps: ["24", "30", "60"],
          rate: ["2M", "4M", "8M", "16M"],
        }).map(([k, opts]) => (
          <label key={k}>
            {l(k)}
            <select
              value={String(data[k])}
              onChange={(e) => set({ ...data, [k]: e.target.value })}
            >
              {opts.map((v) => (
                <option key={v}>{v}</option>
              ))}
            </select>
          </label>
        ))}
      </div>
      {["full", "audio", "control", "record"].map((k) => (
        <label className="tool" key={k}>
          <input
            type="checkbox"
            checked={!!data[k]}
            onChange={(e) => set({ ...data, [k]: e.target.checked })}
          />
          {l(k)}
        </label>
      ))}
      <button
        className="primary"
        onClick={() => run("mirror", data, l("screenNote"))}
      >
        {l("mirror")}
      </button>
    </section>
  );
}
export function Diagnostics({ facts }: { facts: Facts }) {
  const { l, device, server, run, call } = useWorkspace();
  const [logs, set] = useState(""),
    [id, show] = useState(false),
    [details, includeFacts] = useState(true),
    [include, add] = useState(false),
    [saved, result] = useState("");
  const preview = JSON.stringify(
    {
      format: "4uTools/1",
      server,
      authorization: device?.state,
      facts: details ? facts : undefined,
      serial: id ? device?.serial : undefined,
      logs: include ? logs : undefined,
    },
    null,
    2,
  );
  return (
    <section>
      <p>{l("privacyWarn")}</p>
      <div className="actions">
        <button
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
