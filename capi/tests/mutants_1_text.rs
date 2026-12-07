//! Given long multibyte names and reasons, the copied text is cut at a character boundary and ends in nul.
#![cfg(test)]
use ricemath_descriptive_stats::Error;
use ricemath_descriptive_stats_capi as c;

fn bytes(buf: &[core::ffi::c_char]) -> Vec<u8> {
    buf.iter().map(|b| b.to_ne_bytes()[0]).collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Check one copied buffer against the longest whole-character prefix of the source.
fn check(buf: &[core::ffi::c_char], src: &str) {
    let raw = bytes(buf);
    let mut end = src.len().min(raw.len() - 1);
    while !src.is_char_boundary(end) {
        end -= 1;
    }
    assert_eq!(&raw[..end], &src.as_bytes()[..end]);
    assert!(raw[end..].iter().all(|b| *b == 0), "tail must be nul");
    assert_eq!(raw[raw.len() - 1], 0, "final nul");
}

#[test]
fn multibyte_text_is_cut_at_a_character_boundary_with_final_nul() {
    // Two-byte characters: the cut at 31 and at 127 falls inside a character.
    let name = leak("é".repeat(40));
    let reason = leak("é".repeat(70));
    let e = Error::InvalidInput { name, reason };
    let d = c::fault_of(&e, &[]).detail();
    check(&d.field, name);
    check(&d.reason, reason);
    assert_eq!(bytes(&d.field).iter().position(|b| *b == 0), Some(30));
    assert_eq!(bytes(&d.reason).iter().position(|b| *b == 0), Some(126));
}

#[test]
fn ascii_text_fills_exactly_to_the_buffer_length_minus_one() {
    let name = leak("n".repeat(40));
    let reason = leak("r".repeat(200));
    let e = Error::InvalidInput { name, reason };
    let d = c::fault_of(&e, &[]).detail();
    check(&d.field, name);
    check(&d.reason, reason);
    assert_eq!(bytes(&d.field).iter().position(|b| *b == 0), Some(31));
    assert_eq!(bytes(&d.reason).iter().position(|b| *b == 0), Some(127));
}
