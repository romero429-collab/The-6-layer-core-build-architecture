//! Layer 4. The host supplies `now_ms`. It does not read a clock inside the
//! core, and it does not hold state. Scheduling stays in Layer 1.

/// Envelope body for `task.due`. The integer is data, not a syscall.
pub fn due_payload(now_ms: i64) -> String {
    format!("{{\"now_ms\":{now_ms}}}")
}
