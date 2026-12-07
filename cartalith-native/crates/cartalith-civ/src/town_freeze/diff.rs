//! Where two stored town forms first differ, in words (TL-5's arm64 leg, 2026-11-28).
//!
//! On the 6T, one frozen town of 34 (seed 483920, "Dagrhurnridge") read "the generator draws it differently now"
//! with no cheap reason: the recipe and the `site_hash` agreed, so the world-derived inputs matched at the stored
//! precision and the layout still came out different, and the dump that would say how was not taken. This is that
//! dump: [`summary`] walks two [`encode`](super::encode)d forms and names the first difference inside each member
//! that differs (its path, the two values or the two lengths), so the next device pass answers "which element, how
//! far apart" from the report card itself.
//!
//! **Diagnostic only.** Nothing reads it but the check report's `detail` rows; it never decides a verdict
//! ([`super::within_rounding`] and [`super::layout_hash`] do) and never changes a layout.

use serde_json::Value;

/// At most this many members are named: a changed town can differ in a dozen members and the card is one screen.
/// A labelled judgement.
const MAX_LINES: usize = 6;
/// Longest value printed, in characters; a long string (a hex scalar, a joined list) is cut with an ellipsis.
const MAX_VALUE: usize = 28;
/// How deep a path is followed into nested members before the value there is printed whole. Stored forms nest
/// about three deep (`member.d[i]`), so 4 reaches every leaf without printing a whole array.
const MAX_DEPTH: usize = 4;

/// One line per member of `a` (the frozen form) that differs from `b` (a fresh layout's), in member order, at most
/// [`MAX_LINES`]: `"buildings.d[212]: 40 vs 41 (of 880)"`. Members only in one form are named as missing. Empty when
/// the forms are equal, or are not both objects (the stored form always is).
pub fn summary(a: &Value, b: &Value) -> Vec<String> {
    let (Value::Object(x), Value::Object(y)) = (a, b) else { return Vec::new() };
    let mut out = Vec::new();
    for (k, v) in x {
        match y.get(k) {
            None => out.push(format!("{k}: missing from the new layout")),
            Some(w) if v != w => out.push(format!("{k}{}", first_difference(v, w, 0))),
            _ => {}
        }
        if out.len() == MAX_LINES {
            return out;
        }
    }
    for k in y.keys().filter(|k| !x.contains_key(*k)) {
        if out.len() == MAX_LINES {
            break;
        }
        out.push(format!("{k}: missing from the frozen town"));
    }
    out
}

/// The path and values at the first difference between `a` and `b`, already prefixed with `.` or `[` for a member or
/// index, or `: <x> vs <y>` at a leaf. Arrays of different length say so first, with both lengths.
fn first_difference(a: &Value, b: &Value, depth: usize) -> String {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) if depth < MAX_DEPTH => {
            for (k, v) in x {
                match y.get(k) {
                    None => return format!(".{k}: missing from the new layout"),
                    Some(w) if v != w => return format!(".{k}{}", first_difference(v, w, depth + 1)),
                    _ => {}
                }
            }
            match y.keys().find(|k| !x.contains_key(*k)) {
                Some(k) => format!(".{k}: missing from the frozen town"),
                None => String::new(),
            }
        }
        (Value::Array(x), Value::Array(y)) if depth < MAX_DEPTH => {
            let at = x.iter().zip(y).position(|(p, q)| p != q);
            match (at, x.len() == y.len()) {
                (Some(i), true) => format!("[{i}]{} (of {})", first_difference(&x[i], &y[i], depth + 1), x.len()),
                (Some(i), false) => format!("[{i}]{} ({} vs {} items)", first_difference(&x[i], &y[i], depth + 1), x.len(), y.len()),
                (None, _) => format!(": {} vs {} items", x.len(), y.len()),
            }
        }
        _ => format!(": {} vs {}", short(a), short(b)),
    }
}

/// A value as short text for a report line.
fn short(v: &Value) -> String {
    let s = match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if s.chars().count() > MAX_VALUE {
        format!("{}...", s.chars().take(MAX_VALUE).collect::<String>())
    } else {
        s
    }
}

/// Tests of the diff report: it names the member, the index and both values for a one-integer difference.
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Protects: the report names the member, the index inside its delta stream, both values and the stream length for
    /// a one-integer difference, so a device pass can say WHICH element of WHICH member moved and by how much.
    #[test]
    fn names_the_first_differing_integer_with_its_path_and_both_values() {
        let a = json!({"buildings": {"n": [4, 4], "d": [1, 2, 3, 40, 5]}, "street_len": "3ff0000000000000"});
        let b = json!({"buildings": {"n": [4, 4], "d": [1, 2, 3, 41, 5]}, "street_len": "3ff0000000000000"});
        assert_eq!(summary(&a, &b), vec!["buildings.d[3]: 40 vs 41 (of 5)".to_string()]);
    }

    /// Protects: equal forms give no lines (a diagnostic that always says something would be read as a finding), and
    /// a length difference is reported as lengths, not as a first differing element past the shorter one.
    #[test]
    fn equal_forms_are_silent_and_a_length_difference_names_both_lengths() {
        let a = json!({"edges": [1, 2, 3], "wall": [7]});
        assert!(summary(&a, &a).is_empty());
        let b = json!({"edges": [1, 2, 3, 4], "wall": [7]});
        assert_eq!(summary(&a, &b), vec!["edges: 3 vs 4 items".to_string()]);
    }

    /// Protects: a member present in only one form is named on its own line (an added or dropped member is a
    /// different finding from a moved number), and the list stops at `MAX_LINES`.
    #[test]
    fn a_member_in_one_form_only_is_named_and_the_list_is_capped() {
        let a = json!({"a": 1, "only_frozen": 2});
        let b = json!({"a": 1, "only_fresh": 3});
        assert_eq!(summary(&a, &b), vec!["only_frozen: missing from the new layout".to_string(), "only_fresh: missing from the frozen town".to_string()]);
        let mut x = serde_json::Map::new();
        let mut y = serde_json::Map::new();
        for i in 0..20 {
            x.insert(format!("k{i:02}"), json!(0));
            y.insert(format!("k{i:02}"), json!(1));
        }
        assert_eq!(summary(&Value::Object(x), &Value::Object(y)).len(), 6, "a literal, not MAX_LINES read back");
    }
}
