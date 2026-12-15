//! Synthetic Layer 2 for iOS and Android.
//! Handshake code 1. Native Mojo is 2. The stub is 0.
//! `dot` is the only operation Layer 1 will commit. The float operations
//! are advisory and are not written into the state hash.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_MOBILE_ARENA_BYTES: usize = 128 * 1024 * 1024;
const MAX_DOT_LEN: usize = 64;

static ACTIVE_ARENA_BYTES: AtomicUsize = AtomicUsize::new(0);
static ARENA_CEILING: AtomicUsize = AtomicUsize::new(MAX_MOBILE_ARENA_BYTES);

/// Operations this backend implements. Layer 1 admits only `dot`.
pub const KERNEL_OPS: &[&str] = &["dot", "vector_dot", "cosine_similarity"];

#[no_mangle]
pub extern "C" fn core_build_plugin_handshake() -> i64 {
    1
}

#[no_mangle]
pub extern "C" fn core_build_mojo_execute(
    kernel_op: *const c_char,
    input_json: *const c_char,
    output_buf: *mut c_char,
    output_buf_len: usize,
) -> c_int {
    if kernel_op.is_null() || input_json.is_null() || output_buf.is_null() || output_buf_len == 0 {
        return -1;
    }
    let op = unsafe { CStr::from_ptr(kernel_op) }.to_string_lossy();
    let input = unsafe { CStr::from_ptr(input_json) }.to_string_lossy();
    let payload = match run_kernel_op(&op, &input) {
        Ok(body) => body,
        Err(code) => format!(
            "{{\"status\":\"error\",\"engine\":\"synthetic_mojo_mobile\",\"code\":\"{code}\"}}"
        ),
    };
    let Ok(c_out) = CString::new(payload) else {
        return -2;
    };
    let bytes = c_out.as_bytes_with_nul();
    if bytes.len() > output_buf_len {
        return -3;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), output_buf as *mut u8, bytes.len());
    }
    0
}

fn run_kernel_op(kernel_op: &str, input_json: &str) -> Result<String, &'static str> {
    if !KERNEL_OPS.contains(&kernel_op) {
        return Err("UNSUPPORTED_KERNEL_OP");
    }
    let (a, b) = parse_pair(input_json)?;
    if a.len() != b.len() || a.is_empty() || a.len() > MAX_DOT_LEN {
        return Err("DIMENSION_MISMATCH");
    }
    let estimated = a.len() * std::mem::size_of::<f64>() * 2;
    let ceiling = ARENA_CEILING.load(Ordering::SeqCst);
    let prev = ACTIVE_ARENA_BYTES.fetch_add(estimated, Ordering::SeqCst);
    if prev + estimated > ceiling {
        ACTIVE_ARENA_BYTES.fetch_sub(estimated, Ordering::SeqCst);
        return Err("RESOURCE_THROTTLED");
    }
    let outcome = match kernel_op {
        "dot" => match dot_i64(&a, &b) {
            Ok(value) => Ok(format!(
                "{{\"status\":\"ok\",\"engine\":\"synthetic_mojo_mobile\",\"handshake_code\":1,\"kernel_op\":\"dot\",\"value\":{value}}}"
            )),
            Err(code) => Err(code),
        },
        "vector_dot" => {
            let raw: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
            Ok(advisory("vector_dot", raw))
        }
        "cosine_similarity" => Ok(advisory("cosine_similarity", cosine(&a, &b))),
        _ => Err("UNSUPPORTED_KERNEL_OP"),
    };
    ACTIVE_ARENA_BYTES.fetch_sub(estimated, Ordering::SeqCst);
    outcome
}

fn dot_i64(a: &[f64], b: &[f64]) -> Result<i64, &'static str> {
    let mut acc: i64 = 0;
    for (x, y) in a.iter().zip(b) {
        if x.fract() != 0.0 || y.fract() != 0.0 {
            return Err("DOT_REQUIRES_INTEGERS");
        }
        let xi = *x as i64;
        let yi = *y as i64;
        if xi as f64 != *x || yi as f64 != *y {
            return Err("DOT_REQUIRES_INTEGERS");
        }
        let product = xi.checked_mul(yi).ok_or("OVERFLOW")?;
        acc = acc.checked_add(product).ok_or("OVERFLOW")?;
    }
    Ok(acc)
}

fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm_a = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm_b = b.iter().map(|y| y * y).sum::<f64>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot / (norm_a * norm_b)
    }
}

fn advisory(op: &str, raw: f64) -> String {
    let scaled = (raw * 100_000.0).round() as i64;
    let rounded = (scaled as f64) / 100_000.0;
    format!(
        "{{\"status\":\"ok\",\"engine\":\"synthetic_mojo_mobile\",\"handshake_code\":1,\"kernel_op\":\"{op}\",\"result_scaled_i64\":{scaled},\"result_canonical\":{rounded}}}"
    )
}

fn parse_pair(input: &str) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
    let a = array_after(input, "\"a\"").ok_or("INVALID_INPUT_JSON")?;
    let b = array_after(input, "\"b\"").ok_or("INVALID_INPUT_JSON")?;
    Ok((a, b))
}

fn array_after(input: &str, key: &str) -> Option<Vec<f64>> {
    let start = input.find(key)? + key.len();
    let rest = &input[start..];
    let open = rest.find('[')?;
    let close = rest[open..].find(']')?;
    let body = &rest[open + 1..open + close];
    let mut out = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        out.push(part.parse::<f64>().ok()?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static GATE: Mutex<()> = Mutex::new(());

    #[test]
    fn handshake_returns_synthetic_code_one() {
        assert_eq!(core_build_plugin_handshake(), 1);
    }

    #[test]
    fn dot_is_the_integer_the_kernel_checks() {
        let _hold = GATE.lock().unwrap();
        let op = CString::new("dot").unwrap();
        let input = CString::new(r#"{"a":[1,2],"b":[3,4]}"#).unwrap();
        let mut buf = vec![0u8; 1024];
        let rc = core_build_mojo_execute(
            op.as_ptr(),
            input.as_ptr(),
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
        );
        assert_eq!(rc, 0);
        let out = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) }
            .to_str()
            .unwrap();
        assert!(out.contains("\"value\":11"));
        assert!(out.contains("\"kernel_op\":\"dot\""));
    }

    #[test]
    fn cosine_is_quantized_and_not_a_kernel_commit() {
        let _hold = GATE.lock().unwrap();
        let op = CString::new("cosine_similarity").unwrap();
        let input = CString::new(r#"{"a":[1.0,2.0,3.0],"b":[1.0,2.0,3.0]}"#).unwrap();
        let mut buf = vec![0u8; 1024];
        let rc = core_build_mojo_execute(
            op.as_ptr(),
            input.as_ptr(),
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
        );
        assert_eq!(rc, 0);
        let out = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) }
            .to_str()
            .unwrap();
        assert!(
            out.contains("\"result_scaled_i64\":100000"),
            "cosine output was {out}"
        );
        assert_eq!(KERNEL_OPS[0], "dot");
    }

    #[test]
    fn arena_ceiling_returns_throttled() {
        let _hold = GATE.lock().unwrap();
        ARENA_CEILING.store(8, Ordering::SeqCst);
        let err = run_kernel_op("dot", r#"{"a":[1,2],"b":[3,4]}"#);
        ARENA_CEILING.store(MAX_MOBILE_ARENA_BYTES, Ordering::SeqCst);
        ACTIVE_ARENA_BYTES.store(0, Ordering::SeqCst);
        assert_eq!(err, Err("RESOURCE_THROTTLED"));
    }
}
