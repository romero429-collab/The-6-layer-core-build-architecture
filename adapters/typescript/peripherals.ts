import { envelope, type Envelope } from "../../bridge/client.ts";

export const DEVICES = ["camera", "mic", "files", "notifications", "calendar", "haptics"] as const;
export type Device = (typeof DEVICES)[number];

export function openDevice(id: string, capability: string, device: Device): Envelope {
  return envelope({
    id,
    layer: "adapter",
    op: "peripheral.open",
    capability,
    payload: { device },
  });
}
