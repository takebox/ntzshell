use ntz_test_support::prelude::*;
use pretty_assertions::assert_eq;
use rstest::rstest;

mod background_jobs;
mod environment;
mod pipeline;
mod repl;

//FIXME: jt: we need to focus some fixes on wix as the plugins will differ
#[ignore]
#[test]
fn plugins_are_declared_with_wix() -> Result {
    let code = r#"
        open Cargo.toml
        | get bin.name
        | str replace "ntz_plugin_(extra|core)_(.*)" "ntz_plugin_$2"
        | drop
        | sort-by
        | wrap cargo | merge {
            open wix/main.wxs --raw | from xml
            | get Wix.children.Product.children.0.Directory.children.0
            | where Directory.attributes.Id == "$(var.PlatformProgramFilesFolder)"
            | get Directory.children.Directory.children.0 | last
            | get Directory.children.Component.children
            | each { |it| echo $it | first }
            | skip
            | where File.attributes.Name =~ "ntz_plugin"
            | str substring [_, -4] File.attributes.Name
            | get File.attributes.Name
            | sort-by
            | wrap wix
        }
        | default wix _
        | each { |it| if $it.wix != $it.cargo { 1 } { 0 } }
        | math sum
    "#;

    test().run(code).expect_value_eq(0)
}

#[test]
#[deps(NU, TESTBIN_FAIL)]
fn do_not_panic_if_broken_pipe() -> Result {
    // `ntz -h | fail` used to panic with a BrokenPipe error.
    let result: CompleteResult = test().run("ntz -h | ^fail | complete")?;
    assert_eq!(result.exit_code, 1);
    assert!(result.stderr.is_empty());
    Ok(())
}

#[cfg(target_os = "linux")]
#[rstest]
#[case::stdout(std::fs::File::create("/dev/full").unwrap(), std::process::Stdio::null())]
#[case::stderr(std::process::Stdio::null(), std::fs::File::create("/dev/full").unwrap())]
#[timeout(std::time::Duration::from_secs(5))]
#[ntz_test_support::test]
#[serial]
#[deps(NU)]
fn exit_failure_if_output_full(
    #[case] stdout: impl Into<std::process::Stdio>,
    #[case] stderr: impl Into<std::process::Stdio>,
) -> Result {
    let output = std::process::Command::new(NU.path())
        .arg("-n")
        .stdout(stdout)
        .stderr(stderr)
        .output()?;

    pretty_assertions::assert_matches!(output.status.code(), Some(code) if code != 0);
    Ok(())
}

#[test]
fn ntz_lib_dirs_repl(playground: Playground) -> Result {
    playground.file("scripts/foo.ntz", "$env.FOO = 'foo'")?;

    let scripts = playground.path().join("scripts");
    let mut tester = test()
        .cwd(playground.path())
        .env("NU_LIB_DIRS", [scripts.to_string_lossy().to_string()]);
    let () = tester.run("source-env foo.ntz")?;
    tester.run("$env.FOO").expect_value_eq("foo")
}

