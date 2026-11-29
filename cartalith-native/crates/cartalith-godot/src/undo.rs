//! Global heightmap undo — the reference's `pushUndo`/`undoLast`/
//! `updateUndoUI` (reference HTML lines 9548-9565), `PARITY_AUDIT.md` §3.1's
//! "Global heightmap undo (3 functions) — absent", register `ED-01`/`PR-11`.
//!
//! **Not** the Sculpt draft's stamp-history undo. That one is real, older and
//! entirely separate (`cartalith_spatial::PassBuffer::undo`, exposed as
//! `sculpt_undo`/`sculpt_redo`), and the reference itself keeps the two apart
//! in the same words — its own comment at line 9294 calls the stamp history
//! *"draft-scoped — separate from the field-level undoStack/pushUndo"*. A
//! draft undo pops a stamp that was never written to the field; this pops a
//! whole *committed* height field back off a stack.
//!
//! ## What the reference actually does, read rather than remembered
//!
//! ```js
//! const MAX_UNDO=5; const undoStack=[];
//! function pushUndo(){
//!   undoStack.push(field.slice());
//!   if(undoStack.length>MAX_UNDO) undoStack.shift();
//!   updateUndoUI();
//! }
//! function undoLast(){
//!   if(!undoStack.length) return;
//!   field.set(undoStack.pop()); updateUndoUI();
//!   computeFlow(true); refreshClimate(); renderNow();
//! }
//! ```
//!
//! Three facts worth stating because each of them settled a design question
//! here, and one of them corrects this repository's own index:
//!
//! 1. **It snapshots `field` and nothing else.** Not `riverMask`, not
//!    `riverFloor`, not `lakeMask`, not climate, not civ. One
//!    `Float32Array.slice()`.
//! 2. **The depth is 5, not 1.** `reference/FUNCTION_INDEX.md` line 61 says
//!    *"one level per destructive op"*; `MAX_UNDO=5` and the shipped label
//!    reads "Up to 5 steps saved in memory". The index is wrong on that
//!    detail — noted here rather than silently ported around.
//! 3. **Fifteen call sites, all destructive height ops**: the ten erosion /
//!    coastal / glacial / fjord buttons, and `sculptCommit`. Notably *not*
//!    `centerLandmasses`, which mutates the field and is deliberately not
//!    undoable.
//!
//! ## Where this port diverges, and why
//!
//! The reference is a browser app whose grid tops out far below this one's.
//! `MEMORY_OPTIMIZATION_SCOPE.md` measured this port at ~680 MB steady-state
//! at 2048², with the resolution control offering up to 8192². One `f32`
//! height field is **16 MB at 2048², 64 MB at 4096², 256 MB at 8192²**, so a
//! flat "5 deep" rule would quietly commit to **1.25 GB of undo buffer** on
//! the largest world the UI will let a user pick — more than the whole
//! generated world costs.
//!
//! So the bound is **a byte budget first, the reference's step count
//! second**: evict oldest until the stack is within *both*
//! `budget_bytes` (default [`DEFAULT_BUDGET_BYTES`], 256 MiB) and
//! [`MAX_STEPS`] (5, the reference's own). One step is always kept if one was
//! pushed, even when it alone exceeds the budget — an undo that silently
//! isn't there is worse than a big one you were told about. In practice:
//!
//! | Grid | Bytes/step | Steps kept |
//! |---|---:|---:|
//! | 1024² | 4 MB | 5 (count-bound) |
//! | 2048² | 16 MB | 5 (count-bound) |
//! | 4096² | 64 MB | 4 (budget-bound) |
//! | 8192² | 256 MB | 1 (budget floor) |
//!
//! Two smaller divergences, both forced rather than chosen:
//!
//! - **The stack is cleared on every generate/load.** The reference does not
//!   clear it, which is survivable there because its grid never changes size
//!   mid-session; here `generate_sized` can, and restoring a 2048² field over
//!   a 4096² world would be a length mismatch, not an undo. [`Self::restore`]
//!   also refuses a length mismatch outright, so the clear is a policy and
//!   the length check is the guard.
//! - **Undo marks flow/climate stale instead of re-running them.** The
//!   reference's `undoLast` calls `computeFlow(true); refreshClimate();
//!   renderNow()` inline. `WorldGen::undo_last`/`redo_last` mark
//!   `PipelineStage::Height` changed over the whole map and return; the
//!   recompute is `recompute_stale_stages`' to run.
//!
//!   This bullet used to say the port "defers those" because "this port's
//!   whole commit path already defers" them, citing `sculpt_commit`. **That
//!   citation contradicted the claim**: `sculpt_commit` ends in
//!   `mark_and_recompute` (`lib.rs`), and so do `carve_fjords`, the erosion
//!   ops and the paint commit. What undo actually did was neither defer nor
//!   recompute — it wrote `ws.field` and marked *nothing*, so the graph
//!   reported a world that was current while every derived stage still held
//!   values computed from the field the undo had just thrown away. Whole-map
//!   marking is the fix, because a snapshot swap cannot say which tiles
//!   differ; not recomputing stays deliberate, since this runs synchronously
//!   on the main thread with no progress channel.
//!
//! **What it does not revert, exactly as in the reference:** `river_mask` /
//! `river_floor` locks written by a Sculpt commit's water hooks. Reverting
//! the height without the locks leaves a later commit's
//! `enforce_river_channels` re-clamping cells to a floor whose channel is no
//! longer carved. That is the reference's own behaviour, and matching it
//! costs 0 MB where diverging costs +130 % per step (a `u8` mask plus a
//! second `f32` field). Stated rather than fixed.
//!
//! ## The rock column, on a GF-8 step only
//!
//! A Rock paint commit (`GEOLOGY_FIRST_SCOPE.md` §4.13, owner Ruling BJ)
//! changes the geology column as well as the field, so its step carries a
//! [`ColumnSnapshot`]: `rock_top`, `rock_sub`, `contact`, `regolith` and the
//! `painted` mask, 10 or 11 B per cell on top of the field's 4 (40.3 MB per
//! step at 2048 × 1311 with the mask, arithmetic). It is charged to the same
//! byte budget. [`HeightUndo::restore_with`] restores both or neither. A step
//! without a column (every other kind) is exactly the step it always was.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

use cartalith_terrain::geology::GeologyColumn;

/// The part of a geology column a Rock paint commit can change (GF-8,
/// `GEOLOGY_FIRST_SCOPE.md` §4.13 step 1): what an undo step restores beside
/// the field. `volcanic_setting` and `construction` are not snapshotted
/// because no paint commit writes them.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnSnapshot {
    pub rock_top: Vec<u8>,
    pub rock_sub: Vec<u8>,
    pub contact: Vec<f32>,
    pub regolith: Vec<f32>,
    /// `None` exactly when the column's own mask is absent, so an undo back
    /// past the first paint restores "nobody painted", not an all-zero mask.
    pub painted: Option<Vec<u8>>,
}

impl ColumnSnapshot {
    /// A copy of `c`'s paintable part.
    pub fn of(c: &GeologyColumn) -> Self {
        ColumnSnapshot {
            rock_top: c.rock_top.clone(),
            rock_sub: c.rock_sub.clone(),
            contact: c.contact.clone(),
            regolith: c.regolith.clone(),
            painted: c.painted.clone(),
        }
    }

    /// Cells covered.
    pub fn len(&self) -> usize {
        self.rock_top.len()
    }

    /// `true` if it covers no cells.
    pub fn is_empty(&self) -> bool {
        self.rock_top.is_empty()
    }

    /// Heap bytes held: 1 + 1 + 4 + 4 per cell, plus 1 with the mask.
    fn bytes(&self) -> usize {
        self.rock_top.len()
            + self.rock_sub.len()
            + std::mem::size_of_val(self.contact.as_slice())
            + std::mem::size_of_val(self.regolith.as_slice())
            + self.painted.as_ref().map_or(0, Vec::len)
    }

    /// Writes this snapshot over `c`. The caller has checked the length.
    fn write_into(&self, c: &mut GeologyColumn) {
        c.rock_top.copy_from_slice(&self.rock_top);
        c.rock_sub.copy_from_slice(&self.rock_sub);
        c.contact.copy_from_slice(&self.contact);
        c.regolith.copy_from_slice(&self.regolith);
        c.painted = self.painted.clone();
    }
}

/// The reference's `MAX_UNDO`. Kept literally; the byte budget is what
/// actually binds on a large world.
pub const MAX_STEPS: usize = 5;

/// 256 MiB. Chosen against `MEMORY_OPTIMIZATION_SCOPE.md`'s measured
/// ~680 MB steady-state at 2048²: it buys the reference's full five steps at
/// every resolution up to and including 2048² (80 MB) while capping the
/// 8192² case at one step instead of five.
pub const DEFAULT_BUDGET_BYTES: usize = 256 * 1024 * 1024;

/// Source of [`UndoStep::id`] and `context_pick_bridge::DragRedo::id`: one
/// process-wide counter, so an id is unique across the undo stack, the redo
/// tail and the drag redo stack, and is never reissued (LLM-5).
static NEXT_STEP_ID: AtomicU64 = AtomicU64::new(1);

