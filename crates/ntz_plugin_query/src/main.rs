use ntz_plugin::{JsonSerializer, serve_plugin};
use ntz_plugin_query::Query;

fn main() {
    serve_plugin(&Query {}, JsonSerializer {})
}