#[test]
fn ntz_lib_dirs_script(playground: Playground) -> Result {
    playground.file(
        "scripts/foo.ntz",
        indoc::indoc! {r#"
            $env.FOO = "foo"
        "#},
    )?;
    playground.file(
        "main.ntz",
        indoc::indoc! {"
            source-env foo.ntz
        "},
    )?;

    let scripts = playground.path().join("scripts");
    let mut tester = test()
        .cwd(playground.path())
        .env("NU_LIB_DIRS", [scripts.to_string_lossy().to_string()]);
    let () = tester.run("source-env main.ntz")?;
    tester.run("$env.FOO").expect_value_eq("foo")
}

#[test]
fn ntz_lib_dirs_relative_repl(playground: Playground) -> Result {
    playground.file(
        "scripts/foo.ntz",
        indoc::indoc! {r#"
            $env.FOO = "foo"
        "#},
    )?;

    let mut tester = test()
        .cwd(playground.path())
        .env("NU_LIB_DIRS", ["scripts"]);
    let () = tester.run("source-env foo.ntz")?;
    tester.run("$env.FOO").expect_value_eq("foo")
}

// TODO: add absolute path tests after we expand const capabilities (see #8310)
#[test]
fn const_ntz_lib_dirs_relative(playground: Playground) -> Result {
    playground.file(
        "scripts/foo.ntz",
        indoc::indoc! {r#"
            $env.FOO = "foo"
        "#},
    )?;
    playground.file(
        "main.ntz",
        indoc::indoc! {"
            const NU_LIB_DIRS = [ 'scripts' ]
            source-env foo.ntz
            $env.FOO
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source main.ntz")
        .expect_value_eq("foo")
}

#[test]
fn ntz_lib_dirs_relative_script(playground: Playground) -> Result {
    playground.file(
        "scripts/main.ntz",
        indoc::indoc! {"
            source-env ../foo.ntz
        "},
    )?;
    playground.file(
        "foo.ntz",
        indoc::indoc! {r#"
            $env.FOO = "foo"
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("$env.NU_LIB_DIRS = [ 'scripts' ]; source-env scripts/main.ntz; $env.FOO")
        .expect_value_eq("foo")
}

#[test]
fn run_script_that_looks_like_module(playground: Playground) -> Result {
    let mut tester = test().cwd(playground.path());
    let () = tester.run("module spam { export def eggs [] { 'eggs' } }")?;
    let () = tester.run("export use spam eggs")?;
    let () = tester.run("export def foo [] { eggs }")?;
    let () = tester.run("export alias bar = foo")?;
    let () = tester.run("export def --env baz [] { bar }")?;
    tester.run("baz").expect_value_eq("eggs")
}

#[test]
fn run_export_extern(playground: Playground) -> Result {
    let code = "export extern foo []; help foo | to text";
    let help_text: String = test().cwd(playground.path()).run(code)?;
    assert_contains("Usage", help_text);
    Ok(())
}

#[test]
#[deps(NU)]
fn run_in_login_mode() {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-l", "-c", "echo $ntz.is-login"])
        .output()
        .expect("failed to run ntz");

    assert_eq!("true\n", String::from_utf8_lossy(&child_output.stdout));
    assert!(child_output.stderr.is_empty());
}

#[test]
#[deps(NU)]
fn run_in_not_login_mode() {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-c", "echo $ntz.is-login"])
        .output()
        .expect("failed to run ntz");

    assert_eq!("false\n", String::from_utf8_lossy(&child_output.stdout));
    assert!(child_output.stderr.is_empty());
}

#[test]
#[deps(NU)]
fn run_in_interactive_mode() {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-i", "-c", "echo $ntz.is-interactive"])
        .output()
        .expect("failed to run ntz");

    assert_eq!("true\n", String::from_utf8_lossy(&child_output.stdout));
    assert!(child_output.stderr.is_empty());
}

#[test]
#[deps(NU)]
fn run_in_noninteractive_mode() {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-c", "echo $ntz.is-interactive"])
        .output()
        .expect("failed to run ntz");

    assert_eq!("false\n", String::from_utf8_lossy(&child_output.stdout));
    assert!(child_output.stderr.is_empty());
}

/// `ntz -c` reports every parse warning, not only the first. `@deprecated --report every` warns
/// at each call, and the default `--report first` warns once per deprecated command.
#[rstest]
#[case::report_every("@deprecated --report every\ndef g [] { 1 }\ng; g; g", 3)]
#[case::report_first("@deprecated\ndef g [] { 1 }\ng; g; g", 1)]
#[case::two_commands("@deprecated\ndef g [] { 1 }\n@deprecated\ndef k [] { 2 }\ng; k", 2)]
// The `main` call is parsed after the script, whose warnings are not reported again.
#[case::with_main(
    "@deprecated --report every\ndef g [] { 1 }\ndef main [] { g; g; g }",
    3
)]
// Code the parser tries more than once still warns once per call.
#[case::retried_parse("@deprecated --report every\ndef g [] { 1 }\n[-(g)(2)] | ignore", 1)]
#[case::range_bound("@deprecated --report every\ndef g [] { 1 }\n1..(g) | ignore", 1)]
#[ntz_test_support::test]
#[deps(NU)]
fn commands_report_every_parse_warning(#[case] code: &str, #[case] expected: usize) -> Result {
    let output = std::process::Command::new(NU.path())
        .args(["-n", "-c", code])
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.matches("ntz::parser::deprecated").count(),
        expected,
        "{stderr}"
    );
    Ok(())
}

/// A script file reports every parse warning too.
#[test]
#[deps(NU)]
fn script_reports_every_parse_warning(playground: Playground) -> Result {
    playground.file(
        "deprecated.ntz",
        "@deprecated\ndef g [] { 1 }\n@deprecated\ndef k [] { 2 }\ng; k\n",
    )?;
    let output = std::process::Command::new(NU.path())
        .args(["-n", "deprecated.ntz"])
        .current_dir(playground.path())
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.matches("ntz::parser::deprecated").count(),
        2,
        "{stderr}"
    );
    Ok(())
}

// `$ntz.startup-time` must be a real duration wherever it can be read, also before startup has
// finished and in engines that never ran ntzshell's `main`.
#[test]
fn startup_time_in_embedded_engine() -> Result {
    let startup: std::time::Duration = test().run("$ntz.startup-time")?;
    assert!(
        startup > std::time::Duration::ZERO,
        "startup time {startup:?}"
    );
    Ok(())
}

#[test]
#[deps(NU)]
fn startup_time_while_config_is_evaluated(playground: Playground) -> Result {
    playground.file("config.ntz", "$env.STARTUP_IN_CONFIG = $ntz.startup-time")?;
    let code = "
            ntz --no-std-lib --config config.ntz -c '$env.STARTUP_IN_CONFIG | into int'
            | into int
            | into duration
        ";
    let startup: std::time::Duration = test().cwd(playground.path()).run(code)?;

    assert!(
        startup > std::time::Duration::ZERO,
        "startup time {startup:?}"
    );
    Ok(())
}

// A `try` with a `catch` or `finally` block collects the block's output to know whether
// it failed. When the tried external's stdout is inherited, its output already went to
// the terminal; collecting used to turn the data-less stream into an empty string, which
// printed as a stray blank line after the external's own output. The `try` must be the
// final statement: only the final statement's value is printed, so that is where the
// fabricated empty string became visible.
// https://github.com/ntzshell/ntzshell/issues/18765
#[rstest]
#[case::catch("try { ^$env.TEST_NU_BIN -n -c 'print hi' } catch {}", "hi\n")]
#[case::finally("try { ^$env.TEST_NU_BIN -n -c 'print hi' } finally {}", "hi\n")]
#[case::catch_and_finally(
    "try { ^$env.TEST_NU_BIN -n -c 'print hi' } catch {} finally {}",
    "hi\n"
)]
// The collected stream still reports the external's failure, so `catch` runs.
#[case::catch_on_failure(
    "try { ^$env.TEST_NU_BIN -n -c 'exit 1' } catch { print caught }",
    "caught\n"
)]
#[ntz_test_support::test]
#[deps(NU)]
fn try_catch_inherited_external_output_has_no_extra_blank_line(
    #[case] script: &str,
    #[case] expected: &str,
) {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-c", script])
        .env("TEST_NU_BIN", NU.path())
        .output()
        .expect("failed to run ntz");

    assert_eq!(expected, String::from_utf8_lossy(&child_output.stdout));
    assert!(
        child_output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&child_output.stderr),
    );
}