/// A fresh step identity (LLM-5, `LLM_ASSISTANT_SCOPE.md` s.3). Never `0`
/// and never repeated in a process. Every step a stack takes gets a new one,
/// including a step an undo moves onto the redo tail (the tail re-snapshots
/// the live field rather than moving the old step), so "the same id is still
/// on top" means "nothing was pushed, popped and pushed back since".
///
/// Why it exists: the grouped undo (`shell/undo_group.gd`) must tell its own
/// undone steps on the redo tail from an unrelated step committed and undone
/// after them. Labels cannot (two `Carve fjords` look alike), depth and bytes
/// cannot (a commit-then-undo leaves both where they were); an identity can.
pub fn next_step_id() -> u64 {
    NEXT_STEP_ID.fetch_add(1, Ordering::Relaxed)
}

/// One reverted-to height field, with the name of the operation that was
/// about to overwrite it.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoStep {
    /// Identity from [`next_step_id`] (LLM-5), assigned when the step is
    /// pushed. Read by [`HeightUndo::ids`]; nothing restores from it.
    pub id: u64,
    /// Short operation label (`"Sculpt commit"`, `"Carve fjords"`) — what the
    /// Edit menu shows after "Undo", the way every DCC labels the row.
    pub label: String,
    /// The height field as it was *before* that operation.
    pub field: Vec<f32>,
    /// GF-8: the geology column as it was before a Rock paint commit;
    /// `None` on every other step.
    pub column: Option<ColumnSnapshot>,
}

impl UndoStep {
    /// Heap bytes this step's snapshot occupies (`f32` count x 4). Feeds the live
    /// total in [`HeightUndo`] and the budget check in `evict`; it must stay in step
    /// with how `push` adds and `restore`/`evict` subtract, or the total drifts.
    fn bytes(&self) -> usize {
        self.field.len() * std::mem::size_of::<f32>() + self.column.as_ref().map_or(0, ColumnSnapshot::bytes)
    }
}

/// A bounded stack of pre-operation height fields. Oldest at the front.
#[derive(Debug)]
pub struct HeightUndo {
    stack: VecDeque<UndoStep>,
    /// Live sum of `stack`'s step bytes — maintained on push/pop rather than
    /// recomputed, so `stats()` is free enough for a menu's `about_to_popup`.
    bytes: usize,
    budget_bytes: usize,
}

impl Default for HeightUndo {
    /// `Default` is [`HeightUndo::new`]: an empty stack with the default budget.
    /// Never a zero budget, which would make every push a bare one-step stack.
    fn default() -> Self {
        Self::new()
    }
}

impl HeightUndo {
    /// An empty stack with [`DEFAULT_BUDGET_BYTES`] and the reference's
    /// [`MAX_STEPS`] count bound. It holds nothing until a destructive operation
    /// pushes; it must not pre-allocate a field.
    pub fn new() -> Self {
        Self { stack: VecDeque::new(), bytes: 0, budget_bytes: DEFAULT_BUDGET_BYTES }
    }

    /// Snapshot `field` before a destructive operation. `label` names the
    /// operation, not the state.
    ///
    /// A zero-length field is not pushed: there is no world to revert to, and
    /// an empty step would occupy a slot that a real one could use.
    pub fn push(&mut self, label: &str, field: &[f32]) {
        self.push_with_column(label, field, None);
    }

    /// [`Self::push`] with a column snapshot on the step (GF-8's Rock paint
    /// commit). `None` is exactly [`Self::push`].
    pub fn push_with_column(&mut self, label: &str, field: &[f32], column: Option<ColumnSnapshot>) {
        if field.is_empty() {
            return;
        }
        let step = UndoStep { id: next_step_id(), label: label.to_string(), field: field.to_vec(), column };
        self.bytes += step.bytes();
        self.stack.push_back(step);
        self.evict();
    }

    /// Drop oldest steps until the stack satisfies both bounds — but never
    /// below one step, so a single snapshot larger than the whole budget is
    /// still an undo rather than a silent no-op.
    fn evict(&mut self) {
        while self.stack.len() > 1 && (self.stack.len() > MAX_STEPS || self.bytes > self.budget_bytes) {
            if let Some(dropped) = self.stack.pop_front() {
                self.bytes -= dropped.bytes();
            }
        }
    }

    /// Pop the newest step and write it back over `field`.
    ///
    /// Returns the step's label on success. `None` when the stack is empty,
    /// or when the snapshot's length no longer matches the live field — the
    /// grid was resized under it, and half-restoring a mismatched field would
    /// be worse than refusing. A refused step is still popped: it can never
    /// become valid again, and leaving it would wedge the stack.
    pub fn restore(&mut self, field: &mut [f32]) -> Option<String> {
        self.restore_with(field, None)
    }

    /// [`Self::restore`], also writing the step's column snapshot back over
    /// `column` (GF-8). **Both or neither**: a step that carries a snapshot
    /// is refused (and popped, as a length mismatch is) when `column` is
    /// `None` or a different length, and nothing is written. A step without
    /// a snapshot leaves `column` untouched.
    pub fn restore_with(&mut self, field: &mut [f32], column: Option<&mut GeologyColumn>) -> Option<String> {
        let step = self.stack.pop_back()?;
        self.bytes -= step.bytes();
        if step.field.len() != field.len() {
            return None;
        }
        match (&step.column, column) {
            (None, _) => {}
            (Some(snap), Some(c)) if snap.len() == c.len() => snap.write_into(c),
            (Some(_), _) => return None,
        }
        field.copy_from_slice(&step.field);
        Some(step.label)
    }

    /// Whether the step [`Self::restore_with`] would pop next carries a
    /// column snapshot, so a caller can snapshot the live column onto the
    /// redo tail before the restore overwrites it.
    pub fn next_has_column(&self) -> bool {
        self.stack.back().is_some_and(|s| s.column.is_some())
    }

    /// Drop everything. Called on generate/load — see the module doc.
    pub fn clear(&mut self) {
        self.stack.clear();
        self.bytes = 0;
    }

    /// How many steps are held right now (after eviction). The history ledger
    /// compares this against its height rows at read time, so it must count exactly
    /// what [`Self::restore`] can still pop.
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Whether there is nothing to undo. Drives the Edit menu's disabled state.
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    /// Bytes currently held by the stack. This is the number the Preferences
    /// ▸ Memory row and the reference's own `#undoMem` readout report.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// The current byte budget [`Self::evict`] enforces. Never below the 4 MiB
    /// floor [`Self::set_budget_bytes`] applies.
    pub fn budget_bytes(&self) -> usize {
        self.budget_bytes
    }

    /// Label of the step [`Self::restore`] would pop next, for the Edit
    /// menu's "Undo <operation>" row.
    pub fn next_label(&self) -> Option<&str> {
        self.stack.back().map(|s| s.label.as_str())
    }

    /// Every held step's label, **newest first** — the order
    /// [`Self::restore`] hands them back in, so the first element is always
    /// [`Self::next_label`].
    ///
    /// The stack has held these labels since it was written; only the newest
    /// one was reachable, so a caller could name the step it was about to
    /// pop and nothing else. Exposing the rest costs no memory, retains
    /// nothing extra and moves no bound — [`Self::evict`] still decides what
    /// is in the stack, and this only reads it. Which is the point: a panel
    /// listing undone steps does not need undo to keep more, it needs to see
    /// what undo already keeps.
    pub fn labels(&self) -> impl ExactSizeIterator<Item = &str> {
        self.stack.iter().rev().map(|s| s.label.as_str())
    }

    /// Every held step's [`UndoStep::id`], **newest first** -- the same order
    /// as [`Self::labels`], so element `i` of each describes the same step
    /// (LLM-5's grouped undo reads the redo tail's through
    /// `WorldGen::redo_offer_ids`). Evicted steps are gone from both.
    pub fn ids(&self) -> impl ExactSizeIterator<Item = u64> + '_ {
        self.stack.iter().rev().map(|s| s.id)
    }

    /// Re-budget, evicting immediately if the new budget is smaller.
    /// Clamped to at least one 1024² field (4 MiB) so a caller cannot set a
    /// budget that makes every push a one-step stack by accident.
    pub fn set_budget_bytes(&mut self, bytes: usize) {
        self.budget_bytes = bytes.max(4 * 1024 * 1024);
        self.evict();
    }
}

/// Unit tests for [`HeightUndo`]: ordering, both eviction bounds, the one-step
/// floor, the length-mismatch guard and byte accounting. Pure `Vec<f32>` fixtures;
/// no Godot, no world.
#[cfg(test)]
mod tests {
    use super::*;

    /// Test fixture: an `n`-cell height field filled with `v`.
    fn field(n: usize, v: f32) -> Vec<f32> {
        vec![v; n]
    }

    /// Protects: restore on an empty stack returns `None`, leaves the field untouched and reports zero depth, bytes and label.
    #[test]
    fn empty_stack_restores_nothing() {
        let mut u = HeightUndo::new();
        let mut f = field(4, 1.0);
        assert_eq!(u.restore(&mut f), None);
        assert_eq!(f, field(4, 1.0));
        assert_eq!(u.depth(), 0);
        assert_eq!(u.bytes(), 0);
        assert_eq!(u.next_label(), None);
    }

    /// Protects: the basic round trip: a pushed snapshot is written back over a mutated field and its label returned.
    #[test]
    fn push_then_restore_reverts_the_field() {
        let mut u = HeightUndo::new();
        let mut f = field(4, 1.0);
        u.push("Carve fjords", &f);
        f.iter_mut().for_each(|v| *v = 9.0);
        assert_eq!(u.restore(&mut f).as_deref(), Some("Carve fjords"));
        assert_eq!(f, field(4, 1.0));
        assert!(u.is_empty());
    }

