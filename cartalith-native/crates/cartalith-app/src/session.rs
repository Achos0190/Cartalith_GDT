//! The open world and what the app keeps with it, in one plain struct (`REFACTOR_PLAN.md`, "How T5-a0 to T5-e run").
//!
//! Why: these fields stood on `WorldGen`, which no Rust test can make, because gdext gives its `Base` no public constructor.

/// What one `WorldGen` holds that is not a Godot object: its field `s`, for as long as that `WorldGen` lives.
///
/// Empty today. T5-a1 brings the fields of `WorldGen` under their present names, T5-b to T5-d the other groups; the helpers
/// that need nothing else become methods here.
///
/// **A plain struct, owned by value.** gdext's own cell already refuses a `#[func]` that changes a `WorldGen` while another of
/// its calls runs. A `RefCell`, `Rc`, `Arc`, `Mutex` or `Box` around this struct would add nothing but new ways to panic.
///
/// Must never:
/// - hold or name a Godot type. A field with one stays on `WorldGen`;
/// - be replaced whole after `WorldGen::init`, by `self.s = WorldSession::new()` or `std::mem::replace`. Some of its fields live
///   as long as the app (the look, the libraries, the vault), some as long as the project, some as long as the world: a fresh
///   one would lose the user's world and settings. What opens or closes a world sets the fields it means, one by one;
/// - get a `Default`, derived or written. Some start values are not zero or empty (sea level 0.42 is one), and a field left to
///   a default would start wrong without a word. [`WorldSession::new`] names every field.
pub struct WorldSession {}

impl WorldSession {
    /// The state before any world is open. Names every field, and must never allocate a world: `generate` or an open does that.
    /// Called once, by `WorldGen::init`.
    #[expect(clippy::new_without_default, reason = "no Default on purpose, see the struct; this line warns when one appears")]
    pub fn new() -> Self {
        Self {}
    }
}

/// Tests of the start values.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the start values (`REFACTOR_PLAN.md`, PT-3): every field of a new session holds the value `WorldGen::init` gave
    /// it before it moved here.
    ///
    /// The pattern has no `..`, so a field without a line here does not compile. For each field that moves in: name it in the
    /// pattern and compare it with the value read from the parent commit's `init`, written out as a literal. Never with the
    /// constant `new` uses: both would change together.
    #[test]
    fn a_new_session_starts_with_these_values() {
        let WorldSession {} = WorldSession::new();
    }
}
