export type LayerName = "operator" | "bridge" | "host" | "ui" | "adapter";

export type Envelope = {
  v: 1;
  id: string;
  layer: LayerName;
  op: string;
  capability: string;
  payload: Record<string, unknown>;
};

export function envelope(input: Omit<Envelope, "v">): Envelope {
  return { v: 1, ...input };
}