    /// Protects: LIFO order -- restore hands back the newest step first, each restoring the field state before its operation.
    #[test]
    fn restores_in_reverse_order() {
        let mut u = HeightUndo::new();
        let mut f = field(2, 0.0);
        for step in 1..=3 {
            u.push(&format!("op{step}"), &f);
            f.iter_mut().for_each(|v| *v = step as f32);
        }
        assert_eq!(u.depth(), 3);
        assert_eq!(u.next_label(), Some("op3"));
        assert_eq!(u.restore(&mut f).as_deref(), Some("op3"));
        assert_eq!(f, field(2, 2.0));
        assert_eq!(u.restore(&mut f).as_deref(), Some("op2"));
        assert_eq!(f, field(2, 1.0));
        assert_eq!(u.restore(&mut f).as_deref(), Some("op1"));
        assert_eq!(f, field(2, 0.0));
        assert_eq!(u.restore(&mut f), None);
    }

    /// Protects: the reference's `MAX_UNDO=5` / `shift()` rule: the oldest steps drop and the five survivors restore with the right pre-op values.
    /// The reference's `MAX_UNDO=5` with `undoStack.shift()`: the sixth push
    /// evicts the first, and the oldest reachable state is the fifth-from-last.
    #[test]
    fn count_bound_evicts_oldest() {
        let mut u = HeightUndo::new();
        let mut f = field(2, 0.0);
        for step in 0..8 {
            u.push(&format!("op{step}"), &f);
            f.iter_mut().for_each(|v| *v = (step + 1) as f32);
        }
        assert_eq!(u.depth(), MAX_STEPS);
        assert_eq!(u.next_label(), Some("op7"));
        // Five survivors: op3..op7, holding the pre-op values 3..7.
        for expected in (3..=7).rev() {
            assert_eq!(u.restore(&mut f).as_deref(), Some(format!("op{expected}").as_str()));
            assert_eq!(f, field(2, expected as f32));
        }
        assert!(u.is_empty());
    }

    /// Protects: `labels()` agrees with `next_label()` and `depth()`, is newest-first, and shortens as steps are popped or cleared.
    /// `labels()` is `next_label()` extended to the whole stack, in the same
    /// direction: newest first, first element identical to `next_label()`,
    /// and it shortens as steps are popped.
    #[test]
    fn labels_list_the_whole_stack_newest_first() {
        let mut u = HeightUndo::new();
        let mut f = field(2, 0.0);
        assert_eq!(u.labels().len(), 0, "an empty stack names nothing");
        assert_eq!(u.labels().next(), None);
        for step in 1..=3 {
            u.push(&format!("op{step}"), &f);
            f.iter_mut().for_each(|v| *v = step as f32);
        }
        assert_eq!(u.labels().collect::<Vec<_>>(), vec!["op3", "op2", "op1"]);
        assert_eq!(u.labels().len(), u.depth());
        assert_eq!(u.labels().next(), u.next_label(), "the head must be the next pop");
        u.restore(&mut f);
        assert_eq!(u.labels().collect::<Vec<_>>(), vec!["op2", "op1"]);
        u.clear();
        assert_eq!(u.labels().len(), 0);
    }

    /// Protects: `labels()` is a view of what the stack still holds: names dropped by the count bound or by a shrunk byte budget do not appear.
    /// The list is a view of what the stack **actually holds**, not of what
    /// was pushed: an evicted step is not named, exactly as it is not
    /// counted by `depth()` and not restorable. Eight pushes, five survivors.
    #[test]
    fn labels_do_not_name_evicted_steps() {
        let mut u = HeightUndo::new();
        let f = field(2, 0.0);
        for step in 0..8 {
            u.push(&format!("op{step}"), &f);
        }
        assert_eq!(u.labels().collect::<Vec<_>>(), vec!["op7", "op6", "op5", "op4", "op3"]);

        // ...and the budget bound drops names the same way the count bound
        // does. 4 MiB steps against a 9 MiB budget: two survive, two names.
        let mut b = HeightUndo::new();
        let big = field(1024 * 1024, 0.0);
        for step in 0..5 {
            b.push(&format!("op{step}"), &big);
        }
        assert_eq!(b.labels().len(), 5);
        b.set_budget_bytes(9 * 1024 * 1024);
        assert_eq!(b.labels().collect::<Vec<_>>(), vec!["op4", "op3"]);
        assert_eq!(b.labels().len(), b.depth(), "the list and the depth cannot disagree");
    }

    /// Protects: the maintained byte total (4 bytes per `f32`) follows push, restore and clear exactly.
    #[test]
    fn bytes_tracks_pushes_and_pops() {
        let mut u = HeightUndo::new();
        let mut f = field(1000, 0.0);
        u.push("a", &f);
        assert_eq!(u.bytes(), 4000);
        u.push("b", &f);
        assert_eq!(u.bytes(), 8000);
        u.restore(&mut f);
        assert_eq!(u.bytes(), 4000);
        u.clear();
        assert_eq!(u.bytes(), 0);
        assert_eq!(u.depth(), 0);
    }

    /// Protects: on a large world the byte budget, not the 5-step count, decides how many steps survive.
    /// The budget, not the count, is what binds on a big world. 10 MiB of
    /// budget against 4 MiB steps holds two, not five.
    #[test]
    fn budget_bound_evicts_before_the_count_bound() {
        let mut u = HeightUndo::new();
        u.set_budget_bytes(10 * 1024 * 1024);
        let f = field(1024 * 1024, 0.0); // 4 MiB
        for step in 0..5 {
            u.push(&format!("op{step}"), &f);
        }
        assert_eq!(u.depth(), 2);
        assert!(u.bytes() <= u.budget_bytes());
        assert_eq!(u.next_label(), Some("op4"));
    }

    /// Protects: the one-step floor: a snapshot bigger than the whole budget is kept (and still restores) rather than becoming a silent no-op.
    /// A single step larger than the whole budget is still kept: one big undo
    /// beats a silently absent one. This is the 8192² case.
    #[test]
    fn one_step_survives_an_impossible_budget() {
        let mut u = HeightUndo::new();
        u.set_budget_bytes(4 * 1024 * 1024);
        let mut f = field(4 * 1024 * 1024, 0.5); // 16 MiB, > budget
        u.push("Sculpt commit", &f);
        u.push("Sculpt commit", &f);
        assert_eq!(u.depth(), 1);
        assert!(u.bytes() > u.budget_bytes());
        f[0] = 9.0;
        assert!(u.restore(&mut f).is_some());
        assert_eq!(f[0], 0.5);
    }

    /// Protects: `set_budget_bytes` evicts at once to the new budget instead of waiting for the next push.
    #[test]
    fn shrinking_the_budget_evicts_immediately() {
        let mut u = HeightUndo::new();
        let f = field(1024 * 1024, 0.0); // 4 MiB
        for step in 0..5 {
            u.push(&format!("op{step}"), &f);
        }
        assert_eq!(u.depth(), 5);
        u.set_budget_bytes(9 * 1024 * 1024);
        assert_eq!(u.depth(), 2);
        assert_eq!(u.bytes(), 8 * 1024 * 1024);
    }

    /// Protects: the 4 MiB floor on `set_budget_bytes`, so a zero budget cannot gut undo at every resolution.
    /// The floor stops a caller from setting a budget that would make undo
    /// useless at every resolution.
    #[test]
    fn budget_has_a_floor() {
        let mut u = HeightUndo::new();
        u.set_budget_bytes(0);
        assert_eq!(u.budget_bytes(), 4 * 1024 * 1024);
    }

    /// Protects: a snapshot whose length differs from the live field is never half-written, and is popped so it cannot wedge the stack.
    /// A resized grid: the snapshot is refused *and* dropped, so the next
    /// undo reaches a step that might still fit rather than jamming on this
    /// one forever.
    #[test]
    fn length_mismatch_is_refused_and_dropped() {
        let mut u = HeightUndo::new();
        u.push("op", &field(4, 1.0));
        let mut resized = field(9, 7.0);
        assert_eq!(u.restore(&mut resized), None);
        assert_eq!(resized, field(9, 7.0), "a refused restore must not partially write");
        assert!(u.is_empty(), "a permanently-unusable step is dropped, not left to wedge the stack");
    }

    /// Protects: a zero-length field takes no slot and no bytes.
    #[test]
    fn empty_field_is_not_pushed() {
        let mut u = HeightUndo::new();
        u.push("op", &[]);
        assert!(u.is_empty());
        assert_eq!(u.bytes(), 0);
    }

    /// Protects: (LLM-5): step ids are never 0, strictly newest first, one per
    /// held step, and an evicted step's id leaves with it.
    #[test]
    fn ids_are_unique_newest_first_and_follow_eviction() {
        let mut u = HeightUndo::new();
        for v in 0..7 {
            u.push("step", &field(4, v as f32));
        }
        let ids: Vec<u64> = u.ids().collect();
        // MAX_STEPS (5) held; the literal, not the constant, so a changed
        // bound is noticed here as well as in `count_bound_evicts_oldest`.
        assert_eq!(ids.len(), 5);
        assert!(ids.windows(2).all(|w| w[0] > w[1]), "newest first, strictly: {ids:?}");
        assert!(ids.iter().all(|&i| i != 0), "0 is never issued");
        assert_eq!(u.ids().len(), u.labels().len());
    }

