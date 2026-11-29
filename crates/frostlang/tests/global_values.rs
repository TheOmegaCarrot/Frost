//! [`frostlang::global`]: a host reading the value a script sees by a global's name.

use crate::script;

use frostlang::bytecode::GLOBAL_NAMES;
use frostlang::native::Function;
use frostlang::{Arity, global};

/// The global Function named `name`, which must exist and be a Function.
#[track_caller]
fn global_function(name: &str) -> Function {
    let value = global(name).unwrap_or_else(|| panic!("`{name}` is a global"));
    Function::try_from(value)
        .unwrap_or_else(|value| panic!("`{name}` is a Function, not {value:?}"))
}

#[test]
fn every_global_name_has_a_value() {
    for name in GLOBAL_NAMES {
        assert!(global(name).is_some(), "the global `{name}` has a value");
    }
}

#[test]
fn a_name_no_global_has_gives_none() {
    for name in ["", "nope", "Split", "split ", "std"] {
        assert_eq!(global(name), None, "no global is named {name:?}");
    }
}

#[test]
fn a_global_is_the_value_a_script_sees() {
    // Functions compare by identity, so equality shows it is the very value, not a copy.
    for name in ["split", "reduce", "dig", "map", "curry"] {
        let seen = script::run(name);
        assert_eq!(
            global(name).as_ref(),
            Some(&seen),
            "`global({name:?})` is the value a script sees by that name"
        );
    }
}

#[test]
fn a_global_function_reports_its_arity() {
    // One of each kind, from natives and Frost-written globals alike.
    let cases = [
        ("split", Arity::Exact(2)),
        ("range", Arity::Between(1, 3)),
        ("reduce", Arity::Between(2, 3)),
        ("dig", Arity::AtLeast(1)),
        ("collect", Arity::AtLeast(0)),
    ];
    for (name, arity) in cases {
        assert_eq!(
            global_function(name).arity(),
            arity,
            "the arity of `{name}`"
        );
    }
}
