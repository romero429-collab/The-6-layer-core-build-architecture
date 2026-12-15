# Layer 2 unit element. Selected unless --define=mojo=on.
# This file does not answer the mobile handshake.
# That is a failed probe, not an unavailable terminal state.
# Layer 1 then routes the job through the Layer 3 bridge.

fn run(op: String, payload: String) -> String:
    return "{\"handshake\":\"fail\",\"via\":\"bridge\",\"op\":\"" + op + "\",\"bytes\":" + String(len(payload)) + "}"
