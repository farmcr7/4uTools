import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { hasMessageKey } from "./localization";

export type Target = { deviceId: string; sessionGeneration: number };
type LiveDevice = Target & { freshness: string; state: string };

export function selection(previous: string, devices: LiveDevice[]) {
  const live = devices.filter(
    (d) => d.freshness === "current" && d.state !== "disconnected",
  );
  if (live.length === 1) return live[0].deviceId;
  if (live.length && !live.some((d) => d.deviceId === previous)) return "";
  return previous;
}

// Only identical, concurrent reads share a promise. Never cache completed
// content across navigation, trust changes or later observations.
const pending = new Map<string, Promise<unknown>>();
export function readOnce<T>(command: string, args?: Record<string, unknown>) {
  const key = JSON.stringify([command, args]);
  const running = pending.get(key);
  if (running) return running as Promise<T>;
  const next = Promise.resolve()
    .then(() => invoke<T>(command, args))
    .finally(() => pending.delete(key));
  pending.set(key, next);
  return next;
}

export function issueOf(e: unknown) {
  return typeof e === "string" && hasMessageKey(e) ? e : "error.generic";
}

type Observation<T> = { key: string; data?: T; issue?: string };
export function useDeviceRead<T>(
  kind: "facts" | "browse" | "packages",
  target: Target | undefined,
  invalidate: () => void,
  path = "",
) {
  const [result, set] = useState<Observation<T>>();
  const [revision, bump] = useState(0);
  const key = JSON.stringify([kind, target, path, revision]);
  const deviceId = target?.deviceId;
  const sessionGeneration = target?.sessionGeneration;
  useEffect(() => {
    if (!deviceId || sessionGeneration === undefined) {
      set(undefined);
      return;
    }
    let current = true;
    const request = {
      kind,
      target: { deviceId, sessionGeneration },
      data: kind === "browse" ? { path } : {},
    };
    void readOnce<T>("operate", { request }).then(
      (data) => {
        if (current) set({ key, data });
      },
      (error) => {
        if (!current) return;
        const issue = issueOf(error);
        if (issue === "integrity" || issue === "missing") invalidate();
        set({ key, issue });
      },
    );
    return () => {
      current = false;
    };
  }, [key, kind, deviceId, sessionGeneration, path, invalidate]);
  const visible = result?.key === key && target ? result : undefined;
  return {
    data: visible?.data,
    issue: visible?.issue,
    loading: !!target && !visible,
    refresh: () => bump((r) => r + 1),
  };
}
