use serde_json::Value;

const POINTS_PER_LINE: usize = 6;

/// Formats JSON so that people can read it: small objects and rows of points stay on one line.
pub(super) fn format_json(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0);
    out.push('\n');
    out
}

fn write_value(out: &mut String, value: &Value, indent: usize) {
    match value {
        Value::Object(fields) if fields.values().any(is_container) => {
            let items = fields.iter().map(|(key, value)| {
                move |out: &mut String| {
                    write_scalar(out, &Value::from(key.as_str()));
                    out.push_str(": ");
                    write_value(out, value, indent + 2);
                }
            });
            write_lines(out, ['{', '}'], indent, items);
        }
        Value::Array(items) if items.iter().all(Value::is_array) && !items.is_empty() => {
            let rows = items.chunks(POINTS_PER_LINE).map(|row| {
                move |out: &mut String| {
                    for (i, point) in row.iter().enumerate() {
                        out.push_str(if i > 0 { ", " } else { "" });
                        write_inline(out, point);
                    }
                }
            });
            write_lines(out, ['[', ']'], indent, rows);
        }
        Value::Array(items) if items.iter().any(is_container) => {
            let items = items
                .iter()
                .map(|item| move |out: &mut String| write_value(out, item, indent + 2));
            write_lines(out, ['[', ']'], indent, items);
        }
        _ => write_inline(out, value),
    }
}

fn write_lines(
    out: &mut String,
    [open, close]: [char; 2],
    indent: usize,
    lines: impl Iterator<Item = impl Fn(&mut String)>,
) {
    out.push(open);
    for (i, write_line) in lines.enumerate() {
        out.push_str(if i > 0 { ",\n" } else { "\n" });
        out.push_str(&" ".repeat(indent + 2));
        write_line(out);
    }
    out.push('\n');
    out.push_str(&" ".repeat(indent));
    out.push(close);
}

fn write_inline(out: &mut String, value: &Value) {
    match value {
        Value::Object(fields) if fields.is_empty() => out.push_str("{}"),
        Value::Object(fields) => {
            out.push_str("{ ");
            for (i, (key, value)) in fields.iter().enumerate() {
                out.push_str(if i > 0 { ", " } else { "" });
                write_scalar(out, &Value::from(key.as_str()));
                out.push_str(": ");
                write_inline(out, value);
            }
            out.push_str(" }");
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                out.push_str(if i > 0 { ", " } else { "" });
                write_inline(out, item);
            }
            out.push(']');
        }
        _ => write_scalar(out, value),
    }
}

fn write_scalar(out: &mut String, value: &Value) {
    let text = value.to_string();
    let is_number = value.is_f64();
    out.push_str(if is_number {
        text.strip_suffix(".0").unwrap_or(&text)
    } else {
        &text
    });
}

fn is_container(value: &Value) -> bool {
    match value {
        Value::Object(_) => true,
        Value::Array(items) => !items.is_empty(),
        _ => false,
    }
}
