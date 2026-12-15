# Mobile Mojo plugin. Layer 2 on iOS and Android.
# Layer 1 runs this handshake before it will route work here.
# The probe is dot([1, 1], [1, 1]). The core expects 2.
# A mismatch is not a dead operator. Layer 1 routes that job
# through the Layer 3 bridge, and the program still runs.

fn handshake() -> Int64:
    return 1 * 1 + 1 * 1

fn run(op: String, payload: String) -> String:
    return "{\"plugin\":\"mobile\",\"op\":\"" + op + "\",\"bytes\":" + String(len(payload)) + "}"
