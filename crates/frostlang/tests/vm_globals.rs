//! Tests for the currently-implemented globals: the `is_*` type predicates, the
//! `type`/`to_int`/`to_float` conversions, and the operators. Each is driven the
//! way real code reaches a global (`LoadGlobal` + `Call`), so the test exercises
//! the full native-call path, not just the constructor.
//!
//! (`call` and `try_call` are implemented too, but already covered in
//! `vm_call.rs` and `vm_errors.rs`.)

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::common;

use common::{Pop, global_slot};
use frostlang::bytecode::{Bytecode, CompiledFunction, FormatVersion, NameEntry};
use frostlang::{Arity, FrostArray, FrostError, FrostFloat, MapKey, Value, Vm, frost_closure};

use Bytecode::*;

// ============================================================
// Harness: invoke a global by name with the given argument values
// ============================================================

/// Call global `name` with `args`, returning its result (or the raised error).
/// The args are seated as captures so any `Value` can be passed; the body loads
/// them and `Call`s the global, exactly as compiled code would.
fn run_global(name: &str, args: Vec<Value>) -> Result<Value, FrostError> {
    let slot = global_slot(name);
    let argc = args.len();

    let mut code = vec![Pop, LoadGlobal(slot)];
    code.extend((0..argc as u64).map(LoadLocal));
    code.push(Call(argc as u64));

    let name_table = (0..argc)
        .map(|i| NameEntry {
            name: format!("a{i}"),
            exported: false,
        })
        .collect();
    let main = Arc::new(CompiledFunction {
        version: FormatVersion,
        name: "main".to_string(),
        origin: None,
        code,
        child_fns: Vec::new(),
        constants: Vec::new(),
        key_constants: Vec::new(),
        patterns: Vec::new(),
        name_table,
        num_captures: argc,
        arity: Arity::Exact(0),
        debug_info: None,
    });
    let captures: BTreeMap<String, Value> = args
        .into_iter()
        .enumerate()
        .map(|(i, v)| (format!("a{i}"), v))
        .collect();
    Vm::factory()
        .build(main.assert_well_formed().close(captures).unwrap())
        .run()
        .map_err(frostlang::RunError::into_error)
        .map(|r| r.tail().clone())
}

/// `run_global`, unwrapping the success value.
fn g(name: &str, args: Vec<Value>) -> Value {
    run_global(name, args).unwrap()
}

fn float(f: f64) -> Value {
    Value::Float(FrostFloat::new(f).unwrap())
}

fn arr(elems: Vec<Value>) -> Value {
    Value::Array(FrostArray::from(elems))
}

fn fmap(pairs: Vec<(&str, Value)>) -> Value {
    Value::Map(
        pairs
            .into_iter()
            .map(|(k, v)| (MapKey::from(k), v))
            .collect(),
    )
}

fn func_value() -> Value {
    frost_closure!("f", || Value::Null)
}

// ============================================================
// Type predicates
// ============================================================

#[test]
fn type_predicates() {
    let null = Value::Null;
    let boolean = Value::Bool(true);
    let int = Value::Int(1);
    let flt = float(1.5);
    let string = Value::from("x");
    let bytes = Value::from(vec![0xffu8]);
    let array = arr(vec![Value::Int(1)]);
    let map = fmap(vec![("a", Value::Int(1))]);
    let function = func_value();

    let cases: &[(&str, &Value, bool)] = &[
        ("is_null", &null, true),
        ("is_null", &int, false),
        ("is_bool", &boolean, true),
        ("is_bool", &int, false),
        ("is_int", &int, true),
        ("is_int", &flt, false),
        ("is_float", &flt, true),
        ("is_float", &int, false),
        ("is_string", &string, true),
        ("is_string", &int, false),
        ("is_string", &bytes, false),
        ("is_bytes", &bytes, true),
        ("is_bytes", &string, false),
        ("is_array", &array, true),
        ("is_array", &map, false),
        ("is_map", &map, true),
        ("is_map", &array, false),
        ("is_function", &function, true),
        ("is_function", &int, false),
        ("is_nonnull", &int, true),
        ("is_nonnull", &null, false),
        ("is_numeric", &int, true),
        ("is_numeric", &flt, true),
        ("is_numeric", &string, false),
        ("is_primitive", &null, true),
        ("is_primitive", &boolean, true),
        ("is_primitive", &int, true),
        ("is_primitive", &flt, true),
        ("is_primitive", &string, true),
        ("is_primitive", &bytes, true),
        ("is_primitive", &array, false),
        ("is_primitive", &function, false),
        ("is_structured", &array, true),
        ("is_structured", &map, true),
        ("is_structured", &int, false),
        ("is_structured", &string, false),
        ("is_flat", &string, true),
        ("is_flat", &bytes, true),
        ("is_flat", &int, false),
        ("is_flat", &array, false),
    ];

    for &(global, value, expected) in cases {
        assert_eq!(
            g(global, vec![value.clone()]),
            Value::Bool(expected),
            "{global} on {value:?}"
        );
    }
}

