# Layer 2, feature off. The unit element.
# Bazel selects this file unless --define=mojo=on.
# The stub must complete every call. It does not own state.

fn run(op: String, payload: String) -> String:
    return "{\"available\": false, \"implementation\": \"unavailable\", \"op\": \"" + op + "\", \"echo_len\": " + String(len(payload)) + "}"
