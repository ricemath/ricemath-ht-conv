//! Tests that pin `assisting_flag` and `rm_htconv_error_kind`.

use ricemath_ht_conv::Error;
use ricemath_ht_conv_capi::*;

#[test]
fn assisting_flag_zero_is_opposing() {
    assert_eq!(assisting_flag(0), Ok(false));
}

#[test]
fn assisting_flag_one_is_assisting() {
    assert_eq!(assisting_flag(1), Ok(true));
}

#[test]
fn assisting_flag_rejects_other_codes() {
    for code in [-1, 2, 255, i32::MAX, i32::MIN] {
        match assisting_flag(code) {
            Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "assisting"),
            other => panic!("code {code}: {other:?}"),
        }
    }
}

#[test]
fn error_kind_is_code_and_255() {
    for (code, kind) in [
        (0, 0),
        (1, 1),
        (6, 6),
        (256 + 3, 3),
        (0x1234_5604, 4),
        (-1, 255),
        (255, 255),
        (256, 0),
    ] {
        assert_eq!(rm_htconv_error_kind(code), kind, "code {code}");
    }
}
