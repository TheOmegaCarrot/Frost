//! The globals' items: each a Function, with its arity.
//!
//! White-box: the core check is the only public way to these items, and it checks the core's own documentation,
//! which a test cannot replace; without an arity, a global's entry would skip its signature checks unnoticed.

use frostlang::Arity;
use frostlang::bytecode::GLOBAL_NAMES;

use crate::ItemKind;
use crate::live_items::LiveItems;

#[test]
fn every_global_is_a_function_with_its_arity() {
    let items = LiveItems::globals();
    for name in GLOBAL_NAMES {
        assert_eq!(
            items.kind(name),
            Some(ItemKind::Function),
            "`{name}` is a Function"
        );
        assert!(items.arity(name).is_some(), "`{name}` has its arity");
    }
}

#[test]
fn a_global_s_arity_is_its_function_s() {
    let items = LiveItems::globals();
    let cases = [
        ("split", Arity::Exact(2)),
        ("range", Arity::Between(1, 3)),
        ("dig", Arity::AtLeast(1)),
    ];
    for (name, arity) in cases {
        assert_eq!(items.arity(name), Some(arity), "the arity of `{name}`");
    }
}
