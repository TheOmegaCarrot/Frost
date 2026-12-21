//! A complete Frost command-line interface, built around your configuration.
//!
//! A [`Driver`] holds what a Frost program runs with: the [`Importer`] that
//! decides what it may import, the [`VmRuntimeConfiguration`] that bounds it,
//! and the optimizations it compiles with by default. It also holds how
//! interactive sessions start, in [`ReplSettings`].
//! [`Driver::run`] then parses a command line and carries it out.
//!
//! A script run from the command line gets `args`, an Array of Strings:
//! the script as the command line named it, then the arguments after it.
//! Code given with `-e` is named `-e`, and a script read from standard input
//! `-`.
//!
//! ```no_run
//! use frostlang_driver::{Driver, Exit};
//!
//! fn main() -> Exit {
//!     Driver::new()
//!         .with_name("my-frost")
//!         .with_version(env!("CARGO_PKG_VERSION"))
//!         .run_from_env()
//! }
//! ```
//!
//! # Features
//!
//! - `docs` (on by default): the `docs` subcommand, which writes the
//!   documentation of the language, and whatever else
//!   [`Driver::with_docs`] gives, as a book, or with `--format frost` as a
//!   Frost module holding it as data (see
//!   [`frost_module::render`](frostlang_doc::frost_module::render)). It
//!   compiles that documentation into the build; see [`frostlang::docs`].
//! - `graphical-diagnostics` (off by default): draw compile errors as source
//!   snippets with their labels, in color at a terminal, rather than narrating
//!   them as plain text. A command-line interface for people almost certainly
//!   wants it.

mod cli;
mod fatal;
mod repl;

pub use repl::ReplSettings;

use std::ffi::OsString;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process::{ExitCode, Termination};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use clap::FromArgMatches;
use frostlang::bytecode;
use frostlang::compile::{
    CompilerOptions, Diagnostic, Diagnostics, OptimizationOptions, ParseLimits, compile_in_scope,
};
use frostlang::image::{self, ImageError};
use frostlang::{
    AbortReason, DocSetInput, FrostError, Importer, MissingCaptures, RunErrorKind, Value, Vm,
    VmRuntimeConfiguration, WellFormedProgram,
};
use frostlang_parse::parse_program_with_limits;
use frostlang_repl::{Frontend, LineFrontend, Repl, check_name};

#[cfg(feature = "docs")]
use cli::DocsFormat;
use cli::{Action, Cli, Color, Script};

/// The name a script's arguments are bound to.
const ARGS: &str = "args";

/// A Frost command-line interface: configure it, then [`run`](Self::run) a
/// command line.
///
/// A script's printed output goes to the `stdout` given to [`run`](Self::run),
/// as do help and version text; errors and diagnostics go to its `stderr`.
/// An interactive session shows its results and failures on its
/// [`Frontend`] instead (see [`ReplSettings`]).
#[derive(Debug, Clone)]
pub struct Driver {
    name: String,
    version: String,
    importer: ImporterFor,
    configuration: VmRuntimeConfiguration,
    optimization: OptimizationOptions,
    parse_limits: ParseLimits,
    repl: ReplSettings,
    // Read only by the `docs` subcommand.
    docs: DocsFor,
}

impl Default for Driver {
    fn default() -> Self {
        Self::new()
    }
}

impl Driver {
    /// A driver named `frost`, with nothing importable, the default
    /// [`VmRuntimeConfiguration`], every optimization on, the default
    /// [`ParseLimits`], and the default [`ReplSettings`].
    pub fn new() -> Self {
        Self {
            name: "frost".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            importer: ImporterFor::fixed(Arc::default()),
            configuration: VmRuntimeConfiguration::default(),
            optimization: OptimizationOptions::ALL,
            parse_limits: ParseLimits::new(),
            repl: ReplSettings::new(),
            docs: DocsFor(Arc::new(DocSetInput::new)),
        }
    }

    /// Set how interactive sessions start.
    pub fn with_repl(mut self, settings: ReplSettings) -> Self {
        self.repl = settings;
        self
    }

