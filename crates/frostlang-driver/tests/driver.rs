//! The driver end to end: command lines in; exit statuses, a script's printed
//! output, and the driver's own output out.

#[cfg(feature = "docs")]
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use frostlang::compile::{
    CompilerOptions, Optimization, OptimizationOptions, ParseLimits, compile_in_scope,
};
#[cfg(feature = "docs")]
use frostlang::stdlib::StdlibConfig;
use frostlang::{DocSetInput, Extension, ImporterBuilder, Value, VmRuntimeConfiguration, image};
#[cfg(feature = "docs")]
use frostlang::{MarkdownSource, ModuleMarkdown, Stdlib};
use frostlang_driver::{Driver, Exit, ReplSettings};
use frostlang_repl::{
    Frontend, InvalidName, MetacommandSpec, ReplError, ScriptedFrontend, Transcript,
};

/// What one run produced.
#[derive(Debug)]
struct Ran {
    exit: Exit,
    stdout: String,
    stderr: String,
}

impl Ran {
    /// Each line written to stdout: for a script, the text of each `print`.
    fn printed(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }
}

/// An in-memory output the test reads back once the driver is done with it.
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Buffer {
    fn contents(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Run `driver` on `args` (after the program name), with `stdin` as its
/// standard input, capturing its output. `configure` adjusts the
/// configuration it runs scripts under.
fn run_fed(
    driver: Driver,
    configure: impl FnOnce(&mut VmRuntimeConfiguration),
    stdin: &str,
    args: &[&str],
) -> Ran {
    let mut configuration = VmRuntimeConfiguration::default();
    configure(&mut configuration);
    let (stdout, stderr) = (Buffer::default(), Buffer::default());
    let exit = driver.with_configuration(configuration).run(
        ["frost"].iter().chain(args),
        stdin.as_bytes(),
        stdout.clone(),
        stderr.clone(),
    );
    Ran {
        exit,
        stdout: stdout.contents(),
        stderr: stderr.contents(),
    }
}

/// [`run_fed`] with nothing on standard input.
fn run_configured(
    driver: Driver,
    configure: impl FnOnce(&mut VmRuntimeConfiguration),
    args: &[&str],
) -> Ran {
    run_fed(driver, configure, "", args)
}

fn run(args: &[&str]) -> Ran {
    run_configured(Driver::new(), |_| {}, args)
}

/// [`run`] with `stdin` as standard input.
fn run_with_stdin(stdin: &str, args: &[&str]) -> Ran {
    run_fed(Driver::new(), |_| {}, stdin, args)
}

/// Write `source` to a script file named `name`, returning its path.
fn script(name: &str, source: &str) -> String {
    let path = scratch_path(name);
    fs::write(&path, source).unwrap();
    path
}

/// A path named `name` in the tests' scratch directory, with nothing written
/// there yet.
fn scratch_path(name: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("frostlang-driver-tests");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let _ = fs::remove_file(&path);
    path.to_string_lossy().into_owned()
}

/// Compile `source` to an image named `name`, returning the image's path.
fn image(name: &str, source: &str, options: &[&str]) -> String {
    let script = script(&format!("{name}.frst"), source);
    let image = scratch_path(name);
    let args: Vec<&str> = ["compile", script.as_str(), "-o", image.as_str()]
        .into_iter()
        .chain(options.iter().copied())
        .collect();
    let ran = run(&args);
    assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
    image
}

// --- Running scripts ---

#[test]
fn run_runs_a_script_file() {
    let source = r#"
        print("hello")
        print(1 + 2)
    "#;
    let path = script("run.frst", source);
    for args in [vec!["run", path.as_str()], vec![path.as_str()]] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.printed(), ["hello", "3"], "{args:?}");
        assert_eq!(ran.stderr, "", "{args:?}");
    }
}

#[test]
fn eval_runs_code_from_the_command_line() {
    for flag in ["-e", "--eval"] {
        let ran = run(&[flag, "print([1, 2] + [3])"]);
        assert_eq!(ran.exit, Exit::Success, "{flag}: {ran:?}");
        assert_eq!(ran.printed(), ["[ 1, 2, 3 ]"], "{flag}");
    }
}

#[test]
fn a_scripts_value_is_not_printed() {
    let ran = run(&["-e", "42"]);
    assert_eq!(ran.exit, Exit::Success);
    assert_eq!(ran.stdout, "");
}

#[test]
fn a_runtime_error_fails_the_script_with_its_message_and_backtrace() {
    let source = r#"
        print("before")
        defn f() -> 1 / 0
        f()
        print("after")
    "#;
    let ran = run(&["-e", source]);
    assert_eq!(ran.exit, Exit::Failed);
    assert_eq!(ran.printed(), ["before"], "output before the error stands");
    assert!(
        ran.stderr.starts_with("Error: Division by zero"),
        "{}",
        ran.stderr
    );
    assert!(ran.stderr.contains("  in f\n"), "{}", ran.stderr);
    assert!(ran.stderr.contains("  in <main>\n"), "{}", ran.stderr);
}

#[test]
fn a_compile_error_fails_the_script_with_its_diagnostics() {
    let path = script("broken.frst", "def x = ; 1");
    let unbound = r"
        print(1)
        nope
    ";
    for args in [
        vec!["--color", "never", path.as_str()],
        vec!["--color", "never", "-e", unbound],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Failed, "{args:?}");
        assert!(ran.printed().is_empty(), "nothing runs: {ran:?}");
        assert!(!ran.stderr.is_empty(), "{args:?}");
    }
    let ran = run(&["--color", "never", "-e", unbound]);
    assert!(
        ran.stderr.contains("`nope` is not defined"),
        "{}",
        ran.stderr
    );
    assert!(
        ran.stderr.contains("<eval>"),
        "named for -e: {}",
        ran.stderr
    );
}

#[test]
fn a_diagnostic_names_its_file() {
    let path = script("named.frst", "nope");
    let ran = run(&["--color", "never", &path]);
    assert!(ran.stderr.contains("named.frst"), "{}", ran.stderr);
}

#[test]
fn diagnostics_color_on_request_only() {
    let escape = '\u{1b}';
    let ran = run(&["--color", "always", "-e", "nope"]);
    assert!(ran.stderr.contains(escape), "colored: {:?}", ran.stderr);
    let ran = run(&["--color", "never", "-e", "nope"]);
    assert!(!ran.stderr.contains(escape), "plain: {:?}", ran.stderr);
}

#[test]
fn diagnostics_draw_in_unicode_unless_ascii_is_asked_colored_or_not() {
    let escape = '\u{1b}';
    for ascii in [false, true] {
        for color in ["always", "never"] {
            let mut args = vec!["--color", color, "-e", "nope"];
            if ascii {
                args.insert(0, "--ascii");
            }
            let ran = run(&args);
            assert_eq!(ran.exit, Exit::Failed, "{args:?}: {ran:?}");
            assert!(ran.stderr.contains("nope"), "{args:?}: {}", ran.stderr);
            assert_eq!(
                ran.stderr.contains(escape),
                color == "always",
                "{args:?}: colored exactly when asked, but gave {:?}",
                ran.stderr
            );
            assert_eq!(
                ran.stderr.is_ascii(),
                ascii,
                "{args:?}: ASCII exactly when asked, but gave {:?}",
                ran.stderr
            );
        }
    }
}

#[test]
fn ascii_draws_a_parse_error_from_ast_in_ascii() {
    let path = script("ast-ascii-broken.frst", "def");
    for color in ["always", "never"] {
        let ran = run(&["--ascii", "--color", color, "ast", &path]);
        assert_eq!(ran.exit, Exit::Failed, "{color}: {ran:?}");
        assert!(!ran.stderr.is_empty(), "{color}: {ran:?}");
        assert!(
            ran.stderr.is_ascii(),
            "--color {color}: the diagnostic is ASCII, but gave {:?}",
            ran.stderr
        );
    }
}

/// `--color auto` goes by the streams the driver writes to, which here are
/// buffers, not by whether the test process itself is attached to a terminal.
#[test]
fn auto_color_writes_no_color_to_a_non_terminal() {
    let escape = '\u{1b}';
    let broken = script("auto-color.frst", "nope");
    for args in [vec!["-e", "nope"], vec!["--color", "auto", "-e", "nope"]] {
        let ran = run(&args);
        assert!(!ran.stderr.is_empty(), "{args:?}: {ran:?}");
        assert!(!ran.stderr.contains(escape), "{args:?}: {:?}", ran.stderr);
    }
    let ran = run(&["list", "--color", "auto", &broken]);
    assert!(!ran.stderr.contains(escape), "list: {:?}", ran.stderr);
    let listed = script("auto-color-list.frst", "1");
    let ran = run(&["list", "--color", "auto", &listed]);
    assert!(!ran.stdout.is_empty(), "{ran:?}");
    assert!(!ran.stdout.contains(escape), "list: {:?}", ran.stdout);
}

#[test]
fn an_unreadable_file_is_a_usage_error() {
    let ran = run(&["no-such-script.frst"]);
    assert_eq!(ran.exit, Exit::UsageError);
    assert!(
        ran.stderr.contains("cannot read no-such-script.frst"),
        "{}",
        ran.stderr
    );
}

// --- Checking scripts ---

