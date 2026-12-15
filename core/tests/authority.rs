use kernel::Kernel;
use serde_json::Value;

fn env(id: &str, layer: &str, op: &str, token: &str, payload: &str) -> String {
    format!(r#"{{"v":1,"id":"{id}","layer":"{layer}","op":"{op}","capability":"{token}","payload":{payload}}}"#)
}

fn dispatch(kernel: &mut Kernel, raw: &str) -> Value {
    serde_json::from_str(&kernel.dispatch_json(raw)).unwrap()
}

fn token(kernel: &Kernel, layer: &str) -> String {
    let record: Value = serde_json::from_str(&kernel.boot_record()).unwrap();
    record["tokens"][layer].as_str().unwrap().to_string()
}

#[test]
fn outer_layer_cannot_grant_and_hash_holds() {
    let mut kernel = Kernel::boot(b"seed");
    let before = kernel.state_hash();
    let ui = token(&kernel, "ui");
    let response = dispatch(&mut kernel, &env("g1", "ui", "cap.issue", &ui, r#"{"scope":"write"}"#));
    assert_eq!(response["ok"], false);
    assert_eq!(response["error"]["detail"], "outer layers cannot grant permissions");
    assert_eq!(kernel.state_hash(), before);
}

#[test]
fn capability_is_bound_to_its_layer() {
    let mut kernel = Kernel::boot(b"seed");
    let adapter = token(&kernel, "adapter");
    let response = dispatch(&mut kernel, &env("s1", "ui", "state.put", &adapter, r#"{"key":"a","value":1}"#));
    assert!(response["error"]["detail"].as_str().unwrap().contains("bound to layer 'adapter'"));
}

#[test]
fn ui_cannot_open_camera_adapter_can() {
    let mut kernel = Kernel::boot(b"seed");
    let ui = token(&kernel, "ui");
    let adapter = token(&kernel, "adapter");
    let denied = dispatch(&mut kernel, &env("p1", "ui", "peripheral.open", &ui, r#"{"device":"camera"}"#));
    assert!(denied["error"]["detail"].as_str().unwrap().contains("lacks scope 'peripheral'"));
    let opened = dispatch(&mut kernel, &env("p2", "adapter", "peripheral.open", &adapter, r#"{"device":"camera"}"#));
    assert_eq!(opened["ok"], true);
}

#[test]
fn dot_product_accepts_only_the_exact_i64() {
    let mut kernel = Kernel::boot(b"seed");
    let ui = token(&kernel, "ui");
    let compute = token(&kernel, "compute");
    let input = r#"{"id":"j1","op":"dot","input":{"a":[1,2,3],"b":[4,5,6]}}"#;
    assert_eq!(dispatch(&mut kernel, &env("jsub", "ui", "compute.submit", &ui, input))["ok"], true);
    let pending = kernel.state_hash();
    let wrong = dispatch(&mut kernel, &env("jbad", "compute", "compute.complete", &compute, r#"{"id":"j1","output":{"value":31}}"#));
    assert!(wrong["error"]["detail"].as_str().unwrap().contains("31 != acceptance 32"));
    assert_eq!(kernel.state_hash(), pending);
    assert_eq!(dispatch(&mut kernel, &env("jok", "compute", "compute.complete", &compute, r#"{"id":"j1","output":{"value":32}}"#))["ok"], true);
}

#[test]
fn replay_and_snapshot_detect_tamper() {
    let mut kernel = Kernel::boot(b"seed");
    let ui = token(&kernel, "ui");
    dispatch(&mut kernel, &env("a", "ui", "state.put", &ui, r#"{"key":"k","value":{"z":1,"a":2}}"#));
    let replay = dispatch(&mut kernel, &env("c", "ui", "log.replay", &ui, "{}"));
    assert_eq!(replay["result"]["match"], true);
    let snapshot = kernel.export_snapshot();
    let mut restored = Kernel::import_snapshot(&snapshot).unwrap();
    assert_eq!(dispatch(&mut restored, &env("r", "ui", "state.get", &ui, r#"{"key":"k"}"#))["result"]["value"]["a"], 2);
    let mut tampered: Value = serde_json::from_str(&snapshot).unwrap();
    tampered["state_hash"] = Value::String("dead".into());
    assert!(Kernel::import_snapshot(&tampered.to_string()).is_err());
}

#[test]
fn key_order_does_not_change_the_hash() {
    let mut left = Kernel::boot(b"seed");
    let mut right = Kernel::boot(b"seed");
    let ui = token(&left, "ui");
    dispatch(&mut left, &env("a", "ui", "state.put", &ui, r#"{"key":"k","value":{"z":1,"a":2}}"#));
    dispatch(&mut right, &env("a", "ui", "state.put", &ui, r#"{"key":"k","value":{"a":2,"z":1}}"#));
    assert_eq!(left.state_hash(), right.state_hash());
}

#[test]
fn clock_is_data() {
    let mut kernel = Kernel::boot(b"seed");
    let ui = token(&kernel, "ui");
    dispatch(&mut kernel, &env("t", "ui", "task.schedule", &ui, r#"{"id":"t1","due_ms":50,"label":"later"}"#));
    let early = dispatch(&mut kernel, &env("d0", "ui", "task.due", &ui, r#"{"now_ms":49}"#));
    assert_eq!(early["result"]["tasks"].as_array().unwrap().len(), 0);
    let due = dispatch(&mut kernel, &env("d1", "ui", "task.due", &ui, r#"{"now_ms":50}"#));
    assert_eq!(due["result"]["tasks"].as_array().unwrap().len(), 1);
}

#[test]
fn core_is_not_a_bus_participant() {
    let mut kernel = Kernel::boot(b"seed");
    let response = dispatch(&mut kernel, r#"{"v":1,"id":"c1","layer":"core","op":"state.get","payload":{"key":"a"}}"#);
    assert_eq!(response["error"]["detail"], "core is not a bus participant");
}