// `ignore`, `save --stderr` and `complete` ask for an external's stderr on its own pipe, but a
// `try` with `catch` collects the block's output to see whether it failed, and a value can only
// hold stdout. Collecting a child that still had a stderr pipe failed with "internal error:
// stderr should not exist", so `catch` ran for an external that succeeded. The output after
// the `try` must now be the same as without it, stderr included.
// https://github.com/ntzshell/ntzshell/issues/19335
#[rstest]
#[case::ignore("{} | ignore; print done")]
#[case::ignore_stdout("{} | ignore --stdout; print done")]
#[case::ignore_stderr("{} | ignore --stderr; print done")]
#[case::complete("{} | complete | to ntzson")]
#[case::save_stderr(
    "let d = mktemp -d; {} | save ($d | path join out) --stderr ($d | path join err); [(open --raw ($d | path join out)) (open --raw ($d | path join err))] | to ntzson"
)]
#[ntz_test_support::test]
#[deps(NU)]
fn try_catch_keeps_a_piped_stderr_of_a_successful_external(
    #[case] consumer: &str,
    #[values(
        "print hi; print -e oops",
        // More than a pipe buffer holds: reading it only after the child exits would hang.
        "print -e ('' | fill -c x -w 200000)"
    )]
    external: &str,
) {
    let run = |producer: String| {
        std::process::Command::new(NU.path())
            .args(["-n", "-c", &consumer.replace("{}", &producer)])
            .env("TEST_NU_BIN", NU.path())
            .output()
            .expect("failed to run ntz")
    };
    let external = format!("^$env.TEST_NU_BIN -n -c \"{external}\"");
    let expected = run(external.clone());
    let actual = run(format!("try {{ {external} }} catch {{ print caught }}"));

    assert!(expected.status.success());
    assert_eq!(
        String::from_utf8_lossy(&expected.stdout),
        String::from_utf8_lossy(&actual.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&expected.stderr),
        String::from_utf8_lossy(&actual.stderr)
    );
}

#[rstest]
#[case::in_a_def(
    "def f [] { try { ^$env.TEST_NU_BIN -n -c 'print -e oops' } catch { print caught } }; f | ignore; print done",
    "done\n",
    "oops\n"
)]
// `finally` sees the stdout as a value, and the stderr still goes to the next command.
#[case::finally(
    "try { ^$env.TEST_NU_BIN -n -c 'print hi; print -e oops' } catch { print caught } finally {|v| print $'fin ($v | str trim)' } | ignore --stderr; print done",
    "fin hi\ndone\n",
    ""
)]
#[case::finally_without_catch(
    "try { ^$env.TEST_NU_BIN -n -c 'print -e oops' } finally { print fin } | ignore; print done",
    "fin\ndone\n",
    "oops\n"
)]
// A failing external is still caught.
#[case::failure(
    "try { ^$env.TEST_NU_BIN -n -c 'exit 1' } catch { print caught } | ignore; print done",
    "caught\ndone\n",
    ""
)]
#[ntz_test_support::test]
#[deps(NU)]
fn try_catch_piped_into_ignore_catches_only_a_failing_external(
    #[case] script: &str,
    #[case] stdout: &str,
    #[case] stderr: &str,
) {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "-c", script])
        .env("TEST_NU_BIN", NU.path())
        .output()
        .expect("failed to run ntz");

    assert_eq!(stdout, String::from_utf8_lossy(&child_output.stdout));
    assert_eq!(stderr, String::from_utf8_lossy(&child_output.stderr));
}

#[test]
#[deps(NU)]
fn run_with_no_newline() {
    let child_output = std::process::Command::new(NU.path())
        .args(["-n", "--no-newline", "-c", "\"hello world\""])
        .output()
        .expect("failed to run ntz");

    assert_eq!("hello world", String::from_utf8_lossy(&child_output.stdout)); // with no newline
    assert!(child_output.stderr.is_empty());
}

#[test]
#[deps(NU)]
fn main_script_can_have_subcommands1(playground: Playground) -> Result {
    playground.dir("main_subcommands")?;
    playground.file(
        "script.ntz",
        r#"def "main foo" [x: int] {
                    print ($x + 100)
                  }

                  def "main" [] {
                    print "usage: script.ntz <command name>"
                  }"#,
    )?;

    test()
        .cwd(playground.path())
        .run("ntz script.ntz foo 123 | to text | str trim")
        .expect_value_eq("223")
}

#[test]
#[deps(NU)]
fn main_script_can_have_subcommands2(playground: Playground) -> Result {
    playground.dir("main_subcommands")?;
    playground.file(
        "script.ntz",
        r#"def "main foo" [x: int] {
                    print ($x + 100)
                  }

                  def "main" [] {
                    print "usage: script.ntz <command name>"
                  }"#,
    )?;

    let out: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz | to text")?;

    assert_contains("usage: script.ntz", out);
    Ok(())
}

#[test]
#[deps(NU)]
fn script_with_newline_arg_does_not_split_commands(playground: Playground) -> Result {
    playground.dir("script_newline_arg")?;
    playground.file(
        "script.ntz",
        "def main [...args: string] { print ...($args) }",
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz script.ntz a b \"c\\nd\" | complete")?;

    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "a\nb\nc\nd\n");
    assert!(result.stderr.is_empty());
    Ok(())
}

// regression test for https://github.com/ntzshell/ntzshell/issues/18778
#[test]
#[deps(NU)]
fn script_with_hash_arg_is_not_treated_as_comment(playground: Playground) -> Result {
    playground.dir("script_hash_arg")?;
    playground.file("script.ntz", "def main [color: string] { print $color }")?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run(r##"ntz script.ntz "#000000" | complete"##)?;

    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "#000000\n");
    assert!(result.stderr.is_empty());

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run(r##"ntz script.ntz "#" | complete"##)?;

    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "#\n");
    assert!(result.stderr.is_empty());
    Ok(())
}

