// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 the Appname contributors
//! Image ▸ Trim's colour bases on an OPENED image: the shell opens a PNG
//! as `doc.new` + `edit.paste`, so every opened file is two raster layers
//! (Background + Pasted). `doc.trim` refused a colour basis on any
//! multi-layer document ("needs the flattened composite"), which made the
//! dialog's Top-left / Bottom-right choices refusal-only for the most
//! common document (O-UI's law-(l) sweep, finding 6). The colour bases now
//! read the §4.6 composite through the export's own path.
//!
//! Gates (production assembly): both corner bases trim the white border of
//! a pasted photo to the block exactly; undo restores the canvas.

use appname_core::io::png_io::encode_composite_png;
use appname_core::{Engine, IVec2};
use serde_json::{json, Value};

fn apply(e: &mut Engine, n: &mut u32, mut env: Value) {
    *n += 1;
    env["schema"] = json!("appname.command.v1");
    env["id"] = json!(format!("7e1a0000-0000-4000-8000-{:012x}", *n));
    e.apply_json(&env.to_string())
        .unwrap_or_else(|err| panic!("{}: {err:?}", env["kind"]));
}

/// A 40×30 "photo": an opaque red block over [10,30)×[8,22) on white.
fn opened_photo() -> (Engine, u32) {
    let mut e = appname_assembly::production_assembly().build();
    let mut n = 0;
    apply(
        &mut e,
        &mut n,
        json!({"kind": "doc.new", "params": {"width": 40, "height": 30, "background": "white"}}),
    );
    let red = [0.578_f32, 0.021, 0.021, 1.0];
    let plane: Vec<f32> = (0..30)
        .flat_map(|y| {
            (0..40).flat_map(move |x| {
                if (10..30).contains(&x) && (8..22).contains(&y) {
                    red
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                }
            })
        })
        .collect();
    let png = encode_composite_png(40, 30, &plane).unwrap();
    let asset = e.add_raster_asset(png).unwrap();
    apply(
        &mut e,
        &mut n,
        json!({"kind": "edit.paste",
               "params": {"assetId": asset, "at": [0, 0],
                          "newLayerId": "7e1a0000-0000-4000-8000-0000000000aa"}}),
    );
    assert_eq!(
        e.document().unwrap().z_order_walk().len(),
        2,
        "Background + Pasted"
    );
    (e, n)
}

#[test]
fn color_trim_works_on_an_opened_image() {
    for basis in ["top_left_color", "bottom_right_color"] {
        let (mut e, mut n) = opened_photo();
        apply(
            &mut e,
            &mut n,
            json!({"kind": "doc.trim", "params": {"basis": basis}}),
        );
        assert_eq!(
            e.document().unwrap().geometry().canvas_size,
            IVec2::new(20, 14),
            "{basis}: the white border is trimmed to the block"
        );
        e.undo().unwrap();
        assert_eq!(
            e.document().unwrap().geometry().canvas_size,
            IVec2::new(40, 30),
            "{basis}: undo restores the canvas"
        );
    }
}