    /// Protects: (LLM-5): a step popped and an equal step pushed back is a
    /// *different* identity, which is what lets the grouped undo tell its own
    /// redo-tail entry from an unrelated commit-then-undo with the same label.
    #[test]
    fn a_pop_and_push_back_is_a_new_identity() {
        let mut u = HeightUndo::new();
        let mut f = field(4, 1.0);
        u.push("Carve fjords", &f);
        let first = u.ids().next().unwrap();
        u.restore(&mut f).unwrap();
        u.push("Carve fjords", &f);
        let second = u.ids().next().unwrap();
        assert_ne!(first, second);
        assert_eq!(u.labels().next(), Some("Carve fjords"));
    }

    /// Protects: `clear` empties the stack, byte total and label, so a following restore finds nothing.
    #[test]
    fn clear_resets_everything() {
        let mut u = HeightUndo::new();
        let mut f = field(16, 1.0);
        u.push("a", &f);
        u.push("b", &f);
        u.clear();
        assert!(u.is_empty());
        assert_eq!(u.bytes(), 0);
        assert_eq!(u.next_label(), None);
        assert_eq!(u.restore(&mut f), None);
    }
}

// ============================================================== the ledger ==

/// What kind of thing a [`LedgerEntry`] is, and therefore what can be done
/// about it.
///
/// | Kind | What it means |
/// |---|---|
/// | [`EntryKind::HeightSnapshot`] | A pre-operation height field is held for it. Reverting is real. |
/// | [`EntryKind::Recorded`] | It happened; no snapshot exists, and the row carries the reason. |
/// | [`EntryKind::Floor`] | A generate or a load. History starts here; nothing before it survives. |
/// | [`EntryKind::WayDelete`] | A way deleted from the map context card; the way itself is held elsewhere. |
/// | [`EntryKind::WayDrag`] | One committed road drag (ET-D4); its ways are held elsewhere. |
/// | [`EntryKind::Annotation`] | One edit of a label, an icon or a landmark name; the stores' before and after are held in `annotation_undo`. |
/// | [`EntryKind::SpherePromote`] | A city-state's sphere made a faction (F26); what it changed is held in `WorldGen::sphere_undo`. |
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A height snapshot was pushed for this entry, in the same call.
    HeightSnapshot,
    /// It happened and cannot be walked back. The `&'static str` is the
    /// reason, shown on the row -- never "not implemented".
    Recorded(&'static str),
    /// A generate or a load: everything before it is gone.
    Floor,
    /// A way deleted from the map context card (Ruling BA, 2026-09-28): the
    /// deleted way itself is held in `context_pick_bridge::WayUndo` under this
    /// row's `seq`, so reverting is real **while that entry is live** -- a
    /// property of the way store it came out of, asked at read time exactly as
    /// a height row asks the height stack's depth. See
    /// [`HistoryLedger::rows_with`].
    WayDelete,
    /// One committed way **drag** (ET-D4: every symmetry copy of one gesture is
    /// one row). The ways it pushed, and the index they sit at, are held in
    /// `context_pick_bridge::WayUndo` under this row's `seq`, with the same
    /// fingerprint liveness rule as [`EntryKind::WayDelete`] -- so reverting
    /// is real **while that entry is live**, asked at read time through the
    /// same `way_live` closure ([`HistoryLedger::rows_with`]). Unlike a delete,
    /// reverting *removes* the held ways, and the entry then moves to a drag
    /// **redo** stack that `redo_last` serves.
    WayDrag,
    /// One edit of the hand-placed labels, the placed icons or the landmark
    /// names (add, move, rename, delete, resize, clear). The store's before and
    /// after are held in `annotation_undo::AnnoUndo` under this row's `seq`, with
    /// the same read-time liveness as [`EntryKind::WayDelete`] (asked through the
    /// same `held_live` closure of [`HistoryLedger::rows_with`]): live while the
    /// store still equals what the edit left behind.
    Annotation,
    /// F26 / Ruling GL: a city-state's sphere made a faction. What it changed
    /// is held in `WorldGen::sphere_undo` under this row's `seq`, live while
    /// `city_state_bridge::promote_live` holds (the new faction is still the
    /// roster's last and still holds every place it took).
    SpherePromote,
}

/// One row of the ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerEntry {
    /// Monotonic, never reused within a session. What the shell passes back
    /// to [`HistoryLedger::steps_to_revert_to`].
    pub seq: u64,
    /// `height`, `paint`, `civ`, `world` -- the icon column, and the field
    /// per-subsystem reversal will key on when it lands.
    pub subsystem: &'static str,
    /// The operation, in the same words the Edit menu uses.
    pub label: String,
    /// What it touched. Free text, built by the call site, because only the
    /// call site knows what the interesting extent is.
    pub detail: String,
    /// Milliseconds since the Unix epoch. `0` when the clock refused.
    pub at_ms: u64,
    pub kind: EntryKind,
}

/// How many rows are kept. Generous because a `Recorded` row is a label and
/// a timestamp -- the memory that matters is [`HeightUndo`]'s, and that has
/// its own byte budget.
pub const MAX_LEDGER: usize = 200;

/// The history **ledger** -- `GUI_GAP_REGISTER.md` **ED-02**,
/// `DCC_SHELL_SPEC.md` section 7.1's proposals 1 and 3.
///
/// ## Why this is not a five-row list of [`HeightUndo`]'s labels
///
/// A previous pass declined to build that list, and the reason it gave is
/// the design constraint here: 7.1 asks for a *ledger with per-subsystem
/// reversal*, and shipping the flat list would have answered the easy half
/// of ED-02 while foreclosing the hard one. The hard half is that this
/// application has seven edit domains with three commit models, and a
/// history panel that shows one of them is a history that lies by omission.
///
/// So the ledger **records every commit** and **reverses the ones it can**,
/// and says per row which it is (see [`EntryKind`]). That is strictly more
/// honest than the list, and it is the shape per-subsystem reversal drops
/// into later: a `Recorded` row already knows its subsystem, so turning one
/// on is a kind change rather than a redesign.
///
/// ## What makes a row reversible is [`HeightUndo`], not this type
///
/// The two are deliberately **not** cross-wired. A `HeightSnapshot` row is
/// reversible exactly while its snapshot is still on the stack, and the
/// stack evicts on its own byte budget -- so [`HistoryLedger::rows`] takes
/// the live depth and marks the newest `depth` height rows reversible and
/// every older one not. One source of truth for "is there a snapshot",
/// asked at read time, rather than two structures that can disagree.
///
/// ## Linear, and only linear
///
/// Photoshop's non-linear history is a documented source of user confusion
/// and this engine has no cheap way to re-apply a divergent branch over a
/// regenerated world (7.1 proposal 3's own conclusion). Reverting to a row
/// pops everything above it, and the row reverted to leaves with them -- the
/// snapshot *is* the state before that operation, so once it is restored the
/// operation is not part of the history any more.
///
/// ## The `COMMITTED` boundary lives here, and it is a mark, not a row
///
/// `design/proposed-2026-09-05/Main.dc.html` draws a labelled rule across the
/// step list -- rows at or below it are inside the project file on disk, rows
/// above it are not -- and its footnote's third clause is *"reverting above
/// COMMITTED asks first"*. The shell derived that boundary itself until
/// 2026-09-06, from `EngineBridge.project_saved`, which is correct within one
/// session and **blank for a project saved in an earlier one**.
///
/// **Adding a `saved` field to a [`LedgerEntry`] would not have fixed that,
/// and the measurement is the reason this is a mark instead.** The ledger
/// does not survive a reload at all: `WorldGen::load_save` records an
/// [`EntryKind::Floor`], and [`Self::record`]'s first statement is
/// `self.entries.clear()` for that kind. Every row written before the save is
/// gone by the time the panel asks the question, so a per-row flag would be a
/// field that is never read back.
///
/// So the boundary is three scalars on the ledger itself:
///
/// | | |
/// |---|---|
/// | [`Self::saved_seq`] | highest `seq` known to be in the file. `None` = no such point |
/// | [`Self::saved_at_ms`] | when the file was written, Unix ms. `None` is a real answer -- placeable rule, unknown age |
/// | [`Self::saved_reverted_past`] | a revert unwound past the mark. A file exists and no row here is in it |
///
/// **`None` and "seq 0" are different claims and are spelled differently.**
/// A world that has never been saved has `saved_seq == None`, and the panel
/// draws no rule rather than one at the bottom of the list.
///
/// ### The save format did not move for this
///
/// The cross-session half is [`WorldGen::load_save`] calling
/// [`Self::mark_saved`] with [`file_written_at_ms`] of the archive it just
/// read -- the file's own last-write time, which every archive has and no
/// writer had to start emitting. An archive written by any earlier build of
/// this port opens with a correctly placed rule and a correct age, because
/// nothing inside the archive is consulted for either.
///
/// [`WorldGen::load_save`]: crate::WorldGen
#[derive(Debug, Default)]
pub struct HistoryLedger {
    entries: VecDeque<LedgerEntry>,
    next_seq: u64,
    /// Highest `seq` inside the project file on disk. See the type's own doc
    /// for why this is a mark and not a column on [`LedgerEntry`].
    saved_seq: Option<u64>,
    /// Unix-epoch milliseconds the file was written, when that could be
    /// established at all.
    saved_at_ms: Option<u64>,
    /// Set by [`Self::truncate_to`] / [`Self::pop_newest_height`] when the
    /// undone rows reach the mark -- the state on screen is now *older* than
    /// the file, which is neither "saved" nor "never saved".
    saved_reverted_past: bool,
}