// regression test for https://github.com/ntzshell/ntzshell/issues/19484
#[rstest]
#[case::flag_name_with_semicolon(&["--x;print INJECTED"])]
#[case::flag_name_with_semicolon_and_value(&["--x;print INJECTED=1"])]
#[case::help_flag_with_semicolon(&["--help;print INJECTED"])]
#[case::flag_name_with_newline(&["--x\nprint INJECTED"])]
#[case::flag_name_with_redirection(&["--x>out.txt"])]
#[case::flag_name_with_variable_and_value(&["--x$ntz=1"])]
#[case::stdout_redirection(&["o>", "out.txt"])]
#[case::stderr_append_redirection(&["e>>", "out.txt"])]
#[case::combined_redirection(&["out+err>", "out.txt"])]
#[case::spread(&["...$env.PATH"])]
#[case::range_with_variable(&["0..$ntz.pid"])]
#[case::assignment(&["="])]
#[case::and_and(&["&&"])]
#[case::closing_paren(&["a)"])]
#[ntz_test_support::test]
#[deps(NU)]
fn script_args_are_passed_as_strings(
    #[case] args: &[&str],
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "script.ntz",
        "def main [--x, ...args] { $args | to json --raw }",
    )?;

    test()
        .cwd(playground.path())
        .run_with_data("ntz -n script.ntz ...$in | from json", args.to_vec())
        .expect_value_eq(args.to_vec())?;
    assert!(!playground.path().join("out.txt").exists());
    Ok(())
}

// `ntz -c <commands> <args>` builds its `main` call with the same escaping.
#[test]
#[deps(NU)]
fn commands_main_args_are_passed_as_strings() -> Result {
    let args = vec!["--help;print INJECTED", "...$env.PATH"];

    test()
        .run_with_data(
            "ntz -n -c 'def main [...args] { $args | to json --raw }' ...$in | from json",
            args.clone(),
        )
        .expect_value_eq(args)
}

// An argument quoted only to keep it from running as code still globs like a bare word.
#[rstest]
#[case::dollar("a$")]
#[case::closing_paren("a)")]
#[ntz_test_support::test]
#[deps(NU)]
fn script_glob_args_still_expand(#[case] prefix: &str, #[ignore] playground: Playground) -> Result {
    let files = [format!("{prefix}1.txt"), format!("{prefix}2.txt")];
    playground.empty_file(&files[0])?;
    playground.empty_file(&files[1])?;
    playground.file(
        "script.ntz",
        "def main [g: glob] { ls $g | get name | sort | to json --raw }",
    )?;

    test()
        .cwd(playground.path())
        .run_with_data("ntz -n script.ntz $in | from json", format!("{prefix}*.txt"))
        .expect_value_eq(files.to_vec())
}

