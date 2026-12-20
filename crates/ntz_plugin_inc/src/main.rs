use ntz_plugin::{JsonSerializer, serve_plugin};
use ntz_plugin_inc::IncPlugin;

fn main() {
    serve_plugin(&IncPlugin, JsonSerializer {})
}