impl HistoryLedger {
    /// An empty ledger: no rows, `seq` counter at zero, no saved mark. Equivalent
    /// to `Default`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Unix-epoch milliseconds, or `None` when the clock refuses. Callers
    /// that must produce a number use [`Self::now_ms`]; callers recording a
    /// *claim* about when something happened keep the `None`.
    fn now_ms_opt() -> Option<u64> {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| d.as_millis() as u64)
    }

    /// [`Self::now_ms_opt`] with a refused clock collapsed to `0` -- for stamping
    /// a row, where a number is required. Never used to claim *when a file was
    /// written*; that keeps the `None`.
    fn now_ms() -> u64 {
        Self::now_ms_opt().unwrap_or(0)
    }

    /// Append one entry and return its `seq`.
    ///
    /// A [`EntryKind::Floor`] entry **clears everything before it** rather
    /// than merely marking a boundary, because that is what actually
    /// happens: `HeightUndo::clear` runs on every generate and load, so a row
    /// above a floor could never be reverted to and drawing it would be an
    /// offer the engine cannot keep.
    pub fn record(
        &mut self,
        subsystem: &'static str,
        label: impl Into<String>,
        detail: impl Into<String>,
        kind: EntryKind,
    ) -> u64 {
        if kind == EntryKind::Floor {
            self.entries.clear();
            // ...and the saved mark with them. A generate produces a world
            // that is on no disk anywhere; a load produces one that is, and
            // `WorldGen::load_save` re-marks immediately after this call
            // rather than this method guessing which floor it is holding.
            self.saved_seq = None;
            self.saved_at_ms = None;
            self.saved_reverted_past = false;
        }
        self.next_seq += 1;
        self.entries.push_back(LedgerEntry {
            seq: self.next_seq,
            subsystem,
            label: label.into(),
            detail: detail.into(),
            at_ms: Self::now_ms(),
            kind,
        });
        while self.entries.len() > MAX_LEDGER {
            self.entries.pop_front();
        }
        self.next_seq
    }

    /// How many rows are held. **Test-only**, and gated so it says so:
    /// `rows()` is what every production reader uses, and this and a
    /// matching `is_empty()` sat next to it unconditionally with no caller
    /// outside `#[cfg(test)]` — `cargo check` reported both as dead while
    /// `cargo test` still compiled them, so the warning was permanent and
    /// ignorable. `is_empty()` had no caller at all and is gone.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Every row, oldest first, each paired with whether a snapshot is still
    /// held for it.
    ///
    /// `height_depth` is [`HeightUndo::depth`]: the newest that many
    /// `HeightSnapshot` rows are reversible and every older one is not,
    /// because the stack evicts oldest-first. This is the only place the two
    /// structures meet, and they meet at read time so they cannot drift.
    pub fn rows(&self, height_depth: usize) -> Vec<(&LedgerEntry, bool)> {
        self.rows_with(height_depth, &|_| false)
    }

    /// [`Self::rows`] with the second reversible kind: an
    /// [`EntryKind::WayDelete`], [`EntryKind::WayDrag`] or [`EntryKind::Annotation`] row is live exactly
    /// when `way_live(seq)` says its held way(s) can still be put back (delete)
    /// or taken out again (drag). The height half is
    /// unchanged. Two sources of liveness, each asked at read time, and
    /// still one answer per row.
    pub fn rows_with(&self, height_depth: usize, way_live: &dyn Fn(u64) -> bool) -> Vec<(&LedgerEntry, bool)> {
        let mut seen = 0usize;
        let mut flags: Vec<bool> = Vec::with_capacity(self.entries.len());
        for e in self.entries.iter().rev() {
            let live = (e.kind == EntryKind::HeightSnapshot && seen < height_depth)
                || (matches!(e.kind, EntryKind::WayDelete | EntryKind::WayDrag | EntryKind::Annotation | EntryKind::SpherePromote) && way_live(e.seq));
            if e.kind == EntryKind::HeightSnapshot {
                seen += 1;
            }
            flags.push(live);
        }
        flags.reverse();
        self.entries.iter().zip(flags).collect()
    }

    /// How many [`HeightUndo::restore`] calls it takes to get back to `seq`,
    /// or `None` when that row is not a live snapshot.
    ///
    /// The count is *"this row plus every height snapshot above it"* -- the
    /// linear rule stated as arithmetic. `Recorded` rows above it are not
    /// counted because there is nothing to pop for them; they are dropped
    /// from the ledger by [`Self::truncate_to`] all the same, since claiming
    /// an operation is still in effect after the field under it was rolled
    /// back would be the worse lie.
    pub fn steps_to_revert_to(&self, seq: u64, height_depth: usize) -> Option<usize> {
        self.steps_to_revert_to_with(seq, height_depth, &|_| false)
    }

    /// [`Self::steps_to_revert_to`] over [`Self::rows_with`]: the count is
    /// every **live** row at or above `seq`, of either reversible kind -- one
    /// unified undo step each. A way row that is no longer live is passed over
    /// exactly as a `Recorded` row is (there is nothing to put back), and
    /// [`Self::truncate_to`] drops it all the same.
    pub fn steps_to_revert_to_with(&self, seq: u64, height_depth: usize, way_live: &dyn Fn(u64) -> bool) -> Option<usize> {
        let rows = self.rows_with(height_depth, way_live);
        let idx = rows.iter().position(|(e, _)| e.seq == seq)?;
        if !rows[idx].1 {
            return None;
        }
        Some(rows[idx..].iter().filter(|(_, live)| *live).count())
    }

    /// The highest `seq` ever issued (`0` before any row). Rows are never
    /// reissued, so this moves exactly when something is [`Self::record`]ed --
    /// the stamp the drag-redo stack uses to notice that a commit happened since
    /// its undo (`context_pick_bridge::WayUndo`). Removing a row does not move it.
    pub fn last_seq(&self) -> u64 {
        self.next_seq
    }

    /// `seq` of the newest [`EntryKind::HeightSnapshot`] row, or `None` when
    /// the ledger holds none -- what the unified undo compares against the
    /// newest live way row to decide which of the two a plain `Edit ▸ Undo`
    /// reverts.
    pub fn newest_height_seq(&self) -> Option<u64> {
        self.entries.iter().rev().find(|e| e.kind == EntryKind::HeightSnapshot).map(|e| e.seq)
    }

    /// Drop the one row carrying `seq` -- the way-restore half of a plain
    /// undo, [`Self::pop_newest_height`]'s twin. `false` when no row has it.
    /// Invalidates the `COMMITTED` mark by the same rule the other two removal
    /// paths use.
    pub fn remove_seq(&mut self, seq: u64) -> bool {
        let Some(pos) = self.entries.iter().position(|e| e.seq == seq) else { return false };
        self.entries.remove(pos);
        self.invalidate_mark_at_or_below(seq);
        true
    }

    /// Drop `seq` and everything after it -- what a successful revert leaves
    /// behind.
    ///
    /// Reverting *to* a row at or below the saved mark throws away work that
    /// is in the file, so the boundary stops being placeable and says which
    /// way it went. The panel's own confirmation already warns about exactly
    /// this gesture (*"this reverts past the COMMITTED rule"*); leaving the
    /// mark standing afterwards would draw the rule below every remaining row
    /// and claim the file matches a state it does not.
    pub fn truncate_to(&mut self, seq: u64) {
        while self.entries.back().is_some_and(|e| e.seq >= seq) {
            self.entries.pop_back();
        }
        self.invalidate_mark_at_or_below(seq);
    }

    /// Drop the newest height row -- for the plain `Edit > Undo`, which pops
    /// one snapshot without going through a row.
    pub fn pop_newest_height(&mut self) {
        if let Some(pos) = self.entries.iter().rposition(|e| e.kind == EntryKind::HeightSnapshot) {
            let seq = self.entries[pos].seq;
            self.entries.remove(pos);
            // The newest *height* row is not always the newest row: a paint
            // or civ commit above it is `Recorded` and is not popped here. So
            // this asks the removed row's own seq rather than assuming the
            // undo happened above the mark.
            self.invalidate_mark_at_or_below(seq);
        }
    }

    /// Shared by the two removal paths: a row at or below [`Self::saved_seq`]
    /// has just been undone, so the file on disk no longer matches anything
    /// still listed.
    ///
    /// Eviction by [`MAX_LEDGER`] deliberately does **not** call this -- those
    /// rows are older than the save and are still in the file; forgetting
    /// their names is not unwinding them.
    fn invalidate_mark_at_or_below(&mut self, seq: u64) {
        if self.saved_seq.is_some_and(|s| seq <= s) {
            self.saved_seq = None;
            self.saved_at_ms = None;
            self.saved_reverted_past = true;
        }
    }

    /// Everything at or below the newest `seq` issued is now in the project
    /// file on disk. `at_ms` is when that file was written, Unix ms, and
    /// **stays `None` when it is not known** -- a placeable rule whose age is
    /// unknown is a different thing from one drawn at "just now".
    ///
    /// Called from two places and they are the two ways a world can equal a
    /// file: `project_save_with_documents` after the bytes land, and
    /// `load_save` after the archive's own floor row.
    pub fn mark_saved(&mut self, at_ms: Option<u64>) {
        self.saved_seq = Some(self.next_seq);
        self.saved_at_ms = at_ms;
        self.saved_reverted_past = false;
    }

    /// [`Self::mark_saved`] with this machine's clock -- the save side, where
    /// the write just happened here.
    pub fn mark_saved_now(&mut self) {
        self.mark_saved(Self::now_ms_opt());
    }

    /// Highest `seq` that is inside the file on disk, or `None` when no such
    /// point is known.
    pub fn saved_seq(&self) -> Option<u64> {
        self.saved_seq
    }

    /// When the file was written, Unix ms. `None` even while
    /// [`Self::saved_seq`] is `Some` is a legitimate pair.
    pub fn saved_at_ms(&self) -> Option<u64> {
        self.saved_at_ms
    }

    /// Whether the mark was lost to a revert rather than never set. The panel
    /// says different things for the two, because they are different facts.
    pub fn saved_reverted_past(&self) -> bool {
        self.saved_reverted_past
    }

    /// Forget every row and the saved mark, **without** setting
    /// `saved_reverted_past`: clearing is not a revert. Called alongside
    /// `HeightUndo::clear`, because with the snapshots gone no row could be reverted
    /// to. The `seq` counter is deliberately left alone so `seq`s stay unique.
    pub fn clear(&mut self) {
        self.entries.clear();
        // `clear_undo()` throws the snapshots away, so no row here could be
        // reverted to anyway. The mark goes with them rather than surviving
        // as a boundary across an empty list.
        self.saved_seq = None;
        self.saved_at_ms = None;
        self.saved_reverted_past = false;
    }
}

