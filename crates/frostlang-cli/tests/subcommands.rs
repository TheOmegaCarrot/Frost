//! What `frost`'s subcommands do, and their exit statuses.
//! `frost docs` writing the book is in `docs.rs`.

use std::fs;

use crate::support::{PRINT_ARGS, Scratch};

#[test]
fn check_compiles_without_running() {
    let scratch = Scratch::new();
    scratch.write("greet.frst", "print('ran')");
    let ran = scratch.run(&["check", "greet.frst"]);
    assert_eq!(
        (ran.status, ran.stdout.as_str(), ran.stderr.as_str()),
        (0, "", ""),
        "a clean script: {ran:?}"
    );
}

#[test]
fn check_writes_warnings_and_exits_0() {
    let scratch = Scratch::new();
    scratch.write(
        "warned.frst",
        r"
def unused = 1
print('ran')
",
    );
    let ran = scratch.run(&["check", "warned.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");
    assert_ne!(ran.stderr, "", "the warning is written: {ran:?}");
}

#[test]
fn check_writes_compile_errors_and_exits_1() {
    let scratch = Scratch::new();
    scratch.write(
        "broken.frst",
        r"
print('ran')
def x = 1 +
",
    );
    let ran = scratch.run(&["check", "broken.frst"]);
    assert_eq!(ran.status, 1, "{ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");
    assert_ne!(ran.stderr, "", "the error is written: {ran:?}");
}

#[test]
fn check_reads_a_script_of_dash_from_standard_input() {
    let scratch = Scratch::new();
    let ran = scratch.run_fed("print(args)", &["check", "-"]);
    assert_eq!(
        (ran.status, ran.stdout.as_str()),
        (0, ""),
        "compiles, with `args`: {ran:?}"
    );
    let ran = scratch.run_fed("def x = 1 +", &["check", "-"]);
    assert_eq!(ran.status, 1, "{ran:?}");
}

#[test]
fn check_with_scope_compiles_a_script_using_those_names() {
    let scratch = Scratch::new();
    scratch.write(
        "handler.frst",
        r"
print(request)
print(config)
",
    );
    let ran = scratch.run(&["check", "handler.frst"]);
    assert_eq!(ran.status, 1, "the names are not defined: {ran:?}");
    let ran = scratch.run(&["check", "--scope", "request", "handler.frst"]);
    assert_eq!(ran.status, 1, "`config` is still not defined: {ran:?}");
    let ran = scratch.run(&["check", "--scope", "request,config", "handler.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");
}

#[test]
fn an_image_runs_without_its_source_and_gets_its_path_as_written_then_its_arguments() {
    let scratch = Scratch::new();
    scratch.write("greet.frst", PRINT_ARGS);
    let ran = scratch.run(&["compile", "greet.frst", "-o", "greet.img"]);
    assert_eq!(
        (ran.status, ran.stdout.as_str()),
        (0, ""),
        "compiled without running: {ran:?}"
    );
    fs::remove_file(scratch.path().join("greet.frst")).expect("the source can be removed");

    for command_line in [&["greet.img", "Ada"][..], &["run", "greet.img", "Ada"]] {
        let ran = scratch.run(command_line);
        assert_eq!(ran.status, 0, "`frost {command_line:?}`: {ran:?}");
        assert_eq!(
            ran.printed(),
            ["greet.img", "Ada"],
            "`args` under `frost {command_line:?}`"
        );
    }
}

#[test]
fn help_lists_the_options_of_a_subcommand() {
    let scratch = Scratch::new();
    let ran = scratch.run(&["help", "check"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert!(
        ran.stdout.contains("--scope"),
        "`check`'s own option is listed: {ran:?}"
    );
    let ran = scratch.run(&["--help"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert!(
        ran.stdout.contains("--no-args"),
        "`frost`'s own option is listed: {ran:?}"
    );
}

#[test]
fn docs_replaces_files_of_the_same_names_and_leaves_others_alone() {
    let scratch = Scratch::new();
    let stale = "stale";
    scratch.write("book/src/SUMMARY.md", stale);
    scratch.write("book/notes.txt", stale);
    let ran = scratch.run(&["docs", "-o", "book"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    let read = |path: &str| {
        fs::read_to_string(scratch.path().join("book").join(path))
            .unwrap_or_else(|error| panic!("`book/{path}` can be read: {error}"))
    };
    assert_ne!(read("src/SUMMARY.md"), stale, "the summary is replaced");
    assert_eq!(read("notes.txt"), stale, "another file is left alone");
}
