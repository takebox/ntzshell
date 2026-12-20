use ntz_protocol::{ParseError, ShellError, parser_path::MAX_RUN_SCRIPT_BYTES};
use ntz_test_support::prelude::*;
use pretty_assertions::assert_matches;
use rstest::rstest;
use std::{
    io::Write,
    path::{Component, Path},
};

#[test]
fn run_script_without_main_in_pipeline(playground: Playground) -> Result {
    playground.file(
        "up.ntz",
        indoc::indoc! {"
            str uppercase
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run up.ntz"#)
        .expect_value_eq("HELLO")
}

#[test]
fn run_script_with_main_implicit_in(playground: Playground) -> Result {
    playground.file(
        "main_up.ntz",
        indoc::indoc! {"
            def main [] {
                $in | str uppercase
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run main_up.ntz"#)
        .expect_value_eq("HELLO")
}

#[test]
fn run_null_passes_pipeline_input_through(playground: Playground) -> Result {
    test()
        .cwd(playground.path())
        .run(r#""hello" | run null"#)
        .expect_value_eq("hello")
}

#[test]
fn run_script_with_main_parameters_and_flags(playground: Playground) -> Result {
    playground.file(
        "format.ntz",
        indoc::indoc! {"
            def main [value: string, --char: string] {
                $\"($in) ($value) ($char)\"
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run format.ntz "arg" --char "!" "#)
        .expect_value_eq("hello arg !")
}

#[test]
fn run_script_with_main_parameters_and_short_flags(playground: Playground) -> Result {
    playground.file(
        "format_short.ntz",
        indoc::indoc! {"
            def main [value: string, --char(-c): string] {
                $\"($in) ($value) ($char)\"
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run format_short.ntz "arg" -c "!" "#)
        .expect_value_eq("hello arg !")
}

#[test]
fn run_script_with_main_required_positional_does_not_implicitly_bind_pipeline_input(
    playground: Playground,
) -> Result {
    playground.file(
        "needs_arg.ntz",
        indoc::indoc! {"
            def main [value: string] {
                $value
            }
        "},
    )?;

    let _ = test()
        .cwd(playground.path())
        .run(r#""hello" | run needs_arg.ntz"#)
        .expect_error()?;
    Ok(())
}

#[test]
fn run_script_with_main_keeps_pipeline_input_in_in_when_positional_is_provided(
    playground: Playground,
) -> Result {
    playground.file(
        "in_and_arg.ntz",
        indoc::indoc! {"
            def main [file: path] {
                $\"($in) -> ($file)\"
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""stream" | run in_and_arg.ntz "path.txt""#)
        .expect_value_eq("stream -> path.txt")
}

#[test]
fn run_script_with_exported_main_uses_main_entrypoint(playground: Playground) -> Result {
    playground.file(
        "exported_main.ntz",
        indoc::indoc! {"
            export def main [] {
                $in | str uppercase
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run exported_main.ntz"#)
        .expect_value_eq("HELLO")
}

#[test]
fn run_script_with_exported_env_main_uses_main_entrypoint_without_leaking_env(
    playground: Playground,
) -> Result {
    playground.file(
        "exported_env_main.ntz",
        indoc::indoc! {"
            export def --env main [] {
                $env.RUN_LOCAL = 'secret'
                $in | str uppercase
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run exported_env_main.ntz"#)
        .expect_value_eq("HELLO")?;
    match tester.run("$env.RUN_LOCAL").expect_shell_error()? {
        ShellError::EnvVarNotFoundAtRuntime { envvar_name, .. } if envvar_name == "RUN_LOCAL" => {
            Ok(())
        }
        err => Err(err.into()),
    }
}

#[test]
fn run_script_without_main_large_input_in_each(playground: Playground) -> Result {
    playground.file(
        "double.ntz",
        indoc::indoc! {"
            $in * 2
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("1..1000 | each { run double.ntz } | math sum")
        .expect_value_eq(1001000)
}

#[test]
fn run_does_not_leak_env_from_script_without_main(playground: Playground) -> Result {
    playground.file(
        "set_env.ntz",
        indoc::indoc! {"
            $env.RUN_LOCAL = 'secret'
            $in
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run set_env.ntz"#)
        .expect_value_eq("hello")?;
    match tester.run("$env.RUN_LOCAL").expect_shell_error()? {
        ShellError::EnvVarNotFoundAtRuntime { envvar_name, .. } if envvar_name == "RUN_LOCAL" => {
            Ok(())
        }
        err => Err(err.into()),
    }
}

#[test]
fn run_does_not_leak_env_from_script_main(playground: Playground) -> Result {
    playground.file(
        "set_env_main.ntz",
        indoc::indoc! {"
        def main [] {
            $env.RUN_LOCAL = 'secret'
            $in
        }
    "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run set_env_main.ntz"#)
        .expect_value_eq("hello")?;
    match tester.run("$env.RUN_LOCAL").expect_shell_error()? {
        ShellError::EnvVarNotFoundAtRuntime { envvar_name, .. } if envvar_name == "RUN_LOCAL" => {
            Ok(())
        }
        err => Err(err.into()),
    }
}

/// The script's commands and variable names stay inside it, like its environment.
#[test]
fn run_does_not_leak_definitions_into_the_caller(playground: Playground) -> Result {
    playground.file(
        "defs.ntz",
        indoc::indoc! {"
                    let local = 5
                    def helper [] { 'script helper' }
                    helper
                "},
    )?;

    test()
        .cwd(playground.path())
        .run("run defs.ntz")
        .expect_value_eq("script helper")?;
    test()
        .cwd(playground.path())
        .run("run defs.ntz | ignore; helper")
        .expect_error_code_eq("ntz::shell::external_command")?;
    let err = test()
        .cwd(playground.path())
        .run("run defs.ntz | ignore; $local")
        .expect_parse_error()?;
    assert_matches!(err, ParseError::VariableNotFound(..));
    test()
        .cwd(playground.path())
        .run("def helper [] { 'caller helper' }; run defs.ntz | ignore; helper")
        .expect_value_eq("caller helper")
}

/// While the script runs, `help` and `which` find the commands and modules it declared, as they do
/// when `ntz` runs the script itself.
#[test]
fn run_script_finds_its_own_definitions_by_name(playground: Playground) -> Result {
    playground.file("introspect.ntz", indoc::indoc! {"
                    # The script's helper
                    def helper [] { 'h' }
                    module tools { export def f [] { 1 } }
                    def main [] {
                        [(help helper | lines | first) (which helper | get 0.type) (help tools | lines | first)]
                    }
                "})?;

    test()
        .cwd(playground.path())
        .run("run introspect.ntz")
        .expect_value_eq(["The script's helper", "custom", "Module: tools"])
}

/// `source` of a file that `run` parsed before still declares the file's commands.
#[test]
fn source_after_run_of_the_same_file_declares_its_commands(playground: Playground) -> Result {
    playground.file(
        "defs.ntz",
        indoc::indoc! {"
                    def helper [] { 'script helper' }
                "},
    )?;

    test()
        .cwd(playground.path())
        .run("run defs.ntz | ignore; source defs.ntz; helper")
        .expect_value_eq("script helper")
}

/// A `main` declared by a script that `run` calls isn't called again when the outer script ends.
#[test]
#[deps(NU)]
fn run_main_is_not_called_again_by_the_outer_script(playground: Playground) -> Result {
    playground.file(
        "double.ntz",
        indoc::indoc! {"
                        def main [x: int] { $x * 2 }
                    "},
    )?;
    playground.file(
        "outer.ntz",
        indoc::indoc! {"
                        run double.ntz 21
                    "},
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz -n outer.ntz | complete")?;
    assert_eq!(result.exit_code, 0, "{result:?}");
    assert_eq!(result.stdout.trim(), "42", "{result:?}");
    Ok(())
}

#[test]
fn run_missing_script_reports_error(playground: Playground) -> Result {
    let err = test()
        .cwd(playground.path())
        .run(r#""hello" | run does_not_exist.ntz"#)
        .expect_parse_error()?;
    assert!(
        matches!(err, ParseError::SourcedFileNotFound(ref path, _) if path == "does_not_exist.ntz"),
        "expected missing script error, got: {err:?}"
    );
    Ok(())
}

#[test]
fn run_script_parse_error_reports_error(playground: Playground) -> Result {
    playground.file(
        "bad.ntz",
        indoc::indoc! {"
            def main [ {
                $in
            }
        "},
    )?;

    let _ = test()
        .cwd(playground.path())
        .run(r#""hello" | run bad.ntz"#)
        .expect_parse_error()?;
    Ok(())
}

#[test]
fn run_script_runtime_error_reports_error(playground: Playground) -> Result {
    playground.file(
        "runtime_fail.ntz",
        indoc::indoc! {"
            def main [] {
                error make { msg: 'boom from run' }
            }
        "},
    )?;

    let err = test()
        .cwd(playground.path())
        .run(r#""hello" | run runtime_fail.ntz"#)
        .expect_error()?;
    assert_contains("boom from run", err.to_string());
    Ok(())
}

#[test]
fn run_multiple_scripts_in_pipeline(playground: Playground) -> Result {
    playground.file(
        "up.ntz",
        indoc::indoc! {"
            str uppercase
        "},
    )?;
    playground.file(
        "len.ntz",
        indoc::indoc! {"
            def main [] {
                str length
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run up.ntz | run len.ntz"#)
        .expect_value_eq(5)
}

#[test]
fn run_nested_pipeline_with_each(playground: Playground) -> Result {
    playground.file(
        "up.ntz",
        indoc::indoc! {"
            str uppercase
        "},
    )?;
    playground.file(
        "len.ntz",
        indoc::indoc! {"
            def main [] {
                str length
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("['a', 'bb', 'ccc'] | each { |x| $x | run up.ntz | run len.ntz } | math sum")
        .expect_value_eq(6)
}

#[test]
fn run_does_not_cross_script_main_between_invocations(playground: Playground) -> Result {
    playground.file(
        "run-test1.ntz",
        indoc::indoc! {"
            str uppercase
        "},
    )?;
    playground.file(
        "run-test2.ntz",
        indoc::indoc! {"
            def main [] {
                str length
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run run-test1.ntz"#)
        .expect_value_eq("HELLO")?;
    tester
        .run(r#""hello" | run run-test2.ntz"#)
        .expect_value_eq(5)?;
    tester
        .run(r#""hello" | run run-test1.ntz"#)
        .expect_value_eq("HELLO")
}

#[test]
fn run_main_script_can_be_invoked_repeatedly(playground: Playground) -> Result {
    playground.file(
        "run-test2.ntz",
        indoc::indoc! {"
            def main [] {
                str length
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run run-test2.ntz"#)
        .expect_value_eq(5)?;
    tester
        .run(r#""hello" | run run-test2.ntz"#)
        .expect_value_eq(5)?;
    tester
        .run(r#""hello" | run run-test2.ntz"#)
        .expect_value_eq(5)
}

#[test]
fn run_main_script_tracks_file_edits_in_repl_session(playground: Playground) -> Result {
    playground.file(
        "run-edit.ntz",
        indoc::indoc! {"
            def main [] {
                'hello'
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester.run("run run-edit.ntz").expect_value_eq("hello")?;
    tester.run::<()>(r#"'def main [] { "hello world" }' | save --force run-edit.ntz"#)?;
    tester
        .run("run run-edit.ntz")
        .expect_value_eq("hello world")?;
    tester.run::<()>(r#"'def main [] { "hello" }' | save --force run-edit.ntz"#)?;
    tester.run("run run-edit.ntz").expect_value_eq("hello")
}

#[rstest]
#[case::cached_by_default("run run-edit.ntz", false)]
#[case::full_reparse("run --full-reparse run-edit.ntz", true)]
// The parser only reads a written `--full-reparse`, so `run` reads the spread's.
#[case::record_spread("run ...{full-reparse: true} run-edit.ntz", true)]
#[case::record_spread_variable("let opts = {full-reparse: true}; run ...$opts run-edit.ntz", true)]
#[case::record_spread_off("run ...{full-reparse: false} run-edit.ntz", false)]
#[ntz_test_support::test]
fn run_main_script_in_reused_closure(
    #[case] code: &str,
    #[case] reparses: bool,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "run-edit.ntz",
        indoc::indoc! {"
            def main [] {
                'hello'
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(format!("let runner = {{ {code} }}"))?;
    tester.run("do $runner").expect_value_eq("hello")?;
    let () = tester.run(r#"'def main [] { "hello world" }' | save --force run-edit.ntz"#)?;
    tester
        .run("do $runner")
        .expect_value_eq(if reparses { "hello world" } else { "hello" })?;
    // A second edit catches a reparse that keeps its first result.
    let () = tester.run(r#"'def main [] { "hello again" }' | save --force run-edit.ntz"#)?;
    tester
        .run("do $runner")
        .expect_value_eq(if reparses { "hello again" } else { "hello" })
}

#[test]
fn run_main_script_in_reused_closure_reloads_with_full_reparse(playground: Playground) -> Result {
    playground.file(
        "run-edit.ntz",
        indoc::indoc! {"
            def main [] {
                'hello'
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester.run::<()>("let runner = { run --full-reparse run-edit.ntz }")?;
    tester.run("do $runner").expect_value_eq("hello")?;
    tester.run::<()>(r#"'def main [] { "hello world" }' | save --force run-edit.ntz"#)?;
    tester.run("do $runner").expect_value_eq("hello world")?;
    tester.run::<()>(r#"'def main [] { "hello again" }' | save --force run-edit.ntz"#)?;
    tester.run("do $runner").expect_value_eq("hello again")
}

#[test]
fn run_script_without_main_tracks_file_edits_with_full_reparse(playground: Playground) -> Result {
    playground.file(
        "run-no-main.ntz",
        indoc::indoc! {"
            str uppercase
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run(r#""hello" | run --full-reparse run-no-main.ntz"#)
        .expect_value_eq("HELLO")?;
    tester.run::<()>("'str downcase' | save --force run-no-main.ntz")?;
    tester
        .run(r#""HELLO" | run --full-reparse run-no-main.ntz"#)
        .expect_value_eq("hello")
}

#[test]
fn run_full_reparse_recovers_after_script_parse_error(playground: Playground) -> Result {
    playground.file(
        "run-edit.ntz",
        indoc::indoc! {"
            def main [] {
                'ok'
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run("run --full-reparse run-edit.ntz")
        .expect_value_eq("ok")?;
    tester.run::<()>("'def main [ {' | save --force run-edit.ntz")?;
    let _ = tester
        .run("run --full-reparse run-edit.ntz")
        .expect_shell_error()?;
    tester.run::<()>(r#"'def main [] { "ok again" }' | save --force run-edit.ntz"#)?;
    tester
        .run("run --full-reparse run-edit.ntz")
        .expect_value_eq("ok again")
}

#[test]
fn run_full_reparse_forwards_main_arguments_and_flags(playground: Playground) -> Result {
    playground.file(
        "format.ntz",
        indoc::indoc! {"
            def main [value: string, --char(-c): string] {
                $\"($in) ($value) ($char)\"
            }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#""hello" | run --full-reparse format.ntz "arg" -c "!" "#)
        .expect_value_eq("hello arg !")
}

#[test]
fn run_script_with_toolkit_like_exports_can_be_run_twice_in_repl_session(
    playground: Playground,
) -> Result {
    // Regression: running a toolkit-style script (with exports) must not break
    // subsequent `run` invocations in the same REPL session. The export must not
    // be named `run` — that is a parser keyword and is rejected.
    playground.dir("toolkit")?;
    playground.file(
        "toolkit/wrappers.ntz",
        indoc::indoc! {"
            export def dev [--experimental-options: string] {
                'toolkit dev'
            }
        "},
    )?;
    playground.file(
        "toolkit/mod.ntz",
        indoc::indoc! {"
            export use wrappers.ntz *
            
            export def main [] {
                'toolkit main'
            }
        "},
    )?;
    playground.file(
        "toolkit.ntz",
        indoc::indoc! {"
            export use toolkit *
            
            export def main [] {
                help toolkit
                'ok'
            }
        "},
    )?;

    let mut tester = test().cwd(playground.path());
    tester.run("run toolkit.ntz").expect_value_eq("ok")?;
    tester.run("run toolkit.ntz").expect_value_eq("ok")
}

#[test]
fn run_script_binds_long_flag_by_name_not_declaration_order(playground: Playground) -> Result {
    playground.file(
        "flags.ntz",
        indoc::indoc! {"
            def main [--alpha: int, --beta: int, --gamma: int] {
                $\"($alpha | default 0)/($beta | default 0)/($gamma | default 0)\"
            }
        "},
    )?;

    // `--gamma` must bind to `--gamma` by name. Previously a long flag
    // matched the first declared flag that had no short character
    // (`--alpha`), so the value silently landed in the wrong slot.
    let mut tester = test().cwd(playground.path());
    tester
        .run("run flags.ntz --gamma 3")
        .expect_value_eq("0/0/3")
}

#[test]
fn run_script_binds_switch_by_name_without_shifting_positional(playground: Playground) -> Result {
    playground.file(
        "switch.ntz",
        indoc::indoc! {"
            def main [word: string, --num: int, --verbose] {
                $\"word=($word) num=($num | default 0) verbose=($verbose)\"
            }
        "},
    )?;

    // `--verbose` is a switch declared after the value-taking `--num`.
    // It must bind by name; otherwise it matched `--num`, which then
    // swallowed `hello` as its (int) value and left `word` unbound.
    let mut tester = test().cwd(playground.path());
    tester
        .run("run switch.ntz hello --verbose")
        .expect_value_eq("word=hello num=0 verbose=true")
}

/// Oversized paths must not be loaded by `run` (REPL hang / multi-GiB RAM; #18597).
#[test]
fn run_oversized_file_errors_without_loading(playground: Playground) -> Result {
    let path = playground.path().join("huge.bin");
    let file = std::fs::File::create(&path).expect("create huge.bin");
    // Sparse size only — do not write MAX_RUN_SCRIPT_BYTES of data.
    file.set_len(MAX_RUN_SCRIPT_BYTES + 1)
        .expect("set oversized length");

    let err = test()
        .cwd(playground.path())
        .run("run huge.bin")
        .expect_parse_error()?;
    assert!(
        matches!(
            err,
            ParseError::ScriptFileTooLarge {
                size,
                max_size,
                ..
            } if size == MAX_RUN_SCRIPT_BYTES + 1 && max_size == MAX_RUN_SCRIPT_BYTES
        ),
        "expected ScriptFileTooLarge, got: {err:?}"
    );
    Ok(())
}

/// Binary files must be rejected before the Nu parser runs (#18597).
#[test]
fn run_binary_file_with_nul_errors_without_parsing(playground: Playground) -> Result {
    let path = playground.path().join("binary.bin");
    let mut file = std::fs::File::create(&path).expect("create binary.bin");
    file.write_all(b"not\0a\0script")
        .expect("write binary content");

    let err = test()
        .cwd(playground.path())
        .run("run binary.bin")
        .expect_parse_error()?;
    assert!(
        matches!(err, ParseError::ScriptFileNotText { .. }),
        "expected ScriptFileNotText, got: {err:?}"
    );
    Ok(())
}

/// Invalid UTF-8 (no NULs) must also be rejected as non-text for `run`.
#[test]
fn run_invalid_utf8_file_errors_without_parsing(playground: Playground) -> Result {
    let path = playground.path().join("bad_utf8.bin");
    // Lone continuation bytes: invalid UTF-8, no NULs.
    std::fs::write(&path, [0x80, 0x81, 0x82, 0x83, 0xFF]).expect("write invalid utf-8");

    let err = test()
        .cwd(playground.path())
        .run("run bad_utf8.bin")
        .expect_parse_error()?;
    assert!(
        matches!(err, ParseError::ScriptFileNotText { .. }),
        "expected ScriptFileNotText, got: {err:?}"
    );
    Ok(())
}

/// Dense C0 control characters (no NULs, valid UTF-8 bytes) look like binary to `run`.
#[test]
fn run_control_heavy_file_errors_without_parsing(playground: Playground) -> Result {
    let path = playground.path().join("controls.bin");
    // Mostly BEL/SOH-style controls; still valid UTF-8 single bytes, no NULs.
    let mut bytes = vec![0x01u8; 100];
    bytes.extend_from_slice(b"\n");
    std::fs::write(&path, bytes).expect("write control-heavy file");

    let err = test()
        .cwd(playground.path())
        .run("run controls.bin")
        .expect_parse_error()?;
    assert!(
        matches!(err, ParseError::ScriptFileNotText { .. }),
        "expected ScriptFileNotText, got: {err:?}"
    );
    Ok(())
}

/// `--full-reparse` skips parse-time load, so oversized files must still be rejected at runtime.
#[test]
fn run_full_reparse_oversized_file_errors(playground: Playground) -> Result {
    let path = playground.path().join("huge.bin");
    let file = std::fs::File::create(&path).expect("create huge.bin");
    file.set_len(MAX_RUN_SCRIPT_BYTES + 1)
        .expect("set oversized length");

    let err = test()
        .cwd(playground.path())
        .run("run --full-reparse huge.bin")
        .expect_shell_error()?;
    assert_contains("too large", err.to_string());
    Ok(())
}

/// The script from issue #19266.
const FLAGS_SCRIPT: &str = indoc::indoc! {"
    def main [--foo(-f): string, --bar(-b)] {
        {foo: $foo, bar: $bar}
    }
"};

#[rstest]
#[case::issue_19266(r#"run flags.ntz --foo "23" --bar=true"#, Some("23"), true)]
// `-f` after the path is `main`'s `--foo`, not `run --full-reparse`.
#[case::flags_after_the_path("run flags.ntz -f x -b", Some("x"), true)]
#[case::full_reparse(r#"run --full-reparse flags.ntz -f "23" --bar=true"#, Some("23"), true)]
#[case::caller_variables(
    r#"do {|value| run flags.ntz --foo $value } "from closure""#,
    Some("from closure"),
    false
)]
// The path follows `--`, even when it starts with `-`.
#[case::path_after_double_dash("run -- -flags.ntz --foo x", Some("x"), false)]
// The parser splits `--name=value`, so the value is evaluated.
#[case::inline_value(r#"let v = "hi"; run flags.ntz --foo=$v"#, Some("hi"), false)]
// A flag takes the next argument as its value, as in a call to `main`.
#[case::dash_value("run flags.ntz --foo -b", Some("-b"), false)]
// As in a call to `main`, `null` leaves out a flag that doesn't take it.
#[case::null_value("let v = null; run flags.ntz --foo $v", None, false)]
// A batch of short flags sets each one, and the last one takes the next argument.
#[case::short_flag_batch("run flags.ntz -bf x", Some("x"), true)]
// A spread taken as a flag's value is the word as written, as in a call to `main`.
#[case::spread_as_a_flag_value("let l = [a b]; run flags.ntz --foo ...$l", Some("...$l"), false)]
// A record spread after the path sets `main`'s flags, as in a call to `main`.
#[case::record_spread(r#"run flags.ntz ...{foo: "23", bar: true}"#, Some("23"), true)]
#[case::record_spread_variable(r#"let o = {foo: "x"}; run flags.ntz ...$o"#, Some("x"), false)]
// A record spread before the path sets `run`'s flags.
#[case::record_spread_before_the_path(
    r#"run ...{full-reparse: true} flags.ntz --foo "x""#,
    Some("x"),
    false
)]
fn run_binds_main_flags(
    #[case] code: &str,
    #[case] foo: Option<&str>,
    #[case] bar: bool,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;
    playground.file("-flags.ntz", FLAGS_SCRIPT)?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(test_record! {"foo" => foo, "bar" => bar})
}

#[rstest]
#[case::unknown_flag(r#"run flags.ntz --foo "23" --huh?"#, "ntz::parser::unknown_flag")]
#[case::extra_positional(r#"run flags.ntz --foo "23" hello"#, "ntz::parser::extra_positional")]
#[case::missing_flag_value("run flags.ntz --foo", "ntz::parser::missing_flag_param")]
#[case::bad_switch_value("run flags.ntz --bar=maybe", "ntz::shell::cant_convert")]
#[case::unknown_null_flag("run flags.ntz --huh=null", "ntz::parser::unknown_flag")]
#[case::value_flag_inside_a_batch(
    "run flags.ntz -fb x",
    "ntz::parser::only_last_flag_in_batch_can_take_arg"
)]
#[case::unknown_flag_in_a_batch("run flags.ntz -bx", "ntz::parser::unknown_flag")]
// The parser can't tell that `--foo` takes the `--`, so it leaves `--bar=false` a word whose value
// is only text. A call to `main` binds `false`; `run` can't, but it doesn't turn `--bar` on either.
#[case::switch_value_after_a_dash_value(
    "run flags.ntz --foo -- --bar=false",
    "ntz::shell::cant_convert"
)]
#[case::full_reparse_unknown_flag("run --full-reparse flags.ntz --huh?", "ntz::parser::unknown_flag")]
// `run`'s own `--full-reparse` doesn't count after the path, even with `null`.
#[case::full_reparse_null("run flags.ntz --full-reparse=null", "ntz::parser::unknown_flag")]
// As in a call to `main`, `--help` shows its help once the other arguments check out.
#[case::help_with_an_extra_positional("run flags.ntz --help extra", "ntz::parser::extra_positional")]
#[case::help_with_an_unknown_flag("run flags.ntz --help --huh", "ntz::parser::unknown_flag")]
// `-inf` names `main`'s `-f`, so it reads as short flags, as in a call to `main`.
#[case::number_with_a_short_flag("run flags.ntz -inf", "ntz::parser::unknown_flag")]
// As in a call to `main`, a dash word that isn't a number reads as short flags, even with a
// character that isn't a letter, so a mistyped `--dry-run` doesn't become a value.
#[case::dashed_word("run flags.ntz -dry-run", "ntz::parser::unknown_flag")]
#[case::dashed_word_for_a_positional("run word.ntz -dry-run", "ntz::parser::unknown_flag")]
#[case::short_flag_with_a_value_after_equals("run flags.ntz -f=x", "ntz::parser::unknown_flag")]
fn run_rejects_arguments_main_does_not_accept(
    #[case] code: &str,
    #[case] error_code: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;
    playground.file(
        "word.ntz",
        indoc::indoc! {"
                    def main [word: string] { $word }
                "},
    )?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_error_code_eq(error_code)
}

#[rstest]
// The arguments are parsed without `main`'s signature, so `23` stays an `int`.
#[case::flag("run flags.ntz --foo 23", "string", Some("quote the value"))]
#[case::positional("run word.ntz 23", "string", Some("quote the value"))]
// Quoting a variable would pass its name, so there's no hint for it.
#[case::variable("let n = 5; run word.ntz $n", "string", None)]
#[case::number_for_a_float("run float.ntz 5", "float", Some("pass a value of type `float`"))]
// The hint comes first, then the item that doesn't match.
#[case::list_item(
    "run names.ntz [a 23]",
    "list<string>",
    Some("pass a value of type `list<string>`\nitem `1`: expected string, got int")
)]
// A spread list item gets the hint too, and its own detail after it.
#[case::spread_list_item(
    "run rest.ntz ...[[a 23]]",
    "list<string>",
    Some("pass a value of type `list<string>`\nitem `1`: expected string, got int")
)]
// A record gets no hint, but still names the field that doesn't match.
#[case::record_field(
    "run cfg.ntz {a: 23}",
    "record<a: string>",
    Some("field `a`: expected string, got int")
)]
fn run_does_not_convert_script_arguments(
    #[case] code: &str,
    #[case] expected_type: &str,
    #[case] hint: Option<&str>,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;
    playground.file(
        "word.ntz",
        indoc::indoc! {"
                def main [word: string] { $word }
            "},
    )?;
    playground.file(
        "float.ntz",
        indoc::indoc! {"
                def main [x: float] { $x }
            "},
    )?;
    playground.file(
        "names.ntz",
        indoc::indoc! {"
                def main [names: list<string>] { $names }
            "},
    )?;
    playground.file(
        "cfg.ntz",
        indoc::indoc! {"
                def main [cfg: record<a: string>] { $cfg }
            "},
    )?;
    playground.file(
        "rest.ntz",
        indoc::indoc! {"
                def main [...rest: list<string>] { $rest }
            "},
    )?;

    let err = test()
        .cwd(playground.path())
        .run(code)
        .expect_shell_error()?;
    match hint {
        None => assert_matches!(
            err,
            ShellError::CantConvert { to_type, help: None, .. } if to_type == expected_type
        ),
        Some(hint) => assert_matches!(
            err,
            ShellError::CantConvert { to_type, help: Some(help), .. }
                if to_type == expected_type && help.contains(hint)
        ),
    }
    Ok(())
}

#[test]
fn run_script_arguments_use_the_callers_scope(playground: Playground) -> Result {
    playground.file(
        "shadow.ntz",
        indoc::indoc! {r#"
                const name = "script"
                def helper [] { "script" }
                def main [a: string, b: string] { [$a $b] }
            "#},
    )?;

    // This parse of the script doesn't change what the arguments mean. A second `run` of
    // it in the same scope would see the definitions the first one declared.
    test()
        .cwd(playground.path())
        .run(r#"let name = "caller"; def helper [] { "caller" }; run shadow.ntz $name (helper)"#)
        .expect_value_eq(test_value!(["caller", "caller"]))
}

#[rstest]
// A call to `main` can't spread a list into it without a rest parameter either.
#[case::list_without_rest(
    "let args = [--bar]; run flags.ntz ...$args",
    "Cannot spread a list into this command"
)]
// A record spread after the path is checked against `main`'s flags, as in a call to `main`.
#[case::record_unknown_flag("run flags.ntz ...{huh: x}", "Unknown flag `huh` in spread record")]
#[case::record_wrong_type("run flags.ntz ...{foo: 23}", "Can't convert to string")]
// `run`'s own `--full-reparse` is unknown to `main`, not `main`'s `-f`.
#[case::record_with_a_run_flag(
    "let opts = {full-reparse: true}; run flags.ntz ...$opts",
    "Unknown flag `full-reparse` in spread record"
)]
// A record spread before the path is checked against `run`'s flags.
#[case::record_before_the_path("run ...{foo: x} flags.ntz", "Unknown flag `foo` in spread record")]
// A list spread fills rest arguments, which can't come before the path.
#[case::list_before_the_path(
    "let l = [a]; run ...$l flags.ntz",
    "Cannot spread a list before required positional arguments are provided"
)]
// A call to a wrapped `main` rejects the spread too, instead of passing the record's text on.
#[case::record_into_a_wrapped_main(
    "let o = {verbose: true}; run wrapped.ntz a ...$o b",
    "Unknown flag `verbose` in spread record"
)]
// A wrapped `main` has no `--help`, so a spread can't ask for its help, as in a call to it.
#[case::help_into_a_wrapped_main(
    "run wrapped.ntz ...{help: true}",
    "Unknown flag `help` in spread record"
)]
fn run_rejects_spreads(
    #[case] code: &str,
    #[case] message: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;
    playground.file(
        "wrapped.ntz",
        indoc::indoc! {"
                def --wrapped main [...rest] { $rest }
            "},
    )?;

    let err = test()
        .cwd(playground.path())
        .run(code)
        .expect_shell_error()?;
    assert_contains(message, err.to_string());
    Ok(())
}

/// A spread field of the wrong type keeps its own help and points at the field's value `23`, not
/// at the whole spread.
#[test]
fn run_spread_field_error_points_at_the_field(playground: Playground) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;

    let err = test()
        .cwd(playground.path())
        .run("run flags.ntz ...{foo: 23}")
        .expect_shell_error()?;
    assert_matches!(
        err,
        ShellError::CantConvert { help: Some(help), span, .. }
            if help == "spread field `foo` does not match the type of `--foo`" && span.len() == 2
    );
    Ok(())
}

#[test]
fn run_rejects_unknown_flags_before_the_script_path(playground: Playground) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;

    let err = test()
        .cwd(playground.path())
        .run("run --foo x flags.ntz")
        .expect_parse_error()?;
    assert_matches!(
        err,
        ParseError::UnknownFlag(command, flag, _, _) if command == "run" && flag == "foo"
    );
    Ok(())
}

#[rstest]
#[case::cached("run flags.ntz --help")]
#[case::full_reparse("run --full-reparse flags.ntz --help")]
// The help is a string even when `main` declares other input and output types.
#[case::typed_main(r#""input" | run typed.ntz --help"#)]
// A record spread asks for help as `run`'s own `--help`.
#[case::record_spread("run flags.ntz ...{help: true}")]
fn run_help_after_the_script_path_shows_main_help(
    #[case] code: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("flags.ntz", FLAGS_SCRIPT)?;
    playground.file(
        "typed.ntz",
        indoc::indoc! {"
                    def main [--foo(-f): string]: nothing -> int { 1 }
                "},
    )?;

    let help: String = test().cwd(playground.path()).run(code)?;
    assert_contains("-f, --foo <string>", help);
    Ok(())
}

#[test]
fn run_binds_short_flags_like_a_call_to_main(playground: Playground) -> Result {
    playground.file(
        "short.ntz",
        indoc::indoc! {"
                def main [-a, -b, --g, --other(-g), --eh(-é)] {
                    {a: $a, b: $b, g: $g, other: $other, eh: $eh}
                }
            "},
    )?;

    // `-b` is a short-only flag, `-g` is `--other`'s short, and `-é` isn't a letter.
    test()
        .cwd(playground.path())
        .run("run short.ntz -b -g -é")
        .expect_value_eq(test_record! {
            "a" => false,
            "b" => true,
            "g" => false,
            "other" => true,
            "eh" => true,
        })
}

#[rstest]
#[case::words("run wrapped.ntz --verbose build -- x")]
#[case::spread("let args = [--verbose build]; run wrapped.ntz ...$args -- x")]
fn run_passes_unknown_flags_to_a_wrapped_main(
    #[case] code: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "wrapped.ntz",
        indoc::indoc! {"
                def --wrapped main [...rest] { $rest }
            "},
    )?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(test_value!(["--verbose", "build", "--", "x"]))
}

#[test]
fn run_calls_main_with_attributes(playground: Playground) -> Result {
    playground.file(
        "attr.ntz",
        indoc::indoc! {r#"
            @example "greet" { main --foo x }
            def main [--foo: string] { $foo }
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("run attr.ntz --foo x")
        .expect_value_eq("x")
}

#[test]
fn run_main_arguments_fill_positionals_and_rest(playground: Playground) -> Result {
    playground.file(
        "rest.ntz",
        indoc::indoc! {"
                def main [first: string, ...rest: int] {
                    {first: $first, rest: $rest, in: $in}
                }
            "},
    )?;

    test()
        .cwd(playground.path())
        .run(r#"let more = [2 3]; "input" | run rest.ntz a 1 ...$more"#)
        .expect_value_eq(test_value!({first: "a", rest: [1, 2, 3], in: "input"}))
}

#[test]
fn run_main_arguments_after_double_dash_are_positional(playground: Playground) -> Result {
    playground.file(
        "word.ntz",
        indoc::indoc! {"
                def main [word: string, --flag] { $word }
            "},
    )?;

    test()
        .cwd(playground.path())
        .run("run word.ntz -- --flag")
        .expect_value_eq("--flag")
}

#[rstest]
// `run` reads its own `--full-reparse` only before the path, so this value isn't evaluated as a
// constant for `run`.
#[case::variable(r#"let v = "x"; run reparse.ntz --full-reparse=$v"#, Some("x"))]
// `run`'s `--full-reparse` doesn't take `null`, but `main`'s does.
#[case::null("run reparse.ntz --full-reparse=null", None)]
fn run_full_reparse_flag_after_the_script_path_is_mains(
    #[case] code: &str,
    #[case] expected: Option<&str>,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "reparse.ntz",
        indoc::indoc! {r#"
                def main [--full-reparse: any = "default"] { $full_reparse }
            "#},
    )?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(expected)
}

#[test]
fn run_reads_a_negative_number_where_main_takes_one(playground: Playground) -> Result {
    playground.file(
        "float.ntz",
        indoc::indoc! {"
                def main [x: float] { $x }
            "},
    )?;

    // As in a call to `main`, a word that names no short flag of `main` is a number here.
    test()
        .cwd(playground.path())
        .run("run float.ntz -inf")
        .expect_value_eq(f64::NEG_INFINITY)
}

// The parser reads these words as values before it knows `main`'s signature, so they stay values
// for a parameter of any type, where a call to `main` takes them only for a number parameter.
#[rstest]
#[case::int("-1", "int")]
#[case::int_with_underscores("-1_000", "int")]
#[case::filesize("-5kb", "filesize")]
#[case::duration("-5sec", "duration")]
#[case::range("-1..5", "range")]
#[case::infinity("-inf", "float")]
fn run_reads_a_negative_literal_for_any_parameter(
    #[case] word: &str,
    #[case] expected_type: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "any.ntz",
        indoc::indoc! {"
                def main [x?: any] { $x | describe }
            "},
    )?;

    test()
        .cwd(playground.path())
        .run(format!("run any.ntz {word}"))
        .expect_value_eq(expected_type)
}

#[rstest]
// `--foo=null` reaches `main`, so a flag that takes `null` gets it instead of its default.
#[case::null_flag("run defaults.ntz --foo=null", test_value!({foo: (), bb: false}))]
fn run_binds_flags_by_their_long_name(
    #[case] code: &str,
    #[case] expected: Value,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "defaults.ntz",
        indoc::indoc! {"
            def main [--foo: any = 5, --bb] { {foo: $foo, bb: $bb} }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(expected)
}

#[test]
fn run_null_spread_into_main_without_rest_adds_nothing(playground: Playground) -> Result {
    playground.file(
        "optional.ntz",
        indoc::indoc! {"
                def main [word?: string] { $word }
            "},
    )?;

    test()
        .cwd(playground.path())
        .run("let n = null; run optional.ntz ...$n hello")
        .expect_value_eq("hello")
}

#[test]
fn run_counts_toward_the_recursion_limit(playground: Playground) -> Result {
    playground.file(
        "rec.ntz",
        indoc::indoc! {r#"
            def main [n: int] {
                if $n > 0 { run --full-reparse rec.ntz ($n - 1) } else { "bottom" }
            }
        "#},
    )?;

    // Each level is a call to `main`, so the limit stops the recursion before the stack
    // overflows.
    test()
        .cwd(playground.path())
        .run("$env.config.recursion_limit = 10; run --full-reparse rec.ntz 30")
        .expect_error_code_eq("ntz::shell::recursion_limit_reached")
}

/// The parser stores a script's path as written, `..` and all. `source` and `run` still see it
/// with the `..` resolved, so `$env.CURRENT_FILE` names the script itself.
#[rstest]
#[case::source("$env.CURRENT_FILE", "source ../cur.ntz")]
#[case::run("def main [] { $env.CURRENT_FILE }", "run ../cur.ntz")]
fn script_path_through_parent_dir_is_resolved(
    #[case] script: &str,
    #[case] code: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("scripts/cur.ntz", script)?;
    playground.dir("scripts/sub")?;

    let current_file: String = test()
        .cwd(playground.path().join("scripts").join("sub"))
        .run(code)?;
    let current_file = Path::new(&current_file);
    assert!(
        current_file.ends_with(Path::new("scripts").join("cur.ntz")),
        "{current_file:?}"
    );
    assert!(
        current_file
            .components()
            .all(|component| component != Component::ParentDir),
        "{current_file:?}"
    );
    Ok(())
}