/// Unix-epoch milliseconds of `path`'s last write, or `None` when the
/// filesystem will not say.
///
/// This is the whole of the cross-session `COMMITTED` boundary's age, and it
/// is why the save format did not have to change: a project archive's own
/// mtime is when it was last written, which is what a save is, and every
/// archive ever written by this port has one. A stamp inside the archive
/// would have been a format addition whose absence in older files had to be
/// spelled "unknown" — this reaches the same answer for those files instead
/// of the same gap.
///
/// `None` on any refusal (the file was moved between the read and this call,
/// a filesystem with no mtime, a platform error). The caller keeps the `None`
/// rather than substituting `now`, which would report a years-old project as
/// saved this minute.
pub fn file_written_at_ms(path: &str) -> Option<u64> {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as u64)
}

/// Unit tests for [`HistoryLedger`]: floors, reversibility read from the live
/// stack depth, the linear revert rule, `MAX_LEDGER` eviction, the `COMMITTED`
/// mark's life cycle, Ruling BA's way rows and [`file_written_at_ms`].
#[cfg(test)]
mod ledger_tests {
    use super::*;

    /// Test fixture: five rows, seq 1..=5 -- Floor, Recorded (civ), height,
    /// Recorded (paint), height. Tests below quote seq numbers against this shape.
    fn ledger() -> HistoryLedger {
        let mut l = HistoryLedger::new();
        l.record("world", "Generate world", "seed 1", EntryKind::Floor);
        l.record("civ", "Settlement dropped", "Sedge Ford", EntryKind::Recorded("no snapshot"));
        l.record("height", "Carve fjords", "512 sq", EntryKind::HeightSnapshot);
        l.record("paint", "Paint commit", "412 cells", EntryKind::Recorded("no snapshot"));
        l.record("height", "Sculpt commit", "512 sq", EntryKind::HeightSnapshot);
        l
    }

    /// Protects: a Floor row (generate/load) wipes earlier rows -- it is a start of history, not a divider.
    #[test]
    fn a_floor_clears_everything_before_it() {
        let mut l = ledger();
        assert_eq!(l.len(), 5);
        l.record("world", "Generate world", "seed 2", EntryKind::Floor);
        assert_eq!(l.len(), 1, "a generate is a floor, not a divider");
        assert_eq!(l.rows(0)[0].0.label, "Generate world");
    }

    /// Protects: the only meeting point of ledger and stack: exactly the newest `depth` height rows are offered as reversible, evicted ones are not.
    /// The one place the two structures meet: with two snapshots on the
    /// stack both height rows are live; with one, only the newer is.
    #[test]
    fn reversibility_follows_the_live_stack_depth() {
        let l = ledger();
        let live: Vec<bool> = l.rows(2).iter().map(|(_, b)| *b).collect();
        assert_eq!(live, vec![false, false, true, false, true]);
        let live1: Vec<bool> = l.rows(1).iter().map(|(_, b)| *b).collect();
        assert_eq!(live1, vec![false, false, false, false, true], "an evicted row is not offered");
        let live0: Vec<bool> = l.rows(0).iter().map(|(_, b)| *b).collect();
        assert!(live0.iter().all(|b| !b), "an empty stack offers nothing");
    }

    /// Protects: a `Recorded` or `Floor` row is never flagged reversible at any stack depth.
    #[test]
    fn a_recorded_row_is_never_reversible_however_deep_the_stack() {
        let l = ledger();
        for depth in 0..6 {
            for (e, live) in l.rows(depth) {
                if e.kind != EntryKind::HeightSnapshot {
                    assert!(!live, "{} was offered as reversible", e.label);
                }
            }
        }
    }

    /// Protects: `steps_to_revert_to` counts the row plus the live height rows above it, refuses evicted and Recorded rows, and does not panic on an unknown seq.
    #[test]
    fn reverting_counts_this_row_and_every_snapshot_above_it() {
        let l = ledger();
        let rows = l.rows(2);
        let fjords = rows.iter().find(|(e, _)| e.label == "Carve fjords").unwrap().0.seq;
        let sculpt = rows.iter().find(|(e, _)| e.label == "Sculpt commit").unwrap().0.seq;
        assert_eq!(l.steps_to_revert_to(sculpt, 2), Some(1));
        assert_eq!(l.steps_to_revert_to(fjords, 2), Some(2));
        // with only one snapshot left, the older row is not an offer at all
        assert_eq!(l.steps_to_revert_to(fjords, 1), None);
        // and neither is a recorded row, ever
        let paint = rows.iter().find(|(e, _)| e.label == "Paint commit").unwrap().0.seq;
        assert_eq!(l.steps_to_revert_to(paint, 2), None);
        assert_eq!(l.steps_to_revert_to(9999, 2), None, "an unknown seq is not a panic");
    }

    /// Protects: linear history: `truncate_to` removes the target row and everything after it, Recorded rows included.
    #[test]
    fn a_revert_takes_everything_above_it_with_it() {
        let mut l = ledger();
        let seqs: Vec<u64> = l.rows(2).iter().map(|(e, _)| e.seq).collect();
        l.truncate_to(seqs[2]);
        let left: Vec<&str> = l.rows(0).iter().map(|(e, _)| e.label.as_str()).collect();
        assert_eq!(left, vec!["Generate world", "Settlement dropped"]);
    }

    /// Protects: `pop_newest_height` removes the newest height row even when a Recorded row is newer, and is a no-op when no height row remains.
    #[test]
    fn a_plain_undo_removes_the_newest_snapshot_and_not_a_recorded_row() {
        let mut l = ledger();
        l.pop_newest_height();
        let left: Vec<&str> = l.rows(0).iter().map(|(e, _)| e.label.as_str()).collect();
        assert_eq!(
            left,
            vec!["Generate world", "Settlement dropped", "Carve fjords", "Paint commit"]
        );
        l.pop_newest_height();
        let left2: Vec<&str> = l.rows(0).iter().map(|(e, _)| e.label.as_str()).collect();
        assert_eq!(left2, vec!["Generate world", "Settlement dropped", "Paint commit"]);
        // with no snapshots left it is a no-op, not a pop of something else
        l.pop_newest_height();
        assert_eq!(l.len(), 3);
    }

    /// Protects: `MAX_LEDGER` caps the row count and evicts oldest-first.
    #[test]
    fn the_ledger_is_bounded_and_drops_the_oldest() {
        let mut l = HistoryLedger::new();
        for i in 0..(MAX_LEDGER + 20) {
            l.record("civ", format!("op{i}"), "", EntryKind::Recorded("r"));
        }
        assert_eq!(l.len(), MAX_LEDGER);
        assert_eq!(l.rows(0)[0].0.label, "op20", "the oldest twenty were dropped");
    }

    // -- the `COMMITTED` boundary ------------------------------------------
    //
    // A wall-clock instant used as a literal, so the assertions below pin the
    // value that was handed in rather than whatever `now_ms_opt()` returns:
    // 2023-11-14T22:13:20Z.
    /// A fixed, plausible Unix-epoch-millisecond write time (2023-11-14T22:13:20Z,
    /// a labelled judgement: any literal would do) handed to `mark_saved`.
    const WRITTEN_AT: u64 = 1_700_000_000_000;

    /// Protects: never saved is `None`/`None`/`false`, a different claim from a mark at seq 0 or a reverted-past mark.
    /// The never-saved case, which the panel must draw as *no rule* rather
    /// than a rule at seq 0. All three answers are absent, and absent is a
    /// different value from zero.
    #[test]
    fn a_world_that_was_never_saved_has_no_boundary() {
        let l = ledger();
        assert_eq!(l.saved_seq(), None);
        assert_eq!(l.saved_at_ms(), None);
        assert!(!l.saved_reverted_past(), "never saved is not the same fact as reverted past");
    }