#[test]
fn check_compiles_without_running() {
    let path = script("check.frst", r#"print("should not print")"#);
    let ran = run(&["check", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert!(ran.printed().is_empty(), "{ran:?}");
    assert_eq!(ran.stderr, "");
}

#[test]
fn check_reports_diagnostics() {
    let path = script("check-broken.frst", "nope");
    let ran = run(&["check", "--color", "never", &path]);
    assert_eq!(ran.exit, Exit::Failed);
    assert!(
        ran.stderr.contains("`nope` is not defined"),
        "{}",
        ran.stderr
    );
    // A runtime error is not a diagnostic: check passes it.
    let path = script("check-raises.frst", "1 / 0");
    assert_eq!(run(&["check", &path]).exit, Exit::Success);
}

// --- Compiled images ---

#[test]
fn an_image_runs_as_its_script_does() {
    let source = r#"
        defn fib(n) -> if n < 2: n else: fib(n - 1) + fib(n - 2)
        print(fib(15))
        print([0.0, -0.0, {a: [1, "two"]}, x'00ff'])
    "#;
    let script = script("image-source.frst", source);
    let image = image("image-runs", source, &[]);
    let from_script = run(&[&script]);
    assert_eq!(from_script.exit, Exit::Success, "{from_script:?}");
    for args in [vec!["run", image.as_str()], vec![image.as_str()]] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.stdout, from_script.stdout, "{args:?}");
        assert_eq!(ran.stderr, "", "{args:?}");
    }
}

#[test]
fn compile_writes_an_image_without_running_the_script() {
    let image = image("image-quiet", r#"print("should not print")"#, &[]);
    assert!(fs::metadata(&image).is_ok_and(|file| file.len() > 0));
    // Only running the image prints.
    assert_eq!(run(&[&image]).printed(), ["should not print"]);
}

#[test]
fn an_image_runs_as_compiled_whatever_the_optimizations_asked_for() {
    let run_under_small_budget = |args: &[&str]| {
        run_configured(
            Driver::new(),
            |configuration| configuration.fuel = NonZeroU64::new(5),
            args,
        )
        .exit
    };
    // Unfolded, FOLDABLE exceeds the budget; folded, it fits.
    let unfolded = image("image-unfolded", FOLDABLE, &["-O", "none"]);
    let folded = image("image-folded", FOLDABLE, &["-O", "all"]);
    assert_eq!(
        run_under_small_budget(&["run", "-O", "all", &unfolded]),
        Exit::Failed
    );
    assert_eq!(
        run_under_small_budget(&["run", "-O", "none", &folded]),
        Exit::Success
    );
}

#[test]
fn a_runtime_error_in_an_image_fails_it() {
    let image = image("image-raises", "1 / 0", &[]);
    let ran = run(&[&image]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(ran.stderr.contains("Division by zero"), "{}", ran.stderr);
}

#[test]
fn compile_reports_diagnostics_and_writes_nothing() {
    let script = script("image-broken.frst", "nope");
    let output = scratch_path("image-broken");
    let ran = run(&["compile", "--color", "never", &script, "-o", &output]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("`nope` is not defined"),
        "{}",
        ran.stderr
    );
    assert!(fs::metadata(&output).is_err(), "no image is written");
}

#[test]
fn compile_needs_an_output() {
    let script = script("image-no-output.frst", "1");
    let ran = run(&["compile", &script]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
}

#[test]
fn an_unwritable_output_is_a_usage_error() {
    let script = script("image-unwritable.frst", "1");
    let output = scratch_path("no-such-dir/image");
    let ran = run(&["compile", &script, "-o", &output]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("cannot write"), "{}", ran.stderr);
}

#[test]
fn check_and_compile_take_scripts_not_images() {
    let image = image("image-not-a-script", "1", &[]);
    let output = scratch_path("image-recompiled");
    for args in [
        vec!["check", image.as_str()],
        vec!["compile", image.as_str(), "-o", output.as_str()],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::UsageError, "{args:?}: {ran:?}");
        assert!(
            ran.stderr.contains("is a compiled image, not a script"),
            "{args:?}: {}",
            ran.stderr
        );
    }
}

#[test]
fn an_image_from_another_version_is_a_usage_error() {
    let path = image("image-other-version", "1", &[]);
    // Swap the version the image records for another of the same length.
    let version = env!("CARGO_PKG_VERSION").as_bytes();
    let other: Vec<u8> = version
        .iter()
        .map(|&byte| if byte.is_ascii_digit() { b'9' } else { byte })
        .collect();
    assert_ne!(
        version,
        other.as_slice(),
        "the test needs a different version"
    );
    let mut bytes = fs::read(&path).unwrap();
    let at = bytes
        .windows(version.len())
        .position(|window| window == version)
        .expect("an image records its version");
    bytes[at..at + version.len()].copy_from_slice(&other);
    fs::write(&path, bytes).unwrap();

    let ran = run(&[&path]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    let other = String::from_utf8(other).unwrap();
    assert!(
        ran.stderr.contains(&format!("compiled by Frost {other}")),
        "{}",
        ran.stderr
    );
}

#[test]
fn a_damaged_image_is_a_usage_error() {
    let path = image("image-damaged", r#"print("a fairly long script")"#, &[]);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    let ran = run(&[&path]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("it is damaged"), "{}", ran.stderr);
}

/// Compile `source` to an image named `name` as a host can and the driver
/// cannot, with `outer_scope` in its enclosing scope, returning the image's
/// path.
fn host_image(name: &str, source: &str, outer_scope: &[&str]) -> String {
    let program = compile_in_scope(name, source, CompilerOptions::new(), outer_scope)
        .expect("the script compiles in that scope")
        .code;
    let path = scratch_path(name);
    fs::write(&path, image::encode(&program)).unwrap();
    path
}

#[test]
fn an_image_capturing_what_a_run_cannot_supply_is_a_usage_error() {
    // Each prints first, so a run that started would show.
    for (name, source, outer_scope, missing) in [
        (
            "image-host-one",
            r"
            print('ran')
            outer + 1
            ",
            ["outer"].as_slice(),
            "`outer`",
        ),
        // Missing names in name order; `args` is captured too but goes
        // unnamed, since a run supplies it.
        (
            "image-host-two",
            r"
            print('ran')
            [outer, inner, args]
            ",
            ["args", "outer", "inner"].as_slice(),
            "`inner`, `outer`",
        ),
    ] {
        let path = host_image(name, source, outer_scope);
        for args in [
            ["run", path.as_str(), "an-arg"].as_slice(),
            &[path.as_str()],
        ] {
            let ran = run(args);
            assert_eq!(ran.exit, Exit::UsageError, "{args:?}: {ran:?}");
            assert!(
                ran.stderr.contains(&format!(
                    "cannot run {path}: it captures {missing}, but a run supplies only `args`"
                )),
                "{args:?}: {ran:?}"
            );
            assert_eq!(ran.stdout, "", "{args:?}: nothing runs");
        }
    }
}

#[test]
fn an_image_capturing_only_args_or_nothing_runs() {
    let path = host_image("image-host-args", "print(args[1])", &["args"]);
    let ran = run(&["run", &path, "an-arg"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, "an-arg\n", "the image runs with its arguments");
    let path = host_image("image-host-none", "print('alone')", &[]);
    let ran = run(&["run", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, "alone\n", "an image capturing nothing runs");
}

#[test]
fn a_script_that_is_not_text_is_a_usage_error() {
    let path = scratch_path("not-text.frst");
    fs::write(&path, [0x66, 0xff, 0xfe]).unwrap();
    let ran = run(&[&path]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("not UTF-8 text"), "{}", ran.stderr);
}

// --- Interactive sessions ---

/// What one interactive session produced: the run, and each outcome its
/// frontend was shown.
#[derive(Debug)]
struct Session {
    ran: Ran,
    outcomes: Vec<Result<Value, ReplError>>,
}

impl Session {
    /// Each outcome's value. Every input must have succeeded.
    fn values(&self) -> Vec<Value> {
        self.outcomes
            .iter()
            .map(|outcome| {
                outcome
                    .clone()
                    .unwrap_or_else(|error| panic!("an input failed: {error}\n{self:?}"))
            })
            .collect()
    }
}

/// Run the command line `args` on `driver`, its configuration adjusted by
/// `configure`, with sessions starting from `settings` on a scripted frontend
/// reading `segments`.
fn run_session_configured(
    driver: Driver,
    settings: ReplSettings,
    segments: &[&str],
    configure: impl FnOnce(&mut VmRuntimeConfiguration),
    args: &[&str],
) -> Session {
    let transcript = Transcript::default();
    let settings = {
        let segments: Vec<String> = segments.iter().map(ToString::to_string).collect();
        let transcript = transcript.clone();
        settings.with_frontend(move || {
            Box::new(ScriptedFrontend::new(segments.clone()).with_transcript(transcript.clone()))
        })
    };
    let ran = run_configured(driver.with_repl(settings), configure, args);
    Session {
        ran,
        outcomes: transcript.outcomes(),
    }
}

/// [`ReplSettings`] that read no config file, so a developer's own does not
/// reach the tests.
fn settings() -> ReplSettings {
    ReplSettings::new().without_config()
}

/// [`run_session_configured`] on the default driver and settings.
fn run_session(segments: &[&str], args: &[&str]) -> Session {
    run_session_configured(Driver::new(), settings(), segments, |_| {}, args)
}

#[test]
fn repl_starts_an_interactive_session() {
    let session = run_session(&["def x = 20", "x + 1"], &["repl"]);
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(session.values(), [Value::Null, Value::Int(21)]);
    assert_eq!(
        (session.ran.stdout.as_str(), session.ran.stderr.as_str()),
        ("", ""),
        "the session's outcomes go to its frontend"
    );
}

#[test]
fn repl_basic_leaves_a_host_frontend_in_place() {
    let session = run_session(&["def x = 20", "x + 1"], &["repl", "--basic"]);
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(
        session.values(),
        [Value::Null, Value::Int(21)],
        "the host's frontend should run the session"
    );
}

#[test]
fn repl_help_lists_basic() {
    let help = run(&["repl", "--help"]).stdout;
    assert!(help.contains("--basic"), "{help}");
}

#[test]
fn no_arguments_away_from_a_terminal_run_the_script_on_standard_input() {
    // `Driver::run` takes standard input not to be a terminal.
    let session = run_session_configured(Driver::new(), settings(), &["1"], |_| {}, &[]);
    assert!(session.outcomes.is_empty(), "no session: {session:?}");
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    let ran = run_with_stdin("print(1 + 2)\nprint(args)", &[]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["3", r#"[ "-" ]"#],
        "named `-`, as if by `-`"
    );
}

#[test]
fn a_sessions_prints_go_to_stdout_and_its_results_to_the_frontend() {
    let session = run_session(&["print('a')", "1", "print('b'); 2"], &["repl"]);
    assert_eq!(session.ran.printed(), ["a", "b"], "{session:?}");
    assert_eq!(
        session.values(),
        [Value::Null, Value::Int(1), Value::Int(2)]
    );
}

#[test]
fn a_failed_input_is_shown_on_the_frontend_and_the_session_carries_on() {
    let session = run_session(&["nope", "1 / 0", "3"], &["repl"]);
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(session.ran.stderr, "", "{session:?}");
    assert!(
        matches!(
            session.outcomes.as_slice(),
            [
                Err(ReplError::Compile(_)),
                Err(ReplError::Run(_)),
                Ok(Value::Int(3)),
            ]
        ),
        "{session:?}"
    );
}

#[test]
fn each_session_starts_afresh() {
    // The frontend is made anew for each session, or the second would read
    // nothing; and bindings do not carry over, or its `x` would be bound.
    let transcript = Transcript::default();
    let settings = {
        let transcript = transcript.clone();
        settings().with_frontend(move || {
            Box::new(ScriptedFrontend::new(["x", "def x = 1"]).with_transcript(transcript.clone()))
        })
    };
    let driver = Driver::new().with_repl(settings);
    for _ in 0..2 {
        run_configured(driver.clone(), |_| {}, &["repl"]);
    }
    let outcomes = transcript.outcomes();
    assert!(
        matches!(
            outcomes.as_slice(),
            [
                Err(ReplError::Compile(_)),
                Ok(Value::Null),
                Err(ReplError::Compile(_)),
                Ok(Value::Null),
            ]
        ),
        "{outcomes:?}"
    );
}

#[test]
fn a_session_uses_the_drivers_configuration_and_the_chosen_optimizations() {
    let importer = ImporterBuilder::new()
        .with_extension(Extension::new("answer", Value::Int(42)).unwrap())
        .unwrap()
        .build();
    let driver = Driver::new().with_importer(importer);
    let segments = ["import('ext.answer')", FOLDABLE];
    let small_budget = |configuration: &mut VmRuntimeConfiguration| {
        configuration.fuel = NonZeroU64::new(5);
    };
    // Folded, FOLDABLE fits the budget; unfolded, it runs out.
    let folded = run_session_configured(
        driver.clone(),
        settings(),
        &segments,
        small_budget,
        &["repl"],
    );
    assert_eq!(folded.values(), [Value::Int(42), Value::Int(0)]);
    let unfolded = run_session_configured(
        driver,
        settings(),
        &segments,
        small_budget,
        &["repl", "-O", "none"],
    );
    match unfolded.outcomes.as_slice() {
        [Ok(Value::Int(42)), Err(ReplError::Run(error))] => {
            assert!(error.message().contains("fuel"), "{}", error.message());
        }
        other => panic!("the budget should run out, but gave {other:?}"),
    }
}

#[test]
fn a_session_whose_frontend_fails_is_a_usage_error() {
    struct Broken;
    impl Frontend for Broken {
        fn read_segment(&mut self) -> io::Result<Option<String>> {
            Err(io::Error::other("input is gone"))
        }
        fn render(&mut self, _: Result<&Value, &ReplError>) -> io::Result<()> {
            panic!("nothing was read, so nothing should be rendered");
        }
        fn render_text(&mut self, _: &str) -> io::Result<()> {
            panic!("nothing was read, so nothing should be rendered");
        }
    }
    let driver = Driver::new().with_repl(settings().with_frontend(|| Box::new(Broken)));
    let ran = run_configured(driver, |_| {}, &["repl"]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("input is gone"), "{}", ran.stderr);
}

#[test]
fn a_session_whose_frontend_brings_a_refused_metacommand_is_a_usage_error() {
    /// Claims `:help`, which is the REPL's own.
    struct Usurper;
    impl Frontend for Usurper {
        fn read_segment(&mut self) -> io::Result<Option<String>> {
            panic!("a refused frontend should read nothing");
        }
        fn render(&mut self, _: Result<&Value, &ReplError>) -> io::Result<()> {
            panic!("a refused frontend should be shown nothing");
        }
        fn render_text(&mut self, _: &str) -> io::Result<()> {
            panic!("a refused frontend should be shown nothing");
        }
        fn metacommands(&self) -> Vec<MetacommandSpec> {
            vec![MetacommandSpec::new("help", "Help, but mine")]
        }
    }
    let driver = Driver::new().with_repl(settings().with_frontend(|| Box::new(Usurper)));
    let ran = run_configured(driver, |_| {}, &["repl"]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(
        ran.stderr
            .contains("`:help` would replace a built-in metacommand"),
        "{}",
        ran.stderr
    );
}

#[test]
fn a_session_ends_at_quit() {
    let session = run_session(&["1", ":quit", "2"], &["repl"]);
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(session.values(), [Value::Int(1)]);
}

#[test]
fn every_session_starts_with_the_seeded_bindings() -> Result<(), InvalidName> {
    // A seed shadows a global, and a session may rebind it; the next session
    // starts from the seed again.
    let seeded = settings()
        .with_binding("answer", Value::Int(41))?
        .with_bindings([("id", Value::from("seeded"))])?;
    for _ in 0..2 {
        let session = run_session_configured(
            Driver::new(),
            seeded.clone(),
            &["[answer, id]", "def answer = answer + 1", "answer"],
            |_| {},
            &["repl"],
        );
        assert_eq!(
            session.values(),
            [
                Value::array([Value::Int(41), Value::from("seeded")]),
                Value::Null,
                Value::Int(42),
            ]
        );
    }
    Ok(())
}

#[test]
fn every_session_keeps_the_chosen_number_of_recent_results() {
    let segments = ["1", "2", "results"];
    let chosen = run_session_configured(
        Driver::new(),
        settings().with_results_kept(1),
        &segments,
        |_| {},
        &["repl"],
    );
    assert_eq!(
        chosen.values(),
        [Value::Int(1), Value::Int(2), Value::array([2])]
    );
    // Unchosen, sessions keep the REPL's default.
    let default = run_session(&segments, &["repl"]);
    assert_eq!(
        default.values(),
        [Value::Int(1), Value::Int(2), Value::array([1, 2])]
    );
}

#[test]
fn a_seed_name_frost_cannot_refer_to_is_refused() {
    for name in ["if", "and", "$1", "two words", "my-name", "1x", ""] {
        let refused = ReplSettings::new()
            .with_binding(name, Value::Null)
            .expect_err(name);
        assert_eq!(refused.name(), name);
    }
}

// --- Interactive sessions: the config file ---

/// A config file named `name` holding `source`, returning its path.
fn config_file(name: &str, source: &str) -> String {
    script(name, source)
}

/// A driver that can import `ext.answer`, which is 42.
fn answering_driver() -> Driver {
    let importer = ImporterBuilder::new()
        .with_extension(Extension::new("answer", Value::Int(42)).unwrap())
        .unwrap()
        .build();
    Driver::new().with_importer(importer)
}

/// Config source that keeps one recent result.
const KEEP_ONE: &str = r"
export def session = {results_kept: 1}
";

/// Config source that preloads `ext.answer` as `answer`.
const PRELOAD_ANSWER: &str = r"
export def session = {preload: {answer: 'ext.answer'}}
";

/// The values of a session of `1`, `2`, then `results`, as `args` and
/// `settings` run it.
fn results_after_two(settings: ReplSettings, args: &[&str]) -> Session {
    run_session_configured(
        Driver::new(),
        settings,
        &["1", "2", "results"],
        |_| {},
        args,
    )
}

#[test]
fn a_config_file_is_applied_to_repl_sessions() {
    let path = config_file("keep_one.frst", KEEP_ONE);
    let session = results_after_two(settings().with_config_file(&path), &["repl"]);
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([2])],
        "the config's results_kept should apply"
    );
}

#[test]
fn a_config_file_overrides_the_settings_results_kept() {
    let path = config_file("keep_one_over_three.frst", KEEP_ONE);
    let session = results_after_two(
        settings().with_results_kept(3).with_config_file(&path),
        &["repl"],
    );
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([2])],
        "{session:?}"
    );
}

#[test]
fn a_config_file_applies_with_repl_basic_too() {
    let path = config_file("keep_one_basic.frst", KEEP_ONE);
    let session = results_after_two(settings().with_config_file(&path), &["repl", "--basic"]);
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([2])],
        "{session:?}"
    );
}

#[test]
fn a_configs_preload_binds_a_module_the_drivers_importer_serves() {
    let path = config_file("preload.frst", PRELOAD_ANSWER);
    let with_config = run_session_configured(
        answering_driver(),
        settings().with_config_file(&path),
        &["answer"],
        |_| {},
        &["repl"],
    );
    assert_eq!(with_config.ran.exit, Exit::Success, "{with_config:?}");
    assert_eq!(with_config.values(), [Value::Int(42)]);
    let without = run_session_configured(
        answering_driver(),
        settings(),
        &["answer"],
        |_| {},
        &["repl"],
    );
    assert!(
        matches!(without.outcomes.as_slice(), [Err(ReplError::Compile(_))]),
        "nothing binds `answer` without the config: {without:?}"
    );
}

#[test]
fn repl_no_config_reads_no_config_file_even_when_one_is_named() {
    let path = config_file("keep_one_unread.frst", KEEP_ONE);
    let session = results_after_two(
        ReplSettings::new().with_config_file(&path),
        &["repl", "--no-config"],
    );
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([1, 2])],
        "the REPL's default of recent results should hold"
    );
}

#[test]
fn repl_no_config_works_with_basic() {
    let path = config_file("keep_one_basic_unread.frst", KEEP_ONE);
    let session = results_after_two(
        ReplSettings::new().with_config_file(&path),
        &["repl", "--basic", "--no-config"],
    );
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([1, 2])],
        "{session:?}"
    );
}

