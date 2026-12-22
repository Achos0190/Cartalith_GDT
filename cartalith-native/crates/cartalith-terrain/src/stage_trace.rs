//! **Stage trace** -- refactor gate GT-trace's printer (`REFACTOR_PLAN.md` step G0-c of R2-0, owner approval Ruling
//! LC item 12). With the Cargo feature `stage-trace` on, the [`crate::stage_trace!`] macro prints one line per
//! generation stage, naming the stage and digesting what it wrote, so a refactor that splits
//! `generate_terrain_inner` and `tectonic_substrate` into stage functions (T8) can be checked stage by stage against
//! the trace recorded before it (`refactor-r2-0-2026-12-21/lane-a/`).
//!
//! **Why here, in `cartalith-terrain`.** It is the lowest crate the two traced functions' crate (`cartalith-engine`)
//! depends on, so terrain's own stages can use the same macro later; `cartalith-engine`'s `stage-trace` feature turns
//! this one on. No `Cargo.toml` may enable it by default (G0-j checks that).
//!
//! **Zero cost when off.** The macro's two definitions are chosen by `cfg` at this crate's compile time: with the
//! feature off it expands to nothing, so its arguments are never type-checked, compiled or evaluated, and this module
//! does not exist. Must never change a generated value when on: every argument is read, never written, and the line
//! goes to stdout only.
//!
//! **Line format:** `STAGE_TRACE|<function>|<stage>|<name>=<value>|...`. A grid or record's value is its FNV-1a 64
//! digest in hex (floats by their exact bits, length first); a scalar prints itself (floats by their bits in hex, so
//! a last-bit change shows); an `Option` argument that is `None` prints `none`, so an absent value never reads like an
//! empty one. A record passed as its `Debug` text (`format!("{x:?}")`) is a string and prints that text's digest, so a
//! `None` passed that way prints the digest of the text `None` (`a2da50b5cf7b9717`), not `none`.

/// FNV-1a 64 (Fowler-Noll-Vo; the published offset basis and prime) over raw bytes, starting from `h`.
fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// FNV-1a's published 64-bit offset basis.
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// What a [`crate::stage_trace!`] argument prints. Implemented for the grids, scalars, strings and options the traced
/// stages write.
pub trait TraceValue {
    /// The text after `name=`. Must never mutate or allocate inside the value it reads.
    fn trace_value(&self) -> String;
}

/// A sequence's digest: its length, then each element's little-endian bytes.
fn seq<T>(v: &[T], bytes: impl Fn(&T) -> Vec<u8>) -> String {
    let mut h = fnv(FNV_BASIS, &(v.len() as u64).to_le_bytes());
    for x in v {
        h = fnv(h, &bytes(x));
    }
    format!("{h:016x}")
}

impl TraceValue for [f32] {
    fn trace_value(&self) -> String {
        seq(self, |x| x.to_bits().to_le_bytes().to_vec())
    }
}
impl TraceValue for [f64] {
    fn trace_value(&self) -> String {
        seq(self, |x| x.to_bits().to_le_bytes().to_vec())
    }
}
impl TraceValue for [bool] {
    fn trace_value(&self) -> String {
        seq(self, |x| vec![u8::from(*x)])
    }
}
/// Implements [`TraceValue`] for each listed integer type: a slice prints the digest of its elements' exact
/// little-endian bytes (length first), a scalar prints its decimal value so a count reads as itself in the trace.
macro_rules! trace_ints {
    ($($t:ty),*) => {$(
        impl TraceValue for [$t] {
            fn trace_value(&self) -> String {
                seq(self, |x| x.to_le_bytes().to_vec())
            }
        }
        impl TraceValue for $t {
            fn trace_value(&self) -> String {
                self.to_string()
            }
        }
    )*};
}
trace_ints!(u8, u16, i16, i32, u32, i64, usize);
impl TraceValue for f32 {
    fn trace_value(&self) -> String {
        format!("{:08x}", self.to_bits())
    }
}
impl TraceValue for f64 {
    fn trace_value(&self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl TraceValue for bool {
    fn trace_value(&self) -> String {
        u8::from(*self).to_string()
    }
}
/// A string (typically a record's `Debug` text) by its digest, so a large record prints one short value.
impl TraceValue for str {
    fn trace_value(&self) -> String {
        format!("{:016x}", fnv(fnv(FNV_BASIS, &(self.len() as u64).to_le_bytes()), self.as_bytes()))
    }
}
impl TraceValue for String {
    fn trace_value(&self) -> String {
        self.as_str().trace_value()
    }
}
impl<T: TraceValue> TraceValue for Vec<T>
where
    [T]: TraceValue,
{
    fn trace_value(&self) -> String {
        self.as_slice().trace_value()
    }
}
impl<T: TraceValue + ?Sized> TraceValue for &T {
    fn trace_value(&self) -> String {
        (**self).trace_value()
    }
}
/// A stage function holds the field it rewrites by `&mut`; it prints as the field.
impl<T: TraceValue + ?Sized> TraceValue for &mut T {
    fn trace_value(&self) -> String {
        (**self).trace_value()
    }
}
impl<T: TraceValue> TraceValue for Option<T> {
    fn trace_value(&self) -> String {
        match self {
            Some(v) => v.trace_value(),
            None => "none".to_string(),
        }
    }
}

thread_local! {
    /// The lines [`capture`] is collecting on this thread, or `None` (the default), when [`emit`] prints. Per thread,
    /// because the two traced functions emit from the thread that called them, never from a worker, so tests that run
    /// side by side cannot mix their lines.
    static SINK: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` and returns its value with every stage-trace line it emitted on this thread, in order, instead of printing
/// them. For tests that compare a generation's stages with a committed record (`cartalith-engine`'s
/// `tests/stage_reference.rs`). Must never be nested: the inner call would take the outer call's lines.
pub fn capture<R>(f: impl FnOnce() -> R) -> (R, Vec<String>) {
    SINK.with(|s| *s.borrow_mut() = Some(Vec::new()));
    let r = f();
    (r, SINK.with(|s| s.borrow_mut().take()).unwrap_or_default())
}

/// Prints one stage-trace line from the given values, or hands it to [`capture`]; the macro's expansion calls it. Not
/// for direct use.
#[doc(hidden)]
pub fn emit(func: &str, stage: &str, values: &[(&str, String)]) {
    let mut line = format!("STAGE_TRACE|{func}|{stage}");
    for (k, v) in values {
        line.push('|');
        line.push_str(k);
        line.push('=');
        line.push_str(v);
    }
    SINK.with(|s| match s.borrow_mut().as_mut() {
        Some(lines) => lines.push(line),
        None => println!("{line}"),
    });
}

#[cfg(test)]
mod tests {
    use super::TraceValue;

    /// Protects the trace's encoding: a grid digest is FNV-1a 64 over the length then each element's bits (the empty
    /// grid's digest is FNV-1a of eight zero bytes, 0xa8c7f832281a39c5, computed independently from the published
    /// constants), a float scalar prints its bits, and `None` prints `none` rather than any value.
    #[test]
    fn values_print_as_documented() {
        assert_eq!(Vec::<f32>::new().trace_value(), "a8c7f832281a39c5");
        assert_ne!(vec![0.0f32].trace_value(), vec![-0.0f32].trace_value(), "floats by bits");
        assert_eq!(1.0f64.trace_value(), "3ff0000000000000");
        assert_eq!(None::<Vec<f32>>.trace_value(), "none");
        assert_eq!(true.trace_value(), "1");
        assert_eq!(7usize.trace_value(), "7");
    }
}
