//! Where `frost` writes what a script and `frost` itself produce, and the exit status each outcome ends with.
//! What `fatal` ends with is in `fatal.rs`.

use crate::support::{Ran, Scratch};

#[test]
fn print_writes_to_standard_output_and_stderr_writeln_to_standard_error() {
    let scratch = Scratch::new();
    let source = r"
print('out')
import('std.os').stderr.writeln('err')
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "a script that runs to its end: {ran:?}");
    assert_eq!(ran.stdout, "out\n", "{ran:?}");
    assert_eq!(ran.stderr, "err\n", "{ran:?}");
}

#[test]
fn the_scripts_value_and_exports_are_discarded() {
    let scratch = Scratch::new();
    for source in [
        "42",
        r"
export def x = 1
'value'
",
    ] {
        let ran = scratch.run(&["-e", source]);
        assert_eq!(
            (ran.status, ran.stdout.as_str(), ran.stderr.as_str()),
            (0, "", ""),
            "nothing appears for {source:?}: {ran:?}"
        );
    }
}

#[test]
fn an_uncaught_error_writes_its_message_then_the_calls_innermost_first() {
    let scratch = Scratch::new();
    // No call here is a tail call, so each is still in progress when the error is raised.
    let source = r"
defn inner() -> 1 + error('boom')
defn outer() -> 1 + inner()
print('before')
outer()
print('after')
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 1, "{ran:?}");
    assert_eq!(
        ran.stdout, "before\n",
        "what was printed before the error stays: {ran:?}"
    );
    let (message, trace) = ran
        .stderr
        .split_once('\n')
        .expect("a trace follows the message");
    assert!(
        message.contains("boom"),
        "the message comes first: {}",
        ran.stderr
    );
    let position = |call: &str| {
        trace
            .find(call)
            .unwrap_or_else(|| panic!("the trace shows {call}: {}", ran.stderr))
    };
    assert!(
        position("inner") < position("outer") && position("outer") < position("<main>"),
        "the trace is innermost first: {}",
        ran.stderr
    );
}

#[test]
fn a_fatal_in_a_module_is_an_ordinary_error_at_the_import() {
    let scratch = Scratch::new();
    scratch.write(
        "ender.frst",
        r"
fatal({message: 'from the module', code: 4})
",
    );

    let caught = r"
print(try_call(import, ['ender']).ok)
print('after')
";
    let ran = scratch.run(&["-e", caught]);
    assert_eq!(ran.status, 0, "the run goes on: {ran:?}");
    assert_eq!(ran.printed(), ["false", "after"], "the import is caught");

    let uncaught = r"
import('ender')
print('after')
";
    let ran = scratch.run(&["-e", uncaught]);
    assert_eq!(
        ran.status, 1,
        "the status of an uncaught error, not the module's code: {ran:?}"
    );
    assert_eq!(ran.stdout, "", "{ran:?}");
}

#[test]
fn a_successful_subcommand_exits_0() {
    let scratch = Scratch::new();
    scratch.write("ok.frst", "print('ran')");
    for args in [
        &["check", "ok.frst"][..],
        &["compile", "ok.frst", "-o", "ok.img"],
        &["help", "check"],
        &["--help"],
    ] {
        let ran = scratch.run(args);
        assert_eq!(ran.status, 0, "`frost {args:?}`: {ran:?}");
    }
}

/// Assert that `ran` is a usage error: status 2, with nothing on standard output and the reason on standard error.
#[track_caller]
fn assert_usage_error(ran: &Ran, context: &str) {
    assert_eq!(ran.status, 2, "{context}: {ran:?}");
    assert_eq!(ran.stdout, "", "{context}: nothing ran: {ran:?}");
    assert_ne!(ran.stderr, "", "{context}: the reason is given: {ran:?}");
}

