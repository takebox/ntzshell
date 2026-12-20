mod math;

use crate::PolarsPlugin;
use ntz_plugin::PluginCommand;

pub(crate) fn computation_commands() -> Vec<Box<dyn PluginCommand<Plugin = PolarsPlugin>>> {
    math::commands()
}
