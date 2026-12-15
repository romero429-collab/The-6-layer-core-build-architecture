//! Host-registered Layer 2 probe.
//!
//! `//core:kernel` does not link `//:core_build_layer2`. The host registers
//! the C handshake after it links that library. No registration means the
//! JSON probe is used, and only when the mojo feature is on.

use std::sync::Mutex;

pub type PluginHandshake = unsafe extern "C" fn() -> i64;

static PLUGIN: Mutex<Option<PluginHandshake>> = Mutex::new(None);

pub fn register_plugin_handshake(f: PluginHandshake) {
    *PLUGIN.lock().expect("plugin handshake lock") = Some(f);
}

pub fn clear_plugin_handshake() {
    *PLUGIN.lock().expect("plugin handshake lock") = None;
}

pub fn linked_plugin_code() -> Option<i64> {
    let guard = PLUGIN.lock().expect("plugin handshake lock");
    guard.map(|f| unsafe { f() })
}
