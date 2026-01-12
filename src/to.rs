use nu_protocol::{LabeledError, Value};

use kdl::{KdlDocument, KdlEntry, KdlIdentifier, KdlNode, KdlValue};
use miette::SourceSpan;

fn span(value: &Value) -> Result<SourceSpan, LabeledError> {
    Ok(SourceSpan::new(
        value.span().start.into(),
        value.span().end - value.span().start,
    ))
}

pub(crate) fn build_document(document: &Value) -> Result<KdlDocument, LabeledError> {
    let mut doc = KdlDocument::new();

    doc.set_span(span(document)?);

    let nodes = doc.nodes_mut();

    // TODO: implement the else branch
    match document {
        Value::Record { val, .. } => {
            for (i, col) in (0_i32..).zip(val.iter()) {
                let node = build_node(col.0, col.1)
                    .unwrap_or(KdlNode::new(KdlIdentifier::from(format!("arg{}", i))));
                nodes.push(node);
            }
        }
        Value::List { vals, .. } => {
            for val in vals {
                let node = build_node("", val).unwrap_or_else(|_| {
                    panic!("failed to build node, val: {}", val.to_debug_string())
                });
                nodes.push(node);
            }
        }
        _ => todo!(),
    }

    Ok(doc)
}

fn build_node(name: &str, node: &Value) -> Result<KdlNode, LabeledError> {
    let mut identifier = KdlIdentifier::from(name);
    identifier.set_repr(name);
    let mut kdl_node = KdlNode::new(identifier);

    kdl_node.set_span(span(node)?);

    kdl_node.clear_children();
    let entries = kdl_node.entries_mut();
    match node {
        Value::Nothing { .. } => {}
        Value::String { .. } | Value::Int { .. } | Value::Float { .. } | Value::Bool { .. } => {
            entries.push(build_entry(node).unwrap())
        }
        Value::List { vals, .. } => {
            for val in vals {
                entries.push(build_entry(val).unwrap())
            }
        }
        // TODO: implement when node is a record, i.e. with children
        // TODO: default arm
        _ => todo!(),
    }

    Ok(kdl_node)
}

fn build_entry(entry: &Value) -> Result<KdlEntry, LabeledError> {
    let span = span(entry)?;

    let mut entry = match entry {
        Value::Record { val, .. } => {
            if val.len() != 1 {
                return Err(LabeledError {
                    msg: "entry should be either a record with one key".to_string(),
                    labels: vec![].into(),
                    code: None,
                    url: None,
                    help: None,
                    inner: Box::new(vec![]),
                });
            }

            let (prop_name, prop_value) = val.iter().next().unwrap();
            let value = match prop_value {
                Value::String { val, .. } => KdlValue::String(val.to_string()),
                Value::Int { val, .. } => KdlValue::Integer(*val as i128),
                Value::Float { val, .. } => KdlValue::Float(*val),
                Value::Bool { val, .. } => KdlValue::Bool(*val),
                Value::Nothing { .. } => KdlValue::Null,
                // Value::Filesize { val, .. } => KdlValue::String(val.to_string()),
                // Value::Duration { val, .. } => KdlValue::String(val.to_string()),
                // Value::Date { val, .. } => KdlValue::String(val.to_string()),
                // Value::CellPath { val, .. } => KdlValue::String(val.to_string()),
                _ => {
                    return Err(LabeledError {
                        msg: "value not supported, expected string, int, float, bool or null"
                            .to_string(),
                        labels: vec![].into(),
                        code: None,
                        url: None,
                        help: None,
                        inner: Box::new(vec![]),
                    });
                }
            };

            // Convert &String to &str for KdlIdentifier
            KdlEntry::new_prop(prop_name.as_str(), value)
        }
        Value::String { val, .. } => KdlEntry::new(KdlValue::String(val.to_string())),
        Value::Int { val, .. } => KdlEntry::new(KdlValue::Integer(*val as i128)),
        Value::Float { val, .. } => KdlEntry::new(KdlValue::Float(*val)),
        Value::Bool { val, .. } => KdlEntry::new(KdlValue::Bool(*val)),
        Value::Nothing { .. } => KdlEntry::new(KdlValue::Null),
        // TODO: default arm
        _ => todo!(),
    };

    entry.set_span(span);
    // entry.set_leading(" ");

    Ok(entry)
}
