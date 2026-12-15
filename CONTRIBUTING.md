# Contributing

Pull requests are checked against the layer rules. The diagram does not change.

1. State, capabilities, and the command log stay in `core/`. Layer 5 and Layer 6 do not grant and do not write the store.
2. A new bus command is a kernel envelope. The caller presents a token minted at boot. An origin code is not a grant.
3. A `.mojo` file that Bazel compiles on desktop needs the mobile C stub selected by [bazel/mojo_gate.bzl](bazel/mojo_gate.bzl). The runtime handshake stays device, then plugin, then the Layer 3 bridge.
4. The HTTP MCP gateway stays behind `--features http-gateway` and `enabled = false`.

```bash
cargo test
cargo test --features mojo
```
