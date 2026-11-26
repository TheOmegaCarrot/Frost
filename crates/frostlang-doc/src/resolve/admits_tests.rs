//! Which targets each disambiguator admits.
//!
//! White-box: `global@` admits a type the globals document, but the globals document none yet,
//! so no set built through the public API holds one.

use crate::Disambiguator;
use crate::place::{DocumentId, Target};
use crate::resolve::admits;

fn module() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

#[test]
fn global_admits_whatever_the_globals_document_documents() {
    let admitted = [
        Target::Entry {
            document: DocumentId::Globals,
            path: "map".to_string(),
        },
        Target::Type {
            document: DocumentId::Globals,
            name: "T".to_string(),
        },
    ];
    for target in &admitted {
        assert!(
            admits(Some(Disambiguator::Global), target),
            "`global@` admits {target:?}"
        );
    }
    let refused = [
        Target::Entry {
            document: module(),
            path: "map".to_string(),
        },
        Target::Type {
            document: module(),
            name: "T".to_string(),
        },
        Target::Document {
            document: DocumentId::Globals,
        },
        Target::Document { document: module() },
    ];
    for target in &refused {
        assert!(
            !admits(Some(Disambiguator::Global), target),
            "`global@` refuses {target:?}"
        );
    }
}
