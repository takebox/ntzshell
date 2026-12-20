use ntz_protocol::{ByteStream, PipelineData, Signals, Span};
use ntz_test_support::playground::Playground;
use ntz_test_support::prelude::*;
use pretty_assertions::assert_eq;

#[test]
fn parse_script_success(playground: Playground) -> Result {
    playground.file(
        "script.ntz",
        indoc::indoc! {r#"
            greet "world"
            
            def greet [name] {
            echo "hello" $name
            }
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("ntz-check script.ntz")
        .expect_value_eq(true)
}

#[test]
fn parse_script_with_wrong_type(playground: Playground) -> Result {
    playground.file(
        "script.ntz",
        indoc::indoc! {r#"
            greet "world"
            
            def greet [name] {
            echo "hello" $name
            }
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("ntz-check --debug --as-module script.ntz")
        .expect_shell_error()?;
    assert_eq!(err.generic_error()?, "Failed to parse content");

    Ok(())
}
#[test]
fn parse_script_failure(playground: Playground) -> Result {
    playground.file(
        "script.ntz",
        indoc::indoc! {r#"
            greet "world"
            
            def greet [name {
            echo "hello" $name
            }
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("ntz-check --debug script.ntz")
        .expect_shell_error()?;
    let msg = err.generic_msg()?;
    assert!(
        msg.contains("Unclosed delimiter") || msg.contains("expected `]`"),
        "unexpected err: {msg}"
    );

    Ok(())
}

#[test]
fn parse_module_success(playground: Playground) -> Result {
    playground.file(
        "foo.ntz",
        indoc::indoc! {r#"
            # foo.ntz
            
            export def hello [name: string] {
                $"hello ($name)!"
            }
            
            export def hi [where: string] {
                $"hi ($where)!"
            }
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("ntz-check --as-module foo.ntz")
        .expect_value_eq(true)
}

#[test]
fn parse_module_with_wrong_type(playground: Playground) -> Result {
    playground.file(
        "foo.ntz",
        indoc::indoc! {r#"
            # foo.ntz
            
            export def hello [name: string {
                $"hello ($name)!"
            }
            
            export def hi [where: string] {
                $"hi ($where)!"
            }
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("ntz-check --debug foo.ntz")
        .expect_shell_error()?;
    assert_eq!(err.generic_error()?, "Failed to parse content");

    Ok(())
}
#[test]
fn parse_module_failure(playground: Playground) -> Result {
    playground.file(
        "foo.ntz",
        indoc::indoc! {r#"
            # foo.ntz
            
            export def hello [name: string {
                $"hello ($name)!"
            }
            
            export def hi [where: string] {
                $"hi ($where)!"
            }
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("ntz-check --debug --as-module foo.ntz")
        .expect_shell_error()?;
    let msg = err.generic_msg()?;
    assert!(
        msg.contains("Unclosed delimiter") || msg.contains("expected `]`"),
        "unexpected err: {msg}"
    );

    Ok(())
}

#[test]
fn file_not_exist(playground: Playground) -> Result {
    let err = test()
        .cwd(playground.path())
        .run("ntz-check --as-module foo.ntz")
        .expect_io_error()?;
    assert_eq!(
        err.kind,
        ntz_engine::command_prelude::ErrorKind::FileNotFound
    );
    Ok(())
}

#[test]
fn parse_module_success_2(playground: Playground) -> Result {
    playground.file(
        "foo.ntz",
        indoc::indoc! {r#"
            # foo.ntz
            
            export-env { $env.MYNAME = "Arthur, King of the Britons" }
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("ntz-check --as-module foo.ntz")
        .expect_value_eq(true)
}

#[test]
fn parse_script_success_with_raw_stream() -> Result {
    let code = r#"
        greet "world"

        def greet [name] {
          echo "hello" $name
        }
    "#;
    test().run_with_data("ntz-check", code).expect_value_eq(true)
}

#[test]
fn parse_module_success_with_raw_stream() -> Result {
    let code = r#"
        export def hello [name: string] {
            $"hello ($name)!"
        }

        export def hi [where: string] {
            $"hi ($where)!"
        }
    "#;
    test()
        .run_with_data("ntz-check --as-module", code)
        .expect_value_eq(true)
}

#[test]
fn parse_string_as_script_success() -> Result {
    let code = "two\nlines";
    test().run_with_data("ntz-check", code).expect_value_eq(true)
}

#[test]
fn parse_string_as_script() -> Result {
    let code = "two\nlines";
    let err = test()
        .run_with_data("ntz-check --debug --as-module", code)
        .expect_shell_error()?;
    assert_eq!(err.generic_error()?, "Failed to parse content");
    Ok(())
}

/// A parse-time evaluation error's label is its one-line message, not the full
/// rendered report, which `--debug` has already printed.
#[test]
fn parse_time_eval_error_label_is_one_line() -> Result {
    let err = test()
        .run_with_data("ntz-check --debug", "const x = (1 / 0)")
        .expect_shell_error()?;
    assert_eq!(err.generic_msg()?, "Found : Division by zero");
    Ok(())
}

#[test]
fn parse_module_success_with_internal_stream() -> Result {
    let code = r#"
        export def hello [name: string] {
            $"hello ($name)!"
        }

        export def hi [where: string] {
            $"hi ($where)!"
        }
    "#;

    test()
        .run_raw_with_data(
            "lines | ntz-check --as-module",
            PipelineData::byte_stream(
                ByteStream::read_string(code.into(), Span::test_data(), Signals::empty()),
                None,
            ),
        )?
        .body
        .into_value(Span::test_data())
        .map_err(Into::into)
        .expect_value_eq(true)
}

#[test]
fn parse_script_success_with_complex_internal_stream() -> Result {
    let code = r#"
        #grep for ntz
        def grep-ntz [
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
        ] {
            if ($entrada | is-empty) {
                if ($in | column? name) {
                    grep -ihHn $search ($in | get name)
                } else {
                    ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
            }
            | rename "source file" "line number"
        }
    "#;

    test()
        .run_raw_with_data(
            "lines | ntz-check",
            PipelineData::byte_stream(
                ByteStream::read_string(code.into(), Span::test_data(), Signals::empty()),
                None,
            ),
        )?
        .body
        .into_value(Span::test_data())
        .map_err(Into::into)
        .expect_value_eq(true)
}

#[test]
fn parse_script_failure_with_complex_internal_stream() -> Result {
    let code = r#"
        #grep for ntz
        def grep-ntz [
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
        ]
            if ($entrada | is-empty) {
                if ($in | column? name) {
                    grep -ihHn $search ($in | get name)
                } else {
                    ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
            }
            | rename "source file" "line number"
        }
    "#;

    test()
        .run_raw_with_data(
            "lines | ntz-check",
            PipelineData::byte_stream(
                ByteStream::read_string(code.into(), Span::test_data(), Signals::empty()),
                None,
            ),
        )?
        .body
        .into_value(Span::test_data())
        .map_err(Into::into)
        .expect_value_eq(false)
}

#[test]
fn parse_script_success_with_complex_external_stream(playground: Playground) -> Result {
    playground.file(
        "grep.ntz",
        indoc::indoc! {r#"
        #grep for ntz
        def grep-ntz [
          search   #search term
          entrada?  #file or pipe
          #
          #Examples
          #grep-ntz search file.txt
          #ls **/* | some_filter | grep-ntz search
          #open file.txt | grep-ntz search
        ] {
          if ($entrada | is-empty) {
            if ($in | column? name) {
              grep -ihHn $search ($in | get name)
            } else {
              ($in | into string) | grep -ihHn $search
            }
          } else {
              grep -ihHn $search $entrada
          }
          | lines
          | parse "{file}:{line}:{match}"
          | str trim
          | update match {|f|
              $f.match
              | ntz-highlight
            }
          | rename "source file" "line number"
        }
        
    "#},
    )?;

    test()
        .cwd(playground.path())
        .run("open grep.ntz | ntz-check")
        .expect_value_eq(true)
}

#[test]
fn parse_module_success_with_complex_external_stream(playground: Playground) -> Result {
    playground.file(
        "grep.ntz",
        indoc::indoc! {r#"
            #grep for ntz
            def grep-ntz [
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
            ] {
            if ($entrada | is-empty) {
                if ($in | column? name) {
                grep -ihHn $search ($in | get name)
                } else {
                ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
                }
            | rename "source file" "line number"
            }
            
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("open grep.ntz | ntz-check --debug --as-module")
        .expect_value_eq(true)
}

#[test]
fn parse_with_flag_success_for_complex_external_stream(playground: Playground) -> Result {
    playground.file(
        "grep.ntz",
        indoc::indoc! {r#"
            #grep for ntz
            def grep-ntz [
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
            ] {
            if ($entrada | is-empty) {
                if ($in | column? name) {
                grep -ihHn $search ($in | get name)
                } else {
                ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
                }
            | rename "source file" "line number"
            }
            
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("open grep.ntz | ntz-check --debug")
        .expect_value_eq(true)
}

#[test]
fn parse_with_flag_failure_for_complex_external_stream(playground: Playground) -> Result {
    playground.file(
        "grep.ntz",
        indoc::indoc! {r#"
            #grep for ntz
            def grep-ntz
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
            ] {
            if ($entrada | is-empty) {
                if ($in | column? name) {
                grep -ihHn $search ($in | get name)
                } else {
                ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
                }
            | rename "source file" "line number"
            }
            
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("open grep.ntz | ntz-check --debug")
        .expect_shell_error()?;
    assert_eq!(err.generic_error()?, "Failed to parse content");

    Ok(())
}

#[test]
fn parse_with_flag_failure_for_complex_list_stream(playground: Playground) -> Result {
    playground.file(
        "grep.ntz",
        indoc::indoc! {r#"
            #grep for ntz
            def grep-ntz
            search   #search term
            entrada?  #file or pipe
            #
            #Examples
            #grep-ntz search file.txt
            #ls **/* | some_filter | grep-ntz search
            #open file.txt | grep-ntz search
            ] {
            if ($entrada | is-empty) {
                if ($in | column? name) {
                grep -ihHn $search ($in | get name)
                } else {
                ($in | into string) | grep -ihHn $search
                }
            } else {
                grep -ihHn $search $entrada
            }
            | lines
            | parse "{file}:{line}:{match}"
            | str trim
            | update match {|f|
                $f.match
                | ntz-highlight
                }
            | rename "source file" "line number"
            }
            
        "#},
    )?;

    let err = test()
        .cwd(playground.path())
        .run("open grep.ntz | lines | ntz-check --debug")
        .expect_shell_error()?;
    assert_eq!(err.generic_error()?, "Failed to parse content");

    Ok(())
}

#[test]
fn parse_script_with_nested_scripts_success(playground: Playground) -> Result {
    playground.file(
        "lol/lol.ntz",
        indoc::indoc! {"
            source-env ../foo.ntz
            use lol_shell.ntz
            overlay use ../lol/lol_shell.ntz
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
        .run("ntz-check lol/lol.ntz")
        .expect_value_eq(true)
}

#[test]
fn ntz_check_respects_file_pwd(playground: Playground) -> Result {
    playground.file(
        "lol/lol.ntz",
        indoc::indoc! {"
            $env.RETURN = (ntz-check ../foo.ntz)
        "},
    )?;
    playground.file(
        "foo.ntz",
        indoc::indoc! {"
            echo 'foo'
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("source-env lol/lol.ntz; $env.RETURN")
        .expect_value_eq(true)
}
#[test]
fn ntz_check_module_dir(playground: Playground) -> Result {
    playground.file(
        "lol/mod.ntz",
        indoc::indoc! {"
            export module foo.ntz
            export def main [] { 'lol' }
        "},
    )?;
    playground.file(
        "lol/foo.ntz",
        indoc::indoc! {"
            export def main [] { 'lol foo' }
        "},
    )?;

    test()
        .cwd(playground.path())
        .run("ntz-check lol")
        .expect_value_eq(true)
}

// Loading code only warns about an error in an `@example`, but `ntz-check` fails on it.
#[test]
fn parse_script_with_error_in_example() -> Result {
    let code = r#""@example 'add' { 1 + }\ndef add [] {}""#;

    let mut tester = test();
    tester
        .run(format!("{code} | ntz-check"))
        .expect_value_eq(false)?;
    let err = tester
        .run(format!("{code} | ntz-check --debug"))
        .expect_shell_error()?;
    assert_contains("Incomplete math expression", err.generic_msg()?);
    Ok(())
}

#[test]
fn debug_error_is_marked_already_reported(playground: Playground) -> Result {
    playground.file("bad.ntz", "if $foo { print 2 }\n")?;

    let display_errors = ntz_protocol::Config::default().display_errors;

    let script_err = test()
        .cwd(playground.path())
        .run("ntz-check --debug bad.ntz")
        .expect_shell_error()?;
    assert!(!display_errors.should_show(&script_err));

    let module_err = test()
        .cwd(playground.path())
        .run("ntz-check --debug --as-module bad.ntz")
        .expect_shell_error()?;
    assert!(!display_errors.should_show(&module_err));

    let each_err = test()
        .cwd(playground.path())
        .run("ls bad.ntz | each {|f| ntz-check --debug $f.name }")
        .expect_shell_error()?;
    assert!(!display_errors.should_show(&each_err));

    Ok(())
}
