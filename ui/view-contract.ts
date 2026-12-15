// The view renders a response and submits an envelope.
// It does not mint capabilities or call kernel_boot.

export type ViewCommand = {
  op: string;
  payload: Record<string, unknown>;
};

export type ViewResult = {
  ok: boolean;
  detail: string;
  stateHash: string;
};
