//! Tools call `Kernel::dispatch_json`. The presented token is checked first.
//! Layer 1 may then use a token it minted itself. The caller does not pick that token.

use std::sync::{Arc, Mutex};

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ErrorData as McpError};
use rmcp::{tool, tool_handler, tool_router, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::kernel::{Kernel, Layer};
use crate::mcp::audit::AuditLog;
use crate::mcp::capability::CallerContext;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QueryStateParams {
    pub key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ScheduleTaskParams {
    pub id: String,
    pub title: String,
    pub due_ms: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ComputeParams {
    pub id: String,
    pub a: Vec<i64>,
    pub b: Vec<i64>,
    /// Value the device returned for dot([1, 1], [1, 1]). Absent means the device missed.
    pub device_probe: Option<i64>,
}

#[derive(Clone)]
pub struct MainframeMcpServer {
    kernel: Arc<Mutex<Kernel>>,
    caller: CallerContext,
    audit: Arc<AuditLog>,
}

#[tool_router]
impl MainframeMcpServer {
    pub fn bind(kernel: Arc<Mutex<Kernel>>, caller: CallerContext, audit: Arc<AuditLog>) -> Self {
        Self {
            kernel,
            caller,
            audit,
        }
    }

    pub fn audit(&self) -> Arc<AuditLog> {
        Arc::clone(&self.audit)
    }

    #[tool(description = "Read one Layer 1 state record. Requires the read scope on the presented token.")]
    pub fn query_state(
        &self,
        Parameters(params): Parameters<QueryStateParams>,
    ) -> Result<CallToolResult, McpError> {
        self.gated("query_state", "read", json!({"key": params.key}), "state.get")
    }

    #[tool(description = "Schedule a task on the supplied due_ms. The kernel has no clock.")]
    pub fn schedule_task(
        &self,
        Parameters(params): Parameters<ScheduleTaskParams>,
    ) -> Result<CallToolResult, McpError> {
        self.gated(
            "schedule_task",
            "schedule",
            json!({"id": params.id, "label": params.title, "due_ms": params.due_ms}),
            "task.schedule",
        )
    }

    #[tool(description = "Run dot through the device probe, then the plugin, then the Layer 3 bridge.")]
    pub fn execute_compute(
        &self,
        Parameters(params): Parameters<ComputeParams>,
    ) -> Result<CallToolResult, McpError> {
        if let Err(reason) = self.require("compute.submit") {
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                "execute_compute",
                "SECURITY_DENIED",
                &reason,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(reason)]));
        }
        let mut kernel = self.kernel.lock().expect("kernel lock");
        let host = kernel
            .token(Layer::Host)
            .expect("host token")
            .to_string();
        let probe = params.device_probe.unwrap_or(-1);
        let first = dispatch(
            &mut kernel,
            &host,
            "host",
            "hs-device",
            "operator.handshake",
            json!({"target": "mobile", "probe": probe}),
        );
        if !first.ok {
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                "execute_compute",
                "SECURITY_DENIED",
                &first.detail,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(first.detail)]));
        }
        if first.via.as_deref() == Some("pending") {
            let plugin_probe = crate::compute::linked_plugin_code().unwrap_or(-1);
            let second = dispatch(
                &mut kernel,
                &host,
                "host",
                "hs-plugin",
                "operator.handshake",
                json!({"target": "mobile", "probe": plugin_probe}),
            );
            if !second.ok {
                self.audit.record(
                    &self.caller.session_id,
                    self.caller.origin,
                    "execute_compute",
                    "SECURITY_DENIED",
                    &second.detail,
                );
                return Ok(CallToolResult::error(vec![ContentBlock::text(second.detail)]));
            }
        }
        let submit_layer = layer_of_token(&kernel, &self.caller.token);
        let submitted = dispatch(
            &mut kernel,
            &self.caller.token,
            &submit_layer,
            "job",
            "compute.submit",
            json!({"id": params.id, "op": "dot", "input": {"a": params.a, "b": params.b}}),
        );
        if !submitted.ok {
            let decision = if submitted.code == "denied" {
                "SECURITY_DENIED"
            } else {
                "ERROR"
            };
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                "execute_compute",
                decision,
                &submitted.detail,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(submitted.detail)]));
        }
        let via = submitted.via.clone().unwrap_or_default();
        let (layer, token) = if via == "bridge" {
            (
                "bridge",
                kernel.token(Layer::Bridge).expect("bridge token").to_string(),
            )
        } else {
            (
                "operator",
                kernel.token(Layer::Operator).expect("operator token").to_string(),
            )
        };
        let value = expected_dot(&params.a, &params.b);
        let done = dispatch(
            &mut kernel,
            &token,
            layer,
            "done",
            "compute.complete",
            json!({"id": params.id, "output": {"value": value}}),
        );
        if !done.ok {
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                "execute_compute",
                "ERROR",
                &done.detail,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(done.detail)]));
        }
        let body = json!({
            "id": params.id,
            "via": via,
            "value": value,
            "checked_by": "core",
            "state_hash": kernel.state_hash(),
        });
        drop(kernel);
        self.audit.record(
            &self.caller.session_id,
            self.caller.origin,
            "execute_compute",
            "ALLOWED",
            &body.to_string(),
        );
        Ok(CallToolResult::success(vec![ContentBlock::text(body.to_string())]))
    }

    fn require(&self, scope: &str) -> Result<(), String> {
        let kernel = self.kernel.lock().expect("kernel lock");
        if kernel.has_scope(&self.caller.token, scope) {
            Ok(())
        } else {
            Err(format!(
                "SECURITY_DENIED: origin {} lacks scope {scope}",
                self.caller.origin
            ))
        }
    }

    fn gated(
        &self,
        method: &str,
        scope: &str,
        payload: Value,
        op: &str,
    ) -> Result<CallToolResult, McpError> {
        if let Err(reason) = self.require(scope) {
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                method,
                "SECURITY_DENIED",
                &reason,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(reason)]));
        }
        let layer = {
            let kernel = self.kernel.lock().expect("kernel lock");
            layer_of_token(&kernel, &self.caller.token)
        };
        let mut kernel = self.kernel.lock().expect("kernel lock");
        let outcome = dispatch(
            &mut kernel,
            &self.caller.token,
            &layer,
            method,
            op,
            payload,
        );
        if !outcome.ok {
            let decision = if outcome.code == "denied" {
                "SECURITY_DENIED"
            } else {
                "ERROR"
            };
            let detail = outcome.detail.clone();
            drop(kernel);
            self.audit.record(
                &self.caller.session_id,
                self.caller.origin,
                method,
                decision,
                &detail,
            );
            return Ok(CallToolResult::error(vec![ContentBlock::text(detail)]));
        }
        let body = outcome.raw.clone();
        let hash = kernel.state_hash();
        drop(kernel);
        let text = json!({"state_hash": hash, "result": body}).to_string();
        self.audit.record(
            &self.caller.session_id,
            self.caller.origin,
            method,
            "ALLOWED",
            &text,
        );
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }
}

