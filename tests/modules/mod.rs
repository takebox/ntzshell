use ntz_test_support::prelude::*;
use rstest::rstest;

#[test]
fn module_private_import_decl(playground: Playground) -> Result {
    playground.file(
        "main.ntz",
        indoc::indoc! {"
            use spam.ntz foo-helper

            export def foo [] { foo-helper }
        "},
    )?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            def get-foo [] { "foo" }
            export def foo-helper [] { get-foo }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_private_import_alias(playground: Playground) -> Result {
    playground.file(
        "main.ntz",
        indoc::indoc! {"
            use spam.ntz foo-helper

            export def foo [] { foo-helper }
        "},
    )?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            export alias foo-helper = echo "foo"
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_private_import_decl_not_public(playground: Playground) -> Result {
    playground.file("main.ntz", "use spam.ntz foo-helper")?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            def get-foo [] { "foo" }
            export def foo-helper [] { get-foo }
        "#},
    )?;

    test()
        .cwd(playground.path())
        .run("use main.ntz foo")
        .expect_error_code_eq("ntz::parser::export_not_found")
}

#[test]
fn module_public_import_decl(playground: Playground) -> Result {
    playground.file("main.ntz", "export use spam.ntz foo")?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            def foo-helper [] { "foo" }
            export def foo [] { foo-helper }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_public_import_alias(playground: Playground) -> Result {
    playground.file("main.ntz", "export use spam.ntz foo")?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            export alias foo = echo "foo"
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_public_import_decl_with_stored_where_condition(playground: Playground) -> Result {
    playground.file("main.ntz", "export use mod.ntz helper")?;

    playground.file(
        "mod.ntz",
        indoc::indoc! {r#"
            export def helper [] {
                let cond = {|x| true }
                [{a: 1}] | where $cond
            }
            
            export def main [] { "ok" }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz helper")?;
    tester
        .run("helper | to ntzson --raw")
        .expect_value_eq("[[a];[1]]")
}

#[test]
fn module_nested_imports(playground: Playground) -> Result {
    playground.file("main.ntz", "export use spam.ntz [ foo bar ]")?;
    playground.file("spam.ntz", "export use spam2.ntz [ foo bar ]")?;
    playground.file("spam2.ntz", "export use spam3.ntz [ foo bar ]")?;
    playground.file(
        "spam3.ntz",
        indoc::indoc! {r#"
            export def foo [] { "foo" }
            export alias bar = echo "bar"
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz bar")?;
    tester.run("bar").expect_value_eq("bar")
}

#[test]
fn module_nested_imports_in_dirs(playground: Playground) -> Result {
    playground.file("main.ntz", "export use spam/spam.ntz [ foo bar ]")?;
    playground.at("spam", |spam| {
        spam.file("spam.ntz", "export use spam2/spam2.ntz [ foo bar ]")?;
        spam.file("spam2/spam2.ntz", "export use ../spam3/spam3.ntz [ foo bar ]")?;
        spam.file(
            "spam3/spam3.ntz",
            indoc::indoc! {r#"
                export def foo [] { "foo" }
                export alias bar = echo "bar"
            "#},
        )
    })?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz bar")?;
    tester.run("bar").expect_value_eq("bar")
}

#[test]
fn module_public_import_decl_prefixed(playground: Playground) -> Result {
    playground.file("main.ntz", "export use spam.ntz")?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            def foo-helper [] { "foo" }
            export def foo [] { foo-helper }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz")?;
    tester.run("main spam foo").expect_value_eq("foo")
}

#[test]
fn module_nested_imports_in_dirs_prefixed(playground: Playground) -> Result {
    playground.file(
        "main.ntz",
        r#"export use spam/spam.ntz [ "spam2 foo" "spam2 spam3 bar" ]"#,
    )?;
    playground.at("spam", |spam| {
        spam.file("spam.ntz", "export use spam2/spam2.ntz")?;
        spam.file(
            "spam2/spam2.ntz",
            indoc::indoc! {"
                export use ../spam3/spam3.ntz
                export use ../spam3/spam3.ntz foo
            "},
        )?;
        spam.file(
            "spam3/spam3.ntz",
            indoc::indoc! {r#"
                export def foo [] { "foo" }
                export alias bar = echo "bar"
            "#},
        )
    })?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use main.ntz")?;
    tester.run("main spam2 foo").expect_value_eq("foo")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(r#"use main.ntz "spam2 spam3 bar""#)?;
    tester.run("spam2 spam3 bar").expect_value_eq("bar")
}

#[test]
fn module_import_env_1(playground: Playground) -> Result {
    playground.file(
        "main.ntz",
        indoc::indoc! {"
            export-env { source-env spam.ntz }

            export def foo [] { $env.FOO_HELPER }
        "},
    )?;
    playground.file(
        "spam.ntz",
        indoc::indoc! {r#"
            export-env { $env.FOO_HELPER = "foo" }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("source-env main.ntz")?;
    let () = tester.run("use main.ntz foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_import_env_2(playground: Playground) -> Result {
    playground.file("main.ntz", "export-env { source-env spam.ntz }")?;
    playground.file("spam.ntz", r#"export-env { $env.FOO = "foo" }"#)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("source-env main.ntz")?;
    tester.run("$env.FOO").expect_value_eq("foo")
}

#[test]
fn module_cyclical_imports_0(playground: Playground) -> Result {
    playground.file("spam.ntz", "use eggs.ntz")?;

    test()
        .cwd(playground.path())
        .run("module eggs { use spam.ntz }")
        .expect_error_code_eq("ntz::parser::module_not_found")
}

#[test]
fn module_cyclical_imports_1(playground: Playground) -> Result {
    playground.file("spam.ntz", "use spam.ntz")?;

    test()
        .cwd(playground.path())
        .run("use spam.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

#[test]
fn module_cyclical_imports_2(playground: Playground) -> Result {
    playground.file("spam.ntz", "use eggs.ntz")?;
    playground.file("eggs.ntz", "use spam.ntz")?;

    test()
        .cwd(playground.path())
        .run("use spam.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

#[test]
fn module_cyclical_imports_3(playground: Playground) -> Result {
    playground.file("spam.ntz", "use eggs.ntz")?;
    playground.file("eggs.ntz", "use bacon.ntz")?;
    playground.file("bacon.ntz", "use spam.ntz")?;

    test()
        .cwd(playground.path())
        .run("use spam.ntz")
        .expect_error_code_eq("ntz::parser::circular_import")
}

#[test]
fn module_import_const_file(playground: Playground) -> Result {
    playground.file("spam.ntz", r#"export def foo [] { "foo" }"#)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("const file = 'spam.ntz'")?;
    let () = tester.run("use $file foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_import_const_module_name(playground: Playground) -> Result {
    playground.file("spam.ntz", r#"export def foo [] { "foo" }"#)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(r#"module spam { export def foo [] { "foo" } }"#)?;
    let () = tester.run("const mod = 'spam'")?;
    let () = tester.run("use $mod foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_valid_def_name() -> Result {
    test()
        .run(r#"module spam { def spam [] { "spam" } }"#)
        .expect_value_eq(())
}

#[test]
fn module_invalid_def_name() -> Result {
    test()
        .run(r#"module spam { export def spam [] { "spam" } }"#)
        .expect_error_code_eq("ntz::parser::named_as_module")
}

#[test]
fn module_valid_alias_name_1() -> Result {
    test()
        .run(r#"module spam { alias spam = echo "spam" }"#)
        .expect_value_eq(())
}

#[test]
fn module_valid_alias_name_2() -> Result {
    test()
        .run(r#"module spam { alias main = echo "spam" }"#)
        .expect_value_eq(())
}

#[test]
fn module_invalid_alias_name() -> Result {
    test()
        .run(r#"module spam { export alias spam = echo "spam" }"#)
        .expect_error_code_eq("ntz::parser::named_as_module")
}

#[test]
fn module_main_alias_not_allowed() -> Result {
    test()
        .run("module spam { export alias main = echo 'spam' }")
        .expect_error_code_eq("ntz::parser::export_main_alias_not_allowed")
}

#[test]
fn module_valid_known_external_name() -> Result {
    test()
        .run("module spam { extern spam [] }")
        .expect_value_eq(())
}

#[test]
fn module_invalid_known_external_name() -> Result {
    test()
        .run("module spam { export extern spam [] }")
        .expect_error_code_eq("ntz::parser::named_as_module")
}

#[test]
fn main_inside_module_is_main() -> Result {
    let mut tester = test();
    let () = tester.run(
        "
        module spam {
            export def main [] { 'foo' };
            export def foo [] { main }
        }
        ",
    )?;
    let () = tester.run("use spam foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn module_as_file() -> Result {
    let mut tester = test().cwd("tests/modules");
    let () = tester.run("module samples/spam.ntz")?;
    let () = tester.run("use spam foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn export_module_as_file() -> Result {
    let mut tester = test().cwd("tests/modules");
    let () = tester.run("export module samples/spam.ntz")?;
    let () = tester.run("use spam foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[test]
fn deep_import_patterns() -> Result {
    let module_decl = "
        module spam {
            export module eggs {
                export module beans {
                    export def foo [] { 'foo' };
                    export def bar [] { 'bar' }
                }; export use beans
            }; export use eggs
        }
    ";

    let mut tester = test();
    let () = tester.run(module_decl)?;
    let () = tester.run("use spam")?;
    tester.run("spam eggs beans foo").expect_value_eq("foo")?;

    let mut tester = test();
    let () = tester.run(module_decl)?;
    let () = tester.run("use spam eggs")?;
    tester.run("eggs beans foo").expect_value_eq("foo")?;

    let mut tester = test();
    let () = tester.run(module_decl)?;
    let () = tester.run("use spam eggs beans")?;
    tester.run("beans foo").expect_value_eq("foo")?;

    let mut tester = test();
    let () = tester.run(module_decl)?;
    let () = tester.run("use spam eggs beans foo")?;
    tester.run("foo").expect_value_eq("foo")
}

#[rstest]
fn deep_import_aliased_external_args(
    #[values(
        "use spam; spam eggs beans foo bar",
        "use spam eggs; eggs beans foo bar",
        "use spam eggs beans; beans foo bar",
        "use spam eggs beans foo; foo bar"
    )]
    input: &str,
) -> Result {
    let module_decl = "
        module spam {
            export module eggs {
                export module beans {
                    export alias foo = ^echo
                }; export use beans
            }; export use eggs
        }
    ";
    let mut tester = test().inherit_path();
    let () = tester.run(module_decl)?;
    tester.run(input).expect_value_eq("bar")
}

#[rstest]
#[case("spam", "spam")]
#[case("spam foo", "foo")]
#[case("spam bar", "bar")]
#[case("spam foo baz", "foobaz")]
#[case("spam bar baz", "barbaz")]
#[case("spam baz", "spambaz")]
#[case::deep("spam bacon", "bacon")]
#[case::deep("spam bacon foo", "bacon foo")]
#[case::deep("spam bacon beans", "beans")]
#[case::deep("spam bacon beans foo", "beans foo")]
fn module_dir(#[case] code: &str, #[case] expected: impl IntoValue) -> Result {
    let mut tester = test().cwd("tests/modules");
    let () = tester.run("use samples/spam")?;
    tester.run(code).expect_value_eq(expected)
}

#[test]
fn module_dir_import_twice_no_panic() -> Result {
    let import = "use samples/spam";
    let mut tester = test().cwd("tests/modules");
    let () = tester.run(import)?;
    let () = tester.run(import)?;
    tester.run("spam").expect_value_eq("spam")
}

#[test]
fn module_dir_missing_mod_ntz() -> Result {
    test()
        .cwd("tests/modules")
        .run("use samples/missing_mod_ntz")
        .expect_error_code_eq("ntz::parser::module_missing_mod_ntz_file")
}

#[test]
fn module_dir_circular_import_through_parent_dir(playground: Playground) -> Result {
    playground.file("spam/mod.ntz", "export module spam2")?;
    playground.file("spam/spam2/mod.ntz", "use ../mod.ntz")?;

    test()
        .cwd(playground.path())
        .run("use spam")
        .expect_error_code_eq("ntz::parser::circular_import")
}

/// Standard library paths like `std/log/mod.ntz` are virtual, so a real file at the same
/// relative path under the directory ntz was started in is a different file.
#[test]
#[deps(NU)]
fn module_wrapping_std_module_of_same_path_is_not_circular(playground: Playground) -> Result {
    playground.file("std/log/mod.ntz", "export use std/log *")?;

    // The child ntz is started in the playground, where `std/log/mod.ntz` is a real file.
    let result: CompleteResult = test()
        .cwd(playground.path())
        .run(r#"ntz -n -c "use ./std/log; 'imported'" | complete"#)?;

    assert_eq!(result.stdout.trim(), "imported", "{result:?}");
    Ok(())
}

#[test]
fn module_dir_name_keeps_dots(playground: Playground) -> Result {
    playground.dir("spam.eggs")?;
    playground.file("spam.eggs/mod.ntz", r#"export def foo [] { "foo" }"#)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.eggs")?;
    tester.run("spam.eggs foo").expect_value_eq("foo")?;
    tester
        .run("scope modules | where name == 'spam.eggs' | length")
        .expect_value_eq(1)
}

#[test]
fn allowed_local_module() -> Result {
    test()
        .run("module spam { module spam {} }")
        .expect_value_eq(())
}

#[test]
fn not_allowed_submodule() -> Result {
    test()
        .run("module spam { export module spam {} }")
        .expect_error_code_eq("ntz::parser::named_as_module")
}

#[test]
fn module_self_name() -> Result {
    let mut tester = test();
    let () = tester.run("module spam { export module mod { export def main [] { 'spam' } } }")?;
    let () = tester.run("use spam")?;
    tester.run("spam").expect_value_eq("spam")
}

#[test]
fn module_self_name_main_not_allowed() -> Result {
    test()
        .run(
            "
            module spam {
                export def main [] { 'main spam' };

                export module mod {
                    export def main [] { 'mod spam' }
                }
            }
            ",
        )
        .expect_error_code_eq("ntz::parser::module_double_main")?;

    test()
        .run(
            "
            module spam {
                export module mod {
                    export def main [] { 'mod spam' }
                };

                export def main [] { 'main spam' }
            }
            ",
        )
        .expect_error_code_eq("ntz::parser::module_double_main")
}

#[test]
fn module_main_not_found() -> Result {
    let mut tester = test();
    let () = tester.run("module spam {}")?;
    tester
        .run("use spam main")
        .expect_error_code_eq("ntz::parser::export_not_found")?;

    let mut tester = test();
    let () = tester.run("module spam {}")?;
    tester
        .run("use spam [ main ]")
        .expect_error_code_eq("ntz::parser::export_not_found")
}

#[test]
fn nested_list_export_works() -> Result {
    let module = "
        module spam {
            export module eggs {
                export def bacon [] { 'bacon' }
            }

            export def sausage [] { 'sausage' }
        }
    ";

    let mut tester = test();
    let () = tester.run(module)?;
    let () = tester.run("use spam [sausage eggs]")?;
    tester.run("eggs bacon").expect_value_eq("bacon")
}

#[rstest]
#[case(
    &[
        "use voice.ntz",
        r#""export def cat [] { 'woem' }" | save -f animals.ntz"#,
        "use voice.ntz",
    ],
    "voice animals cat",
    "woem"
)]
#[case(
    &[
        "use voice.ntz",
        r#""export def cat [] { 'meow' }" | save -f animals.ntz"#,
        // should also verify something unchanged if `use voice`.
        "use voice",
    ],
    "voice animals cat",
    "meow"
)]
#[case(
    &[
        "use voice.ntz animals cat",
        r#""export def cat [] { 'woem' }" | save -f animals.ntz"#,
        "use voice.ntz animals cat",
    ],
    "cat",
    "woem"
)]
fn reload_submodules(
    #[case] setup: &[&str],
    #[case] code: &str,
    #[case] expected: impl IntoValue,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("voice.ntz", "export module animals.ntz; export use animals")?;
    playground.file("animals.ntz", "export def cat [] { 'meow' }")?;

    let mut tester = test().cwd(playground.path());
    for line in setup {
        let () = tester.run(line)?;
    }
    tester.run(code).expect_value_eq(expected)
}

#[test]
fn use_submodules(playground: Playground) -> Result {
    playground.file("voice.ntz", "export use animals.ntz")?;
    playground.file("animals.ntz", "export def cat [] { 'meow' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester
        .run("(voice animals cat) == 'woem'")
        .expect_value_eq(true)?;

    // `use voice` by name picks up the change too.
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'meow' }" | save -f animals.ntz"#)?;
    let () = tester.run("use voice")?;
    tester
        .run("(voice animals cat) == 'meow'")
        .expect_value_eq(true)?;

    // also verify something is changed when using members.
    playground.file("voice.ntz", "export use animals.ntz cat")?;
    playground.file("animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester.run("(voice cat) == 'woem'").expect_value_eq(true)?;

    playground.file("voice.ntz", "export use animals.ntz *")?;
    playground.file("animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester.run("(voice cat) == 'woem'").expect_value_eq(true)?;

    playground.file("voice.ntz", "export use animals.ntz [cat]")?;
    playground.file("animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester.run("(voice cat) == 'woem'").expect_value_eq(true)
}

#[rstest]
// `shared.ntz` is reached through both `a.ntz` and `b.ntz`: changing it must reload both.
#[case(r#""export def s [] { 'woem' }" | save -f shared.ntz"#, ["woem", "woem"])]
// The walk finds `a.ntz` and `shared.ntz` unchanged first; marking them as seen must not stop it
// from going on to find the change in `b.ntz`.
#[case(r#""use shared.ntz; export def y [] { 'woem' }" | save -f b.ntz"#, ["meow", "woem"])]
fn reload_module_reached_through_several_imports(
    #[case] change: &str,
    #[case] expected: [&str; 2],
    #[ignore] playground: Playground,
) -> Result {
    playground.file("lib.ntz", "export use a.ntz; export use b.ntz")?;
    playground.file("a.ntz", "use shared.ntz; export def x [] { shared s }")?;
    playground.file("b.ntz", "use shared.ntz; export def y [] { shared s }")?;
    playground.file("shared.ntz", "export def s [] { 'meow' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use lib.ntz")?;
    let () = tester.run(change)?;
    let () = tester.run("use lib.ntz")?;
    tester
        .run("[(lib a x) (lib b y)]")
        .expect_value_eq(expected.to_vec())
}

#[test]
fn use_nested_submodules(playground: Playground) -> Result {
    playground.file("voice.ntz", "export use animals.ntz")?;
    playground.file("animals.ntz", "export use nested_animals.ntz")?;
    playground.file("nested_animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f nested_animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester
        .run("(voice animals nested_animals cat) == 'woem'")
        .expect_value_eq(true)?;

    playground.file("voice.ntz", "export use animals.ntz")?;
    playground.file("animals.ntz", "export use nested_animals.ntz cat")?;
    playground.file("nested_animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("use voice.ntz")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f nested_animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester
        .run("(voice animals cat) == 'woem'")
        .expect_value_eq(true)?;

    playground.file("animals.ntz", "export use nested_animals.ntz cat")?;
    playground.file("nested_animals.ntz", "export def cat [] { 'meow' }")?;
    let mut tester = test().cwd(playground.path());
    let () = tester.run("module voice { export module animals.ntz }")?;
    let () = tester.run("use voice")?;
    let () = tester.run(r#""export def cat [] { 'woem' }" | save -f nested_animals.ntz"#)?;
    let () = tester.run("use voice.ntz")?;
    tester
        .run("(voice animals cat) == 'woem'")
        .expect_value_eq(true)
}

// `use <name>` reads the module's file again once it has changed, like `use <path>` does.
#[rstest]
#[case::prefixed("use spam.ntz", "use spam", "spam foo")]
#[case::glob("use spam.ntz *", "use spam *", "foo")]
#[case::member("use spam.ntz foo", "use spam foo", "foo")]
#[case::member_list("use spam.ntz [foo]", "use spam [foo]", "foo")]
fn use_by_name_reads_a_changed_file(
    #[case] first: &str,
    #[case] again: &str,
    #[case] call: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("spam.ntz", "export def foo [] { 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(first)?;
    let () = tester.run(r#""export def foo [] { 'new' }" | save -f spam.ntz"#)?;
    // Nothing changes until the next `use`.
    tester.run(call).expect_value_eq("old")?;
    let () = tester.run(again)?;
    tester.run(call).expect_value_eq("new")
}

#[rstest]
#[case::mod_ntz("pkg/mod.ntz")]
#[case::imported("pkg/sub.ntz")]
fn use_by_name_reads_a_changed_directory_module(
    #[case] edited: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.dir("pkg")?;
    playground.file("pkg/mod.ntz", "export use sub.ntz *")?;
    playground.file("pkg/sub.ntz", "export def foo [] { 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use pkg")?;
    tester.run("pkg foo").expect_value_eq("old")?;
    let () = tester.run_with_data(format!("save -f {edited}"), "export def foo [] { 'new' }")?;
    let () = tester.run("use pkg")?;
    tester.run("pkg foo").expect_value_eq("new")
}

#[test]
fn use_by_name_runs_a_changed_export_env(playground: Playground) -> Result {
    playground.file("spam.ntz", "export-env { $env.SPAM = 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz")?;
    let () = tester.run(r#""export-env { $env.SPAM = 'new' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam")?;
    tester.run("$env.SPAM").expect_value_eq("new")
}

// A module written at the prompt has no file to read, even if one with its name sits in the cwd.
#[test]
fn use_by_name_keeps_an_inline_module(playground: Playground) -> Result {
    playground.file("spam.ntz", "export def foo [] { 'file' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("module spam { export def foo [] { 'inline' } }")?;
    let () = tester.run("use spam")?;
    tester.run("spam foo").expect_value_eq("inline")
}

#[test]
fn use_by_name_keeps_the_module_when_its_file_is_gone(playground: Playground) -> Result {
    playground.file("spam.ntz", "export def foo [] { 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz")?;
    std::fs::remove_file(playground.path().join("spam.ntz"))?;
    let () = tester.run("use spam")?;
    tester.run("spam foo").expect_value_eq("old")
}

// Reloading drops what the new version no longer exports, however the module was imported.
#[rstest]
#[case::path_prefixed("use spam.ntz", "use spam.ntz", "spam bar", "spam foo")]
#[case::path_glob("use spam.ntz *", "use spam.ntz *", "bar", "foo")]
#[case::name_prefixed("use spam.ntz", "use spam", "spam bar", "spam foo")]
#[case::name_glob("use spam.ntz *", "use spam *", "bar", "foo")]
#[case::alias_prefixed("use spam.ntz", "use spam.ntz", "spam baz", "spam foo")]
#[case::alias_glob("use spam.ntz *", "use spam.ntz *", "baz", "foo")]
#[case::main_prefixed("use spam.ntz", "use spam.ntz", "spam", "spam foo")]
#[case::main_glob("use spam.ntz *", "use spam.ntz *", "spam", "foo")]
#[case::prefixed_then_glob("use spam.ntz", "use spam.ntz *", "spam bar", "foo")]
#[case::submodule("use spam.ntz *", "use spam.ntz *", "sub cmd", "foo")]
fn deleted_definition_goes_away_on_reload(
    #[case] first: &str,
    #[case] again: &str,
    #[case] deleted: &str,
    #[case] kept: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "spam.ntz",
        "
            export module sub { export def cmd [] { 'cmd' } }
            export def main [] { 'main' }
            export def foo [] { 'old' }
            export def bar [] { 'bar' }
            export alias baz = echo 'baz'
            ",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(first)?;
    let _: Value = tester.run(deleted)?;
    let () = tester.run(r#""export def foo [] { 'new' }" | save -f spam.ntz"#)?;
    let () = tester.run(again)?;
    tester.run(kept).expect_value_eq("new")?;
    tester
        .run(deleted)
        .expect_error_code_eq("ntz::shell::external_command")
}

#[test]
fn deleted_type_alias_goes_away_on_reload(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export type Animal = string; export def foo [] { 'foo' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run("let a: Animal = 'cat'")?;
    let () = tester.run(r#""export def foo [] { 'foo' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam.ntz *")?;
    tester
        .run("let b: Animal = 'cat'")
        .expect_error_code_eq("ntz::parser::unknown_type")
}

#[test]
fn reload_keeps_a_command_redefined_since_the_import(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'bar' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run("def bar [] { 'mine' }")?;
    let () = tester.run(r#""export def foo [] { 'foo' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam.ntz *")?;
    tester.run("bar").expect_value_eq("mine")
}

// Dropping a re-export doesn't undo importing the same command from its own module.
#[rstest]
#[case::direct("export use b.ntz [foo bar]", "export use b.ntz [foo]")]
#[case::through_another_module("export use c.ntz [foo bar]", "export use c.ntz [foo]")]
fn reload_keeps_a_command_imported_from_its_own_module(
    #[case] first: &str,
    #[case] edited: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "b.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'bar' }",
    )?;
    playground.file("c.ntz", "export use b.ntz [foo bar]")?;
    playground.file("a.ntz", first)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use b.ntz bar")?;
    let () = tester.run("use a.ntz *")?;
    let () = tester.run_with_data("save -f a.ntz", edited)?;
    let () = tester.run("use a *")?;
    tester.run("bar").expect_value_eq("bar")
}

#[test]
fn reload_hides_a_dropped_reexport_you_only_got_through_the_module(
    playground: Playground,
) -> Result {
    playground.file(
        "b.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'bar' }",
    )?;
    playground.file("a.ntz", "export use b.ntz [foo bar]")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use a.ntz *")?;
    let () = tester.run_with_data("save -f a.ntz", "export use b.ntz [foo]")?;
    let () = tester.run("use a *")?;
    tester.run("foo").expect_value_eq("foo")?;
    tester
        .run("bar")
        .expect_error_code_eq("ntz::shell::external_command")
}

// `use a.ntz *` binds `b` when `a` has `export use b.ntz`. That doesn't count as importing from `b`.
#[test]
fn reload_hides_a_deleted_command_of_a_module_the_glob_bound(playground: Playground) -> Result {
    playground.file(
        "b.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'bar' }",
    )?;
    playground.file("a.ntz", "export use b.ntz")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use a.ntz *")?;
    let () = tester.run_with_data("save -f b.ntz", "export def foo [] { 'new' }")?;
    let () = tester.run("use a *")?;
    tester.run("b foo").expect_value_eq("new")?;
    tester
        .run("b bar")
        .expect_error_code_eq("ntz::shell::external_command")
}

// A reload moves every name still showing the old version, not only the ones this `use` named.
#[rstest]
#[case::bare_after_prefixed(
    &["use spam.ntz *"],
    "use spam",
    "foo"
)]
#[case::member_after_another_member(
    &["use spam.ntz foo", "use spam.ntz bar"],
    "use spam foo",
    "bar"
)]
#[case::prefixed_after_member(
    &["use spam.ntz"],
    "use spam foo",
    "spam bar"
)]
#[case::by_path(&["use spam.ntz foo", "use spam.ntz bar"], "use spam.ntz foo", "bar")]
fn reload_moves_kept_names_to_the_new_version(
    #[case] first: &[&str],
    #[case] again: &str,
    #[case] call: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'old' }; export def bar [] { 'old' }",
    )?;

    let mut tester = test().cwd(playground.path());
    for command in first {
        let () = tester.run(*command)?;
    }
    let () = tester.run_with_data(
        "save -f spam.ntz",
        "export def foo [] { 'new' }; export def bar [] { 'new' }",
    )?;
    let () = tester.run(again)?;
    tester.run(call).expect_value_eq("new")
}

#[test]
fn reload_moves_kept_constants_and_submodules_to_the_new_version(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export const X = 'old'; export module sub { export def x [] { 'old' } }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data(
        "save -f spam.ntz",
        "export const X = 'new'; export module sub { export def x [] { 'new' } }",
    )?;
    let () = tester.run("use spam")?;
    tester.run("$X").expect_value_eq("new")?;
    let () = tester.run("use sub")?;
    tester.run("sub x").expect_value_eq("new")
}

#[rstest]
#[case::glob("use spam *")]
#[case::prefixed("use spam")]
#[case::by_path("use spam.ntz *")]
fn deleted_constant_goes_away_on_reload(
    #[case] again: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("spam.ntz", "export const X = 'old'; export const Y = 'old'")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export const Y = 'new'")?;
    let () = tester.run(again)?;
    tester.run("$Y").expect_value_eq("new")?;
    tester
        .run("$X")
        .expect_error_code_eq("ntz::parser::variable_not_found")
}

#[test]
fn reload_keeps_a_constant_redefined_since_the_import(playground: Playground) -> Result {
    playground.file("spam.ntz", "export const X = 'old'; export const Y = 'old'")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run("const X = 'mine'")?;
    let () = tester.run_with_data("save -f spam.ntz", "export const Y = 'new'")?;
    let () = tester.run("use spam *")?;
    tester.run("$X").expect_value_eq("mine")
}

#[test]
fn reload_keeps_a_constant_imported_from_its_own_module(playground: Playground) -> Result {
    playground.file("b.ntz", "export const X = 'x'; export const Y = 'y'")?;
    playground.file("a.ntz", "export use b.ntz [X Y]")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use b.ntz X")?;
    let () = tester.run("use a.ntz *")?;
    let () = tester.run_with_data("save -f a.ntz", "export use b.ntz [Y]")?;
    let () = tester.run("use a *")?;
    tester.run("$X").expect_value_eq("x")
}

#[test]
fn reload_keeps_a_type_alias_imported_from_its_own_module(playground: Playground) -> Result {
    playground.file(
        "b.ntz",
        "export type Animal = string; export type Size = int",
    )?;
    playground.file("a.ntz", "export use b.ntz [Animal Size]")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use b.ntz Animal")?;
    let () = tester.run("use a.ntz *")?;
    let () = tester.run_with_data("save -f a.ntz", "export use b.ntz [Size]")?;
    let () = tester.run("use a *")?;
    let () = tester.run("let a: Size = 1")?;
    let () = tester.run("let b: Animal = 'cat'")?;
    Ok(())
}

#[test]
fn reload_moves_a_kept_type_alias_to_the_new_version(playground: Playground) -> Result {
    playground.file("spam.ntz", "export type Animal = string")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export type Animal = int")?;
    let () = tester.run("use spam")?;
    let () = tester.run("let a: Animal = 1")?;
    tester
        .run("let b: Animal = 'cat'")
        .expect_error_code_eq("ntz::parser::type_mismatch")
}

const SPAM_WITH_SUBMODULE: &str =
    "export module sub { export def x [] { 'old' } }; export def foo [] { 'old' }";

#[rstest]
#[case::glob("use spam.ntz *", "use spam *")]
#[case::prefixed_reload("use spam.ntz *", "use spam")]
#[case::by_path("use spam.ntz *", "use spam.ntz *")]
#[case::imported_by_name("use spam.ntz sub", "use spam")]
fn deleted_submodule_goes_away_on_reload(
    #[case] first: &str,
    #[case] again: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file("spam.ntz", SPAM_WITH_SUBMODULE)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(first)?;
    let () = tester.run("use sub")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    let () = tester.run(again)?;
    tester
        .run("use sub")
        .expect_error_code_eq("ntz::parser::module_not_found")?;
    tester
        .run("scope modules | where name == sub | is-empty")
        .expect_value_eq(true)
}

#[test]
fn deleted_submodule_goes_away_in_the_source_unit_of_the_reload(playground: Playground) -> Result {
    playground.file("spam.ntz", SPAM_WITH_SUBMODULE)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    tester
        .run("use spam *; use sub")
        .expect_error_code_eq("ntz::parser::module_not_found")
}

// The file a deleted submodule came from can still be there, and importing it binds the name.
#[rstest]
#[case::same_source_unit(&["use spam *; use sub.ntz; use sub"])]
#[case::later_source_unit(&["use spam *", "use sub.ntz"])]
fn importing_a_deleted_submodule_again_brings_it_back(
    #[case] again: &[&str],
    #[ignore] playground: Playground,
) -> Result {
    playground.file("sub.ntz", "export def x [] { 'sub' }")?;
    playground.file(
        "spam.ntz",
        "export module sub.ntz; export def foo [] { 'old' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    for command in again {
        let () = tester.run(*command)?;
    }
    let () = tester.run("use sub")?;
    tester.run("sub x").expect_value_eq("sub")
}

#[test]
fn importing_a_deleted_submodule_in_a_block_brings_it_back_there(playground: Playground) -> Result {
    playground.file("sub.ntz", "export def x [] { 'sub' }")?;
    playground.file(
        "spam.ntz",
        "export module sub.ntz; export def foo [] { 'old' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    tester
        .run("use spam *; do { use sub.ntz; use sub; sub x }")
        .expect_value_eq("sub")?;
    tester
        .run("use sub")
        .expect_error_code_eq("ntz::parser::module_not_found")
}

#[test]
fn submodule_added_back_after_a_reload_is_found(playground: Playground) -> Result {
    let with_sub = "export module sub.ntz; export def foo [] { 'old' }";
    playground.file("sub.ntz", "export def x [] { 'sub' }")?;
    playground.file("spam.ntz", with_sub)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    let () = tester.run("use spam *")?;
    let () = tester.run_with_data("save -f spam.ntz", with_sub)?;
    let () = tester.run("use spam *")?;
    let () = tester.run("use sub")?;
    tester.run("sub x").expect_value_eq("sub")
}

#[test]
fn reload_keeps_your_own_module_with_a_dropped_name(playground: Playground) -> Result {
    playground.file("spam.ntz", SPAM_WITH_SUBMODULE)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run("module sub { export def x [] { 'mine' } }")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    let () = tester.run("use spam *")?;
    let () = tester.run("use sub")?;
    tester.run("sub x").expect_value_eq("mine")
}

#[test]
fn reload_in_a_block_hides_a_dropped_submodule_only_there(playground: Playground) -> Result {
    playground.file("spam.ntz", SPAM_WITH_SUBMODULE)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    tester
        .run("do { use spam *; use sub }")
        .expect_error_code_eq("ntz::parser::module_not_found")?;

    let () = tester.run("do { use spam * }")?;
    let () = tester.run("use sub")?;
    tester.run("sub x").expect_value_eq("old")?;

    let () = tester.run("use spam *")?;
    tester
        .run("use sub")
        .expect_error_code_eq("ntz::parser::module_not_found")
}

// Moving names doesn't undo what you did to them since the import.
#[rstest]
#[case::your_own_definition("def foo [] { 'mine' }", "foo", "mine")]
#[case::your_own_constant("const X = 'mine'", "$X", "mine")]
fn reload_leaves_your_own_definitions_alone(
    #[case] yours: &str,
    #[case] call: &str,
    #[case] expected: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'old' }; export const X = 'old'",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run(yours)?;
    let () = tester.run_with_data(
        "save -f spam.ntz",
        "export def foo [] { 'new' }; export const X = 'new'",
    )?;
    let () = tester.run("use spam")?;
    tester.run(call).expect_value_eq(expected)
}

#[test]
fn reload_leaves_a_hidden_command_hidden(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'old' }; export def bar [] { 'old' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run("hide bar")?;
    let () = tester.run_with_data(
        "save -f spam.ntz",
        "export def foo [] { 'new' }; export def bar [] { 'new' }",
    )?;
    let () = tester.run("use spam")?;
    tester.run("foo").expect_value_eq("new")?;
    tester
        .run("bar")
        .expect_error_code_eq("ntz::shell::external_command")
}

// `hide <module>` reaches a bare name imported before the reload, because the reload moved it.
#[test]
fn hide_after_a_prefixed_reload_hides_earlier_bare_names(playground: Playground) -> Result {
    playground.file("spam.ntz", "export def foo [] { 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz *")?;
    let () = tester.run_with_data("save -f spam.ntz", "export def foo [] { 'new' }")?;
    let () = tester.run("use spam")?;
    let () = tester.run("hide spam")?;
    tester
        .run("foo")
        .expect_error_code_eq("ntz::shell::external_command")
}

// A bare module name isn't a path, so `FILE_PWD` has to come from the module's file.
#[test]
fn use_by_name_reload_sets_file_pwd(playground: Playground) -> Result {
    playground.dir("mods")?;
    playground.file("mods/foo.ntz", "export def v [] { 1 }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use mods/foo.ntz")?;
    let () = tester.run_with_data(
        "save -f mods/foo.ntz",
        "export-env { $env.WHERE = ($env.FILE_PWD | path basename) }",
    )?;
    let () = tester.run("use foo")?;
    tester.run("$env.WHERE").expect_value_eq("mods")
}

#[test]
fn command_added_back_after_a_reload_is_visible(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'old' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz")?;
    let () = tester.run(r#""export def foo [] { 'foo' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam.ntz")?;
    tester
        .run("spam bar")
        .expect_error_code_eq("ntz::shell::external_command")?;
    let () = tester
        .run(r#""export def foo [] { 'foo' }; export def bar [] { 'new' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam.ntz")?;
    tester.run("spam bar").expect_value_eq("new")
}

// Undoing an edit brings back the earlier version, which is still cached.
#[rstest]
#[case::prefixed("use spam.ntz", "spam bar", "spam only_v2")]
#[case::glob("use spam.ntz *", "bar", "only_v2")]
fn reverting_a_file_restores_its_commands(
    #[case] import: &str,
    #[case] in_v1: &str,
    #[case] in_v2: &str,
    #[ignore] playground: Playground,
) -> Result {
    const V1: &str = "export def foo [] { 'foo' }; export def bar [] { 'bar' }";
    const V2: &str = "export def foo [] { 'foo' }; export def only_v2 [] { 'v2' }";

    playground.file("spam.ntz", V1)?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(import)?;
    let () = tester.run_with_data("save -f spam.ntz", V2)?;
    let () = tester.run(import)?;
    let _: Value = tester.run(in_v2)?;
    let () = tester.run_with_data("save -f spam.ntz", V1)?;
    let () = tester.run(import)?;
    tester.run(in_v1).expect_value_eq("bar")?;
    tester
        .run(in_v2)
        .expect_error_code_eq("ntz::shell::external_command")?;
    // The module's name now means this version again.
    let () = tester.run("hide spam")?;
    tester
        .run(in_v1)
        .expect_error_code_eq("ntz::shell::external_command")
}

// Two files that share a module name are different modules, so neither one replaces the other.
#[test]
fn other_file_with_the_same_module_name_keeps_commands(playground: Playground) -> Result {
    playground.dir("a")?;
    playground.dir("b")?;
    playground.file("a/spam.ntz", "export def only_a [] { 'a' }")?;
    playground.file("b/spam.ntz", "export def only_b [] { 'b' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use a/spam.ntz")?;
    let () = tester.run("use b/spam.ntz")?;
    tester.run("spam only_a").expect_value_eq("a")?;
    tester.run("spam only_b").expect_value_eq("b")
}

#[test]
fn hide_after_a_reload_hides_every_command(playground: Playground) -> Result {
    playground.file(
        "spam.ntz",
        "export def foo [] { 'foo' }; export def bar [] { 'bar' }",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use spam.ntz")?;
    let () = tester.run(r#""export def foo [] { 'foo' }" | save -f spam.ntz"#)?;
    let () = tester.run("use spam.ntz")?;
    let () = tester.run("hide spam")?;
    tester
        .run("spam foo")
        .expect_error_code_eq("ntz::shell::external_command")?;
    tester
        .run("spam bar")
        .expect_error_code_eq("ntz::shell::external_command")
}

// A module's `@example` calls its commands by their public names (`mymod sub`). They resolve to
// the module's own commands, not to the commands the caller of `use` has under those names.
// `use` only warns about an error in an example, but `ntz-check` fails on it, so `true` from
// `ntz-check` means the example resolved.
#[rstest]
#[case::extra_positional("def mymod [] {}", "mymod sub", "export def sub [] { 'sub' }")]
#[case::unknown_flag(
    "def 'mymod sub' [] {}",
    "mymod sub --loud",
    "export def sub [--loud] { 'sub' }"
)]
#[case::missing_positional(
    "def 'mymod sub' [x: int] {}",
    "mymod sub",
    "export def sub [] { 'sub' }"
)]
#[case::type_mismatch(
    "def 'mymod sub' [x: int] {}",
    "mymod sub abc",
    "export def sub [x?: string] { 'sub' }"
)]
#[case::main_command(
    "def mymod [x: int] {}",
    "mymod",
    "export def main [] {}\nexport def sub [] { 'sub' }"
)]
#[case::extern_command(
    "def mymod [] {}",
    "mymod ext --flag",
    "export extern ext [--flag]\nexport def sub [] { 'sub' }"
)]
#[case::quoted_name(
    "def mymod [] {}",
    "mymod sub x 1",
    "export def 'sub x' [n: int] {}\nexport def sub [] { 'sub' }"
)]
fn use_resolves_example_to_module_commands(
    #[case] caller: &str,
    #[case] example: &str,
    #[case] module_defs: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "mymod/mod.ntz",
        format!("@example 'call sub' {{ {example} }}\n{module_defs}\n"),
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run(caller)?;
    tester
        .run("ntz-check --as-module mymod")
        .expect_value_eq(true)?;
    let () = tester.run("use mymod")?;
    tester.run("mymod sub").expect_value_eq("sub")
}

// A command that `export use` or `export alias` brings in has its public name in the module's
// examples, below that line or above it.
#[rstest]
#[case::main_of_other_file("export use other.ntz [ main ]", "mymod other", "other")]
#[case::other_file_as_submodule("export use other.ntz", "mymod other sub", "sub")]
#[case::all_of_other_file("export use other.ntz *", "mymod sub", "sub")]
#[case::alias("export alias shout = str upcase", "'hi' | mymod shout", "HI")]
fn use_resolves_example_to_reexported_commands(
    #[case] reexport: &str,
    #[case] example: &str,
    #[case] expected: &str,
    #[values(true, false)] reexport_first: bool,
    #[ignore] playground: Playground,
) -> Result {
    let example_and_main =
        format!("@example 'call it' {{ {example} }}\nexport def main [] {{ 'main' }}");
    let module = if reexport_first {
        format!("{reexport}\n{example_and_main}\n")
    } else {
        format!("{example_and_main}\n{reexport}\n")
    };
    playground.file("mymod/mod.ntz", module)?;
    playground.file(
        "mymod/other.ntz",
        "export def main [] { 'other' }\nexport def sub [] { 'sub' }\n",
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run("ntz-check --as-module mymod")
        .expect_value_eq(true)?;
    let () = tester.run("use mymod")?;
    tester.run(example).expect_value_eq(expected)
}

// A wrong example above the `export use` line is checked again once the module knows the
// command, and only that check's error is reported: the flag, not the extra positional argument
// the first check found before `mymod other` existed. The file that `export use` loads has a
// correct example above its own `export alias`. Each module checks its own examples again, with
// its own names, so the outer example isn't checked with `other.ntz`'s names and lost.
#[test]
#[deps(NU)]
fn use_warns_about_wrong_example_above_reexport(playground: Playground) -> Result {
    playground.file(
        "mymod/mod.ntz",
        "@example 'call other' { mymod other --nope }\nexport def main [] { 'main' }\nexport use other.ntz [ main ]\n",
    )?;
    playground.file(
        "mymod/other.ntz",
        "@example 'shout' { 'hi' | other shout }\nexport def main [] { 'other' }\nexport alias shout = str upcase\n",
    )?;

    let mut tester = test().cwd(playground.path());
    tester
        .run("ntz-check --as-module mymod")
        .expect_value_eq(false)?;
    let result: CompleteResult = tester.run("ntz -n -c 'use mymod; mymod other' | complete")?;

    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout.trim(), "other");
    assert_eq!(
        result.stderr.matches("ntz::parser::invalid_example").count(),
        1
    );
    assert_contains("doesn't have flag `nope`", result.stderr);
    Ok(())
}

// A submodule's example calls its command by the name its parent gives it, which the submodule
// doesn't know. With an older `mymod` in scope, that name resolves to the older command, but
// `use` only warns about it (#19692).
#[test]
fn use_new_version_with_example_in_submodule(playground: Playground) -> Result {
    playground.file("v1/mymod/mod.ntz", "export def main [] { 'v1' }\n")?;
    playground.file(
        "v2/mymod/mod.ntz",
        "export use rec.ntz [ main ]\nexport def main [] { 'v2' }\n",
    )?;
    playground.file(
        "v2/mymod/rec.ntz",
        "@example 'call rec' { mymod rec }\nexport def main [] { 'rec' }\n",
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use v1/mymod")?;
    let () = tester.run("use v2/mymod")?;
    tester.run("mymod rec").expect_value_eq("rec")
}

// Each module's examples see that module's names: the outer module's names come back after a
// nested module is parsed.
#[test]
fn use_resolves_examples_in_nested_module(playground: Playground) -> Result {
    playground.file(
        "spam/mod.ntz",
        indoc::indoc! {r#"
            export module eggs {
                @example "call foo" { eggs foo }
                export def foo [] { "foo" }
            }
            @example "call bar" { spam bar }
            export def bar [] { "bar" }
        "#},
    )?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("def spam [] {}; def eggs [] {}")?;
    tester
        .run("ntz-check --as-module spam")
        .expect_value_eq(true)?;
    let () = tester.run("use spam")?;
    tester.run("spam bar").expect_value_eq("bar")
}

// The public names are in scope only for the example, not for the module's command bodies.
#[test]
fn module_example_names_stay_in_the_example() -> Result {
    let code = r#"
        def mymod [] { "caller" }
        module mymod {
            @example "call sub" { mymod sub }
            export def sub [] { "sub" }
            export def other [] { mymod }
        }
        use mymod
        mymod other
    "#;

    test().run(code).expect_value_eq("caller")
}

// An error in a module's example, checked against the module's commands, fails `ntz-check` but
// not `use`.
#[rstest]
#[case::no_caller_command(None, "mymod sub --no-such-flag 1 2")]
#[case::caller_command_has_the_flag(Some("def 'mymod sub' [--loud] {}"), "mymod sub --loud")]
#[case::undefined_variable(Some("def mymod [] {}"), "$nope | mymod sub")]
#[case::unexpected_end(Some("def mymod [] {}"), "mymod sub |")]
fn use_loads_module_with_error_in_example(
    #[case] caller: Option<&str>,
    #[case] example: &str,
    #[ignore] playground: Playground,
) -> Result {
    playground.file(
        "mymod/mod.ntz",
        format!("@example 'call sub' {{ {example} }}\nexport def sub [] {{ 'sub' }}\n"),
    )?;

    let mut tester = test().cwd(playground.path());
    if let Some(caller) = caller {
        let () = tester.run(caller)?;
    }
    tester
        .run("ntz-check --as-module mymod")
        .expect_value_eq(false)?;
    let () = tester.run("use mymod")?;
    tester.run("mymod sub").expect_value_eq("sub")
}

// `use` reports an error in an example as a warning.
#[test]
#[deps(NU)]
fn use_warns_about_error_in_example(playground: Playground) -> Result {
    playground.file(
        "mymod/mod.ntz",
        "@example 'call sub' { mymod sub --no-such-flag }\nexport def sub [] { 'sub' }\n",
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz -n -c 'use mymod; mymod sub' | complete")?;

    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout.trim(), "sub");
    assert_contains("ntz::parser::invalid_example", result.stderr);
    Ok(())
}

// An error in the attribute itself, outside the example's code, still fails `use`.
#[test]
fn use_reports_example_without_description(playground: Playground) -> Result {
    playground.file(
        "mymod/mod.ntz",
        "@example { mymod sub }\nexport def sub [] { 'sub' }\n",
    )?;

    test()
        .cwd(playground.path())
        .run("use mymod")
        .expect_error_code_eq("ntz::parser::parse_mismatch_with_full_string_msg")
}

#[test]
fn use_reloaded_module_with_example_of_new_subcommand(playground: Playground) -> Result {
    playground.file("mymod/mod.ntz", "export def main [] { 'old' }")?;

    let mut tester = test().cwd(playground.path());
    let () = tester.run("use mymod")?;
    let () = tester.run(
        r#"[
            '@example "call sub" { mymod sub }'
            'export def sub [] { "sub" }'
        ] | str join "\n" | save -f mymod/mod.ntz"#,
    )?;
    tester
        .run("ntz-check --as-module mymod")
        .expect_value_eq(true)?;
    let () = tester.run("use mymod")?;
    tester.run("mymod sub").expect_value_eq("sub")?;
    tester
        .run("scope commands | where name == 'mymod sub' | get 0.examples.0.example")
        .expect_value_eq("mymod sub")
}

// std's examples resolve to std's commands, so `use` prints no warning.
#[test]
#[deps(NU)]
fn use_std_module_with_command_of_same_name_in_scope() -> Result {
    let result: CompleteResult = test().run(
        "ntz -n -c 'def iter [] {}; use std/iter; [1 2 3] | iter find {|e| $e == 2 }' | complete",
    )?;

    assert_eq!(result.stderr, "");
    assert_eq!(result.stdout.trim(), "2");
    Ok(())
}

// An unclosed example block fails `use`: the file's lexer rejects it. The export comes first, so
// the open block can't swallow it, and the example is parsed with the module's names in scope.
#[test]
fn use_reports_unclosed_module_example(playground: Playground) -> Result {
    playground.file(
        "mymod/mod.ntz",
        "export def sub [] { 'sub' }\n@example 'call sub' { mymod sub\n",
    )?;

    test()
        .cwd(playground.path())
        .run("use mymod")
        .expect_error_code_eq("ntz::parser::unclosed_delimiter")
}

// An unbalanced delimiter in an example fails `use` the same way. The lexer's error is the only
// report: the errors the example's own parse finds stay errors, not warnings.
#[test]
#[deps(NU)]
fn use_reports_unbalanced_module_example(playground: Playground) -> Result {
    playground.file(
        "mymod/mod.ntz",
        "@example 'count' { [1 2 | length }\nexport def sub [] { 'sub' }\n",
    )?;

    let result: CompleteResult = test()
        .cwd(playground.path())
        .run("ntz -n -c 'use mymod' | complete")?;

    assert_ne!(result.exit_code, 0);
    assert_contains("ntz::parser::unbalanced_delimiter", &result.stderr);
    assert_contains_not("invalid_example", result.stderr);
    Ok(())
}

// Regression tests for #10618: traversing into a submodule whose name also appears as a command,
// constant, or `main` in the parent module must resolve the remaining members inside the submodule.
const SUBMODULE_WITH_MAIN_SETUP: &str = r#"
    module b {
        export def main [] { "b" }
        export def c [] { "b c" }
    }
    module a { export use b }
"#;

const SUBMODULE_WITH_CONST_SETUP: &str = r#"
    module b {
        export const X = 42
        export def c [] { "b c" }
    }
    module a { export use b }
"#;

const SUBMODULE_NAMED_MAIN_SETUP: &str = r#"
    module a {
        export def main [] { "a" }
        export module main {
            export def c [] { "c" }
        }
    }
"#;

fn assert_module_import(
    setup: &str,
    import: &str,
    expected: std::result::Result<(&str, &str), &str>,
) -> Result {
    let mut tester = test();
    let () = tester.run(setup)?;
    match expected {
        Ok((call, value)) => {
            let () = tester.run(import)?;
            tester.run(call).expect_value_eq(value)
        }
        Err(error_code) => tester.run(import).expect_error_code_eq(error_code),
    }
}

#[rstest]
#[case::non_existing_member("use a b zzz", Err("ntz::parser::export_not_found"))]
#[case::list_with_non_existing_member("use a b [c zzz]", Err("ntz::parser::export_not_found"))]
#[case::non_submodule_trailing_member("use a b c d", Err("ntz::parser::wrong_import_pattern"))]
#[case::subcommand("use a b c", Ok(("c", "b c")))]
#[case::main_subcommand("use a b main", Ok(("b", "b")))]
#[case::list_members("use a b [c main]", Ok(("[(b) (c)] | str join ','", "b,b c")))]
#[case::glob_members("use a b *", Ok(("[(b) (c)] | str join ','", "b,b c")))]
#[case::bare_name_keeps_main("use a b", Ok(("b", "b")))]
fn use_submodule_with_main(
    #[case] import: &str,
    #[case] expected: std::result::Result<(&str, &str), &str>,
) -> Result {
    assert_module_import(SUBMODULE_WITH_MAIN_SETUP, import, expected)
}

#[rstest]
#[case::non_existing_member("use a b zzz", Err("ntz::parser::export_not_found"))]
#[case::list_with_non_existing_member("use a b [c zzz]", Err("ntz::parser::export_not_found"))]
#[case::subcommand("use a b c", Ok(("c", "b c")))]
#[case::constant("use a b X", Ok(("$X | into string", "42")))]
#[case::list_members(
    "use a b [c X]",
    Ok(("[(c) ($X | into string)] | str join ','", "b c,42"))
)]
#[case::glob_members(
    "use a b *",
    Ok(("[(c) ($X | into string)] | str join ','", "b c,42"))
)]
#[case::bare_name_keeps_const("use a b", Ok(("$b.X | into string", "42")))]
fn use_submodule_with_const(
    #[case] import: &str,
    #[case] expected: std::result::Result<(&str, &str), &str>,
) -> Result {
    assert_module_import(SUBMODULE_WITH_CONST_SETUP, import, expected)
}

#[test]
fn use_exported_submodule_bare_keeps_all_exports() -> Result {
    let mut tester = test();
    let () = tester.run(
        r#"
            module a {
                export module b {
                    export def main [] { "b" }
                    export def c [] { "b c" }
                    export const X = 42
                }
            }
        "#,
    )?;
    let () = tester.run("use a b")?;
    tester
        .run("[(b) (b c) ($b.X | into string)] | str join ','")
        .expect_value_eq("b,b c,42")?;
    tester
        .run("use a b zzz")
        .expect_error_code_eq("ntz::parser::export_not_found")
}

#[rstest]
#[case::non_existing_member("use a main zzz", Err("ntz::parser::export_not_found"))]
#[case::subcommand("use a main c", Ok(("c", "c")))]
#[case::bare_main_keeps_parent_main("use a main", Ok(("a", "a")))]
fn use_submodule_named_main_with_parent_main(
    #[case] import: &str,
    #[case] expected: std::result::Result<(&str, &str), &str>,
) -> Result {
    assert_module_import(SUBMODULE_NAMED_MAIN_SETUP, import, expected)
}

#[test]
fn use_std_assert_non_existing_subcommand_errors() -> Result {
    test()
        .run("use std assert foo")
        .expect_error_code_eq("ntz::parser::export_not_found")?;
    test()
        .run("use std assert [equal foo]")
        .expect_error_code_eq("ntz::parser::export_not_found")?;
    test()
        .run("use std math foo")
        .expect_error_code_eq("ntz::parser::export_not_found")
}

#[test]
fn use_std_assert_and_math_valid_subcommands() -> Result {
    let mut tester = test();
    let () = tester.run("use std assert equal")?;
    let () = tester.run("equal 1 1")?;

    let mut tester = test();
    let () = tester.run("use std math PI")?;
    tester.run("$PI > 3").expect_value_eq(true)
}

#[test]
fn use_deep_submodules_with_main_resolves_and_errors() -> Result {
    let setup = r#"
        module c {
            export def main [] { "c" }
            export def d [] { "c d" }
        }
        module b {
            export def main [] { "b" }
            export use c
        }
        module a {
            export use b
        }
    "#;

    assert_module_import(setup, "use a b c d", Ok(("d", "c d")))?;
    assert_module_import(setup, "use a b c zzz", Err("ntz::parser::export_not_found"))
}

#[test]
fn use_main_without_submodule_trailing_member_errors() -> Result {
    let mut tester = test();
    let () = tester.run(r#"module a { export def main [] { "a" } }"#)?;
    tester
        .run("use a main zzz")
        .expect_error_code_eq("ntz::parser::wrong_import_pattern")
}
