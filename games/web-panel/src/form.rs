//! Reads what a form on a page sends: `words=Hello+there%21&colour=red`.
use kit::prelude::*;

/// The value of one field, or nothing when the form has no such field.
pub fn field(form: &str, wanted: &str) -> Option<String> {
    form.split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == wanted)
        .map(|(_, value)| decode(value))
}

/// Browsers send a space as `+`, and other special letters as `%` with two digits for each byte.
fn decode(text: &str) -> String {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let [first, after @ ..] = rest {
        rest = after;
        match first {
            b'+' => bytes.push(b' '),
            b'%' => match two_digits(rest) {
                Some(byte) => {
                    bytes.push(byte);
                    rest = &rest[2..];
                }
                None => bytes.push(b'%'),
            },
            other => bytes.push(*other),
        }
    }
    String::from_utf8_lossy(&bytes).to_string()
}

/// A byte from two hexadecimal digits, such as `3F`.
fn two_digits(text: &[u8]) -> Option<u8> {
    let high = (*text.first()? as char).to_digit(16)?;
    let low = (*text.get(1)? as char).to_digit(16)?;
    Some((high * 16 + low) as u8)
}
