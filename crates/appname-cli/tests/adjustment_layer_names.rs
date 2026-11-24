// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 the Appname contributors
//! O-UI's sweep (10-20): a new adjustment layer was named after its raw op
//! id ("adjustment.curves"), in the Layers panel, saved documents and PSD
//! exports. §2.6 gives a layer a default name at creation; the engine now
//! uses the menu catalog's English ("Invert").
//!
//! Gate: `adjustment.add` through the assembled engine names the layer
//! "Invert"; undo removes it and redo restores the same name.

use appname_core::Engine;
use serde_json::json;

fn apply(e: &mut Engine, n: u32, mut env: serde_json::Value) {
    env["schema"] = json!("appname.command.v1");
    env["id"] = json!(format!("ad1a0000-0000-4000-8000-{n:012x}"));
    e.apply_json(&env.to_string())
        .unwrap_or_else(|err| panic!("{}: {err}", env["kind"]));
}

fn names(e: &Engine) -> Vec<String> {
    let doc = e.document().unwrap();
    doc.z_order_walk()
        .into_iter()
        .map(|id| doc.layer(id).unwrap().name().to_string())
        .collect()
}

#[test]
fn a_new_invert_layer_is_named_invert() {
    let mut e = appname_assembly::production_assembly().build();
    apply(
        &mut e,
        1,
        json!({"kind": "doc.new", "params": {"width": 32, "height": 32, "background": "white"}}),
    );
    apply(
        &mut e,
        2,
        json!({"kind": "adjustment.add", "params": {
            "opKind": "adjustment.invert",
            "newLayerId": "ad1a0000-0000-4000-8000-0000000000a1",
            "newOpId": "ad1a0000-0000-4000-8000-0000000000b1",
            "params": {}}}),
    );
    let after = names(&e);
    assert!(after.iter().any(|n| n == "Invert"), "{after:?}");
    assert!(
        !after.iter().any(|n| n.starts_with("adjustment.")),
        "{after:?}"
    );
    e.undo().unwrap();
    assert!(!names(&e).iter().any(|n| n == "Invert"));
    e.redo().unwrap();
    assert_eq!(names(&e), after, "redo restores the same name");
}
