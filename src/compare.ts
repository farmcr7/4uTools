// Bind comparison reads to captured sessions, never the active UI selection.
export async function compareSessions<
  T extends { deviceId: string; sessionGeneration: number },
  R,
>(
  targets: T[],
  read: (target: Pick<T, "deviceId" | "sessionGeneration">) => Promise<R>,
  emit: (row: { target: T; data?: R; issue?: string }) => void,
  stop: () => boolean,
) {
  const list = targets
    .slice(0, 8)
    .map((target) => ({
      target,
      route: {
        deviceId: target.deviceId,
        sessionGeneration: target.sessionGeneration,
      },
    }));
  let cancelled = false;
  for (const { target, route } of list) {
    if (cancelled || stop()) {
      emit({ target, issue: "cancelled" });
      continue;
    }
    try {
      const data = await read(route);
      emit(stop() ? { target, issue: "cancelled" } : { target, data });
    } catch (e) {
      cancelled = e === "cancelled";
      emit({ target, issue: typeof e === "string" ? e : "error.generic" });
    }
  }
}
