use std::sync::Mutex;

use kernel::{clear_plugin_handshake, register_plugin_handshake, Kernel, Layer, DEMO_SEED};
use serde_json::{json, Value};

static GATE: Mutex<()> = Mutex::new(());

unsafe extern "C" fn stub_returns_zero() -> i64 {
    0
}

unsafe extern "C" fn synthetic_returns_one() -> i64 {
    1
}

fn send(kernel: &mut Kernel, id: &str, layer: Layer, op: &str, payload: Value) -> Value {
    let token = kernel.token(layer).unwrap().to_string();
    let raw = json!({
        "v": 1,
        "id": id,
        "layer": layer.as_str(),
        "op": op,
        "capability": token,
        "payload": payload,
    });
    serde_json::from_str(&kernel.dispatch_json(&raw.to_string())).unwrap()
}

#[test]
fn registered_stub_zero_fails_the_plugin_even_if_the_json_probe_is_2() {
    let _hold = GATE.lock().unwrap();
    register_plugin_handshake(stub_returns_zero);
    let mut kernel = Kernel::boot(DEMO_SEED);
    let device = send(
        &mut kernel,
        "d",
        Layer::Host,
        "operator.handshake",
        json!({"target": "mobile", "probe": 1}),
    );
    assert_eq!(device["result"]["via"], "pending");
    let plugin = send(
        &mut kernel,
        "p",
        Layer::Host,
        "operator.handshake",
        json!({"target": "mobile", "probe": 2}),
    );
    assert_eq!(plugin["result"]["stage"], "plugin");
    assert_eq!(plugin["result"]["handshake"], "fail");
    assert_eq!(plugin["result"]["via"], "bridge");
    assert_eq!(plugin["result"]["backend"], "bridge");
    clear_plugin_handshake();
}

#[test]
fn synthetic_code_one_routes_to_the_operator() {
    let _hold = GATE.lock().unwrap();
    register_plugin_handshake(synthetic_returns_one);
    let mut kernel = Kernel::boot(DEMO_SEED);
    let device = send(
        &mut kernel,
        "d",
        Layer::Host,
        "operator.handshake",
        json!({"target": "mobile", "probe": 1}),
    );
    assert_eq!(device["result"]["via"], "pending");
    let plugin = send(
        &mut kernel,
        "p",
        Layer::Host,
        "operator.handshake",
        json!({"target": "mobile", "probe": 2}),
    );
    assert_eq!(plugin["result"]["handshake"], "pass");
    assert_eq!(plugin["result"]["via"], "operator");
    assert_eq!(plugin["result"]["backend"], "synthetic");
    let token = kernel.token(Layer::Bridge).unwrap().to_string();
    let replay: Value = serde_json::from_str(&kernel.dispatch_json(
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
    clear_plugin_handshake();
}