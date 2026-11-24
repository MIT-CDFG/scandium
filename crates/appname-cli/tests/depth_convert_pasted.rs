// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 the Appname contributors

//! Convert Depth on an opened image: the shell opens a PNG as `doc.new` +
//! `edit.paste`, and the pasted layer is f32 storage inside an 8-bit
//! document. Depth conversion decoded every layer as if stored at the
//! DOCUMENT's depth, so Convert Depth ▸ 32-bit float decoded the pasted
//! layer a second time (grey 128 exported 55). Each layer now converts from
//! its own storage kind; a layer already at the target depth is unchanged.
//!
//! Gate: the real binary's open path (new + import), then
//! `doc.depth_convert` to f32 and back to u8, exports the grey unchanged
//! after each step.

use appname_core::io::png_io::{decode_png_to_buffer, encode_composite_png};
use appname_core::{IVec2, ProfileId};
use std::process::Command;

fn run(args: &[&str]) {
    let o = Command::new(env!("CARGO_BIN_EXE_appname"))
        .args(args)
        .output()
        .expect("binary spawns");
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}

/// Red of the exported composite at (8, 8), as decoded linear light.
fn exported_red(dir: &std::path::Path, doc: &str, tag: &str) -> f32 {
    let out = dir.join(format!("{tag}.png"));
    run(&[
        "export",
        "--doc",
        doc,
        "--format",
        "png",
        "--out",
        out.to_str().unwrap(),
    ]);
    let (buf, _, _) = decode_png_to_buffer(&std::fs::read(out).unwrap(), ProfileId::nil()).unwrap();
    buf.read_pixel_f32(IVec2::new(8, 8))[0]
}

#[test]
fn convert_depth_leaves_an_opened_image_unchanged() {
    let dir = std::env::temp_dir().join(format!("appname-depth-pasted-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A 16x16 PNG of sRGB grey 128 (linear ~0.2158), opened as the shell does.
    let grey = 0.215_861_f32;
    let plane: Vec<f32> = (0..16 * 16).flat_map(|_| [grey, grey, grey, 1.0]).collect();
    let png = dir.join("grey.png");
    std::fs::write(&png, encode_composite_png(16, 16, &plane).unwrap()).unwrap();
    let doc = dir.join("d.appname");
    let doc = doc.to_str().unwrap();
    run(&[
        "new",
        "--width",
        "16",
        "--height",
        "16",
        "--background",
        "transparent",
        "--out",
        doc,
    ]);
    run(&["import", "--doc", doc, "--image", png.to_str().unwrap()]);
    let opened = exported_red(&dir, doc, "e0");
    for (n, to) in [(1, "f32"), (2, "u8")] {
        let cmd = dir.join(format!("c{n}.json"));
        std::fs::write(
            &cmd,
            format!(
                r#"{{"schema":"appname.command.v1","id":"d1c00000-0000-4000-8000-00000000000{n}","kind":"doc.depth_convert","params":{{"to":"{to}"}}}}"#
            ),
        )
        .unwrap();
        run(&["apply", "--doc", doc, "--file", cmd.to_str().unwrap()]);
        let after = exported_red(&dir, doc, &format!("e{n}"));
        assert!(
            (after - opened).abs() < 1e-4,
            "after Convert Depth → {to}: red {after} vs opened {opened} (grey 128 must stay 128)"
        );
    }
}
