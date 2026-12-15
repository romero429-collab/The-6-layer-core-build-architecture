//! C ABI. The caller passes a token Layer 1 minted. An origin code is not accepted.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{json, Value};

use crate::kernel::{Kernel, DEMO_SEED};
use crate::mcp::audit::AuditLog;
use crate::mcp::capability::CallerContext;
use crate::mcp::server::MainframeMcpServer;

static KERNEL: OnceLock<Arc<Mutex<Kernel>>> = OnceLock::new();
static AUDIT: OnceLock<Arc<AuditLog>> = OnceLock::new();

fn kernel() -> Arc<Mutex<Kernel>> {
    Arc::clone(KERNEL.get_or_init(|| Arc::new(Mutex::new(Kernel::boot(DEMO_SEED)))))
}

fn audit() -> Arc<AuditLog> {
    Arc::clone(AUDIT.get_or_init(|| Arc::new(AuditLog::default())))
}

/// `capability` is a boot token. `jsonrpc` is one JSON-RPC 2.0 object.
/// The caller frees the result with `core_mcp_free_string`.
#[no_mangle]
pub extern "C" fn core_mcp_dispatch(
    capability: *const c_char,
    jsonrpc: *const c_char,
) -> *mut c_char {
    if capability.is_null() || jsonrpc.is_null() {
        return std::ptr::null_mut();
    }
    let capability = unsafe { CStr::from_ptr(capability) }.to_string_lossy();
    let jsonrpc = unsafe { CStr::from_ptr(jsonrpc) }.to_string_lossy();
    let response = handle_jsonrpc(&capability, &jsonrpc);
    CString::new(response)
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn core_mcp_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }
}

fn handle_jsonrpc(capability: &str, raw: &str) -> String {
    let value: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(err) => {
            return rpc_error(Value::Null, -32700, &format!("parse: {err}"));
        }
    };
    let id = value.get("id").cloned().unwrap_or(Value::Null);
    let method = value.get("method").and_then(Value::as_str).unwrap_or("");
    if method == "initialize" {
        return json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2025-11-25",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "layer1-mcp", "version": "0.1.0"}
            }
        })
        .to_string();
    }
    if method != "tools/call" {
        return rpc_error(id, -32601, "method not found");
    }
    let name = value
        .pointer("/params/name")
        .and_then(Value::as_str)
        .unwrap_or("");
    let arguments = value
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let kernel = kernel();
    let known = {
        let guard = kernel.lock().expect("kernel lock");
        guard.has_scope(capability, "read")
            || guard.has_scope(capability, "schedule")
            || guard.has_scope(capability, "compute.submit")
            || guard.has_scope(capability, "write")
    };
    if !known && capability != "internal" {
        let has_any = {
            let guard = kernel.lock().expect("kernel lock");
            [
                crate::kernel::Layer::Ui,
                crate::kernel::Layer::Adapter,
                crate::kernel::Layer::Operator,
                crate::kernel::Layer::Bridge,
                crate::kernel::Layer::Host,
            ]
            .iter()
            .any(|layer| guard.token(*layer) == Some(capability))
        };
        if !has_any {
            audit().record("ffi", "unknown", name, "SECURITY_DENIED", "unknown capability");
            return rpc_result(id, true, "SECURITY_DENIED: unknown capability");
        }
    }
    let caller = CallerContext::bind("ffi", "ffi", capability);
    let server = MainframeMcpServer::bind(kernel, caller, audit());
    let result = match name {
        "query_state" => {
            let key = arguments.get("key").and_then(Value::as_str).unwrap_or("");
            server.query_state(rmcp::handler::server::wrapper::Parameters(
                crate::mcp::server::QueryStateParams { key: key.to_string() },
            ))
        }
        "schedule_task" => {
            let id = arguments.get("id").and_then(Value::as_str).unwrap_or("");
            let title = arguments.get("title").and_then(Value::as_str).unwrap_or("");
            let due_ms = arguments.get("due_ms").and_then(Value::as_i64).unwrap_or(0);
            server.schedule_task(rmcp::handler::server::wrapper::Parameters(
                crate::mcp::server::ScheduleTaskParams {
                    id: id.to_string(),
                    title: title.to_string(),
                    due_ms,
                },
            ))
        }
        _ => {
            return rpc_error(id, -32602, "unknown tool");
        }
    };
    match result {
        Ok(call) => {
            let text = call
                .content
                .iter()
                .find_map(|block| match block {
                    rmcp::model::ContentBlock::Text(text) => Some(text.text.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let is_error = call.is_error.unwrap_or(false);
            rpc_result(id, is_error, &text)
        }
        Err(err) => rpc_error(id, -32603, &err.to_string()),
    }
}

fn rpc_error(id: Value, code: i64, message: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": message}
    })
    .to_string()
}

fn rpc_result(id: Value, is_error: bool, text: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {"content": [{"type": "text", "text": text}], "isError": is_error}
    })
    .to_string()
}
