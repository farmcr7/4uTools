import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { applyLocale, formatNumber, hasMessageKey, loadLocale, saveLocale, t, type Locale, type MessageKey } from "./localization";

type DeviceState = "authorized" | "unauthorized" | "offline" | "bootloader" | "disconnected" | "unknown";
type ObservationFreshness = "current" | "last_known";
type Device = {
  deviceId: string;
  serial: string;
  sessionGeneration: number;
  state: DeviceState;
  freshness: ObservationFreshness;
  model?: string;
  product?: string;
  transportId?: string;
};
type AppError = { code: string; messageKey: string; technicalDetail?: string };
type DeviceSnapshot = { adbServer: "available" | "unavailable" | "conflict" | "invalid_response"; observation: "fresh" | "timed_out" | "unavailable" | "conflict" | "invalid_response"; adbExecutableFound: boolean; adbVersion?: string; devices: Device[]; error?: AppError };
type NavKey = "overview" | "files" | "apps" | "screen" | "diagnostics";

const navItems: NavKey[] = ["overview", "files", "apps", "screen", "diagnostics"];

export default function App() {
  const [snapshot, setSnapshot] = useState<DeviceSnapshot | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [locale, setLocale] = useState<Locale>(loadLocale);
  const [errorKey, setErrorKey] = useState<MessageKey | null>(null);
  const refreshing = useRef(false);
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(async () => {
    if (refreshing.current) return;
    refreshing.current = true;
    setBusy(true);
    setErrorKey(null);
    try {
      const next = await invoke<DeviceSnapshot>("list_devices");
      setSnapshot(next);
      setSelectedId((current) => current && next.devices.some((device) => device.deviceId === current)
        ? current
        : next.devices.find((device) => device.state === "authorized")?.deviceId ?? next.devices[0]?.deviceId ?? null);
    } catch (reason) {
      setSnapshot((previous) => previous && {
        ...previous, observation: "unavailable", error: undefined,
        devices: previous.devices.map((device) => ({ ...device, freshness: "last_known" })),
      });
      setErrorKey(readErrorKey(reason));
    } finally {
      refreshing.current = false;
      setBusy(false);
    }
  }, []);

  useEffect(() => {
    applyLocale(locale);
    saveLocale(locale);
  }, [locale]);

  useEffect(() => { void refresh(); }, [refresh]);

  const selected = snapshot?.devices.find((device) => device.deviceId === selectedId);
  const selectedGeneration = selected?.sessionGeneration;

  useEffect(() => {
    let active = true;
    if (!selected || selected.freshness !== "current" || selected.state === "disconnected") return () => { active = false; };
    const target = { deviceId: selected.deviceId, sessionGeneration: selected.sessionGeneration };
    void invoke<Device>("inspect_device", { target }).catch((reason: unknown) => {
      if (active) setErrorKey(readErrorKey(reason));
    });
    return () => { active = false; };
  }, [selected?.deviceId, selectedGeneration, selected?.state, selected?.freshness]);

  // Inspection validates the target. Only discovery updates visible connection facts.
  const displayDevice = selected;
  const fresh = snapshot?.observation === "fresh";
  const status = displayDevice ? deviceLabel(displayDevice, locale) : t(locale, "device.waiting");
  const serverErrorKey = snapshot?.error && hasMessageKey(snapshot.error.messageKey) ? snapshot.error.messageKey : null;

  return (
    <main className="app-shell">
      <aside className="rail" aria-label={t(locale, "app.eyebrow")}>
        <div className="brand-mark" aria-label="4uTools">4u</div>
        <nav>{navItems.map((item, index) => <button className={`nav-item ${index === 0 ? "active" : ""}`} key={item} title={t(locale, `nav.${item}` as MessageKey)} aria-label={t(locale, `nav.${item}` as MessageKey)}>
          {icon(index)}<span>{t(locale, `nav.${item}` as MessageKey)}</span>
        </button>)}</nav>
        <button className="nav-item settings" title={t(locale, "nav.settings")} aria-label={t(locale, "nav.settings")}>⚙<span>{t(locale, "nav.settings")}</span></button>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div className="title-block"><div className="eyebrow">{t(locale, "app.eyebrow")}</div><h1>{t(locale, "device.center")}</h1></div>
          <div className="top-actions">
            <label className="language-picker"><span>{t(locale, "language.label")}</span><select value={locale} onChange={(event) => setLocale(event.target.value as Locale)} aria-label={t(locale, "language.label")}>
              <option value="en">{t(locale, "language.english")}</option><option value="ar">{t(locale, "language.arabic")}</option>
            </select></label>
            <label className="device-picker"><span>{t(locale, "device.active")}</span><select value={selectedId ?? ""} onChange={(event) => setSelectedId(event.target.value || null)} aria-label={t(locale, "device.active")}>
              {!snapshot?.devices.length && <option value="">{t(locale, "device.noneSelected")}</option>}
              {snapshot?.devices.map((device) => <option value={device.deviceId} key={`${device.deviceId}:${device.sessionGeneration}`}>
                {t(locale, "device.itemName", { name: device.model ?? device.serial, state: deviceLabel(device, locale) })}
              </option>)}
            </select></label>
            <button className="refresh-button" onClick={() => void refresh()} disabled={busy}>{busy ? t(locale, "action.scanning") : `↻  ${t(locale, "action.refresh")}`}</button>
          </div>
        </header>

        <div className="content">
          {errorKey && <div role="alert" className="notice error"><strong>{t(locale, "status.discoveryFailed")}</strong><span>{t(locale, errorKey)}</span></div>}
          {serverErrorKey && <div role="status" className={`notice ${snapshot?.adbServer === "conflict" ? "error" : ""}`}><strong>{t(locale, snapshot?.observation === "conflict" ? "server.conflictTitle" : "status.discoveryFailed")}</strong><span>{t(locale, serverErrorKey)}</span></div>}
          {snapshot && !snapshot.adbExecutableFound && <div role="status" className="notice"><strong>{t(locale, "tool.notFoundTitle")}</strong><span>{t(locale, "tool.notFoundBody")}</span></div>}

          <section className="hero-card">
            <div className="hero-copy"><div className="status-line"><span className={`status-dot ${displayDevice && fresh ? displayDevice.state : "muted"}`} />{status}</div>
              <h2>{displayDevice ? displayDevice.model ?? t(locale, "format.deviceName") : t(locale, "device.connect")}</h2>
              <p>{displayDevice ? displayDevice.freshness === "last_known" ? t(locale, "device.lastKnownDescription") : stateDescription(displayDevice.state, locale) : t(locale, "device.connectHelp")}</p>
              {!displayDevice && <div className="steps"><span><b>1</b>{t(locale, "device.stepCable")}</span><span><b>2</b>{t(locale, "device.stepApprove")}</span></div>}
            </div>
            <div className="device-art" aria-hidden="true"><div className="phone"><div className="phone-camera"/><div className="phone-screen"><div className="screen-orbit"/><div className="screen-line"/><div className="screen-line short"/></div></div><div className="cable"/></div>
          </section>

          <div className="section-heading"><div><div className="eyebrow">{t(locale, "module.workspace")}</div><h2>{displayDevice ? t(locale, "device.overview") : t(locale, "device.getStarted")}</h2></div><span className="tool-version">{snapshot?.adbVersion ?? t(locale, "status.adbVersionUnavailable")}</span></div>

          <div className="module-grid">
            <Module title={t(locale, "module.files")} description={t(locale, "module.filesDescription")} icon="▤" status={t(locale, "module.filesStatus")} />
            <Module title={t(locale, "module.apps")} description={t(locale, "module.appsDescription")} icon="◈" status={t(locale, "module.appsStatus")} />
            <Module title={t(locale, "module.screen")} description={t(locale, "module.screenDescription")} icon="▣" status={t(locale, "module.screenStatus")} />
            <Module title={t(locale, "module.diagnostics")} description={t(locale, "module.diagnosticsDescription")} icon="⌁" status={t(locale, "module.diagnosticsStatus")} />
          </div>

          <section className="details-card">
            <div className="details-title"><h3>{t(locale, "device.details")}</h3><span>{fresh ? t(locale, "device.count", { count: formatNumber(locale, snapshot?.devices.filter((device) => device.state !== "disconnected").length ?? 0) }) : t(locale, "device.notReported")}</span></div>
            {displayDevice ? <div className="detail-grid"><Detail label={t(locale, "device.id")} value={displayDevice.serial} /><Detail label={t(locale, "device.state")} value={status} /><Detail label={t(locale, "device.product")} value={displayDevice.product ?? t(locale, "device.notReported")} /><Detail label={t(locale, "device.transportId")} value={displayDevice.transportId ?? t(locale, "device.notReported")} /></div> : <p className="empty-copy">{t(locale, fresh ? "device.noAuthorized" : "device.unknown")}</p>}
          </section>
          <footer>{t(locale, "footer.privacy")}</footer>
        </div>
      </section>
    </main>
  );
}

