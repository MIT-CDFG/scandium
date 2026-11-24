// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 the Appname contributors
//
// Spec: contracts/commands/doc.depth_convert.yaml — to enum u8|u16|f16|f32;
// dither default true (down-conversions). Runtime: u8/f32 storage-backed;
// u16 feature-gated, f16 paused — both answer not_implemented, so they
// render DISABLED with the milestone tooltip (never faked). Class C
// (whole-document snapshot) — expensive-undo note shown.

import QtQuick
import AppnameShell
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: root
    modal: true
    title: AppI18n.tr("ui.dialog.depth.title")
    anchors.centerIn: parent
    padding: 12
    property string errorText: ""
    // 1.0.3 (O-UI's law-(l) sweep 10-20): converting to the depth the
    // document already has changed nothing yet recorded a step. The dialog
    // opens on the first live depth that differs, and Apply waits for one.
    onOpened: {
        errorText = "";
        for (let i = 0; i < depths.length; ++i)
            if (depths[i].live && depths[i].to !== AppDoc.docDepth) {
                depth.currentIndex = i;
                break;
            }
    }

    readonly property var depths: [
        // 1.0 final (corrigendum (l)): 16-bit integer and 16-bit float are
        // removed; the engine refuses both in 1.0 (not_implemented,
        // measured), so they were greyed-always choices.
        { key: "ui.depth.u8", to: "u8", live: true },
        { key: "ui.depth.f32", to: "f32", live: true }
    ]

    ColumnLayout {
        spacing: 8
        RowLayout {
            Label { text: AppI18n.tr("ui.dialog.depth.to") }
            ComboBox {
                id: depth
                Layout.preferredWidth: 150
                textRole: "label"
                // A11Y-3: §31.1 label association.
                Accessible.name: AppI18n.tr("ui.dialog.depth.to")
                model: root.depths.map(d => ({ label: AppI18n.tr(d.key), live: d.live }))
                delegate: ItemDelegate {
                    required property var model
                    required property int index
                    width: depth.width
                    text: model.label
                    enabled: root.depths[index].live
                }
            }
        }
        // 1.0.3 (law (l), O-WATCH #1538): the Dither switch did nothing (the
        // engine ignores the flag; exports were byte-identical), so it is
        // removed; the command says what the engine does: no dither.
        // Static caption: disabled entries get no hover events (R7).
        Label {
            text: AppI18n.tr("ui.panel.layers.milestone_tooltip",
                             {"kind": "u16/f16"})
            font.pixelSize: 11
            color: Theme.textSecondary
        }
        Label {
            text: AppI18n.tr("ui.dialog.class_c_note")
            font.pixelSize: 11
            color: Theme.textSecondary
        }
        Label {
            visible: root.errorText !== ""; text: root.errorText
            color: Theme.warnText; wrapMode: Text.WordWrap; Layout.maximumWidth: 280
        }
        RowLayout {
            Layout.alignment: Qt.AlignRight
            Button { text: AppI18n.tr("ui.dialog.cancel"); onClicked: root.close() }
            Button {
                objectName: "depthApply"
                text: AppI18n.tr("ui.dialog.apply")
                enabled: AppDoc.hasDocument && root.depths[depth.currentIndex].live
                         && root.depths[depth.currentIndex].to !== AppDoc.docDepth
                onClicked: {
                    const r = AppDoc.applyCommand("doc.depth_convert", {}, {
                        to: root.depths[depth.currentIndex].to,
                        dither: false
                    }, "");
                    if (r.ok) root.close(); else root.errorText = r.code + ": " + r.message;
                }
            }
        }
    }
}
