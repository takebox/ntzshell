use ntz_engine::command_prelude::*;
use ntz_protocol::shell_error::generic::GenericError;

#[derive(Clone)]
pub struct FromNuon;

impl Command for FromNuon {
    fn name(&self) -> &str {
        "from ntzson"
    }

    fn description(&self) -> &str {
        "Convert from ntzson to structured data."
    }

    fn signature(&self) -> ntz_protocol::Signature {
        Signature::build("from ntzson")
            .input_output_types(vec![(Type::String, Type::Any)])
            .category(Category::Formats)
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                example: "'{ a:1 }' | from ntzson",
                description: "Converts ntzson formatted string to table.",
                result: Some(Value::test_record(record! {
                    "a" => Value::test_int(1),
                })),
            },
            Example {
                example: "'{ a:1, b: [1, 2] }' | from ntzson",
                description: "Converts ntzson formatted string to table.",
                result: Some(Value::test_record(record! {
                    "a" => Value::test_int(1),
                    "b" => Value::test_list(vec![Value::test_int(1), Value::test_int(2)]),
                })),
            },
            Example {
                example: "'{a:1,b:[1,2]}' | from ntzson",
                description: "Converts raw ntzson formatted string to table.",
                result: Some(Value::test_record(record! {
                    "a" => Value::test_int(1),
                    "b" => Value::test_list(vec![Value::test_int(1), Value::test_int(2)]),
                })),
            },
        ]
    }

    fn run(
        &self,
        engine_state: &EngineState,
        _stack: &mut Stack,
        call: &Call,
        input: PipelineData,
    ) -> Result<PipelineData, ShellError> {
        let head = call.head;
        let (string_input, _span, metadata) = input.collect_string_strict(head)?;

        match ntzson::from_ntzson(&string_input, Some(head)) {
            Ok(mut result) => {
                // Ranges in the text stop on Ctrl-C, as ranges written in code do.
                result.inject_signals_recursive(engine_state.signals());
                Ok(result.into_pipeline_data_with_metadata(
                    metadata.map(|md| md.with_content_type(None)),
                ))
            }
            Err(err) => Err(ShellError::Generic(
                GenericError::new(
                    "error when loading ntzson text",
                    "could not load ntzson text",
                    head,
                )
                .with_inner([err]),
            )),
        }
    }
}

#[cfg(test)]
mod test {
    use ntz_cmd_lang::eval_pipeline_without_terminal_expression;

    use crate::Reject;
    use crate::{Metadata, MetadataSet};

    use super::*;

    #[test]
    fn test_examples() -> ntz_test_support::Result {
        ntz_test_support::test().examples(FromNuon)
    }

    #[test]
    fn test_content_type_metadata() {
        let mut engine_state = Box::new(EngineState::new());
        let delta = {
            let mut working_set = StateWorkingSet::new(&engine_state);

            working_set.add_decl(Box::new(FromNuon {}));
            working_set.add_decl(Box::new(Metadata {}));
            working_set.add_decl(Box::new(MetadataSet {}));
            working_set.add_decl(Box::new(Reject {}));

            working_set.render()
        };

        engine_state
            .merge_delta(delta)
            .expect("Error merging delta");

        let cmd = "'[[a, b]; [1, 2]]' | metadata set --content-type 'application/x-ntzson' --path-columns [name] | from ntzson | metadata | reject span | $in";
        let result = eval_pipeline_without_terminal_expression(
            cmd,
            std::env::temp_dir().as_ref(),
            &mut engine_state,
        );
        assert_eq!(
            Value::test_record(
                record!("path_columns" => Value::test_list(vec![Value::test_string("name")]))
            ),
            result.expect("There should be a result")
        )
    }
}
