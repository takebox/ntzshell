use ntz_test_support::prelude::*;

#[test]
fn print_config_ntz_default_to_stdout() -> Result {
    test()
        .run("config ntz --default")
        .expect_value_eq(ntz_config::ConfigFileKind::Config.default())
}
