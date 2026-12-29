//! ET-E1's test helpers: a PNG chunk walker (lengths, types, CRCs, `IEND`
//! last) and the Display P3 profile check, shared by `export_raster_core.rs`'s and
//! `export_session.rs`'s unit tests and `tests/render_it/export_stream.rs`. Written
//! against the PNG and ICC layouts, not against the writers above.

/// CRC-32 (ISO 3309, as PNG specifies it), bit by bit: reflected
/// polynomial `0xEDB88320`, initial value and final XOR all ones.
fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &byte in data {
        c ^= byte as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// Every chunk in `png` as `(type, data)`, in file order. Panics on a bad
/// signature, a CRC mismatch, or bytes after `IEND`; asserts non-empty.
pub(crate) fn chunks(png: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "not a PNG signature");
    let (mut p, mut out) = (8usize, Vec::new());
    while p < png.len() {
        let len = u32::from_be_bytes(png[p..p + 4].try_into().unwrap()) as usize;
        let body = &png[p + 4..p + 8 + len];
        assert_eq!(crc32(body), u32::from_be_bytes(png[p + 8 + len..p + 12 + len].try_into().unwrap()), "CRC mismatch at {p}");
        let kind: [u8; 4] = body[..4].try_into().unwrap();
        out.push((kind, body[4..].to_vec()));
        p += 12 + len;
        if &kind == b"IEND" {
            break;
        }
    }
    assert_eq!(p, png.len(), "bytes after IEND, or no IEND");
    assert!(!out.is_empty(), "a PNG with no chunks proves nothing");
    out
}

/// How many chunks of type `kind` the file holds.
pub(crate) fn count(png: &[u8], kind: &[u8; 4]) -> usize {
    chunks(png).iter().filter(|(k, _)| k == kind).count()
}

/// The `sRGB`/`iCCP` census the ET-E1 acceptance names, as `(sRGB, iCCP)`.
pub(crate) fn labels(png: &[u8]) -> (usize, usize) {
    (count(png, b"sRGB"), count(png, b"iCCP"))
}

/// The one `iCCP` chunk's profile, inflated: profile name, NUL,
/// compression method (must be 0, zlib deflate -- the only one PNG
/// defines), then the zlib stream. `None` when there is no `iCCP`.
pub(crate) fn iccp_profile(png: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let (_, data) = chunks(png).into_iter().find(|(k, _)| k == b"iCCP")?;
    let nul = data.iter().position(|&b| b == 0).expect("iCCP has no NUL after its name");
    assert!((1..=79).contains(&nul), "iCCP profile name must be 1..79 bytes");
    assert_eq!(data[nul + 1], 0, "iCCP compression method must be 0");
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(&data[nul + 2..]).read_to_end(&mut out).expect("iCCP inflates");
    Some(out)
}

/// Asserts `icc` parses (with `moxcms`, the reader) as a Display P3
/// profile: the P3 primaries `.68/.32 .265/.69 .15/.06` and the D65 white
/// `.3127/.3290` within 1e-4 (the scope's bar), recovered from the
/// D50-adapted colorants through the profile's own `chad` matrix; sRGB's
/// IEC 61966-2-1 parametric curve on all three channels (g 2.4, a 1/1.055,
/// b 0.055/1.055, c 1/12.92, d 0.04045, within 1e-4: `s15Fixed16` stores
/// to 1.5e-5); and the `cicp` primaries tag = 12 (ITU-T H.273, SMPTE EG
/// 432-1, Display P3 on D65). Every expected value is a published literal.
pub(crate) fn assert_display_p3_profile(icc: &[u8]) {
    let p = moxcms::ColorProfile::new_from_slice(icc).expect("moxcms parses the profile");
    let chad = p.chromatic_adaptation.expect("a chad tag").v;
    let inv = inverse(chad);
    let xy = |c: [f64; 3]| {
        let v = mul(inv, c);
        let s = v[0] + v[1] + v[2];
        (v[0] / s, v[1] / s)
    };
    let near = |got: (f64, f64), want: (f64, f64), what: &str| {
        assert!((got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4, "{what}: {got:?} vs {want:?}");
    };
    let col = |c: moxcms::Xyzd| [c.x, c.y, c.z];
    near(xy(col(p.red_colorant)), (0.680, 0.320), "red");
    near(xy(col(p.green_colorant)), (0.265, 0.690), "green");
    near(xy(col(p.blue_colorant)), (0.150, 0.060), "blue");
    // The white the colorants sum to is the D50 PCS white; un-adapted it
    // must be D65.
    let sum = [0, 1, 2].map(|i| col(p.red_colorant)[i] + col(p.green_colorant)[i] + col(p.blue_colorant)[i]);
    near(xy(sum), (0.3127, 0.3290), "white");
    let want = [2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.04045];
    for (name, trc) in [("red", &p.red_trc), ("green", &p.green_trc), ("blue", &p.blue_trc)] {
        match trc {
            Some(moxcms::ToneReprCurve::Parametric(v)) => {
                assert_eq!(v.len(), 5, "{name}: parametric type 3 has five parameters");
                for (g, w) in v.iter().zip(want) {
                    assert!((*g as f64 - w).abs() < 1e-4, "{name} TRC {v:?} is not the sRGB curve");
                }
            }
            other => panic!("{name} TRC is not parametric: {other:?}"),
        }
    }
    assert_eq!(p.cicp.expect("a cicp tag").color_primaries as u8, 12, "cicp primaries must be H.273 12 (Display P3, D65)");
}

/// `m · v` for a row-major 3x3.
fn mul(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| m[r][0] * v[0] + m[r][1] * v[1] + m[r][2] * v[2])
}

/// Inverse of a 3x3 by the adjugate; the `chad` matrix is far from
/// singular (it is close to identity).
fn inverse(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let c = |r0: usize, c0: usize, r1: usize, c1: usize| m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
    let det = m[0][0] * c(1, 1, 2, 2) - m[0][1] * c(1, 0, 2, 2) + m[0][2] * c(1, 0, 2, 1);
    assert!(det.abs() > 1e-9, "singular chad");
    [
        [c(1, 1, 2, 2) / det, -c(0, 1, 2, 2) / det, c(0, 1, 1, 2) / det],
        [-c(1, 0, 2, 2) / det, c(0, 0, 2, 2) / det, -c(0, 0, 1, 2) / det],
        [c(1, 0, 2, 1) / det, -c(0, 0, 2, 1) / det, c(0, 0, 1, 1) / det],
    ]
}
