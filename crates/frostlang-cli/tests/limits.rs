//! How deeply calls and imports may nest under `frost`.

use crate::support::Scratch;

#[test]
fn up_to_a_million_calls_may_be_in_progress_and_more_is_a_catchable_error() {
    let scratch = Scratch::new();
    // The top level and `try_call` are calls in progress too: with them, `deep(999997)` reaches exactly a million.
    let source = r"
defn deep(n) -> if n == 0: 0 else: 1 + deep(n - 1)
print(try_call(deep, [999997]).ok)
print(try_call(deep, [999998]).ok)
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(
        ran.printed(),
        ["true", "false"],
        "a million calls run; one more is an error `try_call` catches"
    );
}

#[test]
fn a_tail_call_adds_no_depth() {
    let scratch = Scratch::new();
    let source = r"
defn count(n, total) -> if n == 0: total else: count(n - 1, total + 1)
print(count(2000000, 0))
";
    let ran = scratch.run(&["-e", source]);
    assert_eq!(ran.status, 0, "{ran:?}");
    assert_eq!(ran.printed(), ["2000000"], "twice the call depth limit");
}

/// A scratch directory holding a chain of `length` modules, `m1` to `m{length}`, each importing the next.
fn import_chain(length: u32) -> Scratch {
    let scratch = Scratch::new();
    for k in 1..length {
        scratch.write(
            &format!("m{k}.frst"),
            format!("export def v = import('m{}').v\n", k + 1),
        );
    }
    scratch.write(&format!("m{length}.frst"), "export def v = 'bottom'\n");
    scratch
}

#[test]
fn imports_may_nest_64_deep_and_deeper_is_a_catchable_error() {
    let source = r"
print(try_call(import, ['m1']).ok)
print('after')
";
    for (length, imported) in [(64, "true"), (65, "false")] {
        let ran = import_chain(length).run(&["-e", source]);
        assert_eq!(ran.status, 0, "{length} nested imports: {ran:?}");
        assert_eq!(
            ran.printed(),
            [imported, "after"],
            "{length} nested imports"
        );
    }
}