#[test]
fn an_invalid_command_line_exits_2() {
    let scratch = Scratch::new();
    scratch.write("ok.frst", "print('ran')");
    for args in [
        &["--color=no-such-choice", "ok.frst"][..],
        &["compile", "ok.frst"],
        &["check"],
        &["--no-args", "ok.frst", "an argument"],
    ] {
        assert_usage_error(&scratch.run(args), &format!("`frost {args:?}`"));
    }
}

#[test]
fn a_script_that_cannot_be_read_or_is_not_text_exits_2() {
    let scratch = Scratch::new();
    let not_utf8 = [b'1', b'+', 0xff, 0xfe];
    scratch.write("binary.frst", not_utf8);
    assert_usage_error(&scratch.run(&["missing.frst"]), "a missing file");
    assert_usage_error(
        &scratch.run(&["check", "missing.frst"]),
        "checking a missing file",
    );
    assert_usage_error(&scratch.run(&["binary.frst"]), "a file not UTF-8");

    let mut piped = scratch.frost(&["-"]);
    let output = piped
        .stdin(std::fs::File::open(scratch.path().join("binary.frst")).unwrap())
        .output()
        .expect("`frost` should run");
    assert_usage_error(&crate::support::ran(output), "standard input not UTF-8");
}

// Where reading an open directory fails.
#[cfg(target_os = "linux")]
#[test]
fn standard_input_that_cannot_be_read_exits_2() {
    let scratch = Scratch::new();
    let directory = std::fs::File::open(scratch.path()).expect("a directory opens");
    let output = scratch
        .frost(&["-"])
        .stdin(directory)
        .output()
        .expect("`frost` should run");
    assert_usage_error(
        &crate::support::ran(output),
        "a directory on standard input",
    );
}

#[test]
fn an_image_given_to_a_subcommand_that_takes_only_a_script_exits_2() {
    let scratch = Scratch::new();
    scratch.write("ok.frst", "print('ran')");
    assert_eq!(
        scratch.run(&["compile", "ok.frst", "-o", "ok.img"]).status,
        0
    );
    for args in [
        &["check", "ok.img"][..],
        &["compile", "ok.img", "-o", "again.img"],
        &["ast", "ok.img"],
    ] {
        assert_usage_error(&scratch.run(args), &format!("`frost {args:?}`"));
    }
}

#[test]
fn an_image_that_cannot_be_loaded_exits_2() {
    let scratch = Scratch::new();
    scratch.write("long.frst", "print('a fairly long script')");
    assert_eq!(
        scratch
            .run(&["compile", "long.frst", "-o", "long.img"])
            .status,
        0
    );
    let image = std::fs::read(scratch.path().join("long.img")).expect("the image was written");
    scratch.write("damaged.img", &image[..image.len() / 2]);
    assert_usage_error(&scratch.run(&["damaged.img"]), "a damaged image");
    assert_usage_error(
        &scratch.run(&["run", "damaged.img"]),
        "running a damaged image",
    );
}

#[test]
fn a_file_that_cannot_be_written_exits_2() {
    let scratch = Scratch::new();
    scratch.write("ok.frst", "print('ran')");
    scratch.write("a file", "");
    assert_usage_error(
        &scratch.run(&["compile", "ok.frst", "-o", "no-such-directory/ok.img"]),
        "an image into a missing directory",
    );
    assert_usage_error(
        &scratch.run(&["docs", "-o", "a file"]),
        "a book into a path that is a file",
    );
}

#[test]
fn a_script_may_exit_2_through_fatal() {
    let scratch = Scratch::new();
    let source = r"
if len(args) != 3: fatal({message: 'usage: resize WIDTH HEIGHT', code: 2})
print('resized')
";
    let ran = scratch.run(&["-e", source, "640"]);
    assert_eq!(ran.status, 2, "{ran:?}");
    assert_eq!(ran.stdout, "", "{ran:?}");
    assert_eq!(ran.stderr, "usage: resize WIDTH HEIGHT\n", "{ran:?}");
    let ran = scratch.run(&["-e", source, "640", "480"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.stdout, "resized\n", "{ran:?}");
}
