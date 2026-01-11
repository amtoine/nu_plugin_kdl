mod from;
mod to;

use std::str::FromStr;

use nu_plugin::{EngineInterface, EvaluatedCall, Plugin, PluginCommand, SimplePluginCommand};
use nu_protocol::{LabeledError, Signature, Type, Value};

use kdl::KdlDocument;

pub struct KDL;

impl KDL {
    pub fn to(&self, call: &EvaluatedCall, input: &Value) -> Result<Value, LabeledError> {
        let document = to::build_document(input)?;
        Ok(Value::string(document.to_string(), call.head))
    }
}

/// plugin commands
struct From;
struct To;

impl Plugin for KDL {
    fn version(&self) -> String {
        "0.109.1".to_string()
    }

    fn commands(&self) -> Vec<Box<dyn nu_plugin::PluginCommand<Plugin = Self>>> {
        vec![Box::new(From), Box::new(To)]
    }
}

impl SimplePluginCommand for From {
    type Plugin = KDL;

    fn name(&self) -> &str {
        "from kdl"
    }

    fn description(&self) -> &str {
        "converts a KDL document to a Nushell value"
    }

    fn signature(&self) -> Signature {
        Signature::build(PluginCommand::name(self)).input_output_type(Type::String, Type::String)
    }

    fn run(
        &self,
        _: &KDL,
        _: &EngineInterface,
        _: &EvaluatedCall,
        input: &Value,
    ) -> Result<Value, LabeledError> {
        let doc = match input.get_type() {
            nu_protocol::Type::String => KdlDocument::from_str(input.as_str().unwrap()),
            _ => {
                return Err(LabeledError {
                    msg: "input to `kdl from` has invalid KDL format".to_string(),
                    labels: vec![].into(),
                    code: None,
                    url: None,
                    help: None,
                    inner: Box::new(vec![]),
                })
            }
        };

        Ok(from::parse_document(&doc.unwrap()))
    }
}

impl SimplePluginCommand for To {
    type Plugin = KDL;

    fn name(&self) -> &str {
        "to kdl"
    }

    fn description(&self) -> &str {
        "converts a Nushell value to a KDL document"
    }

    fn signature(&self) -> Signature {
        Signature::build(PluginCommand::name(self)).input_output_type(Type::Any, Type::String)
    }

    fn run(
        &self,
        _: &KDL,
        _: &EngineInterface,
        call: &EvaluatedCall,
        input: &Value,
    ) -> Result<Value, LabeledError> {
        let document = to::build_document(input)?;
        Ok(Value::string(document.to_string(), call.head))
    }
}