    /// Set the name shown in help and usage messages, and the title of the
    /// book the `docs` subcommand writes, where it also heads the part
    /// holding the host's pages (see [`with_docs`](Self::with_docs)).
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Set the function giving what the `docs` subcommand documents, in
    /// either format: the modules a script may import, say, and pages about
    /// this program. It is called only when documentation is asked for. The
    /// default gives [`DocSetInput::new`]: the language alone.
    ///
    /// The documentation is what this function gives, and nothing ties it to
    /// the importer: a module installed but left out here is not documented,
    /// and the subcommand reports nothing about it. Without
    /// [`DocSetInput::with_stdlib`], links into the standard library render as
    /// text. Keeping the two in step is the host's concern.
    ///
    /// Without the `docs` feature, there is no `docs` subcommand, and the
    /// function is never called.
    pub fn with_docs(mut self, input: impl Fn() -> DocSetInput + Send + Sync + 'static) -> Self {
        self.docs = DocsFor(Arc::new(input));
        self
    }

    /// Set the version `--version` reports.
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    /// Set what scripts may import, the same for every script.
    pub fn with_importer(mut self, importer: Arc<Importer>) -> Self {
        self.importer = ImporterFor::fixed(importer);
        self
    }

    /// Set what scripts may import, chosen for each command line: `importer` is
    /// given the path of the script file to run, as the command line names it,
    /// or `None` when there is none, as for a script from standard input or
    /// `-e`, or an interactive session.
    /// Replaces an importer set with [`with_importer`](Self::with_importer).
    pub fn with_importer_for(
        mut self,
        importer: impl Fn(Option<&Path>) -> Arc<Importer> + Send + Sync + 'static,
    ) -> Self {
        self.importer = ImporterFor(Arc::new(importer));
        self
    }

    /// Set the configuration every script runs under. Its
    /// [`print_sink`](VmRuntimeConfiguration::print_sink) is replaced by the
    /// `stdout` given to [`run`](Self::run).
    pub fn with_configuration(mut self, configuration: VmRuntimeConfiguration) -> Self {
        self.configuration = configuration;
        self
    }

    /// Set the optimizations scripts compile with before the command line's
    /// `-O` changes them.
    pub fn with_optimization(mut self, optimization: OptimizationOptions) -> Self {
        self.optimization = optimization;
        self
    }

    /// Set how deeply scripts may nest.
    pub fn with_parse_limits(mut self, limits: ParseLimits) -> Self {
        self.parse_limits = limits;
        self
    }

