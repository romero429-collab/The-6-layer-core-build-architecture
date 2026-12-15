# The 6-layer core build architecture

Starter for every project that uses this architecture.

Layer 1 is a compiled Rust kernel. It is the only authority over state, tasks, compute acceptance, device leases, and capabilities. Layers 2–6 do not grant permissions and do not write state except by sending a schema-checked JSON envelope that the kernel accepts.

```
δ : Σ × Command → Σ × Response
```

Time is not in that domain. A caller may pass `now_ms` as data. The kernel does not read a clock. Whether a command is allowed is decided inside the transition, not by the caller.

## Verify

```sh
cargo test --workspace
```

Wasm host ABI (zero imports; `kernel_boot`, `dispatch`, `alloc`, `dealloc` return `(ptr << 32) | len`):

```sh
rustup target add wasm32-unknown-unknown
cargo build -p kernel --release --target wasm32-unknown-unknown --lib
node scripts/abi-check.mjs
```

`MODULE.bazel` pins rules_rust 0.75.0. Cargo is the verified path. Do not keep a second copy of the state machine in another language.

## Boot the host

```sh
printf '\n' | CORE_SEED=layer-1-demo-seed cargo run -q -p kernel --bin kernel-repl
```

The first stdout line is the host record: schema, state hash, and one token per outer layer. That line is not a bus operation. `layer-1-demo-seed` is public. Production hosts pass their own entropy and do not print tokens into a shared log.

## What you add per project

| Path | Layer | Rule |
| --- | --- | --- |
| `core/` | 1 Rust | Authority. Change it only when the invariant changes, and add a test. |
| `compute/` | 2 Mojo | Numeric work. Return a result. Do not write state. |
| `MODULE.bazel` | 3 Bazel | One graph for the kernel. |
| `bridge/` | 4 JSON | Envelope shape. No second protocol. |
| `ui/` | 5 Expo / React | Render responses. Submit envelopes. No domain rules. |
| `adapters/` | 6 TypeScript | Ask for a device lease, then touch the OS. |

`cap.issue` and `cap.revoke` are recognized so the attempt is explicit, then denied: `outer layers cannot grant permissions`. The denial does not change the state hash.

Accepted transitions are appended to the log. Queries are not. `log.replay` rebuilds state from the log and checks the hash. Snapshots persist the log; the hash must match a replay or the snapshot is rejected. An embedded SQLite file is where that blob goes. SQL is not accepted from the bus.

Rust retains absolute authority over the state machine. Non-core layers communicate strictly through the JSON bus and cannot grant themselves permissions.
