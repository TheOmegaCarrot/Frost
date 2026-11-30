//! The modules `frost` serves: file modules from its module directories, and the modules installed in it.

use std::env;

use crate::support::Scratch;

/// A module exporting `where`, naming the module directory it is in.
fn module_in(directory: &str) -> String {
    format!("export def where = '{directory}'\n")
}

/// A scratch directory holding a script `scripts/main.frst`, an empty working directory `work`,
/// and the directories `lib1` and `lib2`, each holding modules found in each directory before it.
///
/// Module `a` is in all four; `b` in all but `scripts`; `c` in `lib1` and `lib2`; `d` in `lib2` only.
fn module_directories() -> Scratch {
    let scratch = Scratch::new();
    for (directory, modules) in [
        ("scripts", &["a"][..]),
        ("work", &["a", "b"]),
        ("lib1", &["a", "b", "c"]),
        ("lib2", &["a", "b", "c", "d"]),
    ] {
        for module in modules {
            scratch.write(&format!("{directory}/{module}.frst"), module_in(directory));
        }
    }
    scratch.write(
        "scripts/main.frst",
        r"
each(['a', 'b', 'c', 'd'], fn name -> print(import(name).where))
",
    );
    scratch
}

/// The value for `FROST_MODULE_PATH` in [`module_directories`]: `lib1` relative to `work`, a directory that does not
/// exist, and `lib2` as an absolute path.
fn module_path(scratch: &Scratch) -> std::ffi::OsString {
    env::join_paths([
        std::path::PathBuf::from("../lib1"),
        scratch.path().join("no-such-directory"),
        scratch.path().join("lib2"),
    ])
    .expect("the module path joins")
}

#[test]
fn modules_are_found_in_the_scripts_directory_then_the_working_directory_then_the_module_path() {
    let scratch = module_directories();
    let mut command = scratch.frost(&["../scripts/main.frst"]);
    command
        .current_dir(scratch.path().join("work"))
        .env("FROST_MODULE_PATH", module_path(&scratch));
    let ran = crate::support::finish(&mut command, "");
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["scripts", "work", "lib1", "lib2"],
        "each module from the first directory holding it; the missing one skipped"
    );
}

#[test]
fn code_given_with_e_or_on_standard_input_has_no_script_directory() {
    let scratch = module_directories();
    let source = r"
print(import('a').where)
";
    for (args, stdin) in [(&["-e", source][..], ""), (&["-"], source)] {
        let mut command = scratch.frost(args);
        command
            .current_dir(scratch.path().join("work"))
            .env("FROST_MODULE_PATH", module_path(&scratch));
        let ran = crate::support::finish(&mut command, stdin);
        assert_eq!(ran.status, 0, "{args:?}: {ran:?}");
        assert_eq!(
            ran.printed(),
            ["work"],
            "{args:?}: the working directory first"
        );
    }
}

#[test]
fn a_modules_imports_search_the_module_directories_not_its_own() {
    let scratch = Scratch::new();
    scratch.write("pkg/inner.frst", module_in("pkg"));
    scratch.write(
        "pkg/outer.frst",
        r"
export def bare = try_call(import, ['inner']).ok
export def dotted = import('pkg.inner').where
",
    );
    scratch.write(
        "main.frst",
        r"
def outer = import('pkg.outer')
print(outer.bare)
print(outer.dotted)
",
    );
    let ran = scratch.run(&["main.frst"]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["false", "pkg"],
        "`inner` is not found beside the module; `pkg.inner` is"
    );
}

#[test]
fn names_under_std_and_ext_never_load_files() {
    let scratch = Scratch::new();
    scratch.write("std/local.frst", module_in("std"));
    scratch.write("ext/local.frst", module_in("ext"));
    scratch.write("other/local.frst", module_in("other"));
    let source = r"
print(try_call(import, ['std.local']).ok)
print(try_call(import, ['ext.local']).ok)
print(import('other.local').where)
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["false", "false", "other"],
        "files under `std` and `ext` are not modules; elsewhere they are"
    );
}

#[test]
fn the_installed_modules_are_the_standard_library_and_the_first_party_extensions() {
    let scratch = Scratch::new();
    let source = r"
print(import('std') @ keys())
print(import('ext') @ keys())
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        [
            r#"[ "bits", "encoding", "fs", "math", "os", "random", "regex", "string", "time" ]"#,
            r#"[ "argparse", "datetime", "formats", "http", "sqlite", "uuid" ]"#,
        ],
        "the page lists exactly these"
    );
}
