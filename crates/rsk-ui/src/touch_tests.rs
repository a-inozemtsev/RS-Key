// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn reconstructs_finger_coordinate() {
    // x=100 (0x064): X high 8 = 0x06, X low 4 = 0x4. y=200 (0x0C8): Y high 8 =
    // 0x0C, Y low 4 = 0x8 — so the packed low-nibble byte is 0x48.
    let r = [FINGER_DOWN, 0x06, 0x0C, 0x48, 0, 0, 0];
    assert_eq!(parse_cst328(&r), Some(Point::new(100, 200)));
}

#[test]
fn no_finger_down_is_none() {
    assert_eq!(parse_cst328(&[0x00, 0x06, 0x0C, 0x48]), None);
}

#[test]
fn short_report_is_none() {
    assert_eq!(parse_cst328(&[FINGER_DOWN, 0x06]), None);
    assert_eq!(parse_cst328(&[]), None);
}

#[test]
fn full_scale_is_twelve_bits_each() {
    let r = [FINGER_DOWN, 0xFF, 0xFF, 0xFF];
    assert_eq!(parse_cst328(&r), Some(Point::new(0xFFF, 0xFFF)));
}

#[test]
fn cst816d_reconstructs_finger_coordinate() {
    // x=100 (0x064), y=200 (0x0C8); the high bytes carry event flags in their top bits.
    let r = [1, 0x80, 0x64, 0x40, 0xC8];
    assert_eq!(parse_cst816d(&r), Some(Point::new(100, 200)));
}

#[test]
fn cst816d_no_finger_or_short_report_is_none() {
    assert_eq!(parse_cst816d(&[0, 0x00, 0x64, 0x00, 0xC8]), None);
    assert_eq!(parse_cst816d(&[1, 0x00, 0x64, 0x00]), None);
    assert_eq!(parse_cst816d(&[]), None);
}

#[test]
fn cst816d_full_scale_is_twelve_bits_each() {
    assert_eq!(
        parse_cst816d(&[1, 0xFF, 0xFF, 0xFF, 0xFF]),
        Some(Point::new(0xFFF, 0xFFF))
    );
}
