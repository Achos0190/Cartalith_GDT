//! What is open in the app, without Godot (`REFACTOR_PLAN.md` T5-a0): what the program asks the operating system, and what
//! the New World dialog hands over. T5-a1 to T5-d and T4 bring the open world, the project's files and undo.
//!
//! Why a crate of its own: `cartalith-godot` is a `cdylib` that a test reaches only from inside, and no test can make its
//! `WorldGen`. What stands here can be made and called by a plain test, and by another front end.
//!
//! In these files' comments `WorldGen` and every `#[func]` are `cartalith-godot`'s.
//!
//! Must never: depend on `godot` (`cartalith-engine/tests/layering.rs` holds that) or name one of its types. It stands above
//! civ, render, engine and io, and only `cartalith-godot` stands above it.

/// The named kinds of world, and the New World preview's request checked and drawn.
pub mod new_world;
/// Free disk space and the program's own memory, asked of the operating system.
pub mod platform;
