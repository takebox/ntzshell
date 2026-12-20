use ntz_engine::command_prelude::*;
use ntz_protocol::engine::CommandType;

#[derive(Clone)]
pub struct Try;

impl Command for Try {
    fn name(&self) -> &str {
        "try"
    }

    fn description(&self) -> &str {
        "Try to run a block, if it fails optionally run a catch closure."
    }

    fn signature(&self) -> ntz_protocol::Signature {
        Signature::build("try")
            .input_output_types(vec![(Type::Any, Type::Any)])
            .required("try_block", SyntaxShape::Block, "Block to run.")
            .optional(
                "catch",
                SyntaxShape::OneOf(vec![
                    SyntaxShape::Keyword(
                        b"catch".to_vec(),
                        Box::new(SyntaxShape::OneOf(vec![
                            SyntaxShape::Closure(None),
                            SyntaxShape::Closure(Some(vec![SyntaxShape::Any])),
                        ])),
                    ),
                    SyntaxShape::Keyword(
                        b"finally".to_vec(),
                        Box::new(SyntaxShape::OneOf(vec![
                            SyntaxShape::Closure(None),
                            SyntaxShape::Closure(Some(vec![SyntaxShape::Any])),
                        ])),
                    ),
                ]),
                "Closure to run if try block fails.",
            )
            .optional(
                "finally",
                SyntaxShape::OneOf(vec![
                    SyntaxShape::Keyword(
                        b"catch".to_vec(),
                        Box::new(SyntaxShape::OneOf(vec![
                            SyntaxShape::Closure(None),
                            SyntaxShape::Closure(Some(vec![SyntaxShape::Any])),
                        ])),
                    ),
                    SyntaxShape::Keyword(
                        b"finally".to_vec(),
                        Box::new(SyntaxShape::OneOf(vec![
                            SyntaxShape::Closure(None),
                            SyntaxShape::Closure(Some(vec![SyntaxShape::Any])),
                        ])),
                    ),
                ]),
                "Closure to run anyway.",
            )
            .category(Category::Core)
    }

    fn extra_description(&self) -> &str {
        "This command is a parser keyword. For details, check:
  https://www.ntzshell.sh/book/thinking_in_ntz.html"
    }

    fn command_type(&self) -> CommandType {
        CommandType::Keyword
    }

    fn run(
        &self,
        _engine_state: &EngineState,
        _stack: &mut Stack,
        call: &Call,
        _input: PipelineData,
    ) -> Result<PipelineData, ShellError> {
        Err(super::indirect_keyword_call(self.name(), call.head))
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                description: "Try to run a division by zero.",
                example: "try { 1 / 0 }",
                result: None,
            },
            Example {
                description: "Try to run a division by zero and return a string instead.",
                example: "try { 1 / 0 } catch { 'divided by zero' }",
                result: Some(Value::test_string("divided by zero")),
            },
            Example {
                description: "Try to run a division by zero and report the message.",
                example: "try { 1 / 0 } catch { |err| $err.msg }",
                result: None,
            },
            Example {
                description: "Try to run a division by zero, report the message, and run finally",
                example: "try { 1 / 0 } catch { |err| print $err.msg } finally { 'clean' }",
                result: None,
            },
        ]
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_examples() -> ntz_test_support::Result {
        ntz_test_support::test().examples(Try)
    }
}