    /// Carry out the command line `args`, whose first item is the program name,
    /// as a process's arguments are.
    ///
    /// A script named `-` is read from `stdin`, as is the script when there are
    /// no arguments: `stdin` is taken not to be a terminal, so no arguments
    /// never start an interactive session. A script's printed output, and help
    /// and version text, go to `stdout`; errors and diagnostics go to `stderr`.
    /// Both are flushed before this returns. Neither is taken to be a
    /// terminal, so `--color auto` writes no color.
    ///
    /// A script that calls `fatal` ends this with [`Exit::Fatal`], holding the
    /// value it gave `fatal`, for the caller to report: returned from `main`,
    /// `Exit` reports it by its `Termination`.
    pub fn run<I, T>(
        &self,
        args: I,
        stdin: impl Read,
        stdout: impl Write + Send + 'static,
        stderr: impl Write + Send + 'static,
    ) -> Exit
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let terminals = Terminals {
            stdin: false,
            stdout: false,
            stderr: false,
        };
        self.run_on(args, stdin, stdout, stderr, terminals)
    }

    /// [`run`](Self::run) the process's own command line, with its standard
    /// input, output, and error. No arguments start an interactive session if
    /// standard input is a terminal. `--color auto` colors whichever of
    /// standard output and error is a terminal.
    pub fn run_from_env(&self) -> Exit {
        let terminals = Terminals {
            stdin: io::stdin().is_terminal(),
            stdout: io::stdout().is_terminal(),
            stderr: io::stderr().is_terminal(),
        };
        self.run_on(
            std::env::args_os(),
            io::stdin(),
            io::stdout(),
            io::stderr(),
            terminals,
        )
    }

    fn run_on<I, T>(
        &self,
        args: I,
        mut stdin: impl Read,
        stdout: impl Write + Send + 'static,
        mut stderr: impl Write + Send + 'static,
        terminals: Terminals,
    ) -> Exit
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        // Shared by the print sink and the driver's own output.
        let stdout = Arc::new(Mutex::new(stdout));
        let exit = self.carry_out(args, &mut stdin, &stdout, &mut stderr, terminals);
        let _ = lock(&stdout).flush();
        let _ = stderr.flush();
        exit
    }

    fn carry_out<I, T, W>(
        &self,
        args: I,
        stdin: &mut dyn Read,
        stdout: &Arc<Mutex<W>>,
        stderr: &mut dyn Write,
        terminals: Terminals,
    ) -> Exit
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
        W: Write + Send + 'static,
    {
        let cli = match cli::command(&self.name, &self.version, self.optimization)
            .try_get_matches_from(args)
            .and_then(|matches| Cli::from_arg_matches(&matches))
        {
            Ok(cli) => cli,
            Err(error) => {
                let text = error.render().to_string();
                return if error.use_stderr() {
                    write_out(stderr, &text);
                    Exit::UsageError
                } else {
                    write_out(&mut *lock(stdout), &text);
                    Exit::Success
                };
            }
        };

        let optimization = match cli.options.optimization(self.optimization) {
            Ok(optimization) => optimization,
            Err(invalid) => return usage_error(stderr, &invalid.to_string()),
        };
        let (color, unicode, no_args) =
            (cli.options.color, !cli.options.ascii, cli.options.no_args);
        let action = match cli.action() {
            Ok(action) => action,
            Err(message) => return usage_error(stderr, &message),
        };
        // Documentation is built from what `with_docs` gives alone: no importer is made, and no script runs.
        #[cfg(feature = "docs")]
        if let Action::Docs { format, output } = &action {
            return self.write_docs(*format, output, stderr);
        }
        let printed = Arc::clone(stdout);
        let print_sink = move |text: &str| {
            let _ = writeln!(lock(&printed), "{text}");
        };
        let script_file = match &action {
            Action::Run {
                script: Script::File(path),
                ..
            } => Some(path.as_path()),
            _ => None,
        };
        let importer = (self.importer.0)(script_file);
        let session = Session {
            importer: &importer,
            configuration: self
                .configuration
                .clone()
                .with_print_sink(Arc::new(print_sink)),
            options: CompilerOptions::new()
                .with_optimization(optimization)
                .with_parse_limits(self.parse_limits),
            no_args,
            color,
            unicode,
            terminals,
            stdin,
            stderr,
        };
        let mut stdout = Shared(Arc::clone(stdout));
        match action {
            Action::Run { script, args } => session.run_file(&script, args),
            Action::Eval { code, args } => session.run_source("<eval>", "-e", &code, args),
            Action::Check { script, scope } => session.check_file(&script, &scope),
            Action::Compile { script, output } => session.compile_file(&script, &output),
            Action::Repl { basic, no_config } => session.run_repl(&self.repl, basic, !no_config),
            Action::List { script, scope } => session.list_file(&script, &scope, &mut stdout),
            Action::Ast(script) => session.show_ast(&script, &mut stdout),
            #[cfg(feature = "docs")]
            Action::Docs { .. } => {
                unreachable!("documentation is written before an importer is made")
            }
            Action::Nothing if terminals.stdin => session.run_repl(&self.repl, false, true),
            Action::Nothing => session.run_file(&Script::Stdin, Vec::new()),
        }
    }

    /// Writes the documentation [`with_docs`](Self::with_docs) gives to `output` in `format`:
    /// as a book titled by the program's name, into the directory `output`, or as a Frost module, to the file `output`.
    #[cfg(feature = "docs")]
    fn write_docs(&self, format: DocsFormat, output: &Path, stderr: &mut dyn Write) -> Exit {
        let set = match frostlang_doc::DocSet::build(&(self.docs.0)()) {
            Ok(set) => set,
            Err(error) => {
                write_out(stderr, &format!("error: {error}\n"));
                return Exit::Failed;
            }
        };
        let written = match format {
            DocsFormat::Book => {
                frostlang_doc::mdbook::render(&set, &self.name, &self.name).write_to(output)
            }
            DocsFormat::Frost => fs::write(output, frostlang_doc::frost_module::render(&set)),
        };
        match written {
            Ok(()) => Exit::Success,
            Err(error) => usage_error(
                stderr,
                &format!("cannot write {}: {error}", output.display()),
            ),
        }
    }
}