// ============================================================
// Conversions: type, to_int, to_float
// ============================================================

#[test]
fn type_names_the_value_type() {
    assert_eq!(g("type", vec![Value::Null]), Value::from("Null"));
    assert_eq!(g("type", vec![Value::Bool(true)]), Value::from("Bool"));
    assert_eq!(g("type", vec![Value::Int(1)]), Value::from("Int"));
    assert_eq!(g("type", vec![float(1.5)]), Value::from("Float"));
    assert_eq!(g("type", vec![Value::from("x")]), Value::from("String"));
    assert_eq!(g("type", vec![arr(vec![])]), Value::from("Array"));
    assert_eq!(g("type", vec![fmap(vec![])]), Value::from("Map"));
    assert_eq!(g("type", vec![func_value()]), Value::from("Function"));
}

// `to_int` and `to_float` read a number from a Numeric or a String.
// A value of any other type is a type error; a value of an accepted type whose content
// will not convert is Null. The two outcomes are deliberately distinct.

#[test]
fn to_int_converts_numerics_and_text() {
    assert_eq!(g("to_int", vec![Value::Int(5)]), Value::Int(5));
    assert_eq!(g("to_int", vec![float(1.9)]), Value::Int(1)); // truncates toward zero
    assert_eq!(g("to_int", vec![Value::from("42")]), Value::Int(42));
}

#[test]
fn to_int_reads_a_leading_sign_on_text() {
    assert_eq!(
        g("to_int", vec![Value::from("+5")]),
        Value::Int(5),
        "a leading `+` is accepted"
    );
    assert_eq!(
        g("to_int", vec![Value::from("-5")]),
        Value::Int(-5),
        "a leading `-` negates"
    );
}

#[test]
fn to_int_nulls_on_text_that_does_not_parse() {
    assert_eq!(g("to_int", vec![Value::from("nope")]), Value::Null);
}

#[test]
fn to_int_rejects_types_it_cannot_read_a_number_from() {
    for v in [
        Value::Null,
        Value::Bool(true),
        Value::from(vec![0x34u8, 0x32]), // Bytes spelling "42": still not a number
        arr(vec![Value::Int(1)]),
        fmap(vec![("a", Value::Int(1))]),
    ] {
        let type_name = v.type_name();
        assert!(
            run_global("to_int", vec![v]).is_err(),
            "to_int({type_name}) should be a type error"
        );
    }
}

#[test]
fn to_float_converts_numerics_and_text() {
    assert_eq!(g("to_float", vec![float(1.5)]), float(1.5));
    assert_eq!(g("to_float", vec![Value::Int(2)]), float(2.0));
    assert_eq!(g("to_float", vec![Value::from("3.5")]), float(3.5));
}

#[test]
fn to_float_nulls_on_text_that_does_not_parse() {
    assert_eq!(g("to_float", vec![Value::from("nope")]), Value::Null);
}

#[test]
fn to_float_rejects_types_it_cannot_read_a_number_from() {
    for v in [
        Value::Null,
        Value::Bool(true),
        Value::from(vec![0x33u8, 0x2e, 0x35]), // Bytes spelling "3.5"
        arr(vec![Value::Int(1)]),
        fmap(vec![("a", Value::Int(1))]),
    ] {
        let type_name = v.type_name();
        assert!(
            run_global("to_float", vec![v]).is_err(),
            "to_float({type_name}) should be a type error"
        );
    }
}