#[test]
fn repl_no_config_skips_a_preload() {
    let path = config_file("preload_unread.frst", PRELOAD_ANSWER);
    let session = run_session_configured(
        answering_driver(),
        ReplSettings::new().with_config_file(&path),
        &["answer"],
        |_| {},
        &["repl", "--no-config"],
    );
    assert!(
        matches!(session.outcomes.as_slice(), [Err(ReplError::Compile(_))]),
        "{session:?}"
    );
}

#[test]
fn without_config_reads_no_config_file() {
    let path = config_file("keep_one_dropped.frst", KEEP_ONE);
    let session = results_after_two(
        ReplSettings::new().with_config_file(&path).without_config(),
        &["repl"],
    );
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([1, 2])],
        "{session:?}"
    );
}

#[test]
fn a_later_with_config_file_replaces_without_config() {
    let path = config_file("keep_one_restored.frst", KEEP_ONE);
    let session = results_after_two(
        ReplSettings::new().without_config().with_config_file(&path),
        &["repl"],
    );
    assert_eq!(
        session.values(),
        [Value::Int(1), Value::Int(2), Value::array([2])],
        "{session:?}"
    );
}

#[test]
fn a_config_that_does_not_compile_is_shown_and_the_session_carries_on() {
    let path = config_file("broken.frst", "export def session = (");
    let session = run_session_configured(
        Driver::new(),
        settings().with_config_file(&path),
        &["1 + 1", "results"],
        |_| {},
        &["repl"],
    );
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert!(
        matches!(
            session.outcomes.as_slice(),
            [
                Err(ReplError::Config(_)),
                Ok(Value::Int(2)),
                Ok(Value::Array(_)),
            ]
        ),
        "the config problem is shown, then later segments evaluate: {session:?}"
    );
}

#[test]
fn a_config_file_that_is_missing_is_not_a_problem() {
    let path = scratch_path("never_written.frst");
    let session = run_session_configured(
        Driver::new(),
        settings().with_config_file(&path),
        &["1"],
        |_| {},
        &["repl"],
    );
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(session.values(), [Value::Int(1)]);
}

/// A frontend that reads nothing and records each section it is configured
/// with.
struct Recording {
    sections: Arc<Mutex<Vec<Option<Value>>>>,
}

impl Frontend for Recording {
    fn read_segment(&mut self) -> io::Result<Option<String>> {
        Ok(None)
    }

    fn render(&mut self, _: Result<&Value, &ReplError>) -> io::Result<()> {
        Ok(())
    }

    fn render_text(&mut self, _: &str) -> io::Result<()> {
        Ok(())
    }

    fn config_key(&self) -> Option<&str> {
        Some("host")
    }

    fn configure(&mut self, section: Option<Value>) -> io::Result<()> {
        self.sections.lock().unwrap().push(section);
        Ok(())
    }
}

/// Run a session on a [`Recording`] frontend under `settings`, returning the
/// sections it was configured with.
fn sections_given(settings: ReplSettings, args: &[&str]) -> Vec<Option<Value>> {
    let sections = Arc::new(Mutex::new(Vec::new()));
    let settings = {
        let sections = Arc::clone(&sections);
        settings.with_frontend(move || {
            Box::new(Recording {
                sections: Arc::clone(&sections),
            })
        })
    };
    let ran = run_configured(Driver::new().with_repl(settings), |_| {}, args);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    sections.lock().unwrap().clone()
}

#[test]
fn a_host_frontend_is_given_its_section_of_the_config_file() {
    let path = config_file(
        "host_section.frst",
        r"
export def session = {results_kept: 1}
export def host = {theme: 'dark'}
export def other = {theme: 'light'}
",
    );
    let given = sections_given(settings().with_config_file(&path), &["repl"]);
    assert_eq!(
        given,
        [Some(Value::map([("theme", Value::from("dark"))]))],
        "only the `host` export should reach the frontend"
    );
}

#[test]
fn a_host_frontend_is_given_no_section_when_the_config_exports_none() {
    let path = config_file("no_host_section.frst", KEEP_ONE);
    let given = sections_given(settings().with_config_file(&path), &["repl"]);
    assert_eq!(given, [None], "a missing section asks for the defaults");
}

#[test]
fn a_host_frontend_is_not_configured_without_a_config_file() {
    let given = sections_given(settings(), &["repl"]);
    assert!(given.is_empty(), "{given:?}");
    let path = config_file("host_section_unread.frst", "export def host = {a: 1}");
    let given = sections_given(
        ReplSettings::new().with_config_file(&path),
        &["repl", "--no-config"],
    );
    assert!(given.is_empty(), "{given:?}");
}

#[test]
fn repl_help_lists_no_config() {
    let help = run(&["repl", "--help"]).stdout;
    assert!(help.contains("--no-config"), "{help}");
}

// --- Listing bytecode ---