    /// Protects: `mark_saved` places the `COMMITTED` mark at the newest row's seq and records the given write time.
    /// The mark sits at the newest row, stated two ways: against the row's own
    /// `seq` (the relationship the panel needs -- everything at or below it is
    /// in the file) and against the literal `5`, since `ledger()` records five
    /// rows into a fresh counter.
    #[test]
    fn mark_saved_puts_the_boundary_at_the_newest_row() {
        let mut l = ledger();
        l.mark_saved(Some(WRITTEN_AT));
        let rows = l.rows(0);
        let newest = rows[rows.len() - 1].0.seq;
        assert_eq!(l.saved_seq(), Some(newest));
        assert_eq!(l.saved_seq(), Some(5));
        assert_eq!(l.saved_at_ms(), Some(WRITTEN_AT));
        assert!(!l.saved_reverted_past());
    }

    /// Protects: an unknown file time stays `None` while the mark is still placeable; it never becomes "now".
    /// A file whose write time the filesystem would not give up: the rule is
    /// still placeable and its age is still unknown. Two facts, and the second
    /// is not allowed to become "just now".
    #[test]
    fn an_unknown_write_time_stays_unknown() {
        let mut l = ledger();
        l.mark_saved(None);
        assert_eq!(l.saved_seq(), Some(5), "the boundary is placeable without a time");
        assert_eq!(l.saved_at_ms(), None);
    }

    /// Protects: a generate's Floor clears the saved mark with the rows -- a fresh world is on no disk.
    /// The generate case. A floor clears the rows, and the mark goes with them
    /// -- a freshly generated world is on no disk anywhere.
    #[test]
    fn a_generate_floor_clears_the_boundary() {
        let mut l = ledger();
        l.mark_saved(Some(WRITTEN_AT));
        assert_eq!(l.saved_seq(), Some(5));
        l.record("world", "Generate world", "seed 2", EntryKind::Floor);
        assert_eq!(l.saved_seq(), None);
        assert_eq!(l.saved_at_ms(), None);
        assert!(!l.saved_reverted_past());
    }

    /// Protects: the `load_save` order (Floor, then `mark_saved`): the floor is the saved row, and later edits sit above it without moving it.
    /// The cross-session case at this type's own level, in the order
    /// `WorldGen::load_save` runs it: the load's floor clears everything, and
    /// the mark is set on the floor immediately after. The boundary is then
    /// the only row, and every later edit lands above it.
    #[test]
    fn a_load_marks_the_floor_it_just_recorded() {
        let mut l = ledger();
        let floor = l.record("world", "Open project", "512 x 512", EntryKind::Floor);
        l.mark_saved(Some(WRITTEN_AT));
        assert_eq!(l.saved_seq(), Some(floor));
        assert_eq!(l.saved_at_ms(), Some(WRITTEN_AT));
        assert_eq!(l.len(), 1, "the floor cleared the rows a previous session left");

        let after = l.record("height", "Carve fjords", "512 sq", EntryKind::HeightSnapshot);
        assert!(after > l.saved_seq().unwrap(), "an edit after the load is above the rule");
        assert_eq!(l.saved_seq(), Some(floor), "and does not move it");
    }

    /// Protects: reverting at or below the mark clears it and sets `saved_reverted_past`; reverting above it leaves the mark untouched.
    /// Reverting *to* the saved row, or below it, unwinds work that is in the
    /// file -- so the boundary stops being placeable and says which of the two
    /// reasons it is. Reverting above it leaves the mark alone.
    #[test]
    fn reverting_at_or_below_the_boundary_replaces_it_with_a_reason() {
        // Five rows, saved (mark at 5), then two edits since the save.
        /// Test fixture: [`ledger`], saved (mark at seq 5), then a Recorded row (6) and
        /// a height row (7) above the mark.
        fn saved_then_edited() -> HistoryLedger {
            let mut l = ledger();
            l.mark_saved(Some(WRITTEN_AT));
            l.record("civ", "Rename", "Sevjuniana", EntryKind::Recorded("no snapshot"));
            l.record("height", "Sculpt commit", "512 sq", EntryKind::HeightSnapshot);
            l
        }
        assert_eq!(saved_then_edited().saved_seq(), Some(5));

        // Above the rule: rows 6 and 7 are unsaved work, and unwinding them
        // leaves the file's own state exactly where it was.
        let mut above = saved_then_edited();
        above.truncate_to(6);
        assert_eq!(above.saved_seq(), Some(5));
        assert_eq!(above.saved_at_ms(), Some(WRITTEN_AT));
        assert!(!above.saved_reverted_past());

        // Exactly at it -- the boundary row is itself unwound.
        let mut at = saved_then_edited();
        at.truncate_to(5);
        assert_eq!(at.saved_seq(), None, "the saved row itself was unwound");
        assert!(at.saved_reverted_past());
        assert_eq!(at.saved_at_ms(), None, "no age for a boundary that is not there");

        // Below it.
        let mut below = saved_then_edited();
        below.truncate_to(3);
        assert_eq!(below.saved_seq(), None);
        assert!(below.saved_reverted_past());
    }

    /// Protects: a plain undo invalidates the mark by the popped height row's own seq, not by position in the list.
    /// `Edit > Undo` pops the newest *height* row, which is not always the
    /// newest row -- so the invalidation asks that row's own `seq`. Here the
    /// mark is above the height row being popped, and the boundary survives;
    /// mark below it and it does not.
    #[test]
    fn a_plain_undo_invalidates_only_when_it_reaches_the_boundary() {
        // `ledger()`'s newest height row is seq 5 (Sculpt commit).
        let mut kept = HistoryLedger::new();
        kept.record("height", "Carve fjords", "", EntryKind::HeightSnapshot);
        kept.mark_saved(Some(WRITTEN_AT));
        kept.record("height", "Sculpt commit", "", EntryKind::HeightSnapshot);
        kept.pop_newest_height();
        assert_eq!(kept.saved_seq(), Some(1), "the undone row was above the rule");
        assert!(!kept.saved_reverted_past());

        let mut lost = ledger();
        lost.mark_saved(Some(WRITTEN_AT));
        lost.pop_newest_height();
        assert_eq!(lost.saved_seq(), None, "seq 5 was the rule and it was just undone");
        assert!(lost.saved_reverted_past());
    }

    /// Protects: Ruling BA's `WayDelete` row is live exactly when `way_live(seq)` says so, counted by revert-to like a height row, and never offered by plain `rows()`.
    /// Ruling BA's way row: live only while `way_live` says so, and counted
    /// by a revert-to exactly like a height row. `ledger()` is seqs 1..=5;
    /// the way delete below is seq 6, above the Sculpt commit (5).
    #[test]
    fn a_way_delete_row_is_reversible_while_its_way_is_held() {
        let mut l = ledger();
        let way = l.record("civ", "Delete way", "Old Road", EntryKind::WayDelete);
        assert_eq!(way, 6);
        let held = |s: u64| s == 6;
        let live: Vec<bool> = l.rows_with(2, &held).iter().map(|(_, b)| *b).collect();
        assert_eq!(live, vec![false, false, true, false, true, true]);
        // Not held: the row is drawn and not offered, like a Recorded row.
        let gone: Vec<bool> = l.rows_with(2, &|_| false).iter().map(|(_, b)| *b).collect();
        assert_eq!(gone, vec![false, false, true, false, true, false]);
        // `rows()` alone never offers a way row.
        assert!(!l.rows(2)[5].1);
        // Reverting to the fjords row (seq 3): fjords, sculpt, the way -- 3.
        assert_eq!(l.steps_to_revert_to_with(3, 2, &held), Some(3));
        assert_eq!(l.steps_to_revert_to_with(3, 2, &|_| false), Some(2));
        assert_eq!(l.steps_to_revert_to_with(6, 2, &held), Some(1));
        assert_eq!(l.steps_to_revert_to_with(6, 2, &|_| false), None);
        assert_eq!(l.newest_height_seq(), Some(5), "a way row is not a height row");
    }

    /// Protects: `remove_seq` drops only the named row, reports a missing one as `false`, and invalidates the mark only for rows inside the file.
    #[test]
    fn remove_seq_drops_one_row_and_respects_the_boundary() {
        let mut l = ledger();
        l.mark_saved(Some(WRITTEN_AT)); // mark at 5
        let way = l.record("civ", "Delete way", "", EntryKind::WayDelete); // 6
        assert!(l.remove_seq(way));
        assert_eq!(l.len(), 5);
        assert_eq!(l.saved_seq(), Some(5), "row 6 was above the rule");
        assert!(!l.remove_seq(way), "already gone");
        assert!(l.remove_seq(2));
        assert_eq!(l.saved_seq(), None, "row 2 was inside the file");
        assert!(l.saved_reverted_past());
        let left: Vec<&str> = l.rows(0).iter().map(|(e, _)| e.label.as_str()).collect();
        assert_eq!(left, vec!["Generate world", "Carve fjords", "Paint commit", "Sculpt commit"]);
    }

    /// Protects: `clear` drops the mark but does not set `saved_reverted_past`; clearing is not a revert.
    #[test]
    fn clearing_the_ledger_drops_the_boundary_without_blaming_a_revert() {
        let mut l = ledger();
        l.mark_saved(Some(WRITTEN_AT));
        l.clear();
        assert_eq!(l.saved_seq(), None);
        assert_eq!(l.saved_at_ms(), None);
        assert!(!l.saved_reverted_past());
    }

