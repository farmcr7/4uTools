import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type DeviceState = "authorized" | "unauthorized" | "offline" | "bootloader" | { unknown: string };
type Device = { id: string; state: DeviceState; model?: string; product?: string; transportId?: string };
type DeviceSnapshot = { adbAvailable: boolean; adbVersion?: string; devices: Device[]; message?: string };

const navItems = ["Overview", "Files", "Apps", "Screen", "Diagnostics"];

export default function App() {
  const [snapshot, setSnapshot] = useState<DeviceSnapshot | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const next = await invoke<DeviceSnapshot>("list_devices");
      setSnapshot(next);
      setSelectedId((current) => current && next.devices.some((device) => device.id === current)
        ? current
        : next.devices[0]?.id ?? null);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  const selected = snapshot?.devices.find((device) => device.id === selectedId);

  return (
    <main className="app-shell">
      <aside className="rail" aria-label="Primary navigation">
        <div className="brand-mark" aria-label="4uTools">4u</div>
        <nav>{navItems.map((item, index) => <button className={`nav-item ${index === 0 ? "active" : ""}`} key={item} title={item} aria-label={item}>{icon(index)}<span>{item}</span></button>)}</nav>
        <button className="nav-item settings" title="Settings" aria-label="Settings">⚙<span>Settings</span></button>
      </aside>

      <section className="workspace">
        <header className="topbar">
          <div className="title-block"><div className="eyebrow">ANDROID DEVICE SUITE</div><h1>Device Center</h1></div>
          <div className="top-actions">
            <label className="device-picker"><span>Active device</span><select value={selectedId ?? ""} onChange={(event) => setSelectedId(event.target.value || null)} aria-label="Active device">
              {!snapshot?.devices.length && <option value="">No device selected</option>}
              {snapshot?.devices.map((device) => <option value={device.id} key={device.id}>{device.model ?? device.id} · {stateLabel(device.state)}</option>)}
            </select></label>
            <button className="refresh-button" onClick={() => void refresh()} disabled={busy}>{busy ? "Scanning…" : "↻  Refresh"}</button>
          </div>
        </header>

        <div className="content">
          {error && <div role="alert" className="notice error"><strong>Discovery failed</strong><span>{error}</span></div>}
          {snapshot?.message && <div className="notice"><strong>ADB is not configured</strong><span>{snapshot.message}</span></div>}

          <section className="hero-card">
            <div className="hero-copy"><div className="status-line"><span className={`status-dot ${selected ? stateClass(selected.state) : "muted"}`} />{selected ? stateLabel(selected.state) : "Waiting for a device"}</div>
              <h2>{selected ? selected.model ?? "Android device" : "Connect your Android device"}</h2>
              <p>{selected ? `Connected through ADB · ${selected.id}` : "Connect by USB, enable USB debugging, then approve this computer on your phone. You can also use file transfer without enabling debugging."}</p>
              {!selected && <div className="steps"><span><b>1</b> Connect a data cable</span><span><b>2</b> Approve the phone prompt</span></div>}
            </div>
            <div className="device-art" aria-hidden="true"><div className="phone"><div className="phone-camera"/><div className="phone-screen"><div className="screen-orbit"/><div className="screen-line"/><div className="screen-line short"/></div></div><div className="cable"/></div>
          </section>

          <div className="section-heading"><div><div className="eyebrow">DEVICE WORKSPACE</div><h2>{selected ? "Device overview" : "Get started"}</h2></div><span className="tool-version">{snapshot?.adbVersion ?? "ADB status unavailable"}</span></div>

          <div className="module-grid">
            <Module title="Files" description="Browse and transfer shared files" icon="▤" status="MTP or authorized ADB" />
            <Module title="Apps" description="Review packages and install APKs" icon="◈" status="ADB authorization required" />
            <Module title="Screen" description="Mirror, control, or record the screen" icon="▣" status="scrcpy integration planned" />
            <Module title="Diagnostics" description="Capture device facts and support logs" icon="⌁" status="ADB authorization required" />
          </div>

          <section className="details-card">
            <div className="details-title"><h3>Connection details</h3><span>{snapshot?.devices.length ?? 0} ADB device{snapshot?.devices.length === 1 ? "" : "s"}</span></div>
            {selected ? <div className="detail-grid"><Detail label="Device ID" value={selected.id} /><Detail label="State" value={stateLabel(selected.state)} /><Detail label="Product" value={selected.product ?? "Not reported"} /><Detail label="Transport ID" value={selected.transportId ?? "Not reported"} /></div> : <p className="empty-copy">No authorized ADB device is currently available. MTP-only connections are not shown in this initial foundation.</p>}
          </section>
          <footer>Device operations stay on this computer. Access depends on Android authorization and device support.</footer>
        </div>
      </section>
    </main>
  );
}

function Module({ title, description, icon, status }: { title: string; description: string; icon: string; status: string }) {
  return <article className="module-card"><div className="module-top"><div className="module-icon">{icon}</div><span className="module-arrow">↗</span></div><h3>{title}</h3><p>{description}</p><div className="module-status"><span className="tiny-dot" />{status}</div></article>;
}
function Detail({ label, value }: { label: string; value: string }) { return <div className="detail"><span>{label}</span><strong>{value}</strong></div>; }
function stateLabel(state: DeviceState) { return typeof state === "string" ? ({ authorized: "Authorized", unauthorized: "Needs approval", offline: "Offline", bootloader: "Bootloader" }[state] ?? state) : `Unknown: ${state.unknown}`; }
function stateClass(state: DeviceState) { return typeof state === "string" ? state : "muted"; }
function icon(index: number) { return ["◫", "▤", "◈", "▣", "⌁"][index]; }
