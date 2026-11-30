//! Running the built `frost` as a process, in a scratch directory of its own.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// A script printing each element of its `args` on a line of its own.
pub(crate) const PRINT_ARGS: &str = r"
each(args, fn arg -> print(arg))
";

/// What one run of `frost` ended with.
#[derive(Debug)]
pub(crate) struct Ran {
    pub(crate) status: i32,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

impl Ran {
    /// Each line written to standard output.
    pub(crate) fn printed(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }
}

/// A scratch directory, removed when dropped, that `frost` runs in as its working directory.
pub(crate) struct Scratch(TempDir);

impl Scratch {
    pub(crate) fn new() -> Self {
        Self(tempfile::tempdir().expect("a scratch directory can be made"))
    }

    pub(crate) fn path(&self) -> &Path {
        self.0.path()
    }

    /// Write `contents` to the file at `path`, relative to this directory, making any directories on the way.
    pub(crate) fn write(&self, path: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let full = self.path().join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("the scratch directories can be made");
        }
        fs::write(&full, contents).expect("a scratch file can be written");
        full
    }

    /// The command line `frost args`, run in this directory.
    /// `FROST_MODULE_PATH` is cleared, so the developer's own does not reach the tests.
    pub(crate) fn frost(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_frost"));
        command
            .args(args)
            .current_dir(self.path())
            .env_remove("FROST_MODULE_PATH");
        command
    }

    /// Run `frost args` in this directory with nothing on standard input.
    pub(crate) fn run(&self, args: &[&str]) -> Ran {
        finish(&mut self.frost(args), "")
    }

    /// Run `frost args` in this directory with `stdin` on a pipe for standard input.
    pub(crate) fn run_fed(&self, stdin: &str, args: &[&str]) -> Ran {
        finish(&mut self.frost(args), stdin)
    }
}

/// Run `command`, which runs `frost`, with `stdin` on a pipe for standard input.
pub(crate) fn finish(command: &mut Command, stdin: &str) -> Ran {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`frost` should start");
    child
        .stdin
        .take()
        .expect("standard input is piped")
        .write_all(stdin.as_bytes())
        .expect("`frost` should take its input");
    ran(child.wait_with_output().expect("`frost` should finish"))
}

/// What a finished run of `frost` ended with.
pub(crate) fn ran(output: Output) -> Ran {
    Ran {
        status: output.status.code().expect("`frost` exits with a status"),
        stdout: String::from_utf8(output.stdout).expect("the output is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("the error output is UTF-8"),
    }
}
