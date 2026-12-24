//! The calls of the physics tools with their answers. The tests of RPC, MCP and the CLI use the same
//! ones.

use serde_json::Value;

/// Each case has a scene file, the RPC method, its parameters and the answer. The ids are the
/// ones after the first `scene.load` of a game.
pub fn all() -> Vec<Value> {
    serde_json::from_str(include_str!("cases.json")).unwrap()
}

/// Compares two answers. The contact point of a shape cast is not exact.
pub fn assert_same(answer: &Value, expected: &Value, call: &Value) {
    assert!(same(answer, expected), "{call}: {answer} is not {expected}");
}

fn same(answer: &Value, expected: &Value) -> bool {
    match (answer, expected) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|b| same(v, b)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Number(a), Value::Number(b)) if a.is_f64() && b.is_f64() => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 0.01
        }
        _ => answer == expected,
    }
}
