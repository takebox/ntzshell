use ntz_config::ConfigFileKind;
use ntz_engine::command_prelude::*;
use std::io::Write;

#[derive(Clone)]
pub struct ConfigReset;

impl Command for ConfigReset {
    fn name(&self) -> &str {
        "config reset"
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .switch("ntz", "Reset only ntz config, config.ntz.", Some('n'))
            .switch("env", "Reset only env config, env.ntz.", Some('e'))
            .switch("without-backup", "Do not make a backup.", Some('w'))
            .input_output_types(vec![(Type::Nothing, Type::Nothing)])
            .allow_variants_without_examples(true)
            .category(Category::Env)
    }

    fn description(&self) -> &str {
        "Reset ntzshell environment configurations to default, and saves old config files in the config location as oldconfig.ntz and oldenv.ntz."
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![Example {
            description: "Reset ntzshell configuration files.",
            example: "config reset",
            result: None,
        }]
    }

    fn run(
        &self,
        engine_state: &EngineState,
        stack: &mut Stack,
        call: &Call,
        _input: PipelineData,
    ) -> Result<PipelineData, ShellError> {
        let only_ntz = call.has_flag(engine_state, stack, "ntz")?;
        let only_env = call.has_flag(engine_state, stack, "env")?;
        let no_backup = call.has_flag(engine_state, stack, "without-backup")?;
        let span = call.head;
        let config_path = &engine_state.config_dirs.config_home;
        if !only_env {
            let kind = ConfigFileKind::Config;
            let mut ntz_config = config_path.clone();
            ntz_config.push(kind.path());
            let config_file = kind.scaffold();
            if !no_backup {
                let mut backup_path = config_path.clone();
                backup_path.push(format!(
                    "oldconfig-{}.ntz",
                    jiff::ZonedDateTime::now().strftime("%F-%H-%M-%S"),
                ));
                if let Err(err) = std::fs::rename(ntz_config.clone(), &backup_path) {
                    return Err(ShellError::Io(IoError::new_with_additional_context(
                        err.not_found_as(NotFound::Directory),
                        span,
                        backup_path,
                        "config.ntz could not be backed up",
                    )));
                }
            }
            if let Ok(mut file) = std::fs::File::create(&ntz_config)
                && let Err(err) = writeln!(&mut file, "{config_file}")
            {
                return Err(ShellError::Io(IoError::new_with_additional_context(
                    err.not_found_as(NotFound::File),
                    span,
                    ntz_config,
                    "config.ntz could not be written to",
                )));
            }
        }
        if !only_ntz {
            let kind = ConfigFileKind::Env;
            let mut env_config = config_path.clone();
            env_config.push(kind.path());
            let config_file = kind.scaffold();
            if !no_backup {
                let mut backup_path = config_path.clone();
                backup_path.push(format!(
                    "oldenv-{}.ntz",
                    jiff::ZonedDateTime::now().strftime("%F-%H-%M-%S"),
                ));
                if let Err(err) = std::fs::rename(env_config.clone(), &backup_path) {
                    return Err(ShellError::Io(IoError::new_with_additional_context(
                        err.not_found_as(NotFound::Directory),
                        span,
                        backup_path,
                        "env.ntz could not be backed up",
                    )));
                }
            }
            if let Ok(mut file) = std::fs::File::create(&env_config)
                && let Err(err) = writeln!(&mut file, "{config_file}")
            {
                return Err(ShellError::Io(IoError::new_with_additional_context(
                    err.not_found_as(NotFound::File),
                    span,
                    env_config,
                    "env.ntz could not be written to",
                )));
            }
        }
        Ok(PipelineData::empty())
    }
}
