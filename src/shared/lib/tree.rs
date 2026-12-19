//! Trees of settings as JSON values: merge them, address them by path, list their leaves.

use serde_json::{Map, Value};

/// Tables merge key by key. Anything else, arrays included, replaces.
pub fn merge(base: Value, over: Value) -> Value {
    match (base, over) {
        (Value::Object(mut base), Value::Object(over)) => {
            for (key, value) in over {
                let merged = match base.remove(&key) {
                    Some(old) => merge(old, value),
                    None => value,
                };
                base.insert(key, merged);
            }
            Value::Object(base)
        }
        (_, over) => over,
    }
}

/// One step of a path: a table's key or a list's index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Key(String),
    Index(usize),
}

/// Writes `value` at `steps`, creating tables on the way. A list's item must exist already.
pub fn set(tree: &mut Value, steps: &[Step], value: Value) -> Result<(), String> {
    let Some((last, parents)) = steps.split_last() else {
        *tree = value;
        return Ok(());
    };
    let mut node = tree;
    for (i, step) in parents.iter().enumerate() {
        node = child(node, step, &steps[..=i])?;
    }
    match (node, last) {
        (Value::Object(table), Step::Key(key)) => {
            table.insert(key.clone(), value);
            Ok(())
        }
        (node, step) => {
            *child(node, step, steps)? = value;
            Ok(())
        }
    }
}

fn child<'a>(node: &'a mut Value, step: &Step, so_far: &[Step]) -> Result<&'a mut Value, String> {
    match (node, step) {
        (Value::Object(table), Step::Key(key)) => Ok(table.entry(key.clone()).or_insert_with(|| Value::Object(Map::new()))),
        (Value::Array(items), Step::Index(index)) => {
            let count = items.len();
            items.get_mut(*index).ok_or_else(|| format!("{} doesn't exist: the list has {count} items", path(so_far)))
        }
        (Value::Array(_), Step::Key(_)) => Err(format!("{} is a list: use an item's number", path(&so_far[..so_far.len() - 1]))),
        _ => Err(format!("{} isn't a table", path(&so_far[..so_far.len() - 1]))),
    }
}

/// The value at `steps`, if there is one.
pub fn get<'a>(tree: &'a Value, steps: &[Step]) -> Option<&'a Value> {
    steps.iter().try_fold(tree, |node, step| match step {
        Step::Key(key) => node.get(key),
        Step::Index(index) => node.get(index),
    })
}

/// A path as people write it: `cameras[1].url`.
pub fn path(steps: &[Step]) -> String {
    let mut out = String::new();
    for step in steps {
        match step {
            Step::Key(key) if out.is_empty() => out.push_str(key),
            Step::Key(key) => {
                out.push('.');
                out.push_str(key);
            }
            Step::Index(index) => out.push_str(&format!("[{index}]")),
        }
    }
    out
}

/// Every value that is neither a table nor a list, with its path, in the tree's order. An empty list is a leaf.
pub fn leaves(tree: &Value) -> Vec<(Vec<Step>, &Value)> {
    fn walk<'a>(node: &'a Value, at: &mut Vec<Step>, out: &mut Vec<(Vec<Step>, &'a Value)>) {
        match node {
            Value::Object(table) => {
                for (key, value) in table {
                    at.push(Step::Key(key.clone()));
                    walk(value, at, out);
                    at.pop();
                }
            }
            Value::Array(items) if !items.is_empty() && items.iter().any(|item| item.is_object() || item.is_array()) => {
                for (index, value) in items.iter().enumerate() {
                    at.push(Step::Index(index));
                    walk(value, at, out);
                    at.pop();
                }
            }
            _ => out.push((at.clone(), node)),
        }
    }
    let mut out = Vec::new();
    walk(tree, &mut Vec::new(), &mut out);
    out
}
