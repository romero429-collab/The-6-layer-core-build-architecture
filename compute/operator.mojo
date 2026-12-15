# Layer 2. Subordinate numeric work.
# This function does not write kernel state and cannot grant a capability.
# If this file and the kernel disagree, the kernel is right.

fn dot(a: List[Int64], b: List[Int64]) raises -> Int64:
    if len(a) != len(b) or len(a) == 0 or len(a) > 64:
        raise Error("dot: length must be 1..=64 and equal")
    var acc = Int64(0)
    for i in range(len(a)):
        acc += a[i] * b[i]
    return acc