    /// Protects: `MAX_LEDGER` eviction forgets old names without moving or invalidating the saved mark.
    /// `MAX_LEDGER` eviction forgets old rows' *names*; it does not unwind
    /// them, and they are still in the file. The boundary must not move.
    #[test]
    fn eviction_does_not_disturb_the_boundary() {
        let mut l = HistoryLedger::new();
        l.record("world", "Generate world", "", EntryKind::Floor);
        l.mark_saved(Some(WRITTEN_AT));
        for i in 0..(MAX_LEDGER + 20) {
            l.record("civ", format!("op{i}"), "", EntryKind::Recorded("r"));
        }
        assert_eq!(l.len(), MAX_LEDGER);
        assert_eq!(l.saved_seq(), Some(1), "seq 1 is evicted from the list, not from the file");
        assert_eq!(l.saved_at_ms(), Some(WRITTEN_AT));
        assert!(!l.saved_reverted_past());
    }

    /// Protects: `file_written_at_ms` returns epoch **milliseconds** close to now for a real file and `None` for a missing or empty path.
    /// [`file_written_at_ms`] over a file this test just wrote, and over one
    /// that is not there. The window is deliberately wide -- the assertion is
    /// that a real epoch-milliseconds figure comes back, not a timing.
    #[test]
    fn file_written_at_ms_reads_a_real_mtime_and_refuses_a_missing_path() {
        let dir = std::env::temp_dir().join("cartalith_undo_mtime_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("probe.zip");
        std::fs::write(&path, b"not really a zip").unwrap();

        let at = file_written_at_ms(path.to_str().unwrap()).expect("a file has an mtime");
        let now = HistoryLedger::now_ms_opt().expect("this platform has a clock");
        // 2001-09-09T01:46:40Z: any plausible mtime is far above it, and a
        // seconds-instead-of-milliseconds bug lands far below it.
        assert!(at > 1_000_000_000_000, "epoch milliseconds, not seconds: {at}");
        assert!(at <= now + 60_000, "an mtime cannot be a minute in the future: {at} vs {now}");
        assert!(now - at.min(now) < 600_000, "written seconds ago, not hours: {at} vs {now}");

        std::fs::remove_file(&path).unwrap();
        assert_eq!(file_written_at_ms(path.to_str().unwrap()), None);
        assert_eq!(file_written_at_ms(""), None);
    }

    /// Protects: ET-D4's `WayDrag` row is live exactly when `way_live(seq)` says so (same rule as `WayDelete`), is counted by revert-to, is never offered by plain `rows()`, is not a height row, and `last_seq` follows `record` but not `remove_seq`.
    #[test]
    fn a_way_drag_row_follows_way_live_like_a_delete_and_last_seq_tracks_record() {
        let mut l = ledger();
        assert_eq!(l.last_seq(), 5);
        let drag = l.record("civ", "Draw road", "hand-drawn drag", EntryKind::WayDrag);
        assert_eq!((drag, l.last_seq()), (6, 6));
        let held = |s: u64| s == 6;
        let live: Vec<bool> = l.rows_with(2, &held).iter().map(|(_, b)| *b).collect();
        assert_eq!(live, vec![false, false, true, false, true, true]);
        let gone: Vec<bool> = l.rows_with(2, &|_| false).iter().map(|(_, b)| *b).collect();
        assert_eq!(gone, vec![false, false, true, false, true, false]);
        assert!(!l.rows(2)[5].1, "plain rows() never offers a way row");
        assert_eq!(l.steps_to_revert_to_with(6, 2, &held), Some(1));
        assert_eq!(l.steps_to_revert_to_with(6, 2, &|_| false), None);
        assert_eq!(l.steps_to_revert_to_with(3, 2, &held), Some(3));
        assert_eq!(l.newest_height_seq(), Some(5), "a drag row is not a height row");
        assert!(l.remove_seq(drag));
        assert_eq!(l.last_seq(), 6, "removing a row never rewinds the counter: seq stays monotone");
        assert_eq!(l.record("civ", "Draw track", "", EntryKind::WayDrag), 7);
    }

    /// Protects: an `Annotation` row follows the held-live closure exactly as a way row does, counts in revert-to, is never offered by plain `rows()` and is not a height row.
    #[test]
    fn an_annotation_row_follows_the_held_live_closure() {
        let mut l = ledger();
        let a = l.record("annotations", "Move label", "", EntryKind::Annotation);
        assert_eq!(a, 6);
        let held = |s: u64| s == 6;
        let live: Vec<bool> = l.rows_with(2, &held).iter().map(|(_, b)| *b).collect();
        assert_eq!(live, vec![false, false, true, false, true, true]);
        assert!(!l.rows(2)[5].1, "plain rows() never offers an annotation row");
        assert_eq!(l.steps_to_revert_to_with(6, 2, &held), Some(1));
        assert_eq!(l.steps_to_revert_to_with(6, 2, &|_| false), None);
        assert_eq!(l.newest_height_seq(), Some(5), "an annotation row is not a height row");
    }

    /// Protects: `seq` is what the shell round-trips, so it never repeats within a session -- including across a floor, which clears the rows but not the counter.
    #[test]
    fn seq_never_repeats_across_a_floor() {
        let mut l = HistoryLedger::new();
        let a = l.record("height", "a", "", EntryKind::HeightSnapshot);
        let b = l.record("world", "Generate", "", EntryKind::Floor);
        let c = l.record("height", "c", "", EntryKind::HeightSnapshot);
        assert!(a < b && b < c);
    }
}

/// GF-8's column snapshot on an undo step (`GEOLOGY_FIRST_SCOPE.md` §4.13
/// step 1): both-or-neither restore, the refusal without a column, and the
/// byte charge. The pre-GF-8 tests above are untouched, which is §7 GF-8's
/// "the existing undo tests are unchanged".
#[cfg(test)]
mod column_tests {
    use super::*;
    use cartalith_terrain::geology::{Construction, NO_LAYER};

    /// A 4-cell column whose every paintable byte is `v`-derived, so two
    /// columns built from different `v` differ in every array.
    fn col(v: u8) -> GeologyColumn {
        GeologyColumn {
            rock_top: vec![v; 4],
            rock_sub: vec![NO_LAYER; 4],
            contact: vec![f32::NAN; 4],
            regolith: vec![v as f32 * 0.001; 4],
            volcanic_setting: vec![0; 4],
            construction: Construction::Off,
            painted: (v > 0).then(|| vec![1; 4]),
        }
    }

    /// Bit view, NaN included.
    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    #[test]
    fn a_column_step_restores_the_field_and_the_column_together() {
        // Protects: "undo restores the field and the column byte-identically".
        let mut u = HeightUndo::new();
        let before = col(0);
        u.push_with_column("Rock paint commit", &[0.1; 4], Some(ColumnSnapshot::of(&before)));
        assert!(u.next_has_column());
        let mut field = vec![0.2f32; 4];
        let mut c = col(9);
        assert_eq!(u.restore_with(&mut field, Some(&mut c)).as_deref(), Some("Rock paint commit"));
        assert_eq!(bits(&field), bits(&[0.1; 4]));
        assert_eq!(c.rock_top, before.rock_top);
        assert_eq!(bits(&c.regolith), bits(&before.regolith));
        assert_eq!(bits(&c.contact), bits(&before.contact));
        assert_eq!(c.painted, None, "undo past the first paint restores an absent mask");
    }

    #[test]
    fn a_column_step_without_a_column_writes_neither() {
        // Protects: both-or-neither -- a refused step writes no field byte.
        let mut u = HeightUndo::new();
        u.push_with_column("Rock paint commit", &[0.1; 4], Some(ColumnSnapshot::of(&col(0))));
        let mut field = vec![0.2f32; 4];
        assert_eq!(u.restore_with(&mut field, None), None);
        assert_eq!(bits(&field), bits(&[0.2; 4]));
        assert!(u.is_empty(), "a refused step is popped, as a length mismatch is");
        // A column of the wrong length is refused the same way.
        u.push_with_column("Rock paint commit", &[0.1; 4], Some(ColumnSnapshot::of(&col(0))));
        let mut short = col(9);
        short.rock_top.pop();
        assert_eq!(u.restore_with(&mut field, Some(&mut short)), None);
        assert_eq!(bits(&field), bits(&[0.2; 4]));
    }

    #[test]
    fn a_plain_step_leaves_the_column_alone() {
        // Protects: every pre-GF-8 step kind is unchanged by the column arm.
        let mut u = HeightUndo::new();
        u.push("Sculpt commit", &[0.1; 4]);
        assert!(!u.next_has_column());
        let mut field = vec![0.2f32; 4];
        let mut c = col(9);
        assert!(u.restore_with(&mut field, Some(&mut c)).is_some());
        assert_eq!(c.rock_top, vec![9; 4]);
    }

    #[test]
    fn a_column_step_is_charged_to_the_byte_budget() {
        // Protects: the 4 + 11 B per cell of §4.13 (literal: 4 cells x 15 B
        // with a mask = 60; without the mask 4 x 14 = 56).
        let mut u = HeightUndo::new();
        u.push_with_column("a", &[0.0; 4], Some(ColumnSnapshot::of(&col(1))));
        assert_eq!(u.bytes(), 60);
        u.push_with_column("b", &[0.0; 4], Some(ColumnSnapshot::of(&col(0))));
        assert_eq!(u.bytes(), 116);
        let mut f = vec![0.0f32; 4];
        let mut c = col(5);
        u.restore_with(&mut f, Some(&mut c));
        assert_eq!(u.bytes(), 60);
    }
}
