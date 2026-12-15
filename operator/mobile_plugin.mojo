# Second handshake. Called only after the device probe fails.
# Probe: dot([1, 1], [1, 1]) = 2.
# If this also fails, Layer 1 routes the job through the Layer 3 bridge.

@export
fn handshake() -> Int:
    return 1 * 1 + 1 * 1
