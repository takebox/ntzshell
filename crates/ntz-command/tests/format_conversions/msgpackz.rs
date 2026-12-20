use ntz_test_support::prelude::*;
use pretty_assertions::assert_eq;

#[test]
fn sample_roundtrip() -> Result {
    let path_to_sample_ntzson = FIXTURES.join("formats").join("msgpack").join("sample.ntzson");

    let sample_ntzson =
        std::fs::read_to_string(&path_to_sample_ntzson).expect("failed to open sample.ntzson");

    let code = "open $in | to msgpackz | from msgpackz | to ntzson --indent 4";

    let outcome: String = test().run_with_data(code, path_to_sample_ntzson)?;
    assert_eq!(
        outcome.replace("\r\n", "\n").trim(),
        sample_ntzson.replace("\r\n", "\n").trim()
    );
    Ok(())
}