#[tool_handler]
impl ServerHandler for MainframeMcpServer {}

struct Outcome {
    ok: bool,
    code: String,
    detail: String,
    via: Option<String>,
    raw: Value,
}

fn dispatch(
    kernel: &mut Kernel,
    token: &str,
    layer: &str,
    id: &str,
    op: &str,
    payload: Value,
) -> Outcome {
    let envelope = json!({
        "v": 1,
        "id": id,
        "layer": layer,
        "op": op,
        "capability": token,
        "payload": payload,
    });
    let raw: Value = serde_json::from_str(&kernel.dispatch_json(&envelope.to_string()))
        .unwrap_or_else(|err| json!({"ok": false, "error": {"code": "schema", "detail": err.to_string()}}));
    let ok = raw.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let code = raw
        .pointer("/error/code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let detail = raw
        .pointer("/error/detail")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let via = raw
        .pointer("/result/via")
        .and_then(Value::as_str)
        .map(str::to_string);
    Outcome {
        ok,
        code,
        detail,
        via,
        raw,
    }
}

fn layer_of_token(kernel: &Kernel, token: &str) -> String {
    for layer in [Layer::Ui, Layer::Adapter, Layer::Operator, Layer::Bridge, Layer::Host] {
        if kernel.token(layer) == Some(token) {
            return layer.as_str().to_string();
        }
    }
    "ui".to_string()
}

fn expected_dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