/// Lock `mutex`, even if a panic while it was held poisoned it: a writer left
/// mid-write is still fit to write to.
fn lock<W>(mutex: &Mutex<W>) -> MutexGuard<'_, W> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A writer shared with the print sink, locked for each write so the two
/// interleave in order.
struct Shared<W>(Arc<Mutex<W>>);

impl<W: Write> Write for Shared<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        lock(&self.0).write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        lock(&self.0).flush()
    }
}

/// How a [`Driver`] run ended, and so the process's exit status.
/// Return it from `main` to exit with that status.
#[derive(Debug, Clone, PartialEq)]
pub enum Exit {
    /// Everything asked for was done. Exit status 0.
    Success,
    /// What was asked for failed: the script did not compile, or raised an
    /// error; or the documentation the `docs` subcommand writes does not
    /// build. Exit status 1.
    Failed,
    /// The command line was invalid; a file or standard input could not be
    /// read, a file could not be written or loaded as an image; or an
    /// interactive session's frontend failed. Exit status 2.
    UsageError,
    /// The script called `fatal` with this value, of any type. Returned from
    /// `main`, it ends the process as `Exit`'s `Termination` describes; a
    /// caller may match on it to interpret the value itself.
    Fatal(Value),
}

impl Exit {
    /// The process exit status this stands for; for a `Fatal`, as its
    /// `Termination` says.
    pub fn code(&self) -> u8 {
        match self {
            Exit::Success => 0,
            Exit::Failed => 1,
            Exit::UsageError => 2,
            Exit::Fatal(value) => fatal::code(value).get(),
        }
    }
}

/// Exits with [`code`](Exit::code). A `Fatal` first prints to standard error by
/// the value the script gave `fatal`:
///
/// - A String is printed as the message, and the exit status is 1.
/// - A Map whose only keys are `message` and `code`: `message`, a String, is
///   printed if present, else nothing is; `code`, an Int from 1 to 255, is the
///   exit status, 1 if absent.
/// - Anything else is printed in its debug form, and the exit status is 1,
///   with a line saying why when `code` is the problem. So a mistake, such as
///   a misspelled key, shows rather than ending silently.
///
/// A message is printed as given, followed by a newline unless it ends with
/// one.
impl Termination for Exit {
    fn report(self) -> ExitCode {
        if let Exit::Fatal(value) = &self {
            fatal::print(value);
        }
        ExitCode::from(self.code())
    }
}

/// Chooses the importer for a command line from the path of its script file.
#[derive(Clone)]
struct ImporterFor(Arc<ChooseImporter>);

type ChooseImporter = dyn Fn(Option<&Path>) -> Arc<Importer> + Send + Sync;

impl ImporterFor {
    /// `importer`, whatever the script.
    fn fixed(importer: Arc<Importer>) -> Self {
        Self(Arc::new(move |_| Arc::clone(&importer)))
    }
}

impl std::fmt::Debug for ImporterFor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ImporterFor(..)")
    }
}

/// What the `docs` subcommand documents, gathered only when it runs (see [`Driver::with_docs`]).
#[derive(Clone)]
#[cfg_attr(
    not(feature = "docs"),
    expect(dead_code, reason = "read only by the `docs` subcommand")
)]
struct DocsFor(Arc<GatherDocs>);

type GatherDocs = dyn Fn() -> DocSetInput + Send + Sync;

impl std::fmt::Debug for DocsFor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocsFor(..)")
    }
}

/// Which of a run's standard streams are terminals.
#[derive(Debug, Clone, Copy)]
struct Terminals {
    stdin: bool,
    stdout: bool,
    stderr: bool,
}

/// One command line being carried out.
struct Session<'a> {
    importer: &'a Arc<Importer>,
    configuration: VmRuntimeConfiguration,
    options: CompilerOptions,
    no_args: bool,
    color: Color,
    /// Whether to draw with Unicode rather than ASCII alone.
    unicode: bool,
    terminals: Terminals,
    stdin: &'a mut dyn Read,
    stderr: &'a mut dyn Write,
}

