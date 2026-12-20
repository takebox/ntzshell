use ntz_config::ConfigFileKind;
use ntz_engine::command_prelude::*;

#[derive(Clone)]
pub struct ConfigNu;

impl Command for ConfigNu {
    fn name(&self) -> &str {
        "config ntz"
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .category(Category::Env)
            .input_output_types(vec![(Type::Nothing, Type::Any)])
            .switch(
                "default",
                "Print the internal default `config.ntz` file instead.",
                Some('d'),
            )
            .switch(
                "doc",
                "Print a commented `config.ntz` with documentation instead.",
                Some('s'),
            )
    }

    fn description(&self) -> &str {
        "Edit ntz configurations."
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                description: "Open user's config.ntz in the default editor.",
                example: "config ntz",
                result: None,
            },
            Example {
                description: "Pretty-print a commented `config.ntz` that explains common settings.",
                example: "config ntz --doc | ntz-highlight",
                result: None,
            },
            Example {
                description: "Pretty-print the internal `config.ntz` file which is loaded before user's config.",
                example: "config ntz --default | ntz-highlight",
                result: None,
            },
        ]
    }

    fn run(
        &self,
        engine_state: &EngineState,
        stack: &mut Stack,
        call: &Call,
        _input: PipelineData,
    ) -> Result<PipelineData, ShellError> {
        super::config_::handle_call(ConfigFileKind::Config, engine_state, stack, call)
    }
}
