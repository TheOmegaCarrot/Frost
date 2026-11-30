//! How `frost` takes the script it runs, and what that script's `args` holds.

use crate::support::{PRINT_ARGS, Scratch};

#[test]
fn a_script_file_gets_its_path_as_written_then_its_arguments() {
    let scratch = Scratch::new();
    scratch.write("greet.frst", PRINT_ARGS);
    scratch.write("tools/greet.frst", PRINT_ARGS);
    for (command_line, args) in [
        (&["greet.frst"][..], &["greet.frst"][..]),
        (&["greet.frst", "Ada"], &["greet.frst", "Ada"]),
        (
            &["./tools/greet.frst", "Ada", "Lin"],
            &["./tools/greet.frst", "Ada", "Lin"],
        ),
    ] {
        let ran = scratch.run(command_line);
        assert_eq!(ran.status, 0, "`frost {command_line:?}` succeeds: {ran:?}");
        assert_eq!(ran.printed(), args, "`args` under `frost {command_line:?}`");
    }
}

#[test]
fn code_given_with_e_gets_dash_e_then_its_arguments() {
    let scratch = Scratch::new();
    let ran = scratch.run(&["-e", PRINT_ARGS, "Ada", "Lin"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), ["-e", "Ada", "Lin"], "`args` under `-e`");
}

#[test]
fn a_script_of_dash_is_read_from_standard_input_and_gets_dash() {
    let scratch = Scratch::new();
    let ran = scratch.run_fed(PRINT_ARGS, &["-", "Ada"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), ["-", "Ada"], "`args` under `-`");
}

#[test]
fn no_arguments_away_from_a_terminal_read_the_script_from_standard_input() {
    // A pipe for standard input is not a terminal.
    let scratch = Scratch::new();
    let ran = scratch.run_fed(PRINT_ARGS, &[]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["-"],
        "`args` with no arguments: as if by `-`"
    );
}

#[test]
fn every_word_after_the_script_is_its_argument_even_one_like_an_option() {
    let scratch = Scratch::new();
    scratch.write("args.frst", PRINT_ARGS);
    let options = ["--no-args", "-e", "x", "--help", "-"];

    let command_line: Vec<&str> = ["args.frst"].into_iter().chain(options).collect();
    let ran = scratch.run(&command_line);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), command_line, "after a script file");

    let command_line: Vec<&str> = ["-"].into_iter().chain(options).collect();
    let ran = scratch.run_fed(PRINT_ARGS, &command_line);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), command_line, "after `-`");
}

#[test]
fn a_missing_argument_is_null_so_or_supplies_a_default() {
    let scratch = Scratch::new();
    let code = r"
def name = args[1] or 'world'
print($'hello, ${name}')
";
    let ran = scratch.run(&["-e", code]);
    assert_eq!(
        (ran.status, ran.stdout.as_str()),
        (0, "hello, world\n"),
        "no argument: {ran:?}"
    );
    let ran = scratch.run(&["-e", code, "Ada"]);
    assert_eq!(
        (ran.status, ran.stdout.as_str()),
        (0, "hello, Ada\n"),
        "one argument: {ran:?}"
    );
}

#[test]
fn a_script_named_like_a_subcommand_is_taken_as_the_subcommand() {
    let scratch = Scratch::new();
    scratch.write("check", "print('the script ran')");

    // `check` with no script to check.
    let ran = scratch.run(&["check"]);
    assert_eq!(ran.status, 2, "a usage error: {ran:?}");
    assert_eq!(ran.stdout, "", "the file did not run: {ran:?}");

    // `check` checking the file `check`: it compiles, and does not run.
    let ran = scratch.run(&["check", "check"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "", "the file did not run: {ran:?}");

    let ran = scratch.run(&["run", "check"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["the script ran"],
        "`frost run` runs the file"
    );
}

#[test]
fn run_runs_a_script_as_frost_alone_does() {
    let scratch = Scratch::new();
    scratch.write("greet.frst", PRINT_ARGS);
    let ran = scratch.run(&["run", "greet.frst", "Ada", "-e"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), ["greet.frst", "Ada", "-e"]);
    let ran = scratch.run_fed(PRINT_ARGS, &["run", "-", "Ada"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), ["-", "Ada"], "`-` names standard input");
}

#[test]
fn a_script_with_a_compile_error_does_not_run_at_all() {
    let scratch = Scratch::new();
    // The `print` comes first, so it would have run if anything had.
    let source = r"
print('ran')
def x = 1 +
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 1, "{ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");
    assert_ne!(ran.stderr, "", "the error is on standard error: {ran:?}");
}

#[test]
fn a_script_with_only_warnings_runs_with_the_warnings_on_standard_error() {
    let scratch = Scratch::new();
    let source = r"
def unused = 1
print('ran')
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "ran\n", "{ran:?}");
    assert_ne!(ran.stderr, "", "the warning is on standard error: {ran:?}");
}

