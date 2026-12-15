// Layer 5. Expo / React. The UI can read, write, schedule, and submit compute.
// It cannot open the camera. That capability is Layer 6 only.

export type LayerName = "operator" | "bridge" | "host" | "ui" | "adapter";

export interface Envelope {
  v: 1;
  id: string;
  layer: LayerName;
  op: string;
  capability?: string;
  payload: Record<string, unknown>;
}

const UI_FORBIDDEN = new Set(["peripheral.open", "cap.issue", "cap.revoke"]);

export function uiEnvelope(
  id: string,
  op: string,
  capability: string,
  payload: Record<string, unknown>,
): Envelope {
  if (UI_FORBIDDEN.has(op)) {
    throw new Error(`ui cannot call ${op}`);
  }
  return { v: 1, id, layer: "ui", op, capability, payload };
}