// ============================================================
// Stringification: to_string (compact), pretty (indented)
//
// `to_frost_string`/`to_pretty_string` are exhaustively covered in
// `value_to_string.rs`; these only prove each global reaches the *right* method
// (the compact form vs. the multi-line pretty form) through the native-call path.
// ============================================================

#[test]
fn to_string_renders_the_compact_form() {
    // Top-level strings are unquoted; `null` and numbers render as their literal.
    assert_eq!(g("to_string", vec![Value::from("hi")]), Value::from("hi"));
    assert_eq!(g("to_string", vec![Value::Null]), Value::from("null"));
    assert_eq!(g("to_string", vec![Value::Int(42)]), Value::from("42"));
    // Structures render on a single line; strings nested inside are quoted.
    assert_eq!(
        g(
            "to_string",
            vec![arr(vec![Value::Int(1), Value::from("a")])]
        ),
        Value::from(r#"[ 1, "a" ]"#)
    );
    assert_eq!(
        g("to_string", vec![fmap(vec![("a", Value::Int(1))])]),
        Value::from(r#"{ ["a"]: 1 }"#)
    );
}

#[test]
fn pretty_renders_the_indented_form() {
    // Primitives are identical to the compact form; only structures differ.
    assert_eq!(g("pretty", vec![Value::Int(42)]), Value::from("42"));
    // Structures spread across lines with four-space indentation; identifier-like
    // map keys use shorthand (no brackets or quotes), unlike the compact form.
    assert_eq!(
        g("pretty", vec![arr(vec![Value::Int(1), Value::Int(2)])]),
        Value::from("[\n    1,\n    2\n]")
    );
    assert_eq!(
        g("pretty", vec![fmap(vec![("a", Value::Int(1))])]),
        Value::from("{\n    a: 1\n}")
    );
}

// ============================================================
// Arithmetic operators
// ============================================================

#[test]
fn plus_adds_and_concatenates() {
    assert_eq!(g("plus", vec![Value::Int(1), Value::Int(2)]), Value::Int(3));
    assert_eq!(g("plus", vec![float(1.5), float(2.5)]), float(4.0));
    assert_eq!(g("plus", vec![Value::Int(1), float(2.0)]), float(3.0)); // mixed promotes
    assert_eq!(
        g("plus", vec![Value::from("a"), Value::from("b")]),
        Value::from("ab")
    );
}

#[test]
fn plus_concatenates_arrays() {
    assert_eq!(
        g(
            "plus",
            vec![
                arr(vec![Value::Int(1), Value::Int(2)]),
                arr(vec![Value::Int(3)]),
            ],
        ),
        arr(vec![Value::Int(1), Value::Int(2), Value::Int(3)])
    );
}

#[test]
fn plus_merges_maps_with_rhs_winning() {
    assert_eq!(
        g(
            "plus",
            vec![
                fmap(vec![("a", Value::Int(1))]),
                fmap(vec![("b", Value::Int(2))]),
            ],
        ),
        fmap(vec![("a", Value::Int(1)), ("b", Value::Int(2))])
    );
    // Key collision: the right-hand value wins, matching `+`.
    assert_eq!(
        g(
            "plus",
            vec![
                fmap(vec![("a", Value::Int(1))]),
                fmap(vec![("a", Value::Int(2))]),
            ],
        ),
        fmap(vec![("a", Value::Int(2))])
    );
}

#[test]
fn plus_type_mismatch_errors() {
    assert!(run_global("plus", vec![Value::Int(1), Value::from("x")]).is_err());
}

#[test]
fn minus_times_divide_mod() {
    assert_eq!(
        g("minus", vec![Value::Int(5), Value::Int(3)]),
        Value::Int(2)
    );
    assert_eq!(
        g("times", vec![Value::Int(4), Value::Int(3)]),
        Value::Int(12)
    );
    assert_eq!(
        g("divide", vec![Value::Int(10), Value::Int(2)]),
        Value::Int(5)
    ); // integer division
    assert_eq!(g("mod", vec![Value::Int(10), Value::Int(3)]), Value::Int(1));
}

#[test]
fn divide_and_mod_by_zero_error() {
    assert!(run_global("divide", vec![Value::Int(1), Value::Int(0)]).is_err());
    assert!(run_global("mod", vec![Value::Int(1), Value::Int(0)]).is_err());
}

// ============================================================
// Comparison and equality operators
// ============================================================

#[test]
fn equal_and_not_equal() {
    assert_eq!(
        g("equal", vec![Value::Int(1), Value::Int(1)]),
        Value::Bool(true)
    );
    assert_eq!(
        g("equal", vec![Value::Int(1), Value::Int(2)]),
        Value::Bool(false)
    );
    // No cross-type numeric equality: 1 != 1.0.
    assert_eq!(
        g("equal", vec![Value::Int(1), float(1.0)]),
        Value::Bool(false)
    );
    assert_eq!(
        g("not_equal", vec![Value::Int(1), Value::Int(2)]),
        Value::Bool(true)
    );
    assert_eq!(
        g("not_equal", vec![Value::Int(1), Value::Int(1)]),
        Value::Bool(false)
    );
}

#[test]
fn ordering_comparisons() {
    let t = Value::Bool(true);
    let f = Value::Bool(false);

    assert_eq!(g("less_than", vec![Value::Int(1), Value::Int(2)]), t);
    assert_eq!(g("less_than", vec![Value::Int(2), Value::Int(1)]), f);
    assert_eq!(g("less_than", vec![Value::Int(1), Value::Int(1)]), f);

    assert_eq!(
        g("less_than_or_equal", vec![Value::Int(1), Value::Int(1)]),
        t
    );
    assert_eq!(
        g("less_than_or_equal", vec![Value::Int(2), Value::Int(1)]),
        f
    );

    assert_eq!(g("greater_than", vec![Value::Int(2), Value::Int(1)]), t);
    assert_eq!(g("greater_than", vec![Value::Int(1), Value::Int(2)]), f);

    assert_eq!(
        g("greater_than_or_equal", vec![Value::Int(1), Value::Int(1)]),
        t
    );
    assert_eq!(
        g("greater_than_or_equal", vec![Value::Int(1), Value::Int(2)]),
        f
    );

    // `<` also orders Floats and mixed numerics.
    assert_eq!(
        g("less_than", vec![Value::Int(1), float(1.5)]),
        Value::Bool(true)
    );
}

#[test]
fn comparison_across_unorderable_types_errors() {
    assert!(run_global("less_than", vec![Value::from("a"), Value::Int(1)]).is_err());
}

// ============================================================
// Arity (every implemented global rejects the wrong argument count)
// ============================================================

#[test]
fn globals_enforce_arity() {
    let unary = [
        "is_null",
        "is_int",
        "is_float",
        "is_bool",
        "is_string",
        "is_bytes",
        "is_array",
        "is_map",
        "is_function",
        "is_nonnull",
        "is_numeric",
        "is_primitive",
        "is_structured",
        "is_flat",
        "type",
        "to_int",
        "to_float",
    ];
    for name in unary {
        assert!(run_global(name, vec![]).is_err(), "{name} with 0 args");
        assert!(
            run_global(name, vec![Value::Int(1), Value::Int(2)]).is_err(),
            "{name} with 2 args"
        );
    }

    let binary = [
        "plus",
        "minus",
        "times",
        "divide",
        "mod",
        "equal",
        "not_equal",
        "less_than",
        "less_than_or_equal",
        "greater_than",
        "greater_than_or_equal",
    ];
    for name in binary {
        assert!(
            run_global(name, vec![Value::Int(1)]).is_err(),
            "{name} with 1 arg"
        );
        assert!(
            run_global(name, vec![Value::Int(1), Value::Int(2), Value::Int(3)]).is_err(),
            "{name} with 3 args"
        );
    }
}

// ============================================================
// id: returns its argument unchanged
// ============================================================

#[test]
fn id_returns_its_argument() {
    assert_eq!(g("id", vec![Value::Int(42)]), Value::Int(42));
    assert_eq!(g("id", vec![Value::Null]), Value::Null);
    assert_eq!(
        g("id", vec![arr(vec![Value::Int(1), Value::Int(2)])]),
        arr(vec![Value::Int(1), Value::Int(2)])
    );
}
