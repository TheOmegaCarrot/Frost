//! The integration tests, built as one binary: each file here is a module.

mod docs;
mod exit_status;
mod extensions;
mod fatal;
// Where its module doc says.
#[cfg(all(unix, not(target_os = "android"), not(target_vendor = "apple")))]
mod http_trust;
mod limits;
mod modules;
mod repl;
mod running;
mod subcommands;
mod support;
