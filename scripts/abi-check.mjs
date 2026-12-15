import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const bytes = await readFile(join(root, "target/wasm32-unknown-unknown/release/kernel.wasm"));
const { instance } = await WebAssembly.instantiate(bytes, {});
const exp = instance.exports;

function unpack(packed) {
  const ptr = Number(packed >> 32n);
  const len = Number(packed & 0xffffffffn);
  const text = new TextDecoder().decode(new Uint8Array(exp.memory.buffer, ptr, len));
  exp.dealloc(ptr, len);
  return text;
}

function dispatch(body) {
  const data = new TextEncoder().encode(JSON.stringify(body));
  const ptr = exp.alloc(data.length);
  new Uint8Array(exp.memory.buffer, ptr, data.length).set(data);
  const packed = exp.dispatch(ptr, data.length);
  exp.dealloc(ptr, data.length);
  return JSON.parse(unpack(packed));
}

const boot = JSON.parse(unpack(exp.kernel_boot()));
const before = boot.state_hash;
const denied = dispatch({
  v: 1, id: "g1", layer: "ui", op: "cap.issue", capability: boot.tokens.ui, payload: {},
});
if (denied.ok !== false) throw new Error("cap.issue was allowed");
if (denied.error.detail !== "outer layers cannot grant permissions") throw new Error(denied.error.detail);
if (denied.state_hash !== before) throw new Error("denial moved the state hash");
const wrote = dispatch({
  v: 1, id: "w1", layer: "ui", op: "state.put", capability: boot.tokens.ui,
  payload: { key: "device.tier", value: "edge" },
});
if (!wrote.ok) throw new Error("authorized write failed");
const replay = dispatch({
  v: 1, id: "p1", layer: "ui", op: "log.replay", capability: boot.tokens.ui, payload: {},
});
if (replay.result.match !== true) throw new Error("replay diverged");
console.log("abi ok");
