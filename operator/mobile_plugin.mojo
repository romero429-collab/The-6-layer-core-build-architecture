# Mobile Mojo plugin. This is the second handshake.
# The first handshake is the device itself. This file is called only if that one fails.
# Probe: dot([1, 1], [1, 1]) = 2.
# If this probe also fails, Layer 1 routes the job through the Layer 3 bridge.

fn handshake() -> Int64:
    return 1 * 1 + 1 * 1

fn run(op: String, payload: String) -> String:
    return "{\"plugin\":\"mobile\",\"op\":\"" + op + "\",\"bytes\":" + String(len(payload)) + "}"
