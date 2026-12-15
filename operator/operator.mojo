# Layer 2, feature on. Subordinate compute. Linux, macOS, workstation, server,
# and mobile only after Modular ships ARM64 iOS/Android targets.
# The core still accepts a result only when it matches the recomputed value.

fn dot(a: List[Int], b: List[Int]) -> Int:
    var acc = 0
    for i in range(len(a)):
        acc += a[i] * b[i]
    return acc

fn run(op: String, payload: String) -> String:
    return "{\"available\": true, \"implementation\": \"mojo\", \"op\": \"" + op + "\", \"note\": \"candidate only; core accepts on match\"}"