// The same argument still expands `~` for a `path` parameter.
#[test]
#[deps(NU)]
fn script_path_arg_with_dollar_expands_tilde() -> Result {
    test()
        .run(r#"ntz -n -c 'def main [p: path] { $p | str starts-with "~" }' '~/a$b' | from json"#)
        .expect_value_eq(false)
}

// regression test for https://github.com/ntzshell/ntzshell/issues/17719
#[test]
#[deps(NU)]
fn script_help_shows_single_subcommand(playground: Playground) -> Result {
    playground.dir("main_subcommands_help")?;
    playground.file(
        "script.ntz",
        r#"def "main bar" [] {}
               def "main" [] { help main }"#,
    )?;

    let out: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz --help | to text")?;
    let count_script = out.matches("script.ntz bar").count();
    let count_main = out.matches("main bar").count();
    assert_eq!(
        count_script + count_main,
        1,
        "help output should list exactly one of 'script.ntz bar' or 'main bar', got:\n{}",
        out
    );

    Ok(())
}

// regression test for https://github.com/ntzshell/ntzshell/issues/11657: an alias of a `main`
// subcommand is listed under its own name right after that subcommand, and an alias named like a
// `main` subcommand is listed under its script-qualified name, not as the command it wraps.
#[test]
#[deps(NU)]
fn script_help_lists_main_alias_under_its_own_name(playground: Playground) -> Result {
    playground.file(
        "script.ntz",
        r#"def "main bar" [] {}
               alias mb = main bar
               alias "main baz" = main bar
               def "main" [] { help main }"#,
    )?;

    let out: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz --help | ansi strip")?;
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    let bar_at = lines
        .iter()
        .position(|line| line.starts_with("script.ntz bar (custom)"))
        .unwrap_or_else(|| panic!("no `script.ntz bar` line in:\n{out}"));
    assert!(
        lines
            .get(bar_at + 1)
            .is_some_and(|line| line.starts_with("mb (alias) - Alias for ")),
        "got:\n{out}"
    );
    assert_contains("script.ntz baz (alias)", &out);
    assert_eq!(out.matches("bar (").count(), 1, "got:\n{out}");

    Ok(())
}

#[test]
#[deps(NU)]
fn source_empty_file(playground: Playground) -> Result {
    playground.dir("source_empty_file")?;
    playground.file("empty.ntz", "")?;

    let out: String = test().cwd(playground.path()).run("ntz empty.ntz | to text")?;
    assert!(out.is_empty());
    Ok(())
}

#[rstest]
#[case("source null; null | describe")]
#[case("source-env null; null | describe")]
#[case("use null; null | describe")]
#[case("overlay use null; null | describe")]
fn source_use_null(#[case] code: &str) -> Result {
    test().run(code).expect_value_eq("nothing")
}

#[test]
#[deps(NU)]
fn source_script_with_let_variable(playground: Playground) -> Result {
    playground.file("sss.ntz", "print $xxx; print ($xxx | str length)")?;
    playground.file("lll.ntz", "let xxx = 'let in script'\nsource sss.ntz")?;

    let out: String = test().cwd(playground.path()).run("ntz lll.ntz | to text")?;
    assert_eq!(out, "let in script\n13");
    Ok(())
}

#[test]
#[deps(NU)]
fn source_script_with_mut_variable(playground: Playground) -> Result {
    playground.file("sss.ntz", "print $xxx")?;
    playground.file("mmm.ntz", "mut xxx = 'mut in script'\nsource sss.ntz")?;

    let out: String = test().cwd(playground.path()).run("ntz mmm.ntz | to text")?;
    assert_eq!(out, "mut in script");
    Ok(())
}

#[test]
#[deps(NU)]
fn source_script_can_modify_outer_variable(playground: Playground) -> Result {
    playground.file("inc.ntz", "$xxx = ($xxx + 1)")?;
    playground.file(
        "counter.ntz",
        "mut xxx = 0\nsource inc.ntz\nsource inc.ntz\nprint $xxx",
    )?;

    let out: String = test()
        .cwd(playground.path())
        .run("ntz counter.ntz | to text")?;
    assert_eq!(out, "2");
    Ok(())
}

#[test]
#[deps(NU)]
fn source_script_variable_visible_after_source(playground: Playground) -> Result {
    playground.file("helper.ntz", "$y = 'set in source'")?;
    playground.file("main.ntz", "mut y = 'original'\nsource helper.ntz\nprint $y")?;

    let out: String = test().cwd(playground.path()).run("ntz main.ntz | to text")?;
    assert_eq!(out, "set in source");
    Ok(())
}

#[test]
fn source_redeclared_let_variable(playground: Playground) -> Result {
    // Regression: re-declaring a `let` variable should not break subsequent
    // `source` calls.  The sourced file's block was previously cached with
    // the old VarId across parse sessions (e.g. across REPL inputs),
    // causing spurious variable-not-found errors.
    // See https://github.com/ntzshell/ntzshell/issues/18515

    playground.file("sss.ntz", "$xxx")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("let xxx = 'first'; source sss.ntz")?;
    assert_eq!(out1, "first");

    // Re-declare $xxx then source again.  Each run() creates a new
    // parse session; the second call must re-parse sss.ntz with the
    // new VarId instead of using a stale cached block.
    let out2: String = tester.run("let xxx = 'second'; source sss.ntz")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
fn source_redeclared_mut_variable(playground: Playground) -> Result {
    playground.file("sss.ntz", "$xxx")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("mut xxx = 'first'; source sss.ntz")?;
    assert_eq!(out1, "first");

    let out2: String = tester.run("mut xxx = 'second'; source sss.ntz")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
#[deps(NU)]
fn source_script_with_let_and_main_command(playground: Playground) -> Result {
    // Regression: scripts with both `def main` and `source` should still work

    playground.file("lib.ntz", "print $greeting")?;
    playground.file(
        "app.ntz",
        "let greeting = 'hello'\nsource lib.ntz\ndef main [] {}",
    )?;

    let out: String = test().cwd(playground.path()).run("ntz app.ntz | to text")?;
    assert_eq!(out, "hello");
    Ok(())
}

#[test]
#[deps(NU)]
fn source_nested_free_variable_visible(playground: Playground) -> Result {
    // Outer free var must resolve through nested source chains (A → B → C).

    playground.file("c.ntz", "print $xxx")?;
    playground.file("b.ntz", "source c.ntz")?;
    playground.file("a.ntz", "let xxx = 'nested'\nsource b.ntz")?;

    let out: String = test().cwd(playground.path()).run("ntz a.ntz | to text")?;
    assert_eq!(out, "nested");
    Ok(())
}

#[test]
fn source_env_redeclared_let_variable(playground: Playground) -> Result {
    // Same span-cache / VarId issue as `source` when re-declaring across parse sessions.
    playground.file("env.ntz", "export-env { $env.FROM_SOURCE = $xxx }")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("let xxx = 'first'; source-env env.ntz; $env.FROM_SOURCE")?;
    assert_eq!(out1, "first");

    let out2: String = tester.run("let xxx = 'second'; source-env env.ntz; $env.FROM_SOURCE")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
fn source_redeclared_let_visible_inside_sourced_def(playground: Playground) -> Result {
    // Nested `def` bodies capture outer vars. File-level captures must include
    // those (or the span cache would reuse a stale `foo` after `let` redeclare).
    // See https://github.com/ntzshell/ntzshell/issues/18515

    playground.file("foo.ntz", "def foo [] { $xxx }")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("let xxx = 'first'; source foo.ntz; foo")?;
    assert_eq!(out1, "first");

    let out2: String = tester.run("let xxx = 'second'; source foo.ntz; foo")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
#[deps(NU)]
fn source_script_def_sees_outer_let(playground: Playground) -> Result {
    playground.file("foo.ntz", "def foo [] { $xxx }")?;
    playground.file("app.ntz", "let xxx = 'from-script'\nsource foo.ntz\nfoo")?;

    let out: String = test().cwd(playground.path()).run("ntz app.ntz | to text")?;
    assert_eq!(out, "from-script");
    Ok(())
}

#[test]
fn source_same_file_does_not_multiply_decls(playground: Playground) -> Result {
    // Capture-free sourced files must reuse the cached block so repeated
    // `source` does not add another `def` for the same name each time.

    playground.file(
        "lib.ntz",
        "def shared_a [] { 0 }\ndef shared_b [] { 0 }\ndef shared_c [] { 0 }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("source lib.ntz")?;
    let after_first: i64 = tester.run("scope engine-stats | get num_decls")?;

    let () = tester.run("source lib.ntz")?;
    let () = tester.run("source lib.ntz")?;
    let after_more: i64 = tester.run("scope engine-stats | get num_decls")?;

    assert_eq!(
        after_first, after_more,
        "re-sourcing a capture-free file should reuse decls, not add new ones"
    );
    tester.run("shared_a").expect_value_eq(0)?;
    Ok(())
}

/// A cached `source` declares the file's names again where they're missing: after the scope of
/// the first `source` has ended, in the enclosing block or in a sibling block.
#[rstest]
#[case::def("def zz [] { 'def' }", "zz", "def")]
#[case::alias("alias zz = echo alias", "zz", "alias")]
#[case::const_("const zz = 'const'", "$zz", "const")]
#[case::let_("let zz = 'let'", "$zz", "let")]
#[case::type_alias("type Zz = string", "let x: Zz = 'type'; $x", "type")]
#[case::use_std("use std/assert", "assert true; 'use'", "use")]
#[case::captured_const("const zz = 'captured'\ndef zzget [] { $zz }", "zzget", "captured")]
fn source_cached_file_declares_its_names_in_another_scope(
    #[case] lib: &str,
    #[case] usage: &str,
    #[case] expected: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("lib.ntz", lib)?;

    test()
        .cwd(playground.path())
        .run(format!("do {{ source lib.ntz }}; source lib.ntz; {usage}"))
        .expect_value_eq(expected)?;
    test()
        .cwd(playground.path())
        .run(format!(
            "if true {{ source lib.ntz }}; if true {{ source lib.ntz; {usage} }}"
        ))
        .expect_value_eq(expected)?;
    test()
        .cwd(playground.path())
        .run(format!(
            "do {{ source lib.ntz }}; do {{ source lib.ntz; {usage} }}"
        ))
        .expect_value_eq(expected)
}

/// A variable a sourced file declares belongs to the block around `source`, also when that block
/// is a closure, so the closure doesn't try to capture it from outside.
#[rstest]
#[case::let_in_do("do { source lib.ntz; $zz }", "let")]
#[case::let_in_closure("let c = { source lib.ntz; $zz }; do $c", "let")]
#[case::mut_in_do("do { source lib.ntz; $zzmut }", "mut")]
#[case::nested_source("do { source outer.ntz; $zz }", "let")]
#[case::read_by_file_command("do { source lib.ntz; zzget }", "let")]
fn source_variable_is_local_to_a_closure(
    #[case] code: &str,
    #[case] expected: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "lib.ntz",
        "let zz = 'let'\nmut zzmut = 'mut'\ndef zzget [] { $zz }",
    )?;
    playground.file("outer.ntz", "source lib.ntz")?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(expected)
}

#[test]
fn source_cached_file_declares_its_names_after_hide(playground: Playground) -> Result {
    playground.file("lib.ntz", "def zz [] { 'def' }")?;

    test()
        .cwd(playground.path())
        .run("source lib.ntz; hide zz; source lib.ntz; zz")
        .expect_value_eq("def")
}

/// A second `source` in the same parse and scope reuses the block, as a later one does.
#[test]
fn source_same_file_twice_in_one_parse_does_not_multiply_decls(playground: Playground) -> Result {
    playground.file("lib.ntz", "def shared_a [] { 0 }\ndef shared_b [] { 0 }")?;

    let once: i64 = test()
        .cwd(playground.path())
        .run("source lib.ntz; scope engine-stats | get num_decls")?;
    let twice: i64 = test()
        .cwd(playground.path())
        .run("source lib.ntz; source lib.ntz; scope engine-stats | get num_decls")?;
    assert_eq!(once, twice);
    Ok(())
}

/// Declaring a cached file's names again reuses its declarations instead of parsing it again.
#[test]
fn source_cached_file_in_another_scope_does_not_multiply_decls(playground: Playground) -> Result {
    playground.file("lib.ntz", "def shared_a [] { 0 }\ndef shared_b [] { 0 }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("source lib.ntz")?;
    let () = tester.run("hide shared_a; hide shared_b")?;
    let after_first: i64 = tester.run("scope engine-stats | get num_decls")?;

    let () = tester.run("source lib.ntz")?;
    let after_more: i64 = tester.run("scope engine-stats | get num_decls")?;

    assert_eq!(after_first, after_more);
    tester.run("shared_a").expect_value_eq(0)
}

#[test]
fn source_redeclared_let_visible_through_nested_source(playground: Playground) -> Result {
    // Wrapper files that only `source` a child with free vars must not reuse a
    // stale child block after `let` is redeclared.

    playground.file("b.ntz", "$xxx")?;
    playground.file("a.ntz", "source b.ntz")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("let xxx = 'first'; source a.ntz")?;
    assert_eq!(out1, "first");

    let out2: String = tester.run("let xxx = 'second'; source a.ntz")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
fn source_redeclared_let_visible_through_def_wrapping_source(playground: Playground) -> Result {
    playground.file("b.ntz", "$xxx")?;
    playground.file("a.ntz", "def foo [] { source b.ntz }")?;

    let mut tester = test().cwd(playground.path());

    let out1: String = tester.run("let xxx = 'first'; source a.ntz; foo")?;
    assert_eq!(out1, "first");

    let out2: String = tester.run("let xxx = 'second'; source a.ntz; foo")?;
    assert_eq!(out2, "second");

    Ok(())
}

#[test]
fn source_after_source_env_still_registers_defs(playground: Playground) -> Result {
    // `source` is unscoped; `source-env` is scoped. Reuse must not share those
    // parses, or `source` after `source-env` would skip overlay registration.

    playground.file("lib.ntz", "def from_lib [] { 7 }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("source-env lib.ntz")?;
    tester
        .run("from_lib")
        .expect_error_code_eq("ntz::shell::external_command")?;

    let () = tester.run("source lib.ntz")?;
    tester.run("from_lib").expect_value_eq(7)?;
    Ok(())
}

#[test]
fn source_after_source_env_still_registers_lets(playground: Playground) -> Result {
    // Scoped let-only files snapshot `scope_bindings` as None. Reuse must still
    // distinguish `source` from `source-env` so overlay vars get registered.

    playground.file("lets.ntz", "let foo = 1")?;
    playground.file("consts.ntz", "const bar = 2")?;

    let mut tester = test().cwd(playground.path());

    let () = tester.run("source-env lets.ntz")?;
    tester
        .run("$foo")
        .expect_error_code_eq("ntz::parser::variable_not_found")?;
    let () = tester.run("source lets.ntz")?;
    tester.run("$foo").expect_value_eq(1)?;

    let () = tester.run("source-env consts.ntz")?;
    tester
        .run("$bar")
        .expect_error_code_eq("ntz::parser::variable_not_found")?;
    let () = tester.run("source consts.ntz")?;
    tester.run("$bar").expect_value_eq(2)?;
    Ok(())
}

#[test]
fn source_use_file_named_null(playground: Playground) -> Result {
    playground.file(
        "null",
        r#"export-env { $env.NULL_TEST_GREETING = "hello world" }"#,
    )?;

    test()
        .cwd(playground.path())
        .run(r#"source "null"; $env.NULL_TEST_GREETING"#)
        .expect_value_eq("hello world")?;
    test()
        .cwd(playground.path())
        .run(r#"source-env "null"; $env.NULL_TEST_GREETING"#)
        .expect_value_eq("hello world")?;
    test()
        .cwd(playground.path())
        .run(r#"use "null"; $env.NULL_TEST_GREETING"#)
        .expect_value_eq("hello world")?;
    test()
        .cwd(playground.path())
        .run(r#"overlay use "null"; $env.NULL_TEST_GREETING"#)
        .expect_value_eq("hello world")?;

    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_help_uses_script_name1(playground: Playground) -> Result {
    // Note: this test is somewhat fragile and might need to be adapted if the usage help message changes

    playground.dir("main_filename1")?;
    playground.file(
        "script.ntz",
        "def main [] {}
            ",
    )?;
    let out: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz --help | to text")?;
    assert!(out.contains("> script.ntz"));
    assert!(!out.contains("> main"));
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_help_uses_script_name2(playground: Playground) -> Result {
    // Note: this test is somewhat fragile and might need to be adapted if the usage help message changes

    playground.dir("main_filename2")?;
    playground.file(
        "script.ntz",
        "def main [foo: string] {}
            ",
    )?;
    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz | complete | get stderr")?;
    assert!(stderr.contains("Usage: script.ntz"));
    assert!(!stderr.contains("Usage: main"));
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_subcommand_help_uses_script_name1(playground: Playground) -> Result {
    // Note: this test is somewhat fragile and might need to be adapted if the usage help message changes

    playground.dir("main_filename3")?;
    playground.file(
        "script.ntz",
        "def main [] {}
            def 'main foo' [] {}
            ",
    )?;
    let out: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz foo --help | to text")?;
    assert!(out.contains("> script.ntz foo"));
    assert!(!out.contains("> main foo"));
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_subcommand_help_uses_script_name2(playground: Playground) -> Result {
    // Note: this test is somewhat fragile and might need to be adapted if the usage help message changes

    playground.dir("main_filename4")?;
    playground.file(
        "script.ntz",
        "def main [] {}
            def 'main foo' [bar: string] {}
            ",
    )?;
    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz foo | complete | get stderr")?;
    assert!(stderr.contains("Usage: script.ntz foo"));
    assert!(!stderr.contains("Usage: main foo"));
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_missing_argument_uses_script_name(playground: Playground) -> Result {
    playground.file("script.ntz", "def main [foo: string] { print $foo }")?;
    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz | complete | get stderr")?;
    assert!(stderr.contains("missing foo"));
    assert!(stderr.contains("script.ntz"));
    assert!(!stderr.contains("main"), "error mentioned `main`: {stderr}");
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_subcommand_missing_argument_uses_script_name(playground: Playground) -> Result {
    playground.file(
        "script.ntz",
        "def main [] {}
            def 'main foo' [bar: string] {}
            ",
    )?;
    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz script.ntz foo | complete | get stderr")?;
    assert!(stderr.contains("Missing required positional argument"));
    assert!(stderr.contains("script.ntz foo"));
    assert!(!stderr.contains("main"), "error mentioned `main`: {stderr}");
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_with_space_in_name_uses_script_name(playground: Playground) -> Result {
    // The multi-word name resolves to the script's `main` through the overlay, so the call uses it.

    playground.file("my script.ntz", "def main [foo: string] { $foo }")?;
    test()
        .cwd(playground.path())
        .run("ntz 'my script.ntz' ok | to text | str trim")
        .expect_value_eq("ok")?;

    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz 'my script.ntz' | complete | get stderr")?;
    assert!(stderr.contains("missing foo"));
    assert!(stderr.contains("my script.ntz"));
    assert!(!stderr.contains("main"), "error mentioned `main`: {stderr}");
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_named_like_a_parser_keyword_still_runs(playground: Playground) -> Result {
    // Parsing `<keyword> ok` would run the keyword's own parser: `for` panics, and `source`, `use`,
    // `module` and `alias` report parse errors. `main` is called directly for these names.
    for name in ["for", "source", "source-env", "use", "module", "alias"] {
        playground.file(
            std::path::Path::new(name).join(name),
            "def main [foo: string] { print $\"got ($foo)\" }",
        )?;
        test()
            .cwd(playground.path().join(name))
            .run(format!("ntz {name} ok | to text | str trim"))
            .expect_value_eq("got ok")?;
    }
    Ok(())
}

#[test]
#[deps(NU)]
fn script_without_main_is_unaffected(playground: Playground) -> Result {
    // The script name is only used to call a `main`, so a script without one runs as before.

    playground.file("script.ntz", "print hello")?;
    test()
        .cwd(playground.path())
        .run("ntz script.ntz | to text | str trim")
        .expect_value_eq("hello")
}

#[test]
#[deps(NU)]
fn main_script_named_like_a_value_still_runs(playground: Playground) -> Result {
    // `10kb` parses as a filesize, so `main` is called as `main` here.

    playground.file("10kb", "def main [foo: string] { $foo }")?;
    test()
        .cwd(playground.path())
        .run("ntz 10kb ok | to text | str trim")
        .expect_value_eq("ok")?;

    let stderr: String = test()
        .cwd(playground.path())
        .run("ntz 10kb | complete | get stderr")?;
    assert!(stderr.contains("missing foo"));
    // The snippet shows the call that was run.
    assert!(
        stderr.contains("1 | main"),
        "error didn't fall back to `main`: {stderr}"
    );
    assert!(!stderr.contains("1 | 10kb"), "call used `10kb`: {stderr}");
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_with_helper_named_after_script_runs_main(playground: Playground) -> Result {
    // `build.ntz docs` resolves to the script's own `build.ntz docs` helper, not to `main`, so
    // `main` is called directly and gets `docs` as its argument.

    playground.file(
        "build.ntz",
        "def main [target: string] { print $\"building ($target)\" }
            def 'build.ntz docs' [] { print helper }
            ",
    )?;
    test()
        .cwd(playground.path())
        .run("ntz build.ntz docs | to text | str trim")
        .expect_value_eq("building docs")
}

#[test]
#[deps(NU)]
fn main_script_name_with_separator_is_not_run_as_code(playground: Playground) -> Result {
    // The parser stops a call at `;`, `#` or `|`, so the rest of these names must not be run as
    // code or swallow the arguments.
    playground.file(
        "semicolon/main;print injected",
        "def main [] { print 'main ran' }",
    )?;
    test()
        .cwd(playground.path().join("semicolon"))
        .run("ntz 'main;print injected' | to text | str trim")
        .expect_value_eq("main ran")?;

    let mut names = vec!["main #2.ntz"];
    if !cfg!(windows) {
        // `|` isn't allowed in Windows file names.
        names.push("main|str upcase");
    }
    for name in names {
        playground.file(
            std::path::Path::new(name).join(name),
            "def main [foo: string] { print $\"got ($foo)\" }",
        )?;
        test()
            .cwd(playground.path().join(name))
            .run(format!("ntz '{name}' ok | to text | str trim"))
            .expect_value_eq("got ok")?;
    }
    Ok(())
}

#[test]
#[deps(NU)]
fn script_file_not_found() -> Result {
    let stderr: String = test().run("ntz non-existent-script.ntz foo bar | complete | get stderr")?;
    assert!(
        !stderr.contains(".rs"),
        "internal rust source was mentioned"
    );
    assert!(
        stderr.contains("non-existent-script.ntz"),
        "error did not include script name"
    );
    assert!(
        stderr.contains("commandline"),
        "source file for the error was not commandline"
    );
    Ok(())
}

#[test]
#[deps(NU)]
fn main_script_alias_persists(playground: Playground) -> Result {
    // Verify that renaming 'main' to the script filename doesn't prevent the
    // script from running correctly via its filename as the command name.

    playground.file("script.ntz", "def main [] { 'ok' }")?;

    test()
        .cwd(playground.path())
        .run("ntz script.ntz | to text | str trim")
        .expect_value_eq("ok")
}

#[test]
#[exp(ntz_experimental::NATIVE_CLIP)]
fn builtin_commands_can_be_shadowed_and_extended() -> Result {
    // Demonstrate that importing a module can shadow built-in commands and
    // add new subcommands, which is the motivating use case for this PR.
    let outcome: String = test().run("use std/clip; clip")?;
    assert_contains("clip copy52", &outcome);
    assert_contains("clip prefix", &outcome);

    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[deps(NU)]
fn ntz_env_pwd_symlink(playground: Playground) -> Result {
    // Test that the value of PWD in the environment takes precedence
    // over the current working directory when they point to the same directory.
    let pwd = "linked_current_dir";
    playground.symlink("./", pwd)?;

    let pwd = playground.path().join(pwd);
    let current_dir = std::fs::canonicalize(&pwd).unwrap();
    let child_output = std::process::Command::new(NU.path())
        .args(["-c", "echo $env.PWD"])
        .current_dir(current_dir)
        .env("PWD", &pwd)
        .output()
        .expect("failed to run ntz");
    let output = String::from_utf8(child_output.stdout).unwrap();
    assert_eq!(output.trim_end(), pwd.to_str().unwrap());

    // Make sure that the current_dir still takes precedence
    // if PWD and current_dir point to different directories.
    let pwd = "linked_current_dir2";
    playground.dir("new_current_dir")?;
    playground.symlink("new_current_dir", pwd)?;

    let pwd = playground.path().join(pwd);
    let current_dir = ntz_path::AbsolutePath::try_new(playground.path())
        .expect("playground path is absolute")
        .canonicalize()?;
    let child_output = std::process::Command::new(NU.path())
        .args(["-c", "echo $env.PWD"])
        .current_dir(&current_dir)
        .env("PWD", &pwd)
        .output()
        .expect("failed to run ntz");
    let output = String::from_utf8(child_output.stdout).unwrap();
    assert_eq!(output.trim_end(), current_dir.to_str().unwrap());
    Ok(())
}
