//! Object key order is not part of the state. Objects are emitted with sorted keys.

use serde_json::{Map, Value};

pub fn canonical_json(value: &Value) -> String {
    serde_json::to_string(&normalize(value)).unwrap_or_else(|_| "null".to_string())
}

fn normalize(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = Map::new();
            for key in keys {
                out.insert(key.clone(), normalize(&map[key]));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(normalize).collect()),
        other => other.clone(),
    }
}
