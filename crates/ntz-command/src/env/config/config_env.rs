use ntz_config::ConfigFileKind;
use ntz_engine::command_prelude::*;

#[derive(Clone)]
pub struct ConfigEnv;

impl Command for ConfigEnv {
    fn name(&self) -> &str {
        "config env"
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .category(Category::Env)
            .input_output_types(vec![(Type::Nothing, Type::Any)])
            .switch(
                "default",
                "Print the internal default `env.ntz` file instead.",
                Some('d'),
            )
            .switch(
                "doc",
                "Print a commented `env.ntz` with documentation instead.",
                Some('s'),
            )
        // TODO: Signature narrower than what run actually supports theoretically
    }

    fn description(&self) -> &str {
        "Edit ntz environment configurations."
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                description: "Open user's env.ntz in the default editor.",
                example: "config env",
                result: None,
            },
            Example {
                description: "Pretty-print a commented `env.ntz` that explains common settings.",
                example: "config env --doc | ntz-highlight,",
                result: None,
            },
            Example {
                description: "Pretty-print the internal `env.ntz` file which is loaded before the user's environment.",
                example: "config env --default | ntz-highlight,",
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
        super::config_::handle_call(ConfigFileKind::Env, engine_state, stack, call)
    }
}
