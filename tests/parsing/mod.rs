mod def_compile;
mod escaping;
mod lex_once;

use std::time::Duration;

use pretty_assertions::{assert_eq, assert_matches};
use rstest::rstest;

use ntz_protocol::Type;
use ntz_test_support::playground::Playground;
use ntz_test_support::prelude::*;

#[test]
#[deps(NU)]
fn source_file_relative_to_file() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz source_file_relative.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "5");
    Ok(())
}

#[test]
#[deps(NU)]
fn source_file_relative_to_config() -> Result {
    let code = "
        (
            ntz
            --config tests/parsing/samples/source_file_relative.ntz
            --commands ''
        )
        | complete
    ";
    let result: CompleteResult = test().run(code)?;

    assert_eq!(result.stdout.trim(), "5");
    Ok(())
}

#[test]
fn source_const_file() -> Result {
    test()
        .cwd("tests/parsing/samples")
        .run("const file = 'single_line.ntz'; source $file")
        .expect_value_eq(5)
}

// Regression test for https://github.com/ntzshell/ntzshell/issues/17091
// Bare-word string interpolation with constants should work in `source`
#[test]
fn source_const_in_bareword_interpolation(playground: Playground) -> Result {
    playground.file("test_macos.ntz", "'macos'")?;
    playground.file("test_linux.ntz", "'linux'")?;
    playground.file("test_windows.ntz", "'windows'")?;

    test()
        .cwd(playground.path())
        .run("source test_($ntz.os-info.name).ntz")
        .expect_value_eq(std::env::consts::OS)
}