impl Session<'_> {
    fn run_file(mut self, script: &Script, args: Vec<String>) -> Exit {
        let contents = match self.read(script) {
            Ok(contents) => contents,
            Err(exit) => return exit,
        };
        if image::is_image(&contents) {
            return match image::decode(&contents) {
                // The user chose to run this image; see `Command::Run`.
                Ok(program) => self.run_program(
                    &name(script),
                    program.assert_well_formed(),
                    &invoked_as(script),
                    args,
                ),
                Err(error) => {
                    let message = format!("cannot run {}: {}", name(script), unloadable(&error));
                    self.usage_error(&message)
                }
            };
        }
        match self.source(script, contents) {
            Ok(source) => self.run_source(&name(script), &invoked_as(script), &source, args),
            Err(exit) => exit,
        }
    }

    fn check_file(mut self, script: &Script, scope: &[String]) -> Exit {
        let source = match self
            .check_scope(scope)
            .and_then(|()| self.read_source(script))
        {
            Ok(source) => source,
            Err(exit) => return exit,
        };
        match self.compile_in(&name(script), &source, scope) {
            Ok(_) => Exit::Success,
            Err(exit) => exit,
        }
    }

    fn compile_file(mut self, script: &Script, output: &std::path::Path) -> Exit {
        let program = match self
            .read_source(script)
            .and_then(|source| self.compile(&name(script), &source))
        {
            Ok(program) => program,
            Err(exit) => return exit,
        };
        match fs::write(output, image::encode(&program)) {
            Ok(()) => Exit::Success,
            Err(error) => self.usage_error(&format!("cannot write {}: {error}", output.display())),
        }
    }

    fn list_file(mut self, script: &Script, scope: &[String], output: &mut dyn Write) -> Exit {
        let contents = match self.check_scope(scope).and_then(|()| self.read(script)) {
            Ok(contents) => contents,
            Err(exit) => return exit,
        };
        let function = if image::is_image(&contents) {
            if !scope.is_empty() {
                let message = format!(
                    "cannot list {} with `--scope`: it is a compiled image",
                    name(script)
                );
                return self.usage_error(&message);
            }
            match image::decode(&contents) {
                Ok(program) => bytecode::program_function(&program).clone(),
                Err(error) => {
                    let message = format!("cannot list {}: {}", name(script), unloadable(&error));
                    return self.usage_error(&message);
                }
            }
        } else {
            // A listing is for inspecting the code, so it shows debug info.
            self.options = self.options.with_debug_info(true);
            let program = match self
                .source(script, contents)
                .and_then(|source| self.compile_in(&name(script), &source, scope))
            {
                Ok(program) => program,
                Err(exit) => return exit,
            };
            // A listing shows the code, not the values it closes over.
            let closure = program
                .close_with(|_| Some(Value::Null))
                .expect("every capture is given a value");
            bytecode::closure_function(&closure).clone()
        };
        let color = self.colors(self.terminals.stdout);
        match write!(output, "{}", function.disassemble().with_color(color)) {
            Ok(()) => Exit::Success,
            Err(error) => self.usage_error(&format!("cannot write the listing: {error}")),
        }
    }

    fn show_ast(mut self, script: &Script, output: &mut dyn Write) -> Exit {
        let source = match self.read_source(script) {
            Ok(source) => source,
            Err(exit) => return exit,
        };
        let filename = name(script);
        let program = match parse_program_with_limits(&filename, &source, self.options.parse_limits)
        {
            Ok(program) => program,
            Err(error) => {
                let diagnostic = Diagnostic::from_parse_error(&error, &filename, &source);
                return self.report_diagnostics(&Diagnostics::from(diagnostic));
            }
        };
        let tree = program
            .display_tree(&source)
            .with_unicode(self.unicode)
            .with_color(self.colors(self.terminals.stdout));
        match write!(output, "{tree}") {
            Ok(()) => Exit::Success,
            Err(error) => self.usage_error(&format!("cannot write the tree: {error}")),
        }
    }

    /// Run a session on the frontend `settings` give, or, if they give none,
    /// on a [`LineFrontend`] if `basic` is true, else on the default. It reads
    /// the config file `settings` name only if `config` is true.
    fn run_repl(mut self, settings: &ReplSettings, basic: bool, config: bool) -> Exit {
        // A terminal frontend paints both streams.
        let color = self.colors(self.terminals.stdout && self.terminals.stderr);
        let repl = Repl::new()
            .with_configuration(self.configuration.clone())
            .with_importer(Arc::clone(self.importer))
            .with_optimization(self.options.optimization_options)
            .with_parse_limits(self.options.parse_limits);
        let default_frontend = || -> Box<dyn Frontend> {
            if basic {
                Box::new(LineFrontend::stdin())
            } else {
                frostlang_repl::default_frontend(color, self.unicode)
            }
        };
        let (mut frontend, mut repl) = settings.start(repl, default_frontend, config);
        match repl.run(&mut *frontend) {
            Ok(()) => Exit::Success,
            Err(error) => self.usage_error(&format!("the session ended: {error}")),
        }
    }

    fn run_source(
        mut self,
        filename: &str,
        invoked_as: &str,
        source: &str,
        args: Vec<String>,
    ) -> Exit {
        match self.compile(filename, source) {
            Ok(program) => self.run_program(filename, program, invoked_as, args),
            Err(exit) => exit,
        }
    }

    /// Run `program` as the command line named it, `invoked_as`, with `args`
    /// after it, naming it `filename` in messages.
    fn run_program(
        mut self,
        filename: &str,
        program: WellFormedProgram,
        invoked_as: &str,
        args: Vec<String>,
    ) -> Exit {
        if self.no_args && !args.is_empty() {
            return self.usage_error("`--no-args` takes no arguments for the script");
        }
        // An image a host compiled may capture names a run cannot supply.
        let closure = match close(program, invoked_as, args) {
            Ok(closure) => closure,
            Err(missing) => {
                let message = format!("cannot run {filename}: {}", unsupplied(missing));
                return self.usage_error(&message);
            }
        };
        let outcome = Vm::factory()
            .configuration(self.configuration.clone())
            .with_importer(Arc::clone(self.importer))
            .build(closure)
            .run();
        match outcome {
            Ok(_) => Exit::Success,
            Err(failure) if failure.kind() == RunErrorKind::Aborted(AbortReason::Fatal) => {
                Exit::Fatal(failure.into_error().into_value())
            }
            Err(failure) => self.report_error(&failure.into_error()),
        }
    }

    /// The exit for the first name in `scope` that source cannot refer to, and
    /// so could never capture, if there is one.
    fn check_scope(&mut self, scope: &[String]) -> Result<(), Exit> {
        scope
            .iter()
            .try_for_each(|name| check_name(name))
            .map_err(|invalid| self.usage_error(&format!("`--scope`: {invalid}")))
    }

    /// The program `source` compiles to, with `args` in scope unless
    /// `--no-args` says otherwise, or the exit for its diagnostics.
    fn compile(&mut self, filename: &str, source: &str) -> Result<WellFormedProgram, Exit> {
        self.compile_in(filename, source, &[])
    }

    /// [`compile`](Self::compile), with `scope`'s names in scope too.
    fn compile_in(
        &mut self,
        filename: &str,
        source: &str,
        scope: &[String],
    ) -> Result<WellFormedProgram, Exit> {
        let args: &[&str] = if self.no_args { &[] } else { &[ARGS] };
        let names: Vec<&str> = args
            .iter()
            .copied()
            .chain(scope.iter().map(String::as_str))
            .collect();
        match compile_in_scope(filename, source, self.options, &names) {
            Ok(output) => {
                if !output.lints.is_empty() {
                    let rendered = self.render_diagnostics(&output.lints);
                    write_out(self.stderr, &rendered);
                }
                Ok(output.code)
            }
            Err(errors) => Err(self.report_diagnostics(&errors)),
        }
    }

    /// Whether to color output to a stream, which is a terminal if `terminal`
    /// is true.
    fn colors(&self, terminal: bool) -> bool {
        match self.color {
            Color::Always => true,
            Color::Never => false,
            Color::Auto => {
                terminal && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
            }
        }
    }

    /// The contents of `script`, or the exit for failing to read it.
    fn read(&mut self, script: &Script) -> Result<Vec<u8>, Exit> {
        let contents = match script {
            Script::File(path) => fs::read(path),
            Script::Stdin => {
                let mut contents = Vec::new();
                self.stdin.read_to_end(&mut contents).map(|_| contents)
            }
        };
        contents
            .map_err(|error| self.usage_error(&format!("cannot read {}: {error}", name(script))))
    }

    /// The source of `script`, or the exit for failing to read it as source.
    fn read_source(&mut self, script: &Script) -> Result<String, Exit> {
        let contents = self.read(script)?;
        if image::is_image(&contents) {
            let message = format!("{} is a compiled image, not a script", name(script));
            return Err(self.usage_error(&message));
        }
        self.source(script, contents)
    }

    /// `contents`, read from `script`, as source.
    fn source(&mut self, script: &Script, contents: Vec<u8>) -> Result<String, Exit> {
        String::from_utf8(contents).map_err(|_| {
            self.usage_error(&format!(
                "cannot read {}: it is not UTF-8 text",
                name(script)
            ))
        })
    }

    fn usage_error(&mut self, message: &str) -> Exit {
        usage_error(self.stderr, message)
    }

    fn report_diagnostics(&mut self, errors: &Diagnostics) -> Exit {
        let rendered = self.render_diagnostics(errors);
        write_out(self.stderr, &rendered);
        Exit::Failed
    }

    /// `diagnostics` as they are written to standard error.
    fn render_diagnostics(&self, diagnostics: &Diagnostics) -> String {
        #[cfg(feature = "graphical-diagnostics")]
        match (self.unicode, self.colors(self.terminals.stderr)) {
            (true, true) => diagnostics.render_pretty(),
            (true, false) => diagnostics.render_unicode(),
            (false, true) => diagnostics.render_ascii(),
            (false, false) => diagnostics.render_plain(),
        }
        #[cfg(not(feature = "graphical-diagnostics"))]
        diagnostics.render_narrated()
    }

    fn report_error(&mut self, error: &FrostError) -> Exit {
        write_out(self.stderr, &format!("Error: {}\n", error.with_backtrace()));
        Exit::Failed
    }
}

