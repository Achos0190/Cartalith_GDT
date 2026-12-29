//! What is left here of the renderer's test program, which went to `cartalith-render` with the renderer (R2 T3-a): the test
//! of the paint editor's preview. It compiles `paint_bridge.rs` itself, because this crate is a `cdylib` and a test cannot
//! link it. The file goes with `paint_bridge.rs` at T5-c (`REFACTOR_PLAN.md` section 4.4).
//!
//! Must never: gain a test that needs only `cartalith-render`; that crate has its own `render_it`.

// The modules below say `use crate::render;`.
use cartalith_render::render;

/// `paint_bridge.rs`, compiled once here and shared by the modules below (they `use crate::paint_bridge;`).
#[path = "../../src/paint_bridge.rs"]
#[allow(dead_code)]
mod paint_bridge;

mod paint_preview_cost;