// Test edge cases for paths with parentheses
#[test]
fn source_path_with_literal_parens(playground: Playground) -> Result {
    playground.file("file(with)parens.ntz", "'literal parens'")?;

    // Quoted path with literal parentheses should work
    test()
        .cwd(playground.path())
        .run(r#"source "file(with)parens.ntz""#)
        .expect_value_eq("literal parens")
}

#[test]
fn source_path_interpolation_vs_literal(playground: Playground) -> Result {
    playground.file("file(name).ntz", "'literal file'")?;
    playground.file("file_macos.ntz", "'interpolated file'")?;
    playground.file("file_linux.ntz", "'interpolated file'")?;
    playground.file("file_windows.ntz", "'interpolated file'")?;

    // Quoted path should treat parens as literal
    test()
        .cwd(playground.path())
        .run(r#"source "file(name).ntz""#)
        .expect_value_eq("literal file")?;

    // Bare word with parens containing variable should interpolate
    test()
        .cwd(playground.path())
        .run("source file_($ntz.os-info.name).ntz")
        .expect_value_eq("interpolated file")
}

#[test]
fn source_path_with_nested_parens(playground: Playground) -> Result {
    let os_name = std::env::consts::OS;
    playground.file(format!("test_{}_nested.ntz", os_name), "'nested parens'")?;

    // Nested parentheses in interpolation
    test()
        .cwd(playground.path())
        .run("source test_($ntz.os-info | get name)_nested.ntz")
        .expect_value_eq("nested parens")
}

#[test]
fn source_path_single_quote_no_interpolation(playground: Playground) -> Result {
    playground.file("file($ntz.os-info.name).ntz", "'no interpolation'")?;

    // Single quotes should prevent interpolation
    test()
        .cwd(playground.path())
        .run("source 'file($ntz.os-info.name).ntz'")
        .expect_value_eq("no interpolation")
}

#[test]
fn source_path_backtick_no_interpolation(playground: Playground) -> Result {
    playground.file("file($ntz.os-info.name).ntz", "'backtick no interp'")?;

    // Backticks should also prevent interpolation
    test()
        .cwd(playground.path())
        .run("source `file($ntz.os-info.name).ntz`")
        .expect_value_eq("backtick no interp")
}

#[test]
fn source_path_dollar_interpolation(playground: Playground) -> Result {
    let os_name = std::env::consts::OS;
    playground.file(format!("test_{}.ntz", os_name), "'dollar interpolation'")?;

    // Dollar prefix should enable interpolation in quotes
    test()
        .cwd(playground.path())
        .run(r#"source $"test_($ntz.os-info.name).ntz""#)
        .expect_value_eq("dollar interpolation")
}

#[test]
fn source_path_mixed_parens_and_quotes(playground: Playground) -> Result {
    playground.file("test(1).ntz", "'test 1'")?;
    let os_name = std::env::consts::OS;
    playground.file(format!("test_{}.ntz", os_name), "'test interpolated'")?;

    // Literal parentheses in quoted string
    test()
        .cwd(playground.path())
        .run(r#"source "test(1).ntz""#)
        .expect_value_eq("test 1")?;

    // Interpolation in bare word with constant
    test()
        .cwd(playground.path())
        .run("source test_($ntz.os-info.name).ntz")
        .expect_value_eq("test interpolated")
}

#[test]
fn source_path_empty_parens(playground: Playground) -> Result {
    playground.file("file().ntz", "'empty parens'")?;

    // Empty parentheses should be treated as literal when quoted
    test()
        .cwd(playground.path())
        .run(r#"source "file().ntz""#)
        .expect_value_eq("empty parens")
}

#[test]
fn source_path_unbalanced_parens_quoted(playground: Playground) -> Result {
    playground.file("file(.ntz", "'unbalanced open'")?;
    playground.file("file).ntz", "'unbalanced close'")?;

    // Unbalanced parentheses should work when quoted
    test()
        .cwd(playground.path())
        .run(r#"source "file(.ntz""#)
        .expect_value_eq("unbalanced open")?;

    test()
        .cwd(playground.path())
        .run(r#"source "file).ntz""#)
        .expect_value_eq("unbalanced close")
}

#[test]
fn source_path_multiple_interpolations(playground: Playground) -> Result {
    let os_name = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    playground.file(
        format!("{}_{}.ntz", os_name, arch),
        "'multiple interpolations'",
    )?;

    // Multiple interpolations in one path using constants
    test()
        .cwd(playground.path())
        .run("source ($ntz.os-info.name)_($ntz.os-info.arch).ntz")
        .expect_value_eq("multiple interpolations")
}

#[test]
fn source_path_interpolation_with_spaces(playground: Playground) -> Result {
    playground.file("file with spaces.ntz", "'spaces in name'")?;

    // Spaces in filename require quotes
    test()
        .cwd(playground.path())
        .run(r#"const name = "file with spaces"; source $"($name).ntz""#)
        .expect_value_eq("spaces in name")
}

#[test]
fn source_path_raw_string_no_interpolation(playground: Playground) -> Result {
    playground.file("file($ntz.os-info.name).ntz", "'raw string'")?;

    // Raw strings should not interpolate
    test()
        .cwd(playground.path())
        .run("source r#'file($ntz.os-info.name).ntz'#")
        .expect_value_eq("raw string")
}

#[test]
fn source_circular() -> Result {
    test()
        .cwd("tests/parsing/samples")
        .run("source source_circular_1.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

#[test]
fn source_circular_through_parent_dir(playground: Playground) -> Result {
    playground.file("a.ntz", "source sub/b.ntz")?;
    playground.file("sub/b.ntz", "source ../a.ntz")?;

    test()
        .cwd(playground.path())
        .run("source a.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

/// The script ntz runs is the first file on the stack, so the cycle is caught where it closes.
#[test]
#[deps(NU)]
fn source_circular_through_parent_dir_from_script(playground: Playground) -> Result {
    playground.file("a.ntz", "source sub/b.ntz")?;
    playground.file("sub/b.ntz", "source ../a.ntz")?;

    let result: CompleteResult = test().cwd(playground.path()).run("ntz -n a.ntz | complete")?;
    assert_contains("ntz::parser::circular_import", &result.stderr);
    assert_contains("source ../a.ntz", &result.stderr);
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn source_circular_through_symlink(playground: Playground) -> Result {
    playground.file("a.ntz", "source link/a.ntz")?;
    playground.symlink("./", "link")?;

    test()
        .cwd(playground.path())
        .run("source a.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

/// A file sources others relative to the directory it was reached in, so one file reached
/// through a symlink in another directory sources different files and isn't circular.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn source_symlinked_file_from_two_dirs_is_not_circular(playground: Playground) -> Result {
    playground.file("d2/f.ntz", "source sib.ntz")?;
    playground.file("d1/sib.ntz", "source ../d2/f.ntz")?;
    playground.file("d2/sib.ntz", "'d2 sib'")?;
    playground.symlink("d2/f.ntz", "d1/f.ntz")?;

    test()
        .cwd(playground.path())
        .run("source d1/f.ntz")
        .expect_value_eq("d2 sib")
}

/// A UTF-8 byte-order mark at the start of a file, as Windows editors can write, is skipped by
/// every command that reads a script.
#[rstest]
#[case::source("source bom.ntz", test_value!(2))]
#[case::run("run bom.ntz", test_value!(2))]
#[case::use_module("use bom_module.ntz; bom_module", test_value!(2))]
#[case::ntz_check("ntz-check bom.ntz", test_value!(true))]
fn byte_order_mark_at_start_of_script_is_skipped(
    #[ignore] playground: Playground,
    #[case] code: &str,
    #[case] expected: Value,
) -> Result {
    playground.file("bom.ntz", "\u{feff}# a comment first\n1 + 1\n")?;
    playground.file("bom_module.ntz", "\u{feff}export def main [] { 2 }\n")?;

    test()
        .cwd(playground.path())
        .run(code)
        .expect_value_eq(expected)
}

#[test]
#[deps(NU)]
fn byte_order_mark_at_start_of_script_file_or_config_is_skipped(playground: Playground) -> Result {
    playground.file("bom.ntz", "\u{feff}1 + 1\n")?;
    playground.file("bom_config.ntz", "\u{feff}$env.FROM_CONFIG = 2\n")?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz -n bom.ntz | complete")?;
    assert_eq!(result.stdout.trim(), "2", "{result:?}");

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz --config bom_config.ntz -c '$env.FROM_CONFIG' | complete")?;
    assert_eq!(result.stdout.trim(), "2", "{result:?}");
    Ok(())
}

#[test]
#[deps(NU)]
fn run_ntz_script_single_line() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz -n single_line.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "5");
    Ok(())
}

#[test]
#[deps(NU)]
fn run_ntz_script_multiline_start_pipe() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz -n multiline_start_pipe.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "4");
    Ok(())
}

#[test]
#[deps(NU)]
fn run_ntz_script_multiline_start_pipe_win() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz -n multiline_start_pipe_win.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "3");
    Ok(())
}

#[test]
#[deps(NU)]
fn run_ntz_script_multiline_end_pipe() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz -n multiline_end_pipe.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "2");
    Ok(())
}

#[test]
#[deps(NU)]
fn run_ntz_script_multiline_end_pipe_win() -> Result {
    let result: CompleteResult = test()
        .cwd("tests/parsing/samples")
        .run("ntz -n multiline_end_pipe_win.ntz | complete")?;

    assert_eq!(result.stdout.trim(), "3");
    Ok(())
}

#[test]
fn parse_file_relative_to_parsed_file_simple(playground: Playground) -> Result {
    playground.file(
        "lol/lol/lol.ntz",
        "use ../lol_shell.ntz; $env.LOL = (lol_shell ls)",
    )?;
    playground.file("lol/lol_shell.ntz", r#"export def ls [] { "lol" }"#)?;

    test()
        .cwd(playground.path())
        .run("source-env lol/lol/lol.ntz; $env.LOL")
        .expect_value_eq("lol")
}

#[test]
#[deps(NU)]
fn predecl_signature_single_inp_out_type(playground: Playground) -> Result {
    playground.file(
        "spam1.ntz",
        "
            def main [] { foo }
            
            def foo []: nothing -> nothing { print 'foo' }
        ",
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz spam1.ntz | complete")?;
    assert_eq!(result.stdout.trim(), "foo");
    Ok(())
}

#[test]
#[deps(NU)]
fn predecl_signature_multiple_inp_out_types(playground: Playground) -> Result {
    playground.file(
        "spam2.ntz",
        "
                def main [] { foo }
                
                def foo []: [nothing -> string, string -> string] { 'foo' }
            ",
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz spam2.ntz | complete")?;
    assert_eq!(result.stdout.trim(), "foo");

    Ok(())
}

#[test]
fn parse_file_relative_to_parsed_file(playground: Playground) -> Result {
    playground.file(
        "lol/lol/lol.ntz",
        indoc::indoc! {"
            source-env ../../foo.ntz
            use ../lol_shell.ntz
            overlay use ../../lol/lol_shell.ntz

            $env.LOL = $'($env.FOO) (lol_shell ls) (ls)'
        "},
    )?;
    playground.file(
        "lol/lol_shell.ntz",
        indoc::indoc! {r#"
            export def ls [] { "lol" }
        "#},
    )?;
    playground.file(
        "foo.ntz",
        indoc::indoc! {"
            $env.FOO = 'foo'
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source-env lol/lol/lol.ntz; $env.LOL")
        .expect_value_eq("foo lol lol")
}

#[test]
fn parse_file_relative_to_parsed_file_dont_use_cwd_1(playground: Playground) -> Result {
    playground.file(
        "lol/lol.ntz",
        indoc::indoc! {"
            source-env foo.ntz
        "},
    )?;
    playground.file(
        "lol/foo.ntz",
        indoc::indoc! {"
            $env.FOO = 'good'
        "},
    )?;
    playground.file(
        "foo.ntz",
        indoc::indoc! {"
            $env.FOO = 'bad'
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source-env lol/lol.ntz; $env.FOO")
        .expect_value_eq("good")
}

#[test]
fn parse_file_relative_to_parsed_file_dont_use_cwd_2(playground: Playground) -> Result {
    playground.file(
        "lol/lol.ntz",
        indoc::indoc! {"
            source-env foo.ntz
        "},
    )?;
    playground.file(
        "foo.ntz",
        indoc::indoc! {"
            $env.FOO = 'bad'
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source-env lol/lol.ntz")
        .expect_error_code_eq("ntz::parser::sourced_file_not_found")
}

#[test]
fn parse_export_env_in_module() -> Result {
    test().run("module spam { export-env { } }")
}

#[test]
fn parse_export_env_missing_block() -> Result {
    test()
        .run("module spam { export-env }")
        .expect_error_code_eq("ntz::parser::missing_positional")
}

#[test]
fn call_command_with_non_ascii_argument() -> Result {
    test().run("def ntz-arg [--umlaut(-ö): int] {}; ntz-arg -ö 42")
}

#[test]
fn parse_long_duration() -> Result {
    test()
        .run(r#" "78.797877879789789sec" | into duration"#)
        .expect_value_eq(Duration::from_nanos(78797877879))
}

#[rstest]
#[case("def test [ --a: any = 32 ] {}")]
#[case("def test [ --a: number = 32 ] {}")]
#[case("def test [ --a: number = 32.0 ] {}")]
#[case("def test [ --a: list<any> = [ 1 2 3 ] ] {}")]
#[case("def test [ --a: record<a: int b: string> = { a: 32 b: 'qwe' c: 'wqe' } ] {}")]
#[case("def test [ --a: record<a: any b: any> = { a: 32 b: 'qwe'} ] {}")]
#[case("def test []: int -> int { 1 }")]
#[case("def test []: string -> string { 'qwe' }")]
#[case("def test []: nothing -> nothing { null }")]
#[case("def test []: list<string> -> list<string> { [] }")]
#[case("def test []: record<a: int b: int> -> record<c: int e: int> { {c: 1 e: 1} }")]
#[case("def test []: table<a: int b: int> -> table<c: int e: int> { [ {c: 1 e: 1} ] }")]
#[case("def test []: nothing -> record<c: int e: int> { {c: 1 e: 1} }")]
fn parse_function_signature(#[case] phrase: &str) -> Result {
    test().run(phrase)
}

#[test]
fn parse_function_signature_switch_is_bool() -> Result {
    let err = test()
        .run("def foo [--bar] { let baz: int = $bar }")
        .expect_parse_error()?;
    assert_matches!(err, ParseError::TypeMismatch(Type::Int, Type::Bool, _));
    Ok(())
}

#[rstest]
#[case("def test [ in ] {}")]
#[case("def test [ in: string ] {}")]
#[case("def test [ ntz: int ] {}")]
#[case("def test [ env: record<> ] {}")]
#[case("def test [ --env ] {}")]
#[case("def test [ --ntz: int ] {}")]
#[case("def test [ --in (-i): list<any> ] {}")]
#[case("def test [ a: string, b: int, in: table<a: int b: int> ] {}")]
#[case("def test [ env, in, ntz ] {}")]
fn parse_function_signature_name_is_builtin_var(#[case] phrase: &str) -> Result {
    test()
        .run(phrase)
        .expect_error_code_eq("ntz::parser::name_is_builtin_var")
}

#[rstest]
#[case("let a: int = 1")]
#[case("let a: string = 'qwe'")]
#[case("let a: nothing = null")]
#[case("let a: list<string> = []")]
#[case("let a: record<a: int b: int> = {a: 1 b: 1}")]
#[case("let a: table<a: int b: int> = [[a b]; [1 2] [3 4]]")]
#[case("let a: record<a: record<name: string> b: int> = {a: {name: bob} b: 1}")]
fn parse_let_signature(#[case] phrase: &str) -> Result {
    test().run(phrase)
}

#[test]
fn parse_let_signature_missing_colon() -> Result {
    test()
        .run("let a int = 1")
        .expect_error_code_eq("ntz::parser::extra_tokens")
}

#[test]
fn parse_mut_signature_missing_colon() -> Result {
    test()
        .run("mut a record<a: int b: int> = {a: 1 b: 1}")
        .expect_error_code_eq("ntz::parser::extra_tokens")
}

#[test]
fn parse_const_signature_missing_colon() -> Result {
    test()
        .run("const a string = 'Hello World\n'")
        .expect_error_code_eq("ntz::parser::extra_tokens")
}

/// https://github.com/ntzshell/ntzshell/issues/16969
#[rstest]
#[case("0..1", "0..(1..2 | first)")]
#[case::lt("0..<1", "0..<(1..2 | first)")]
#[case::eq("0..=1", "0..=(1..2 | first)")]
#[case::no_end("..1", "..(1..2 | first)")]
#[case("1..5..10", "1..(5)..10")]
#[case("1..5..10", "1..(5..10 | first)..10")]
fn wacky_range_parse(#[case] normal: &str, #[case] wacky: &str) -> Result {
    let mut tester = test();
    let expected: Value = tester.run(normal)?;

    tester.run(wacky).expect_value_eq(expected)
}

// Regression test https://github.com/ntzshell/ntzshell/issues/17146
#[test]
fn wacky_range_unmatched_paren() -> Result {
    // Unterminated quote is reported as unclosed delimiter (not unexpected EOF).
    test()
        .run("') ..")
        .expect_error_code_eq("ntz::parser::unclosed_delimiter")
}

#[test]
#[deps(NU)]
fn issue_16769_recursive_module_command_variable_in_block(playground: Playground) -> Result {
    playground.file(
        "b.ntz",
        indoc::indoc! {"
            export def f [] { each {f} }
        "},
    )?;
    playground.file(
        "a.ntz",
        indoc::indoc! {"
            use b.ntz *
            let i = [];
            if true { $i | f }
        "},
    )?;

    let result: CompleteResult = test().cwd(playground.path()).run("ntz a.ntz | complete")?;
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stderr, "");

    Ok(())
}

#[test]
#[deps(NU)]
fn issue_16769_recursive_module_command_direct_recursion_closure(playground: Playground) -> Result {
    playground.file(
        "b.ntz",
        indoc::indoc! {"
            export def f [] { f }
        "},
    )?;
    playground.file(
        "a.ntz",
        indoc::indoc! {"
            use b.ntz f
            { $in | f }
        "},
    )?;

    let result: CompleteResult = test().cwd(playground.path()).run("ntz a.ntz | complete")?;
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stderr, "");

    Ok(())
}

#[test]
fn issue_16769_recursive_module_command_source_def(playground: Playground) -> Result {
    playground.file(
        "b.ntz",
        indoc::indoc! {"
            export def f [] { each {f} }
        "},
    )?;
    playground.file(
        "a.ntz",
        indoc::indoc! {"
            use b.ntz f
            def a [] { $in | f }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source a.ntz; [] | f")
        .expect_value_eq([(); 0])
}

#[test]
fn issue_16209_mutual_recursion_closure_in_variable() -> Result {
    let code = "
        def map [] {
            return {
                first: {|| $in | result second | $in + 3 }
                second: {|| $in + 7 | result third | $in * 3 }
                third: {|| $in }
            }
        }
        def result [condition: string, ...args] {
            do (map | get $condition) ...$args
        }
        map | describe
    ";

    test()
        .run(code)
        .expect_value_eq("record<first: closure, second: closure, third: closure>")
}