/// Why a program capturing `missing` cannot run, as the end of a sentence
/// about it.
fn unsupplied(missing: MissingCaptures) -> String {
    let mut names = missing.names;
    names.sort_unstable();
    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    format!(
        "it captures {}, but a run supplies only `{ARGS}`",
        names.join(", ")
    )
}

/// Why an image cannot load, as the end of a sentence about it.
fn unloadable(error: &ImageError) -> String {
    match error {
        ImageError::VersionMismatch { found } => {
            format!("it was compiled by Frost {found}; compile it again with this Frost")
        }
        ImageError::Damaged => "it is damaged".to_string(),
        other => other.to_string(),
    }
}

/// How messages and diagnostics name `script`.
fn name(script: &Script) -> String {
    match script {
        Script::File(path) => path.to_string_lossy().into_owned(),
        Script::Stdin => "<stdin>".to_string(),
    }
}

/// How a script's `args` names `script`: as the command line did.
fn invoked_as(script: &Script) -> String {
    match script {
        Script::File(path) => path.to_string_lossy().into_owned(),
        Script::Stdin => "-".to_string(),
    }
}

/// `program`, ready to run with `invoked_as` then `args` as its `args`,
/// or the names it captures besides `args`.
fn close(
    program: WellFormedProgram,
    invoked_as: &str,
    args: Vec<String>,
) -> Result<Arc<frostlang::Closure>, MissingCaptures> {
    let args: Value = std::iter::once(invoked_as.to_string())
        .chain(args)
        .map(Value::from)
        .collect();
    program.close([(ARGS, args)])
}

/// Write `text` to `out`. A failure to write is ignored: there is nowhere
/// left to report it.
fn write_out(out: &mut dyn Write, text: &str) {
    let _ = out.write_all(text.as_bytes());
}

/// Report `message` to `stderr` as a usage error, and end with [`Exit::UsageError`].
fn usage_error(stderr: &mut dyn Write, message: &str) -> Exit {
    write_out(stderr, &format!("error: {message}\n"));
    Exit::UsageError
}