function Module({ title, description, icon, status }: { title: string; description: string; icon: string; status: string }) {
  return <article className="module-card"><div className="module-top"><div className="module-icon" aria-hidden="true">{icon}</div><span className="module-arrow" aria-hidden="true">↗</span></div><h3>{title}</h3><p>{description}</p><div className="module-status"><span className="tiny-dot" />{status}</div></article>;
}

function Detail({ label, value }: { label: string; value: string }) { return <div className="detail"><span>{label}</span><strong>{value}</strong></div>; }

function stateLabel(state: DeviceState, locale: Locale): string {
  switch (state) {
    case "authorized": return t(locale, "device.authorized");
    case "unauthorized": return t(locale, "device.unauthorized");
    case "offline": return t(locale, "device.offline");
    case "bootloader": return t(locale, "device.bootloader");
    case "disconnected": return t(locale, "device.disconnected");
    default: return t(locale, "device.unknown");
  }
}

function stateDescription(state: DeviceState, locale: Locale): string {
  switch (state) {
    case "authorized": return t(locale, "device.authorized");
    case "unauthorized": return t(locale, "device.unauthorized");
    case "offline": return t(locale, "device.offline");
    case "bootloader": return t(locale, "device.bootloader");
    case "disconnected": return t(locale, "device.disconnected");
    default: return t(locale, "device.unknown");
  }
}

function deviceLabel(device: Device, locale: Locale): string {
  return device.freshness === "last_known" ? t(locale, "device.lastKnown") : stateLabel(device.state, locale);
}
function icon(index: number): string { return ["◫", "▤", "◈", "▣", "⌁"][index]; }

function readErrorKey(reason: unknown): MessageKey {
  if (typeof reason === "object" && reason !== null && "messageKey" in reason) {
    const messageKey = (reason as { messageKey?: unknown }).messageKey;
    if (typeof messageKey === "string" && hasMessageKey(messageKey)) return messageKey;
  }
  return "error.generic";
}
