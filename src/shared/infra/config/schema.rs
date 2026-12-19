//! Reads the JSON Schema of [Config](super::Config) to give text from the environment or a `${…}` its type,
//! to check ranges, and to tell secrets from other values.

use serde_json::{Number, Value};

use crate::shared::lib::tree::{self, Step};

/// The schema node for a value: follows `$ref` and picks the branch of an `Option` that isn't null.
fn resolve<'a>(root: &'a Value, mut node: &'a Value) -> &'a Value {
    for _ in 0..16 {
        if let Some(reference) = node.get("$ref").and_then(Value::as_str) {
            node = root.pointer(reference.trim_start_matches('#')).unwrap_or(&Value::Null);
        } else if let Some(branch) = ["anyOf", "oneOf"]
            .iter()
            .filter_map(|key| node.get(*key).and_then(Value::as_array))
            .flatten()
            .find(|branch| branch.get("type").and_then(Value::as_str) != Some("null"))
        {
            node = branch;
        } else {
            break;
        }
    }
    node
}

fn kind(node: &Value) -> Option<&str> {
    match node.get("type")? {
        Value::String(kind) => Some(kind),
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).find(|kind| *kind != "null"),
        _ => None,
    }
}

/// Text where the schema wants a number, a switch, or a list becomes one: `"40"` → 40, `"true"` → true,
/// `"entry, hall"` → ["entry", "hall"]. Text that doesn't parse stays text, so the type check names it.
pub fn coerce(value: &mut Value, schema: &Value) {
    walk_coerce(value, schema, schema);
}

fn walk_coerce(value: &mut Value, node: &Value, root: &Value) {
    let node = resolve(root, node);
    if let Value::String(text) = value {
        let text = text.trim();
        let typed = match kind(node) {
            Some("integer") => text.parse::<i64>().ok().map(Value::from),
            Some("number") => text.parse::<f64>().ok().and_then(Number::from_f64).map(Value::Number),
            Some("boolean") => match text.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(Value::Bool(true)),
                "false" | "0" | "no" | "off" => Some(Value::Bool(false)),
                _ => None,
            },
            Some("array") if text.is_empty() => Some(Value::Array(Vec::new())),
            Some("array") => Some(Value::Array(text.split(',').map(|item| Value::String(item.trim().to_owned())).collect())),
            _ => None,
        };
        if let Some(typed) = typed {
            *value = typed;
        }
    }
    match value {
        Value::Object(table) => {
            for (key, child) in table.iter_mut() {
                if let Some(child_node) = node.get("properties").and_then(|properties| properties.get(key)) {
                    walk_coerce(child, child_node, root);
                }
            }
        }
        Value::Array(items) => {
            if let Some(item_node) = node.get("items") {
                for item in items {
                    walk_coerce(item, item_node, root);
                }
            }
        }
        _ => {}
    }
}

/// The first number outside its `minimum`..`maximum`, as `path: must be from … to …`.
pub fn check_ranges(value: &Value, schema: &Value) -> Result<(), String> {
    for (steps, leaf) in tree::leaves(value) {
        let Some(number) = leaf.as_f64() else { continue };
        let Some(node) = node_at(schema, &steps) else { continue };
        let min = node.get("minimum").and_then(Value::as_f64);
        let max = node.get("maximum").and_then(Value::as_f64);
        if min.is_some_and(|min| number < min) || max.is_some_and(|max| number > max) {
            let bounds = match (min, max) {
                (Some(min), Some(max)) => format!("from {min} to {max}"),
                (Some(min), None) => format!("at least {min}"),
                (None, Some(max)) => format!("at most {max}"),
                (None, None) => unreachable!(),
            };
            return Err(format!("{}: must be {bounds}, not {leaf}", tree::path(&steps)));
        }
    }
    Ok(())
}

/// The schema node of the value at `steps`.
pub fn node_at<'a>(schema: &'a Value, steps: &[Step]) -> Option<&'a Value> {
    let mut node = resolve(schema, schema);
    for step in steps {
        let next = match step {
            Step::Key(key) => node.get("properties")?.get(key)?,
            Step::Index(_) => node.get("items")?,
        };
        node = resolve(schema, next);
    }
    Some(node)
}

/// Whether the schema marks the value at `steps` as a secret.
pub fn is_secret(schema: &Value, steps: &[Step]) -> bool {
    node_at(schema, steps).and_then(|node| node.get("writeOnly")).and_then(Value::as_bool).unwrap_or(false)
}
