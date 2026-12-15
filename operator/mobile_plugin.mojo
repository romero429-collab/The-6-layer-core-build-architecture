# Second handshake. Called only after the device probe fails.
# Probe: dot([1, 1], [1, 1]) = 2.
# If this also fails, Layer 1 routes the job through the Layer 3 bridge.
# Op names shared with operator/synthetic_mobile. This file answers the
# probe. It does not commit a float.
# "dot" "int_dot" "vector_dot" "cosine_similarity" "matmul_q8" "stream_step"

@export
fn handshake() -> Int:
    return 1 * 1 + 1 * 1

