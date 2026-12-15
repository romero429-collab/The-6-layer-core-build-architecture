# The 6-Layer Core Build Architecture

The 6-Layer Core Build Architecture: a substrate-independent blueprint centering state, persistence, and zero-trust authority in a compiled Rust core, paired with Mojo compute, hermetic Bazel builds, an auditable JSON-over-FFI bridge, Expo/React UI, and thin native platform adapters—running from edge devices to multi-tenant server fleets.

## Specification

Yes—that is actually one of the cleanest advantages of keeping your 6-layer diagram and specification intact.

Because Layer 1 (Rust Core) holds all state, rules, persistence, and authority—and Layer 2 (Mojo / Operator) is strictly a subordinate compute layer governed by Rust—you don't need to redraw or alter the architecture at all. On mobile targets today, Layer 2 simply steps aside (or compiles as a no-op / feature-gated stub in Bazel) without breaking any downstream contracts:

- On iOS & Android today: Bazel compiles Layers 1, 3, 4, 5, and 6. Your Rust Core handles local logic, SQLite, scheduling, and rules directly, while any heavy on-device ML/speech/OCR is either handled by Rust crates or delegated over the JSON-over-FFI bridge to your Layer 6 Swift/Kotlin native adapters. Layer 2 (Mojo) sits dormant on the side with zero structural changes.
- On Linux, macOS, Desktop Workstations, & Server Fleets (and mobile once Modular ships ARM64 iOS/Android targets): Bazel turns the Layer 2 Mojo feature flag on, and your high-throughput AI compute, vector math, and simulation workloads plug straight into the exact same Rust Core boundary.

Treating Layer 2 as compile-time optional on mobile today and hot-pluggable as mobile toolchains catch up keeps your 6-layer standard 100% consistent across every repository, diagram, and deployment target.

## Layers

The diagram is unchanged. Slots 3, 4, and 5 are the three compile targets already named by this repository: the JSON-over-FFI bridge, the host that supplies the clock, and the Expo/React UI.

| # | Name | Holds state | This tree |
|---|---|---|---|
| 1 | Core | Yes. Rules, snapshot persistence, scheduling, authority. | `core/` |
| 2 | Operator (Mojo) | No. Subordinate compute. | `operator/stub.mojo` or `operator/operator.mojo` |
| 3 | Bridge | No. JSON-over-FFI. | `bridge/kernel.h`, `core/src/ffi.rs` |
| 4 | Host | No. Supplies `now_ms`. The core never reads a clock. | `host/clock.rs` |
| 5 | Ui | No. Expo/React. Cannot open the camera. Cannot grant. | `ui/client.ts` |
| 6 | Adapter | No. Swift/Kotlin. Camera and the other device scopes. | `adapter/` |

```text
Build(t) = L1 ⊗ L3 ⊗ L4 ⊗ L5 ⊗ L6 ⊗ (O if mojo(t) = on, else 1)
```

`1` is the stub: same request and result channel, linked implementation is `operator/stub.mojo`. The public type of the build does not change.

| Target | `mojo` | Heavy on-device work |
|---|---|---|
| iOS, Android today | off | Rust in Layer 1, or JSON-over-FFI into Layer 6 |
| Linux, macOS, workstation, server | on | Layer 2, called only by Layer 1 |
| Mobile after Modular ships ARM64 iOS/Android | on | Same Layer 1 boundary. The flag flips. Contracts do not. |

The stub must finish every call. A missing symbol, a panic, or a future that never resolves is a contract break. A result is data. Layer 1 accepts it only when it matches the value Layer 1 recomputes.

## Mobile handshake

Two probes, in order. The same value both times: `dot([1, 1], [1, 1]) = 2`. Layer 3 is not used until both have failed.

1. Device. The host runs the probe on the mobile device itself. A match routes later jobs to the operator and skips the plugin. A miss leaves the route `pending`.
2. Plugin. Tried only after the device miss. A registered `core_build_plugin_handshake` decides the backend: `2` is native Mojo, `1` is the synthetic mobile operator, `0` is the stub. With nothing registered, the JSON probe has to be 2 and the Mojo feature has to be linked. `1` and `2` both route to the operator. The state hash does not record which one. `0` fails.
3. Bridge. If the plugin also misses, Layer 1 routes the job through Layer 3. The bridge may complete it. The operator may not. The core still checks the integer product. Floats are not committed.

A job submitted while the route is `pending` is refused and no job is stored. Desktop skips both probes. The route is part of the state hash, so replay runs the two probes in the same order.

## Authority

Layer 1 is not a bus participant. An outer layer cannot grant. A capability is bound to the layer it was minted for. The UI token cannot open the camera; the adapter token can. A missing capability does not move the state hash. Object key order is not part of the state. Overflow is refused before a job exists. Replay of the command log reproduces the state hash. A snapshot round-trips, and a tampered snapshot is rejected. The same seed mints the same tokens. Due tasks follow the supplied `now_ms`, not a wall clock.

The durable image is that snapshot. Import recomputes the hash and rejects a mismatch, which is the check a SQLite row must pass before the core will treat the bytes as state. The core does not trust the file.

## Build

One Bazel ruleset, not a second plugin. `//bazel:defs.bzl` is the package. It compiles Layer 2 with `rules_mojo` on desktop and server, and a C stub on iOS and Android, because those platforms have no Mojo compiler. It does not compile a second copy of Layer 1, and it does not put the Mojo library in the Rust crate's deps: `mojo_shared_library` provides `CcInfo`, not a crate. The host links `//:core_build_layer2` beside `//core:kernel`.

That select is build time. The runtime sequence is unchanged: device probe, then [operator/mobile_plugin.mojo](operator/mobile_plugin.mojo), then the Layer 3 bridge. A host may register the C handshake from `//:core_build_layer2`. If that function returns 0, the plugin stage fails even when the JSON probe is 2. If nothing is registered, the JSON probe is used, and only when the crate is built with `--features mojo`.

## In-process MCP

Layer 1 exposes one `rmcp` 3.14 engine in [core/src/mcp](core/src/mcp), with two doors over the same kernel. `open_inner_lock` is Layer 1 and the operator, in-process only. `open_outer_gateway` is the UI, the adapter, the bridge, and FFI. The outer door does not list `inner_*` tools, and calling one by name is `SECURITY_DENIED` even if the presented token would have been allowed to write on the bus. FFI is always the outer door. There is no origin code that mints a scope. A denied call stays in the MCP frame log and does not move the state hash. An accepted call is a kernel command, so `log.replay` reproduces it.

The Layer 4 HTTP gateway is `start_opt_in_http_gateway`. `enabled` defaults to `false`. The socket is compiled only with `--features http-gateway` or `bazel build //core:kernel --//bazel/flags:enable_http_mcp_gateway=True`. HTTP callers get the bridge token, which is read-only.

```bash
cargo test
cargo test --features mojo
bazel build //:core_build_layer2_mobile_stub
bazel build //:core_build_layer2
bazel build //core:kernel
```

`--features mojo` links the operator into the Rust crate. It does not move the acceptance check. Default is off, which is the iOS and Android build today. The resolved modules are `platforms` 1.1.0, `rules_cc` 0.2.17, `rules_python` 1.7.0, `rules_mojo` 0.8.0, and `rules_rust` 0.75.0.
