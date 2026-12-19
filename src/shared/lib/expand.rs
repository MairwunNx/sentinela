//! `${…}` references in text, expanded the way docker compose does it.

/// Expands `${NAME}`, `${NAME:-default}` (unset or empty), `${NAME-default}` (unset), `${NAME:?message}` and
/// `${NAME?message}` (an error when unset or empty, or unset). `$$` is a literal `$`, so `$${` gives `${`.
/// An unset `${NAME}` without a default becomes empty and adds a warning that names `at`, never a value.
pub fn expand(text: &str, lookup: impl Fn(&str) -> Option<String>, at: &str, warnings: &mut Vec<String>) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(dollar) = rest.find('$') {
        out.push_str(&rest[..dollar]);
        let after = &rest[dollar + 1..];
        if let Some(tail) = after.strip_prefix('$') {
            out.push('$');
            rest = tail;
        } else if let Some(body) = after.strip_prefix('{') {
            let end = body.find('}').ok_or_else(|| format!("{at}: ${{ without a closing }}"))?;
            out.push_str(&reference(&body[..end], &lookup, at, warnings)?);
            rest = &body[end + 1..];
        } else {
            out.push('$');
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
}

fn reference(body: &str, lookup: &impl Fn(&str) -> Option<String>, at: &str, warnings: &mut Vec<String>) -> Result<String, String> {
    let name_end = body.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(body.len());
    let (name, operator) = body.split_at(name_end);
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(format!("{at}: ${{{body}}} doesn't start with a variable's name"));
    }
    let value = lookup(name);
    let colon = operator.starts_with(':');
    let operator = operator.strip_prefix(':').unwrap_or(operator);
    let missing = value.is_none() || (colon && value.as_deref() == Some(""));
    if let Some(default) = operator.strip_prefix('-') {
        return Ok(if missing { default.to_owned() } else { value.unwrap_or_default() });
    }
    if let Some(message) = operator.strip_prefix('?') {
        if missing {
            let why = if message.is_empty() { String::new() } else { format!(": {message}") };
            return Err(format!("{at}: {name} is not set{why}"));
        }
        return Ok(value.unwrap_or_default());
    }
    if !operator.is_empty() || colon {
        return Err(format!("{at}: ${{{body}}} isn't a reference: use ${{NAME}}, ${{NAME:-default}}, or ${{NAME:?message}}"));
    }
    if value.is_none() {
        warnings.push(format!("{at}: {name} is not set, so it's empty"));
    }
    Ok(value.unwrap_or_default())
}
