// SPDX-License-Identifier: MIT

use super::{Error, Value, field, parse};

#[test]
fn parses_object_values_and_preserves_array_order() {
    let decoded = parse(br#"{"a":1,"b":[true,null]}"#).unwrap();
    let object = decoded.object().unwrap();
    assert_eq!(field(object, "a"), Some(&Value::Number(1)));
    assert_eq!(
        field(object, "b").and_then(Value::array),
        Some([Value::Bool(true), Value::Null].as_slice()),
    );
}

#[test]
fn duplicate_key_is_rejected() {
    assert_eq!(parse(br#"{"a":1,"a":2}"#), Err(Error::DuplicateKey));
}

#[test]
fn trailing_bytes_are_rejected() {
    assert_eq!(parse(b"{} x"), Err(Error::TrailingBytes));
}
