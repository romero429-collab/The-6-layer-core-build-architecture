use std::sync::{Arc, Mutex};

use kernel::mcp::{
    start_opt_in_http_gateway, AuditLog, CallerContext, ComputeParams, HttpGatewayConfig,
    MainframeMcpServer, ScheduleTaskParams,
};
use kernel::{Kernel, Layer, DEMO_SEED};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::ContentBlock;
use serde_json::json;

fn server(layer: Layer) -> (MainframeMcpServer, Arc<Mutex<Kernel>>) {
    let kernel = Arc::new(Mutex::new(Kernel::boot(DEMO_SEED)));
    let token = kernel.lock().unwrap().token(layer).unwrap().to_string();
    let caller = CallerContext::bind("test", layer.as_str(), token);
    let server = MainframeMcpServer::bind(Arc::clone(&kernel), caller, Arc::new(AuditLog::default()));
    (server, kernel)
}

fn text(result: &rmcp::model::CallToolResult) -> String {
    result
        .content
        .iter()
        .find_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn denied_schedule_does_not_move_the_hash() {
    let (mcp, kernel) = server(Layer::Bridge);
    let before = kernel.lock().unwrap().state_hash();
    let result = mcp
        .schedule_task(Parameters(ScheduleTaskParams {
            id: "t1".into(),
            title: "pay".into(),
            due_ms: 5,
        }))
        .unwrap();
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("SECURITY_DENIED"));
    assert_eq!(kernel.lock().unwrap().state_hash(), before);
    let denied = mcp.audit().entries();
    assert_eq!(denied.len(), 1);
    assert_eq!(denied[0].decision, "SECURITY_DENIED");
}

#[test]
fn schedule_is_replayed_from_the_kernel_log() {
    let (mcp, kernel) = server(Layer::Ui);
    let result = mcp
        .schedule_task(Parameters(ScheduleTaskParams {
            id: "t1".into(),
            title: "pay".into(),
            due_ms: 5,
        }))
        .unwrap();
    assert_ne!(result.is_error, Some(true));
    let mut guard = kernel.lock().unwrap();
    let token = guard.token(Layer::Bridge).unwrap().to_string();
    let replay: serde_json::Value = serde_json::from_str(&guard.dispatch_json(
        &json!({
            "v": 1,
            "id": "replay",
            "layer": "bridge",
            "op": "log.replay",
            "capability": token,
            "payload": {}
        })
        .to_string(),
    ))
    .unwrap();
    assert_eq!(replay["result"]["match"], true);
    assert_eq!(replay["result"]["replay_hash"], guard.state_hash());
}

#[test]
fn http_gateway_is_off_by_default() {
    let kernel = Arc::new(Mutex::new(Kernel::boot(DEMO_SEED)));
    let token = kernel.lock().unwrap().token(Layer::Bridge).unwrap().to_string();
    let err = start_opt_in_http_gateway(&HttpGatewayConfig::default(), kernel, &token).unwrap_err();
    assert!(err.contains("enabled = false"));
}

#[test]
fn compute_without_a_plugin_uses_the_bridge() {
    let (mcp, _kernel) = server(Layer::Ui);
    let result = mcp
        .execute_compute(Parameters(ComputeParams {
            id: "dot1".into(),
            a: vec![1, 2],
            b: vec![3, 4],
            device_probe: None,
        }))
        .unwrap();
    assert_ne!(result.is_error, Some(true));
    let body = text(&result);
    assert!(body.contains("\"via\":\"bridge\""));
    assert!(body.contains("\"value\":11"));
    assert!(body.contains("\"checked_by\":\"core\""));
}