#[test]
fn warnings_show_for_the_script_run_but_not_for_its_modules() {
    let scratch = Scratch::new();
    scratch.write(
        "noisy.frst",
        r"
def unused = 1
export def v = 2
",
    );
    scratch.write(
        "main.frst",
        r"
print(import('noisy').v)
",
    );

    let ran = scratch.run(&["noisy.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_ne!(ran.stderr, "", "run itself, the module warns: {ran:?}");

    let ran = scratch.run(&["main.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "2\n", "{ran:?}");
    assert_eq!(
        ran.stderr, "",
        "imported, the module does not warn: {ran:?}"
    );
}

/// The page's script that greets its first argument, behind a `#!` line.
const HELLO: &str = r"#!/usr/bin/env frost
print($'hello, ${args[1]}')
";

#[test]
fn a_hash_bang_line_is_a_comment() {
    let scratch = Scratch::new();
    scratch.write("hello.frst", HELLO);
    let ran = scratch.run(&["hello.frst", "Ada"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "hello, Ada\n", "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");
}

// Where `/usr/bin/env` is sure to be.
#[cfg(target_os = "linux")]
#[test]
fn an_executable_script_with_a_hash_bang_line_runs_as_a_command() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::process::Command;
    use std::{env, fs, io, thread, time::Duration};

    let scratch = Scratch::new();
    let script = scratch.write("hello.frst", HELLO);
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
        .expect("the script can be made executable");
    // `frost` comes first on the search path the `#!` line's `env` uses.
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_frost"))
        .parent()
        .expect("the binary is in a directory");
    let search_path = env::join_paths(
        [bin_dir.to_path_buf()]
            .into_iter()
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .expect("the search path joins");

    // Another test's process, started while the script was open for writing, may briefly hold it open:
    // until it lets go, running the script fails as busy.
    let mut attempts = 0;
    let output = loop {
        attempts += 1;
        match Command::new("./hello.frst")
            .arg("Ada")
            .current_dir(scratch.path())
            .env("PATH", &search_path)
            .env_remove("FROST_MODULE_PATH")
            .output()
        {
            Err(error) if error.kind() == io::ErrorKind::ExecutableFileBusy && attempts < 100 => {
                thread::sleep(Duration::from_millis(20));
            }
            result => break result.expect("the script runs as a command"),
        }
    };
    let ran = crate::support::ran(output);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "hello, Ada\n", "{ran:?}");
}

#[test]
fn args_is_bound_for_the_script_run_but_not_for_its_modules() {
    let scratch = Scratch::new();
    scratch.write(
        "peek.frst",
        r"
export def v = args
",
    );
    scratch.write(
        "plain.frst",
        r"
export def v = 1
",
    );
    let source = r"
print(len(args))
print(try_call(import, ['plain']).ok)
print(try_call(import, ['peek']).ok)
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["1", "true", "false"],
        "the script has `args`; a module using it does not compile"
    );
}

#[test]
fn an_interactive_session_has_no_args() {
    let scratch = Scratch::new();
    let input = r"
args
print('carried on')
";
    let ran = scratch.run_fed(input, &["repl", "--no-config"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "carried on\n", "{ran:?}");
    assert_ne!(ran.stderr, "", "`args` is not defined: {ran:?}");
}

#[test]
fn no_args_compiles_the_script_with_args_unbound() {
    let scratch = Scratch::new();
    scratch.write(
        "uses.frst",
        r"
print('ran')
print(args)
",
    );
    scratch.write(
        "plain.frst",
        r"
print('ran')
",
    );

    let ran = scratch.run(&["--no-args", "uses.frst"]);
    assert_eq!(ran.status, 1, "using `args` is a compile error: {ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");

    let ran = scratch.run(&["--no-args", "plain.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "ran\n", "{ran:?}");

    let ran = scratch.run(&["--no-args", "plain.frst", "Ada"]);
    assert_eq!(ran.status, 2, "no arguments may follow the script: {ran:?}");
    assert_eq!(ran.stdout, "", "nothing ran: {ran:?}");

    let ran = scratch.run(&["check", "uses.frst"]);
    assert_eq!(ran.status, 0, "checked as for a run, with `args`: {ran:?}");
    let ran = scratch.run(&["check", "--no-args", "uses.frst"]);
    assert_eq!(ran.status, 1, "checked without `args`: {ran:?}");
    let ran = scratch.run(&["check", "--no-args", "plain.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
}
