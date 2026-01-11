use miette::IntoDiagnostic;
use nu_protocol::{Record, Span, Value};

use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};

pub(crate) fn parse_document(document: &KdlDocument) -> Value {
    let cols: Vec<String> = document
        .nodes()
        .iter()
        .map(|node| node.name().to_string())
        .collect();
    let vals = document
        .nodes()
        .iter()
        .map(parse_node)
        .collect::<Vec<Value>>();
    let span = Span::new(
        document.span().offset(),
        document.span().offset() + document.len(),
    );

    let record = Record::from_raw_cols_vals(cols, vals, span, span);

    let record = record.into_diagnostic().unwrap();
    Value::record(record, span)
}

fn parse_node(node: &KdlNode) -> Value {
    let entries: Vec<Value> = node.entries().iter().map(parse_entry).collect();

    let span = Span::new(node.span().offset(), node.span().offset() + node.len());

    if let Some(children) = node.children() {
        let children = parse_document(children);

        if entries.is_empty() {
            return children;
        }

        let entries = if entries.len() == 1 {
            entries[0].clone()
        } else {
            // FIXME: use a real span
            Value::list(entries, Span::unknown())
        };

        let cols = vec!["entries".to_string(), "children".to_string()];
        let vals = vec![entries, children];

        Value::record(
            Record::from_raw_cols_vals(cols, vals, span, span)
                .into_diagnostic()
                .unwrap(),
            span,
        )
    } else if entries.is_empty() {
        // FIXME: use a real span
        Value::nothing(Span::unknown())
    } else if entries.len() == 1 {
        entries[0].clone()
    } else {
        // FIXME: use a real span
        Value::list(entries, Span::unknown())
    }
}

fn parse_entry(entry: &KdlEntry) -> Value {
    let span = Span::new(entry.span().offset(), entry.span().offset() + entry.len());

    let value = match entry.value() {
        KdlValue::String(val) => Value::string(val.to_string(), span),
        KdlValue::Integer(val) => Value::int(*val as i64, span),
        KdlValue::Float(val) => Value::float(*val, span),
        KdlValue::Bool(val) => Value::bool(*val, span),
        KdlValue::Null => Value::nothing(span),
    };

    match entry.name() {
        Some(name) => Value::record(
            Record::from_raw_cols_vals(vec![name.value().to_string()], vec![value], span, span)
                .into_diagnostic()
                .unwrap(),
            span,
        ),
        None => value,
    }
}
