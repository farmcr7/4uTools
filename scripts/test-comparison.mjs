import assert from "node:assert/strict";
import { compareSessions } from "../src/compare.ts";
for (const mode of ["stale", "cancelled", "stop"]) {
  const targets = ["usb", "wifi", "last"].map((deviceId) => ({
    deviceId,
    sessionGeneration: 1,
    model: "same",
  }));
  let stop = false;
  const read = [],
    out = [];
  await compareSessions(
    targets,
    async (target) => {
      read.push(target.deviceId + "-" + target.sessionGeneration);
      targets[1].sessionGeneration++;
      if (mode === "stop") {
        stop = true;
        return "late";
      }
      if (target.deviceId === "usb") throw mode;
      return "ok";
    },
    (row) => out.push(row.issue || row.data),
    () => stop,
  );
  assert.deepEqual(
    read,
    mode === "stale" ? ["usb-1", "wifi-1", "last-1"] : ["usb-1"],
  );
  assert.deepEqual(
    out,
    mode === "stale" ? ["stale", "ok", "ok"] : Array(3).fill("cancelled"),
  );
}
console.log(
  "Comparison routing, stale result, queue cancellation and manual stop passed.",
);
