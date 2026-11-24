// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 the Appname contributors

//! ★ regression (lane/1.1 tour crash, O-INT 10-17 05:22): outlining a glyph
//! with NO contours must return an empty command list. freetype-rs 0.38's
//! `ContourIterator` computes `contours.offset(-1)` on a null pointer when
//! `n_contours == 0`, which aborts in debug builds; `glyph_outline_px` must
//! never construct it for an empty outline. Synthetic spike face only.

mod common;

use appname_text::pipeline::FaceId;
use appname_text::raster::FreeTypeRasterizer;

#[test]
fn a_glyph_with_no_contours_outlines_to_nothing_without_aborting() {
    let mut rast = FreeTypeRasterizer::new().unwrap();
    rast.add_face(FaceId(1), common::build()).unwrap();
    // The spike face's space has an advance and no outline at all.
    let space = rast.glyph_outline_px(FaceId(1), common::gid(' '), 40.0);
    assert!(space.is_empty(), "space outlines to nothing: {space:?}");
    // Control: a glyph WITH contours still outlines (the guard is narrow).
    let a = rast.glyph_outline_px(FaceId(1), common::gid('A'), 40.0);
    assert!(!a.is_empty(), "'A' still outlines");
}