#[test]
fn list_shows_a_scripts_bytecode_without_running_it() {
    let source = r"
        def x = [1, 2]
        print(x)
    ";
    let path = script("list.frst", source);
    let ran = run(&["list", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert!(
        ran.stdout.starts_with("function <main>\n"),
        "{}",
        ran.stdout
    );
    assert!(ran.stdout.contains("; print"), "{}", ran.stdout);
    assert!(
        !ran.stdout.contains('\x1b'),
        "no color by default: {}",
        ran.stdout
    );
    assert_eq!(ran.stderr, "");
}

#[test]
fn list_follows_the_optimization_switches() {
    // Folded, FOLDABLE compiles to its value alone; unfolded, it calls.
    let path = script("list-foldable.frst", FOLDABLE);
    let folded = run(&["list", &path]);
    let unfolded = run(&["list", "-O", "none", &path]);
    assert!(!folded.stdout.contains("Call"), "{}", folded.stdout);
    assert!(unfolded.stdout.contains("Call"), "{}", unfolded.stdout);
}

#[test]
fn list_shows_an_images_bytecode_as_compiled() {
    let source = r"
        defn f(n) -> n + 1
        f(2)
    ";
    let script = script("list-image.frst", source);
    let image = image("list-image", source, &["-O", "none"]);
    // Whatever the command line now asks for, the image lists as it was compiled:
    // with the same code, and, as an image is compiled, without debug info.
    let from_image = run(&["list", &image]);
    let from_script = run(&["list", "-O", "none", &script]);
    assert_eq!(from_image.exit, Exit::Success, "{from_image:?}");
    assert!(
        from_script
            .stdout
            .contains("code (line:column, stack height)"),
        "a script lists with its debug info: {}",
        from_script.stdout
    );
    assert_eq!(
        from_image.stdout,
        without_debug_columns(&from_script.stdout),
        "the image lists the script's code"
    );
}

// --- Listing and checking a script for an enclosing scope ---

/// A script whose free names a host would supply.
const CLOSES_OVER: &str = "outer + inner";

/// The names of the slots the listing's first function marks as captures, in
/// name order.
fn captures(listing: &str) -> Vec<&str> {
    let mut names: Vec<&str> = listing
        .lines()
        .skip_while(|line| *line != "  slots")
        .skip(1)
        .take_while(|line| line.starts_with("     "))
        .filter_map(
            |line| match line.split_whitespace().collect::<Vec<_>>()[..] {
                [_, name, "capture"] => Some(name),
                _ => None,
            },
        )
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn list_without_scope_cannot_compile_a_script_with_free_names() {
    let path = script("list-free.frst", CLOSES_OVER);
    let ran = run(&["list", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(ran.stderr.contains("`outer` is not defined"), "{ran:?}");
    assert_eq!(ran.stdout, "", "nothing is listed");
}

#[test]
fn list_with_scope_compiles_the_names_as_captures() {
    let path = script("list-scope.frst", CLOSES_OVER);
    for args in [
        ["list", "--scope", "outer,inner", path.as_str()].as_slice(),
        [
            "list",
            "--scope",
            "outer",
            "--scope",
            "inner",
            path.as_str(),
        ]
        .as_slice(),
        // A name the script does not use is no capture.
        ["list", "--scope", "outer,inner,unused", path.as_str()].as_slice(),
    ] {
        let ran = run(args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(
            captures(&ran.stdout),
            ["inner", "outer"],
            "{args:?}: {}",
            ran.stdout
        );
    }
}

#[test]
fn list_with_scope_still_has_args_in_scope_unless_no_args() {
    let path = script("list-scope-args.frst", "[outer, args]");
    let ran = run(&["list", "--scope", "outer", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(captures(&ran.stdout), ["args", "outer"], "{}", ran.stdout);
    let ran = run(&["list", "--no-args", "--scope", "outer", &path]);
    assert_eq!(
        ran.exit,
        Exit::Failed,
        "`--no-args` leaves `args` free despite `--scope`: {ran:?}"
    );
    assert!(ran.stderr.contains("`args` is not defined"), "{ran:?}");
    let ran = run(&["list", "--no-args", "--scope", "outer,args", &path]);
    assert_eq!(
        ran.exit,
        Exit::Success,
        "`--scope` may name `args` itself: {ran:?}"
    );
    assert_eq!(captures(&ran.stdout), ["args", "outer"], "{}", ran.stdout);
}

#[test]
fn a_scope_name_shadows_the_global_of_that_name() {
    // `print` is a global, but the host supplies its own.
    let path = script("list-scope-shadow.frst", "print(1)");
    let ran = run(&["list", "--scope", "print", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(captures(&ran.stdout), ["print"], "{}", ran.stdout);
    assert!(
        !ran.stdout.contains("LoadGlobal"),
        "`print` is the capture, not the global: {}",
        ran.stdout
    );
}

#[test]
fn a_scope_name_source_cannot_refer_to_is_refused() {
    let path = script("scope-invalid.frst", CLOSES_OVER);
    for subcommand in ["list", "check"] {
        // Names are split on commas only, so a space stays part of a name.
        for (argument, name) in [
            ("outer, inner", " inner"),
            ("outer,,inner", ""),
            ("", ""),
            ("1x", "1x"),
            ("if", "if"),
        ] {
            let ran = run(&[subcommand, &format!("--scope={argument}"), &path]);
            let case = format!("{subcommand} --scope={argument:?}");
            assert_eq!(ran.exit, Exit::UsageError, "{case}: {ran:?}");
            assert!(
                ran.stderr.contains(&format!(
                    "`--scope`: `{name}` is not a name Frost source can refer to"
                )),
                "{case}: {ran:?}"
            );
            assert_eq!(ran.stdout, "", "{case}: nothing is listed");
        }
    }
}

#[test]
fn check_with_scope_accepts_a_script_using_the_names() {
    let path = script("check-scope.frst", CLOSES_OVER);
    let ran = run(&["check", &path]);
    assert_eq!(ran.exit, Exit::Failed, "without `--scope`: {ran:?}");
    assert!(ran.stderr.contains("`outer` is not defined"), "{ran:?}");
    let ran = run(&["check", "--scope", "outer,inner", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stderr, "", "nothing to report");
    let ran = run(&["check", "--scope", "outer", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("`inner` is not defined"),
        "a name `--scope` leaves out is still unbound: {ran:?}"
    );
}

#[test]
fn list_with_scope_refuses_an_image() {
    let image = image("list-scope-image", "1", &[]);
    let ran = run(&["list", "--scope", "outer", &image]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(
        ran.stderr.contains(&format!(
            "cannot list {image} with `--scope`: it is a compiled image"
        )),
        "{ran:?}"
    );
    assert_eq!(ran.stdout, "", "nothing is listed");
}

#[test]
fn list_and_check_help_describe_scope() {
    for subcommand in ["list", "check"] {
        let ran = run(&[subcommand, "--help"]);
        assert_eq!(ran.exit, Exit::Success, "{subcommand}: {ran:?}");
        assert!(
            ran.stdout
                .contains("Advanced options:\n      --scope <NAMES>"),
            "{subcommand}: an advanced option: {}",
            ran.stdout
        );
        let ran = run(&[subcommand, "-h"]);
        assert!(
            !ran.stdout.contains("--scope"),
            "{subcommand}: left out of the summary: {}",
            ran.stdout
        );
    }
}

/// `listing` without its debug info: the code heading's column names, and each
/// instruction's location and height columns.
fn without_debug_columns(listing: &str) -> String {
    const DEBUG_HEADING: &str = "  code (line:column, stack height)";
    let mut in_debug_code = false;
    let mut stripped = String::new();
    for line in listing.lines() {
        if line == DEBUG_HEADING {
            in_debug_code = true;
            stripped.push_str("  code\n");
            continue;
        }
        // A code section runs to the blank line before the next function.
        if line.is_empty() {
            in_debug_code = false;
        }
        stripped.push_str(&if in_debug_code {
            without_debug_row_columns(line)
        } else {
            line.to_string()
        });
        stripped.push('\n');
    }
    stripped
}

/// `line`, from a code section with debug info, without its location and
/// height. A row is `    {index:>4}  {location}  {height}  {rest}`, its columns
/// padded, and blank where it has no debug info; a label line has no index.
fn without_debug_row_columns(line: &str) -> String {
    let Some(row) = line.strip_prefix("    ") else {
        return line.to_string();
    };
    let (index, columns) = row.split_at(4);
    assert!(
        index.trim_start().chars().all(|c| c.is_ascii_digit()),
        "a row starts with its index: {line:?}"
    );
    let columns = columns.trim_start();
    let rest = match columns.split_once(' ') {
        Some((location, after)) if is_location(location) => {
            let after = after.trim_start();
            let (height, rest) = after
                .split_once(' ')
                .expect("a height follows the location");
            assert!(
                height == "-" || height.chars().all(|c| c.is_ascii_digit()),
                "a height is a number or `-`: {line:?}"
            );
            rest.trim_start()
        }
        // Blank debug columns.
        _ => columns,
    };
    format!("    {index}  {rest}")
}

/// Whether `text` is a `line:column`.
fn is_location(text: &str) -> bool {
    text.split_once(':').is_some_and(|(line, column)| {
        [line, column]
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
    })
}

#[test]
fn list_colors_on_request() {
    let path = script("list-color.frst", "1");
    let ran = run(&["list", "--color", "always", &path]);
    assert!(ran.stdout.contains("\x1b["), "{:?}", ran.stdout);
}

#[test]
fn list_reports_a_script_that_does_not_compile() {
    let path = script("list-broken.frst", "nope");
    let ran = run(&["list", "--color", "never", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("`nope` is not defined"),
        "{}",
        ran.stderr
    );
    assert_eq!(ran.stdout, "");
}

#[test]
fn list_refuses_a_damaged_image() {
    let path = image("list-damaged", r#"print("a fairly long script")"#, &[]);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    let ran = run(&["list", &path]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("cannot list"), "{}", ran.stderr);
}

// --- Optimizations ---

/// A pure recursion that folds away entirely when constant folding is on, and
/// otherwise makes eleven calls at runtime.
const FOLDABLE: &str = "(fn f(n) -> if n == 0: 0 else: f(n - 1))(10)";

/// Run [`FOLDABLE`] with `args` under a call budget too small to run it
/// unfolded: it succeeds only if it compiled with constant folding.
fn folds(args: &[&str]) -> bool {
    let args: Vec<&str> = args.iter().copied().chain(["-e", FOLDABLE]).collect();
    let ran = run_configured(
        Driver::new(),
        |configuration| configuration.fuel = NonZeroU64::new(5),
        &args,
    );
    match ran.exit {
        Exit::Success => true,
        Exit::Failed => false,
        Exit::UsageError | Exit::Fatal(_) => panic!("{args:?}: {ran:?}"),
    }
}

#[test]
fn optimizations_follow_the_settings() {
    assert!(folds(&[]), "every optimization is on by default");
    assert!(folds(&["-O", "all"]));
    assert!(!folds(&["-O", "none"]));
    assert!(!folds(&["--optimize", "none"]));
    assert!(!folds(&["-O", "preset=none"]));
    assert!(folds(&["-O", "none,constant-fold=true"]));
    assert!(!folds(&["-O", "constant-fold=false"]));
    assert!(!folds(&[
        "-O",
        "branch-eliminate=false,constant-fold=false"
    ]));
    // `OptimizationOptions::with_settings` reads each `-O`; its own tests cover
    // the settings it takes.
}

#[test]
fn optimize_may_be_given_more_than_once_each_applying_in_turn() {
    assert!(folds(&["-O", "none", "-O", "constant-fold=true"]));
    assert!(!folds(&["-O", "constant-fold=true", "-O", "none"]));
    assert!(folds(&["-O", "none", "--optimize", "all"]));
}

#[test]
fn optimizations_apply_to_a_subcommand_and_before_it() {
    let path = script("foldable.frst", FOLDABLE);
    for args in [["run", "-O", "none", &path], ["-O", "none", "run", &path]] {
        let ran = run_configured(
            Driver::new(),
            |configuration| configuration.fuel = NonZeroU64::new(5),
            &args,
        );
        assert_eq!(ran.exit, Exit::Failed, "{args:?}: {ran:?}");
    }
}

#[test]
fn an_invalid_optimization_setting_is_a_usage_error() {
    for setting in [
        "some",
        "constant-fold",
        "nope=true",
        "constant-fold=yes",
        "preset=x",
    ] {
        let ran = run(&["-O", setting, "-e", "print(1)"]);
        assert_eq!(ran.exit, Exit::UsageError, "{setting:?}: {ran:?}");
        let refusal = OptimizationOptions::ALL.with_settings(setting).unwrap_err();
        assert_eq!(ran.stderr, format!("error: {refusal}\n"), "{setting:?}");
        assert!(ran.printed().is_empty(), "nothing runs: {setting:?}");
    }
}

#[test]
fn the_drivers_default_optimizations_apply_without_a_preset() {
    let ran = run_configured(
        Driver::new().with_optimization(OptimizationOptions::NONE),
        |configuration| configuration.fuel = NonZeroU64::new(5),
        &["-e", FOLDABLE],
    );
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
}

#[test]
fn the_drivers_parse_limits_apply_to_scripts_trees_and_sessions() {
    let three_levels = ParseLimits::UNLIMITED.with_max_recursion_depth(NonZeroU64::new(3));
    let driver = || Driver::new().with_parse_limits(three_levels);
    let (within, past) = ("[[1]]", "[[[1]]]");
    const MESSAGE: &str = "nested too deeply: the limit is 3 levels";

    // Running, checking, and showing the tree each read the script from standard input.
    for args in [vec!["-"], vec!["check", "-"], vec!["ast", "-"]] {
        let ran = run_fed(driver(), |_| {}, within, &args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        let ran = run_fed(driver(), |_| {}, past, &args);
        assert_eq!(ran.exit, Exit::Failed, "{args:?}: {ran:?}");
        assert!(ran.stderr.contains(MESSAGE), "{args:?}: {}", ran.stderr);
    }

    let session = run_session_configured(driver(), settings(), &[within, past], |_| {}, &["repl"]);
    match session.outcomes.as_slice() {
        [Ok(_), Err(ReplError::Compile(diagnostics))] => {
            let rendered = diagnostics.render_narrated();
            assert!(rendered.contains(MESSAGE), "{rendered}");
        }
        other => panic!("the second input should be past the limit, but gave {other:?}"),
    }
}

#[test]
fn every_optimization_can_be_set_by_name() {
    for optimization in Optimization::ALL {
        for value in ["true", "false"] {
            let setting = format!("{}={value}", optimization.name());
            let ran = run(&["-O", &setting, "-e", "1"]);
            assert_eq!(ran.exit, Exit::Success, "{setting}: {ran:?}");
        }
    }
}

// --- The command line itself ---

#[test]
fn help_and_version_go_to_stdout() {
    let ran = run_configured(
        Driver::new().with_name("my-frost").with_version("9.8.7"),
        |_| {},
        &["--version"],
    );
    assert_eq!(ran.exit, Exit::Success);
    assert_eq!(ran.stdout, "my-frost 9.8.7\n");
    assert_eq!(ran.stderr, "");

    let ran = run_configured(Driver::new().with_name("my-frost"), |_| {}, &["--help"]);
    assert_eq!(ran.exit, Exit::Success);
    assert!(ran.stdout.contains("Usage: my-frost"), "{}", ran.stdout);
}

#[test]
fn help_states_the_default_optimizations() {
    let custom = OptimizationOptions::NONE
        .with(Optimization::ConstantFold, true)
        .with(Optimization::CaptureHoist, true);
    for (driver, default) in [
        (Driver::new(), "[default: all]"),
        (
            Driver::new().with_optimization(OptimizationOptions::NONE),
            "[default: none]",
        ),
        (
            Driver::new().with_optimization(custom),
            "[default: none,constant-fold=true,capture-hoist=true]",
        ),
    ] {
        let help = run_configured(driver.clone(), |_| {}, &["--help"]).stdout;
        let start = help.find("--optimize").expect("the help lists --optimize");
        let end = help.find("--no-args").expect("the help lists --no-args");
        let entry = &help[start..end];
        assert!(entry.contains(default), "{entry}");
        // The default is itself a setting `-O` takes.
        let setting = default
            .trim_start_matches("[default: ")
            .trim_end_matches(']');
        let ran = run(&["-O", setting, "-e", "1"]);
        assert_eq!(ran.exit, Exit::Success, "{setting}: {ran:?}");
    }
}

#[test]
fn advanced_options_appear_only_in_the_long_help() {
    let short = run(&["-h"]).stdout;
    let long = run(&["--help"]).stdout;
    for option in ["--optimize", "--no-args"] {
        assert!(!short.contains(option), "`-h` hides {option}:\n{short}");
        assert!(long.contains(option), "`--help` shows {option}:\n{long}");
    }
    let advanced = long
        .find("Advanced options:")
        .expect("`--help` has an advanced section");
    assert!(long[advanced..].contains("--optimize"), "{long}");
    assert!(long[advanced..].contains("--no-args"), "{long}");
    // The rest stay in the short help.
    for option in ["--eval", "--color"] {
        assert!(short.contains(option), "`-h` shows {option}:\n{short}");
    }
}

#[test]
fn usage_names_the_driver() {
    let ran = run_configured(Driver::new().with_name("my-frost"), |_| {}, &["--help"]);
    let expected = "Usage: my-frost [OPTIONS] [SCRIPT [ARGS]...]
       my-frost [OPTIONS] -e CODE [ARGS]...
       my-frost [OPTIONS] <COMMAND>";
    assert!(ran.stdout.contains(expected), "{}", ran.stdout);
    let ran = run_configured(
        Driver::new().with_name("my-frost"),
        |_| {},
        &["run", "--help"],
    );
    assert!(
        ran.stdout
            .contains("Usage: my-frost run [OPTIONS] SCRIPT [ARGS]..."),
        "{}",
        ran.stdout
    );
}

#[test]
fn global_options_may_come_before_a_subcommand() {
    let path = script("before-subcommand.frst", "nope");
    let ran = run(&["--color", "never", "check", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("`nope` is not defined"),
        "{}",
        ran.stderr
    );
    let ran = run(&["--color", "always", "check", &path]);
    assert!(ran.stderr.contains('\x1b'), "colored: {:?}", ran.stderr);
}

#[test]
fn a_bad_command_line_is_a_usage_error() {
    for args in [
        vec!["--no-such-flag"],
        vec!["-O", "some"],
        vec!["-O", "no-such-optimization=true", "-e", "1"],
        vec!["-e", "1", "run", "script.frst"],
        vec!["run"],
        vec!["check"],
        vec!["repl", "script.frst"],
        // `--basic` is `repl`'s alone.
        vec!["--basic"],
        vec!["--basic", "repl"],
        vec!["check", "--basic", "a.frst"],
        vec!["repl", "--basic=yes"],
        // `--no-config` is `repl`'s alone.
        vec!["--no-config"],
        vec!["--no-config", "repl"],
        vec!["check", "--no-config", "a.frst"],
        vec!["repl", "--no-config=yes"],
        vec!["check", "a.frst", "b.frst"],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::UsageError, "{args:?}: {ran:?}");
        assert!(!ran.stderr.is_empty(), "{args:?}");
        assert!(ran.printed().is_empty(), "{args:?}");
    }
}

#[test]
fn exit_statuses_are_conventional() {
    assert_eq!(Exit::Success.code(), 0);
    assert_eq!(Exit::Failed.code(), 1);
    assert_eq!(Exit::UsageError.code(), 2);
    // A fatal's status follows its value, as `frost`'s tests check in full.
    assert_eq!(Exit::Fatal(Value::from("x")).code(), 1);
    assert_eq!(Exit::Fatal(Value::map([("code", Value::Int(3))])).code(), 3);
    assert_eq!(
        Exit::Fatal(Value::map([("code", Value::Int(300))])).code(),
        1
    );
}

// --- A script ending with `fatal` ---

/// Prints, then ends with `fatal`, then would print again.
const FATAL: &str = r"
print('before')
fatal({message: 'stop', code: 3})
print('after')
";

/// The value [`FATAL`] gives `fatal`.
fn fatal_value() -> Value {
    Value::map([("code", Value::Int(3)), ("message", Value::from("stop"))])
}

#[test]
fn a_fatal_script_ends_with_its_value_unprinted() {
    let path = script("fatal.frst", FATAL);
    for args in [
        vec![path.as_str()],
        vec!["run", path.as_str()],
        vec!["-e", FATAL],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Fatal(fatal_value()), "{args:?}: {ran:?}");
        assert_eq!(
            ran.printed(),
            ["before"],
            "nothing runs after `fatal`: {args:?}"
        );
        assert_eq!(ran.stderr, "", "the caller decides what to print: {args:?}");
    }
}

#[test]
fn a_fatal_script_on_standard_input_ends_with_its_value() {
    for args in [vec!["-"], vec![]] {
        let ran = run_with_stdin(FATAL, &args);
        assert_eq!(ran.exit, Exit::Fatal(fatal_value()), "{args:?}: {ran:?}");
        assert_eq!(ran.printed(), ["before"], "{args:?}");
        assert_eq!(ran.stderr, "", "{args:?}");
    }
}

#[test]
fn a_fatal_image_ends_with_its_value() {
    let image = image("fatal-image", FATAL, &[]);
    let ran = run(&["run", &image]);
    assert_eq!(ran.exit, Exit::Fatal(fatal_value()), "{ran:?}");
    assert_eq!(ran.printed(), ["before"]);
}

#[test]
fn an_uncaught_error_is_a_script_failure_not_a_fatal() {
    let ran = run(&["-e", "error('plain')"]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("plain"),
        "reported with its trace: {ran:?}"
    );
}

#[test]
fn try_call_cannot_catch_a_scripts_fatal() {
    let source = r"
try_call(fatal, ['x'])
print('after')
";
    let ran = run(&["-e", source]);
    assert_eq!(ran.exit, Exit::Fatal(Value::from("x")), "{ran:?}");
    assert!(ran.printed().is_empty(), "{ran:?}");
}

// --- A script's arguments ---

/// Prints each of a script's `args` on a line of its own, so a test can
/// compare them without depending on how an Array prints.
const PRINT_EACH_ARG: &str = "each(args, print)";

#[test]
fn a_script_gets_its_path_then_the_arguments_after_it_as_args() {
    let path = script("args.frst", PRINT_EACH_ARG);
    for args in [
        vec![path.as_str(), "a", "b c"],
        vec!["run", path.as_str(), "a", "b c"],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.printed(), [path.as_str(), "a", "b c"], "{args:?}");
    }
}

#[test]
fn a_scripts_path_in_args_is_as_the_command_line_wrote_it() {
    let path = PathBuf::from(script("args-as-written.frst", PRINT_EACH_ARG));
    let (dir, file) = (path.parent().unwrap(), path.file_name().unwrap());
    // Each names the same file, but neither is the path as `script` gave it.
    for written in [
        dir.join(".").join(file),
        dir.join("..").join(dir.file_name().unwrap()).join(file),
    ] {
        let written = written.to_string_lossy().into_owned();
        let ran = run(&[&written, "x"]);
        assert_eq!(ran.exit, Exit::Success, "{written}: {ran:?}");
        assert_eq!(
            ran.printed(),
            [written.as_str(), "x"],
            "the path is kept, not normalized"
        );
    }
}

#[test]
fn a_script_given_no_arguments_gets_only_its_name_in_args() {
    let path = script("no-args.frst", PRINT_EACH_ARG);
    assert_eq!(run(&[&path]).printed(), [path.as_str()]);
    assert_eq!(run(&["-e", PRINT_EACH_ARG]).printed(), ["-e"]);
}

#[test]
fn eval_gets_dash_e_then_the_arguments_after_it_as_args() {
    let ran = run(&["-e", PRINT_EACH_ARG, "a", "b"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["-e", "a", "b"]);
    // However the command line spelled the option.
    let ran = run(&["--eval", PRINT_EACH_ARG, "a"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["-e", "a"]);
}

#[test]
fn everything_after_the_script_is_its_even_what_looks_like_an_option() {
    let path = script("option-like-args.frst", PRINT_EACH_ARG);
    for args in [
        vec![path.as_str(), "-e", "1"],
        vec![path.as_str(), "--color", "never"],
        vec!["run", path.as_str(), "-O", "none", "x"],
        vec![path.as_str(), "run", "-"],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        let after_run = args.strip_prefix(&["run"]).unwrap_or(&args);
        assert_eq!(ran.printed(), after_run, "{args:?}");
    }
}

#[test]
fn a_script_may_bind_args_itself() {
    let ran = run(&["-e", "def args = 'mine'\nprint(args)", "a"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["mine"]);
}

#[test]
fn an_image_gets_its_path_then_its_arguments_as_args() {
    let image = image("args-image", PRINT_EACH_ARG, &[]);
    for args in [vec!["run", image.as_str(), "x"], vec![image.as_str(), "x"]] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.printed(), [image.as_str(), "x"], "{args:?}");
    }
}

#[test]
fn no_args_leaves_the_name_unbound() {
    let ran = run(&["--no-args", "--color", "never", "-e", "print(args)"]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("`args` is not defined"),
        "{}",
        ran.stderr
    );
    // So a script may give it a meaning of its own.
    let ran = run(&["--no-args", "-e", "def args = 1\nprint(args)"]);
    assert_eq!(ran.printed(), ["1"], "{ran:?}");
}

#[test]
fn no_args_refuses_arguments_for_the_script() {
    let ran = run(&["--no-args", "-e", "print(1)", "a"]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert_eq!(
        ran.stderr,
        "error: `--no-args` takes no arguments for the script\n"
    );
    assert!(ran.printed().is_empty(), "nothing runs");
}

#[test]
fn an_image_runs_as_compiled_whatever_no_args_says() {
    let image = image("no-args-image", PRINT_EACH_ARG, &[]);
    let ran = run(&["run", "--no-args", &image]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), [image.as_str()]);
}

// --- Standard input ---

#[test]
fn a_script_of_dash_is_read_from_standard_input() {
    let source = "print(1 + 2)\nprint(args)";
    for args in [vec!["-", "a"], vec!["run", "-", "a"]] {
        let ran = run_with_stdin(source, &args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.printed(), ["3", r#"[ "-", "a" ]"#], "{args:?}");
    }
}

#[test]
fn every_subcommand_reads_a_script_of_dash_from_standard_input() {
    let ran = run_with_stdin("nope", &["check", "--color", "never", "-"]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.contains("<stdin>"),
        "named `<stdin>`: {}",
        ran.stderr
    );

    let listed = run_with_stdin("1 + 2", &["list", "-O", "none", "-"]);
    assert_eq!(listed.exit, Exit::Success, "{listed:?}");
    assert!(listed.stdout.contains("Add"), "{}", listed.stdout);

    let tree = run_with_stdin("1 + 2", &["ast", "-"]);
    assert_eq!(tree.exit, Exit::Success, "{tree:?}");
    assert!(tree.stdout.contains("BinOp"), "{}", tree.stdout);

    let output = scratch_path("stdin-image");
    let compiled = run_with_stdin("print(7)", &["compile", "-", "-o", &output]);
    assert_eq!(compiled.exit, Exit::Success, "{compiled:?}");
    assert_eq!(run(&["run", &output]).printed(), ["7"]);
}

#[test]
fn an_image_on_standard_input_runs() {
    let image = image("stdin-runs-image", "print(8)", &[]);
    let bytes = fs::read(&image).unwrap();
    let (stdout, stderr) = (Buffer::default(), Buffer::default());
    let exit = Driver::new().run(
        ["frost", "-"],
        bytes.as_slice(),
        stdout.clone(),
        stderr.clone(),
    );
    assert_eq!(exit, Exit::Success, "{}", stderr.contents());
    assert_eq!(stdout.contents(), "8\n");
}

#[test]
fn failing_to_read_standard_input_is_a_usage_error() {
    struct Broken;
    impl io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("input is gone"))
        }
    }
    let (stdout, stderr) = (Buffer::default(), Buffer::default());
    let exit = Driver::new().run(["frost", "-"], Broken, stdout.clone(), stderr.clone());
    assert_eq!(exit, Exit::UsageError);
    assert_eq!(
        stderr.contents(),
        "error: cannot read <stdin>: input is gone\n"
    );
}

#[test]
fn standard_input_is_read_only_for_a_script_of_dash() {
    let path = script("ignores-stdin.frst", "print('from the file')");
    let ran = run_with_stdin("print('from stdin')", &[&path, "-"]);
    assert_eq!(ran.printed(), ["from the file"], "{ran:?}");
}

// --- Syntax trees ---

#[test]
fn ast_shows_a_scripts_syntax_tree_without_running_it() {
    let path = script("ast.frst", "print(1 + 2)");
    let ran = run(&["ast", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert!(ran.stdout.contains("BinOp"), "{}", ran.stdout);
    assert!(!ran.stdout.contains("\n3\n"), "nothing ran: {}", ran.stdout);
    assert_eq!(ran.stderr, "");
}

#[test]
fn ast_draws_in_unicode_by_default_and_ascii_on_request() {
    let path = script("ast-styles.frst", "1 + 2");
    let unicode = r"
1:1  BinOp +
1:1  ├── left: Literal 1
1:5  └── right: Literal 2
";
    let ascii = r"
1:1  BinOp +
1:1  |-- left: Literal 1
1:5  `-- right: Literal 2
";
    // `--ascii` is global: it may come before the subcommand or after it.
    for (args, expected) in [
        (vec!["ast", path.as_str()], unicode),
        (vec!["ast", "--ascii", path.as_str()], ascii),
        (vec!["--ascii", "ast", path.as_str()], ascii),
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.stdout, expected.strip_prefix('\n').unwrap(), "{args:?}");
    }
}

#[test]
fn ast_colors_per_the_color_option_in_either_charset() {
    let escape = '\u{1b}';
    let path = script("ast-color.frst", "1 + 2");
    for ascii in [false, true] {
        let with = |color: &str| {
            let mut args = vec!["ast", "--color", color, path.as_str()];
            if ascii {
                args.insert(1, "--ascii");
            }
            run(&args)
        };
        let colored = with("always");
        assert!(
            colored.stdout.contains(escape),
            "--ascii {ascii}, --color always: colored, but gave {colored:?}"
        );
        assert_eq!(
            colored.stdout.contains("|--"),
            ascii,
            "--ascii {ascii}, --color always: ASCII branches exactly when asked, but gave {:?}",
            colored.stdout
        );
        for color in ["never", "auto"] {
            // `auto` writes to a buffer here, not a terminal.
            let plain = with(color);
            assert!(
                !plain.stdout.contains(escape),
                "--ascii {ascii}, --color {color}: uncolored, but gave {plain:?}"
            );
            assert_eq!(
                plain.stdout.is_ascii(),
                ascii,
                "--ascii {ascii}, --color {color}: pure ASCII exactly when asked, but gave {:?}",
                plain.stdout
            );
        }
    }
}

#[test]
fn ast_does_not_compile_the_script() {
    // An unbound name parses, though it would not compile.
    let path = script("ast-unbound.frst", "nope");
    let ran = run(&["ast", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
}

#[test]
fn ast_reports_a_script_that_does_not_parse() {
    let path = script("ast-broken.frst", "def");
    let ran = run(&["ast", "--color", "never", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(ran.stderr.contains("ast-broken.frst"), "{}", ran.stderr);
    assert_eq!(ran.stdout, "");
}

#[test]
fn ast_takes_scripts_not_images() {
    let image = image("ast-image", "1", &[]);
    let ran = run(&["ast", &image]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(
        ran.stderr.contains("is a compiled image, not a script"),
        "{}",
        ran.stderr
    );
}

// --- The embedder's configuration ---

#[test]
fn prints_go_to_stdout_in_place_of_the_configured_sink() {
    let bypassed = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = {
        let bypassed = Arc::clone(&bypassed);
        move |text: &str| bypassed.lock().unwrap().push(text.to_string())
    };
    let ran = run_configured(
        Driver::new(),
        |configuration| configuration.print_sink = Arc::new(sink),
        &["-e", r#"print("to stdout")"#],
    );
    assert_eq!(ran.printed(), ["to stdout"]);
    assert!(bypassed.lock().unwrap().is_empty());
}

#[test]
fn scripts_import_from_the_drivers_importer() {
    let importer = ImporterBuilder::new()
        .with_extension(Extension::new("answer", Value::Int(42)).unwrap())
        .unwrap()
        .build();
    let ran = run_configured(
        Driver::new().with_importer(importer),
        |_| {},
        &["-e", "print(import('ext.answer'))"],
    );
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["42"]);
    // The default driver can import nothing.
    let ran = run(&["-e", "import('ext.answer')"]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
}

/// A driver whose importer, chosen per command line, offers `ext.answer` and
/// records the script path it was chosen for.
fn recording_importer() -> (Driver, Arc<Mutex<Vec<Option<PathBuf>>>>) {
    let chosen_for = Arc::new(Mutex::new(Vec::new()));
    let driver = Driver::new().with_importer_for({
        let chosen_for = Arc::clone(&chosen_for);
        move |script: Option<&Path>| {
            chosen_for
                .lock()
                .unwrap()
                .push(script.map(Path::to_path_buf));
            ImporterBuilder::new()
                .with_extension(Extension::new("answer", Value::Int(42)).unwrap())
                .unwrap()
                .build()
        }
    });
    (driver, chosen_for)
}

#[test]
fn a_per_script_importer_is_given_the_script_files_path() {
    let (driver, chosen_for) = recording_importer();
    let path = script("per_script_importer.frst", "print(import('ext.answer'))");
    let ran = run_configured(driver, |_| {}, &[path.as_str()]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["42"]);
    assert_eq!(*chosen_for.lock().unwrap(), [Some(PathBuf::from(path))]);
}

#[test]
fn a_per_script_importer_is_given_no_path_without_a_script_file() {
    let (driver, chosen_for) = recording_importer();
    let from_eval = run_configured(
        driver.clone(),
        |_| {},
        &["-e", "print(import('ext.answer'))"],
    );
    let from_stdin = run_fed(driver, |_| {}, "print(import('ext.answer'))", &["-"]);
    for ran in [from_eval, from_stdin] {
        assert_eq!(ran.exit, Exit::Success, "{ran:?}");
        assert_eq!(ran.printed(), ["42"]);
    }
    assert_eq!(*chosen_for.lock().unwrap(), [None, None]);
}

#[test]
fn the_importer_set_last_is_the_one_used() {
    let answering = |answer: i64| {
        ImporterBuilder::new()
            .with_extension(Extension::new("answer", Value::Int(answer)).unwrap())
            .unwrap()
            .build()
    };
    let answer = ["-e", "print(import('ext.answer'))"];
    let driver = Driver::new()
        .with_importer_for(move |_| answering(1))
        .with_importer(answering(2));
    let ran = run_configured(driver, |_| {}, &answer);
    assert_eq!(
        ran.printed(),
        ["2"],
        "a fixed importer replaces a per-script one"
    );
    let driver = Driver::new()
        .with_importer(answering(1))
        .with_importer_for(move |_| answering(2));
    let ran = run_configured(driver, |_| {}, &answer);
    assert_eq!(
        ran.printed(),
        ["2"],
        "a per-script importer replaces a fixed one"
    );
}

// --- Lints ---

const LINT: &str = "type name binding";

/// A script with two type names bound as names, which prints `a`.
const LINTED: &str = r#"
def String = "a"
def Int = String
print(Int)
"#;

/// [`LINTED`] without its lints.
const UNLINTED: &str = r#"
print("a")
"#;

/// A script that prints `a` and holds one unused binding, which is not a type
/// name.
const UNUSED_BINDING: &str = r#"
def unused = 1
print("a")
"#;

/// A script with one lint, followed by a runtime error.
const LINTED_THEN_RAISES: &str = r#"
def String = "a"
print(String)
print("before")
1 / 0
"#;

/// A script with one lint, followed by a compile error.
const LINTED_AND_BROKEN: &str = r#"
def String = "a"
print(String)
nope
"#;

/// Assert that `ran` warned of exactly `count` type names bound in the script
/// named `file`.
fn assert_linted(ran: &Ran, file: &str, count: usize, context: &str) {
    assert_eq!(
        ran.stderr.matches(LINT).count(),
        count,
        "{context}: {}",
        ran.stderr
    );
    assert!(
        ran.stderr.contains(file),
        "{context}: names {file}: {}",
        ran.stderr
    );
}

#[test]
fn run_warns_of_a_lint_and_runs_the_script() {
    let linted = script("lint-run.frst", LINTED);
    let clean = script("lint-run-clean.frst", UNLINTED);
    let ran = run(&["--color", "never", &linted]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, run(&[&clean]).stdout, "{ran:?}");
    assert_eq!(ran.printed(), ["a"], "{ran:?}");
    assert_linted(&ran, "lint-run.frst", 2, "run");
    let run_subcommand = run(&["run", "--color", "never", &linted]);
    assert_eq!(run_subcommand.exit, Exit::Success, "{run_subcommand:?}");
    assert_linted(&run_subcommand, "lint-run.frst", 2, "run subcommand");
}

#[test]
fn a_script_with_no_lint_writes_nothing_to_stderr() {
    let clean = script("lint-none.frst", UNLINTED);
    for args in [
        vec!["--color", "never", clean.as_str()],
        vec!["--color", "always", clean.as_str()],
        vec!["check", clean.as_str()],
        vec!["list", clean.as_str()],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.stderr, "", "{args:?}");
    }
    let ran = run(&["-e", "1 + 1"]);
    assert_eq!(ran.stderr, "", "-e: {ran:?}");
    let ran = run_with_stdin("print(1)", &["-"]);
    assert_eq!(ran.stderr, "", "stdin: {ran:?}");
}

#[test]
fn run_warns_of_an_unused_binding_and_runs_the_script() {
    let path = script("lint-unused.frst", UNUSED_BINDING);
    let ran = run(&["--color", "never", &path]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["a"], "{ran:?}");
    assert!(
        ran.stderr.contains("unused binding"),
        "names the lint: {}",
        ran.stderr
    );
    assert!(
        ran.stderr.contains("`unused` is never used"),
        "names the binding: {}",
        ran.stderr
    );
    assert!(
        !ran.stderr.contains(LINT),
        "no type name binding: {}",
        ran.stderr
    );
}

#[test]
fn stdin_warns_of_a_lint_and_runs_the_script() {
    let ran = run_with_stdin(LINTED, &["--color", "never", "-"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, run_with_stdin(UNLINTED, &["-"]).stdout);
    assert_eq!(ran.printed(), ["a"], "{ran:?}");
    assert_linted(&ran, "<stdin>", 2, "stdin");
    let bare = run_with_stdin(LINTED, &["--color", "never"]);
    assert_eq!(bare.exit, Exit::Success, "{bare:?}");
    assert_linted(&bare, "<stdin>", 2, "no arguments");
}

#[test]
fn eval_warns_of_a_lint_and_runs_the_code() {
    let ran = run(&["--color", "never", "-e", LINTED]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, run(&["-e", UNLINTED]).stdout, "{ran:?}");
    assert_eq!(ran.printed(), ["a"], "{ran:?}");
    assert_linted(&ran, "<eval>", 2, "-e");
}

#[test]
fn check_warns_of_a_lint_and_succeeds() {
    let linted = script("lint-check.frst", LINTED);
    let clean = script("lint-check-clean.frst", UNLINTED);
    let ran = run(&["check", "--color", "never", &linted]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, run(&["check", &clean]).stdout, "{ran:?}");
    assert_eq!(ran.stdout, "", "{ran:?}");
    assert_linted(&ran, "lint-check.frst", 2, "check");
}

#[test]
fn compile_warns_of_a_lint_and_writes_the_image() {
    let linted = script("lint-compile.frst", LINTED);
    let output = scratch_path("lint-compile-image");
    let ran = run(&["compile", "--color", "never", &linted, "-o", &output]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, "", "{ran:?}");
    assert_linted(&ran, "lint-compile.frst", 2, "compile");
    assert_eq!(
        run(&["run", &output]).printed(),
        ["a"],
        "the image is written"
    );
}

#[test]
fn list_warns_of_a_lint_and_lists_the_bytecode() {
    let linted = script("lint-list.frst", LINTED);
    let ran = run(&["list", "--color", "never", &linted]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert!(!ran.stdout.is_empty(), "{ran:?}");
    assert!(!ran.stdout.contains(LINT), "lints stay off stdout: {ran:?}");
    assert_linted(&ran, "lint-list.frst", 2, "list");
    let again = run(&["list", "--color", "never", &linted]);
    assert_eq!(ran.stdout, again.stdout, "listing is unaffected by lints");
}

#[test]
fn a_lint_and_a_compile_error_report_only_the_error() {
    let path = script("lint-broken.frst", LINTED_AND_BROKEN);
    for args in [
        vec!["--color", "never", path.as_str()],
        vec!["check", "--color", "never", path.as_str()],
        vec!["list", "--color", "never", path.as_str()],
    ] {
        let ran = run(&args);
        assert_eq!(ran.exit, Exit::Failed, "{args:?}: {ran:?}");
        assert!(
            ran.stderr.contains("`nope` is not defined"),
            "{args:?}: {}",
            ran.stderr
        );
        assert!(!ran.stderr.contains(LINT), "{args:?}: {}", ran.stderr);
        assert!(ran.printed().is_empty(), "{args:?}: {ran:?}");
    }
    let ran = run(&["--color", "never", "-e", LINTED_AND_BROKEN]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(!ran.stderr.contains(LINT), "-e: {}", ran.stderr);
    let output = scratch_path("lint-broken-image");
    let ran = run(&["compile", "--color", "never", &path, "-o", &output]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(!ran.stderr.contains(LINT), "compile: {}", ran.stderr);
}

#[test]
fn lints_come_before_a_runtime_error_on_stderr() {
    let path = script("lint-raises.frst", LINTED_THEN_RAISES);
    let ran = run(&["--color", "never", &path]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert_eq!(ran.printed(), ["a", "before"], "{ran:?}");
    assert_linted(&ran, "lint-raises.frst", 1, "runtime error");
    let lint = ran.stderr.find(LINT).unwrap();
    let error = ran
        .stderr
        .find("Error: Division by zero")
        .unwrap_or_else(|| {
            panic!("the runtime error is reported: {}", ran.stderr);
        });
    assert!(lint < error, "lint first: {}", ran.stderr);
}

#[test]
fn a_lint_renders_in_color_on_request_and_plain_otherwise() {
    let escape = '\u{1b}';
    let path = script("lint-color.frst", LINTED);
    let colored = run(&["--color", "always", &path]);
    let plain = run(&["--color", "never", &path]);
    assert_eq!(colored.exit, Exit::Success, "{colored:?}");
    assert_eq!(plain.exit, Exit::Success, "{plain:?}");
    assert!(colored.stderr.contains(escape), "{:?}", colored.stderr);
    assert!(!plain.stderr.contains(escape), "{:?}", plain.stderr);
    assert_ne!(colored.stderr, plain.stderr, "rendered differently");
    assert_linted(&colored, "lint-color.frst", 2, "always");
    assert_linted(&plain, "lint-color.frst", 2, "never");
}

#[test]
fn running_an_image_shows_no_lint() {
    let image = image("lint-image", LINTED, &[]);
    let ran = run(&["--color", "never", &image]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.printed(), ["a"], "{ran:?}");
    assert_eq!(ran.stderr, "", "an image is not compiled: {ran:?}");
    let ran = run(&["run", &image]);
    assert_eq!(ran.stderr, "", "run: {ran:?}");
}

#[test]
fn a_repl_session_shows_no_lint() {
    let session = run_session(
        &[
            r#"do { def String = "first"; String }"#,
            "do { def Int = 2; Int + 1 }",
        ],
        &["repl"],
    );
    assert_eq!(session.ran.exit, Exit::Success, "{session:?}");
    assert_eq!(
        session.values(),
        [Value::from("first"), Value::Int(3)],
        "{session:?}"
    );
    assert_eq!(session.ran.stderr, "", "no lint: {session:?}");
    assert_eq!(session.ran.stdout, "", "{session:?}");
}

// --- Documentation ---

/// A driver named `greeter`, documenting what `input` gives.
#[cfg(feature = "docs")]
fn documented_driver(input: impl Fn() -> DocSetInput + Send + Sync + 'static) -> Driver {
    Driver::new().with_name("greeter").with_docs(input)
}

/// What `greeter` documents: the contained standard library, and `ext.greet`, documented by `greet_docs`.
#[cfg(feature = "docs")]
fn greeter_input(greet_docs: &str) -> DocSetInput {
    let greet = MarkdownSource::new("greet", "the greet docs", greet_docs.to_string());
    DocSetInput::new()
        .with_stdlib(&Stdlib::contained(StdlibConfig::default()))
        .with_extension(ModuleMarkdown::new(greet))
}

/// A directory named `name` in the tests' scratch directory, not yet existing.
#[cfg(feature = "docs")]
fn scratch_directory(name: &str) -> String {
    let path = scratch_path(name);
    let _ = fs::remove_dir_all(&path);
    path
}

#[cfg(feature = "docs")]
const GREET_DOCS: &str = r"# Greet

Greetings, with [`greeting`].

## `greeting`

A greeting.
";

#[cfg(feature = "docs")]
#[test]
fn docs_writes_the_book_of_what_with_docs_gives() {
    let output = scratch_directory("docs-book");
    let ran = run_configured(
        documented_driver(|| greeter_input(GREET_DOCS)),
        |_| {},
        &["docs", "-o", &output],
    );
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");
    assert_eq!(ran.stdout, "", "{ran:?}");
    let output = Path::new(&output);
    let summary =
        fs::read_to_string(output.join("src/SUMMARY.md")).expect("the book has a summary");
    for page in ["ext/greet.md", "std/math.md", "globals.md"] {
        assert!(
            summary.contains(page),
            "the summary lists {page}: {summary}"
        );
        assert!(output.join("src").join(page).is_file(), "{page} is written");
    }
    assert!(
        !summary.contains("std/fs.md"),
        "a module the input lacks is left out: {summary}"
    );
    let configuration =
        fs::read_to_string(output.join("book.toml")).expect("the book has a configuration");
    assert!(
        configuration.contains("title = \"Frost\""),
        "the book is titled for the language, not for the program embedding it: {configuration}"
    );
}

/// A page about the `greeter` program, linking to `ext.greet` and to a section of its page under it.
#[cfg(feature = "docs")]
const RUNNING_PAGE: &str = r"# Running greeter

How `greeter` runs a script, with [`ext.greet`] at hand, and [its arguments](frost:host.running.arguments#order).
";

/// The page under `running`.
#[cfg(feature = "docs")]
const ARGUMENTS_PAGE: &str = r"# Arguments

What a script is given.

## Order

As written.
";

/// The host pages of `greeter`: `running`, and `running.arguments` under it.
#[cfg(feature = "docs")]
fn greeter_pages() -> Vec<MarkdownSource> {
    vec![
        MarkdownSource::new("running", "the running page", RUNNING_PAGE),
        MarkdownSource::new("running.arguments", "the arguments page", ARGUMENTS_PAGE),
    ]
}

/// What `greeter` documents, its host pages included.
#[cfg(feature = "docs")]
fn greeter_with_pages() -> DocSetInput {
    greeter_input(GREET_DOCS).with_host_pages(greeter_pages())
}

#[cfg(feature = "docs")]
#[test]
fn docs_writes_the_host_pages_under_the_program_s_name() {
    let output = scratch_directory("docs-host-pages");
    let driver = documented_driver(greeter_with_pages);
    let ran = run_configured(driver, |_| {}, &["docs", "-o", &output]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");
    let output = Path::new(&output);
    let summary =
        fs::read_to_string(output.join("src/SUMMARY.md")).expect("the book has a summary");
    let Some((_, program_part)) = summary.split_once("\n# greeter\n") else {
        panic!("the host pages' part is headed by the program's name: {summary}");
    };
    let program_part = program_part
        .split_once("\n# ")
        .map_or(program_part, |(part, _)| part);
    assert_eq!(
        program_part.trim(),
        "- [Running greeter](program/running.md)\n    - [Arguments](program/running/arguments.md)",
        "the part lists the pages in order, nesting the one under the other: {summary}"
    );
    assert!(
        summary.find("\n# greeter\n") > summary.find("\n# Language reference\n")
            && summary.find("\n# greeter\n") < summary.find("\n# Standard library\n"),
        "the part follows the language reference and precedes the standard library: {summary}"
    );
    let running = fs::read_to_string(output.join("src/program/running.md"))
        .expect("the page is written under `program/`");
    assert!(
        running.contains("[`ext.greet`](../ext/greet.md)")
            && running.contains("[its arguments](running/arguments.md#section.order)"),
        "the page's links lead within the book: {running}"
    );
    assert!(
        output.join("src/program/running/arguments.md").is_file(),
        "the page under another is written beneath it"
    );
}

#[cfg(feature = "docs")]
#[test]
fn docs_with_host_pages_that_do_not_build_fail_and_write_nothing() {
    let output = scratch_directory("docs-host-pages-broken");
    // `running.arguments` comes before its parent.
    let driver = documented_driver(|| {
        greeter_input(GREET_DOCS).with_host_pages(greeter_pages().into_iter().rev())
    });
    let ran = run_configured(driver, |_| {}, &["docs", "-o", &output]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.starts_with("error: ") && ran.stderr.contains("`host.running.arguments`"),
        "the failure names the misplaced page: {ran:?}"
    );
    assert!(!Path::new(&output).exists(), "nothing is written");
}

#[test]
fn what_to_document_is_gathered_only_for_the_docs_subcommand() {
    // Running a script never calls the function, whether or not the `docs` feature is on.
    let file = script("docs-gathered-lazily.frst", "print('ran')");
    let driver =
        Driver::new().with_docs(|| -> DocSetInput { panic!("running a script gathers no docs") });
    let ran = run_configured(driver, |_| {}, &[&file]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stdout, "ran\n", "{ran:?}");
}

#[cfg(feature = "docs")]
#[test]
fn docs_makes_no_importer_and_runs_no_example() {
    let output = scratch_directory("docs-no-importer");
    // An example the documentation's checks would fail: building the documentation never runs it.
    let page = MarkdownSource::new(
        "sums",
        "the sums page",
        r"# Sums

Adding numbers.

```frost
1 + 1
#= {result: 3}
```
",
    );
    let driver = Driver::new()
        .with_importer_for(|_| panic!("the docs subcommand makes no importer"))
        .with_docs(move || DocSetInput::new().with_host_pages([page.clone()]));
    let ran = run_configured(driver, |_| {}, &["docs", "-o", &output]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");
    assert!(
        Path::new(&output).join("src/program/sums.md").is_file(),
        "the page is written: {ran:?}"
    );
}

#[cfg(not(feature = "docs"))]
#[test]
fn without_the_docs_feature_there_is_no_docs_subcommand() {
    let help = run(&["--help"]);
    assert!(!help.stdout.contains("docs"), "{}", help.stdout);
}

#[cfg(feature = "docs")]
#[test]
fn docs_that_do_not_build_fail_and_write_nothing() {
    let output = scratch_directory("docs-broken");
    let broken = r"# Greet

Greetings, with [`farewell`].
";
    let driver = documented_driver(move || greeter_input(broken));
    let ran = run_configured(driver, |_| {}, &["docs", "-o", &output]);
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.starts_with("error: ") && ran.stderr.contains("farewell"),
        "the failure names the broken link: {ran:?}"
    );
    assert!(!Path::new(&output).exists(), "nothing is written");
}

#[cfg(feature = "docs")]
#[test]
fn docs_documents_the_language_alone_by_default() {
    let output = scratch_directory("docs-default");
    let ran = run_configured(Driver::new(), |_| {}, &["docs", "-o", &output]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    let summary = fs::read_to_string(Path::new(&output).join("src/SUMMARY.md"))
        .expect("the book has a summary");
    for page in ["](intro/", "](lang/", "](globals.md)"] {
        assert!(
            summary.contains(page),
            "the book holds the language's documentation, linking `{page}`: {summary}"
        );
    }
    for part in ["](std/", "](ext/", "](program/", "](host/"] {
        assert!(
            !summary.contains(part),
            "without `with_docs`, the book documents no module and no host page, but links `{part}`: {summary}"
        );
    }
}

#[cfg(feature = "docs")]
#[test]
fn docs_needs_an_output() {
    let ran = run_configured(documented_driver(greeter_with_pages), |_| {}, &["docs"]);
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.contains("--output"), "{ran:?}");
}

#[cfg(feature = "docs")]
#[test]
fn docs_into_an_unwritable_directory_is_a_usage_error() {
    // A directory cannot be made beneath a file.
    let file = script("docs-in-the-way", "");
    let output = format!("{file}/book");
    let ran = run_configured(
        documented_driver(greeter_with_pages),
        |_| {},
        &["docs", "-o", &output],
    );
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.starts_with("error: cannot write "), "{ran:?}");
}

#[cfg(feature = "docs")]
#[test]
fn help_lists_docs() {
    let ran = run(&["--help"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert!(ran.stdout.contains("docs"), "{}", ran.stdout);
}

/// Every file under the directory `root`, by its path relative to `root`, with its contents.
#[cfg(feature = "docs")]
fn files_under(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(&directory).expect("the directory can be read") {
            let path = entry.expect("the directory entry can be read").path();
            if path.is_dir() {
                directories.push(path);
            } else {
                let contents = fs::read(&path).expect("the file can be read");
                let relative = path.strip_prefix(root).expect("the file is under the root");
                files.insert(relative.to_path_buf(), contents);
            }
        }
    }
    files
}

#[cfg(feature = "docs")]
#[test]
fn docs_format_book_writes_the_book_as_the_default_does() {
    let by_default = scratch_directory("docs-format-default");
    let as_book = scratch_directory("docs-format-book");
    for args in [
        ["docs", "-o", &by_default].as_slice(),
        ["docs", "--format", "book", "-o", &as_book].as_slice(),
    ] {
        let driver = documented_driver(greeter_with_pages);
        let ran = run_configured(driver, |_| {}, args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.stderr, "", "{args:?}: {ran:?}");
        assert_eq!(ran.stdout, "", "{args:?}: {ran:?}");
    }
    let by_default = files_under(Path::new(&by_default));
    let as_book = files_under(Path::new(&as_book));
    assert!(
        by_default.contains_key(Path::new("src/SUMMARY.md")),
        "the default writes a book: {:?}",
        by_default.keys()
    );
    assert_eq!(
        as_book.keys().collect::<Vec<_>>(),
        by_default.keys().collect::<Vec<_>>(),
        "`--format book` writes the files the default does"
    );
    for (path, contents) in &by_default {
        assert!(
            as_book[path] == *contents,
            "`--format book` writes {} as the default does",
            path.display()
        );
    }
}

#[cfg(feature = "docs")]
#[test]
fn docs_format_frost_writes_a_module_exporting_the_set_s_frost_form() {
    let output = scratch_path("docs-format-frost.frst");
    // The module replaces whatever the file held, here something that does not compile.
    fs::write(&output, "def broken = (").unwrap();
    let driver = documented_driver(greeter_with_pages);
    let ran = run_configured(
        driver,
        |_| {},
        &["docs", "--format", "frost", "-o", &output],
    );
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");
    assert_eq!(ran.stdout, "", "{ran:?}");

    // The set of what the driver documents. What the module holds, and its shape, are frostlang-doc's to test.
    let set =
        frostlang_doc::DocSet::build(&greeter_with_pages()).expect("the documentation builds");
    let written = fs::read_to_string(&output).expect("the module is written");
    assert!(
        written == frostlang_doc::frost_module::render(&set),
        "the file holds the Frost-data backend's module of the set, and nothing of what it held: {}",
        &written[..written.len().min(200)]
    );
}

#[cfg(feature = "docs")]
#[test]
fn docs_short_format_option_is_format() {
    let long = scratch_path("docs-format-long.frst");
    let short = scratch_path("docs-format-short.frst");
    for args in [
        ["docs", "--format", "frost", "-o", &long],
        ["docs", "-f", "frost", "-o", &short],
    ] {
        let driver = documented_driver(greeter_with_pages);
        let ran = run_configured(driver, |_| {}, &args);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {ran:?}");
        assert_eq!(ran.stderr, "", "{args:?}: {ran:?}");
        assert_eq!(ran.stdout, "", "{args:?}: {ran:?}");
    }
    let long = fs::read_to_string(&long).expect("`--format frost` writes the module");
    let short = fs::read_to_string(&short).expect("`-f frost` writes the module");
    assert!(
        short == long,
        "`-f frost` writes the module `--format frost` does"
    );
}

#[cfg(feature = "docs")]
#[test]
fn docs_format_frost_with_documentation_that_does_not_build_fails_and_writes_nothing() {
    let output = scratch_path("docs-format-frost-broken.frst");
    // `running.arguments` comes before its parent.
    let driver = documented_driver(|| {
        greeter_input(GREET_DOCS).with_host_pages(greeter_pages().into_iter().rev())
    });
    let ran = run_configured(
        driver,
        |_| {},
        &["docs", "--format", "frost", "-o", &output],
    );
    assert_eq!(ran.exit, Exit::Failed, "{ran:?}");
    assert!(
        ran.stderr.starts_with("error: ") && ran.stderr.contains("`host.running.arguments`"),
        "the failure names the misplaced page: {ran:?}"
    );
    assert!(!Path::new(&output).exists(), "nothing is written");
}

#[cfg(feature = "docs")]
#[test]
fn docs_format_frost_to_an_unwritable_file_is_a_usage_error() {
    // A file cannot be made beneath a file.
    let file = script("docs-format-frost-in-the-way", "");
    let output = format!("{file}/docs.frst");
    let ran = run_configured(
        documented_driver(greeter_with_pages),
        |_| {},
        &["docs", "--format", "frost", "-o", &output],
    );
    assert_eq!(ran.exit, Exit::UsageError, "{ran:?}");
    assert!(ran.stderr.starts_with("error: cannot write "), "{ran:?}");
}

#[cfg(feature = "docs")]
#[test]
fn docs_with_an_unknown_format_is_a_usage_error() {
    for format in ["html", ""] {
        let output = scratch_directory("docs-format-unknown");
        let ran = run_configured(
            documented_driver(greeter_with_pages),
            |_| {},
            &["docs", "--format", format, "-o", &output],
        );
        assert_eq!(ran.exit, Exit::UsageError, "{format:?}: {ran:?}");
        assert!(ran.stderr.contains("--format"), "{format:?}: {ran:?}");
        assert!(
            !Path::new(&output).exists(),
            "{format:?}: nothing is written"
        );
    }
}

#[cfg(feature = "docs")]
#[test]
fn docs_help_describes_format() {
    let ran = run(&["docs", "--help"]);
    assert_eq!(ran.exit, Exit::Success, "{ran:?}");
    for text in [
        "-f, --format <FORMAT>",
        "[default: book]",
        "book:",
        "frost:",
    ] {
        assert!(
            ran.stdout.contains(text),
            "the help shows {text:?}: {}",
            ran.stdout
        );
    }
}
