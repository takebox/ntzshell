use ntz_plugin::{MsgPackSerializer, serve_plugin};
use ntz_plugin_formats::FormatCmdsPlugin;

fn main() {
    serve_plugin(&FormatCmdsPlugin, MsgPackSerializer {})
}
