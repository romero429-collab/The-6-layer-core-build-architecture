/**
 * Layer 5. No state and no grant. The boot token is presented, not minted.
 * The native module is the Layer 6 adapter. It calls core_mcp_dispatch,
 * which is the outer door.
 */
export interface NativeCoreBuild {
  dispatchMcp(bootToken: string, jsonRpc: string): Promise<string>;
  pluginHandshake(): number;
}

export interface JsonRpcResponse<T = unknown> {
  jsonrpc: "2.0";
  id: number | string | null;
  result?: T;
  error?: { code: number; message: string };
}

export async function dispatchCoreMcp<T = unknown>(
  native: NativeCoreBuild,
  bootToken: string,
  method: string,
  params: Record<string, unknown>,
  id: number = 1,
): Promise<JsonRpcResponse<T>> {
  const envelope = JSON.stringify({ jsonrpc: "2.0", id, method, params });
  const raw = await native.dispatchMcp(bootToken, envelope);
  return JSON.parse(raw) as JsonRpcResponse<T>;
}

export function getLayer2Handshake(native: NativeCoreBuild): number {
  return native.pluginHandshake();
}
