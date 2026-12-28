//! The Label tool's Godot-facing bridge state — `UNIFIED_TOOL_PLAN.md`
//! milestone F, the CARTO domain's Label tool (`DCC_SHELL_SPEC.md` §4.5.5:
//! "Click an empty spot creates a label; click an existing one edits it in
//! place").
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `sculpt_bridge.rs`/`icon_bridge.rs` both argue for and follow: `lib.rs`
//! owns the thin `Variant`<->Rust conversion and the `#[func]` surface; this
//! module owns the actual state (the placed-label list and the edit
//! session), with its own `#[cfg(test)]` suite below, exercised by `cargo
//! test -p cartalith-godot`'s ordinary unit-test pass with no Godot runtime
//! involved.
//!
//! ## Why this lives on `WorldGen`, not a second `GodotClass`
//!
//! The same reasoning [`crate::sculpt_bridge::SculptEditor`] and
//! `crate::icon_bridge::IconEditor` already give: nothing about a label list
//! is independently constructible or reusable across worlds (grid
//! coordinates from one generation are meaningless carried over to
//! another), so it is a plain field (`labels: Option<LabelBridge>`) reset
//! every `absorb()`, exactly like `sculpt`/`icons`/`civ_tools`.
//!
//! ## What this module is built on, and what it adds
//!
//! `cartalith_civ::labels` (886 lines, `UNIFIED_TOOL_PLAN.md` milestone E)
//! already ports `MapLabel`, [`LabelEditSession`] (the two-commit-semantics
//! select/confirm/cancel state machine — position commits immediately, the
//! seven style fields are snapshot-and-revertible), the arc text layout
//! (`arc_label_layout`), the box/hit-test geometry (`label_box`,
//! `label_hit_test`) and the three drag-math formulas (resize/rotate/arc).
//! Per this port's own discipline (`cartalith-porting-discipline`): expose
//! tested Rust, don't rewrite it. This module adds only the bookkeeping
//! that file deliberately leaves to its caller (a `Vec<MapLabel>` — no
//! `PassBuffer`, matching milestone D/E's own finding that placing/editing
//! one label is a discrete action with its own confirm/cancel, not a brush
//! stroke) plus **one genuinely new piece of ported geometry**:
//! [`handle_circles`], the five on-canvas handle positions
//! (resize/rotate/arc/check/cross), transcribed below from the reference's
//! `drawCivLayer` (lines 15810-15875 of `reference/Cartalith Gen1
//! v2.10.html`). That code is inline canvas drawing, not a callable
//! function, so `labels.rs` never had a home for it — its own module doc is
//! explicit that it ports `drawArcLabel`, `_civLabelBox`,
//! `_civLabelHitTest` and the pointer-move handler's *drag-math* only
//! (lines 9686-9717); the handles' *rendered positions* (drawn a few
//! thousand lines later, in the render pass, not the input handler) were
//! still missing. This is exactly `STRANDED_TOOLS.md`'s "the verbs exist,
//! the noun cannot be created" gap for Label, closed here.
//!
//! ## Text measurement — still the one thing that can't live in Rust
//!
//! Per `labels.rs`'s own module doc: glyph advances are a property of the
//! loaded font, not the geometry, so real widths must come from a live
//! Godot `Font`. Three call shapes in this file react to that differently:
//!
//! - [`LabelBridge::hit_test`] and [`LabelBridge::handles`] take **no**
//!   width input at all — they pass `meas_w: 0.0` into `label_box`
//!   internally, a disclosed placeholder (the box narrows to
//!   `max(0, fsz*1.3)*1.25`, i.e. a font-height square centred on the
//!   label's origin — hit-testable, just not exactly the rendered
//!   footprint's *width*). This mirrors `icon_bridge::IconEditor::
//!   hit_test`'s own honestly-scoped "box hits only" precedent one step
//!   further: the project-wide UI hold was lifted the same day it was
//!   called (root `CLAUDE.md`, 2026-08-18), and this pair is now reachable
//!   from real shell UI (`map_overlay.gd`, `tool_overlay.gd`,
//!   `cartography_workspace.gd`), but neither caller hands this bridge a
//!   live font to measure with, so inventing a fake width formula here
//!   would dress up a guess as data. `0.0` is visibly a placeholder; a
//!   plausible-looking guess would not be.
//! - [`LabelBridge::glyph_layout`] cannot take this shortcut: arc placement
//!   is fundamentally *about* per-glyph spacing (`labels.rs`'s own note
//!   that a port summing char widths instead of reading `total_w`
//!   separately drifts on any kerned string), so a `0.0` placeholder here
//!   would collapse every glyph onto the label's origin, not just narrow a
//!   box. This is the one call in the whole bridge that requires real
//!   measured widths as inputs — see `WorldGen::label_glyph_layout`'s own
//!   doc comment for the exact contract a caller must satisfy.

use cartalith_civ::labels::{
    arc_label_layout, civ_zoom_k, label_cull_rect, label_font_size, ArcLayout, GeneratedLabels,
    HandleCircle, LabelBox, LabelClass, LabelCullMetrics, LabelEditSession, LabelGenSettings, LabelHandles, LabelRect,
    LabelSizeMode, LabelTypography, LabelViewEnv, MapLabel, LABEL_BOX_LINE_HEIGHT, LABEL_SIZE_MAX,
    LABEL_SIZE_MIN, LABEL_TYPOGRAPHY_DEFAULTS,
};

use crate::selection::{SelectMode, SelectionSet};

/// The generated labelling pass's own `#[godot_api(secondary)]` surface.
///
/// **A submodule rather than a block in this file, and rather than a new
/// top-level module.** This file's header promises it is "deliberately free of
/// any `godot` dependency", the same isolation `sculpt_bridge.rs`/
/// `icon_bridge.rs` argue for, and that promise is worth keeping: the state
/// below is exercised by an ordinary unit-test pass with no Godot runtime. A
/// sibling of `label_bridge.rs` would have to be registered in `lib.rs`, which
/// two other agents are editing on this date. A child module is neither: it is
/// a new file, `label_bridge/generate.rs`, declared here.
mod generate;

/// OG-11d: the edits of generated lake labels stay with the lake they were given to, and a lake over the date line has one name.
mod lake;
pub(crate) use lake::{continents_across, Joined};

/// The map context request's read-only pick (`label_pick_all`) —
/// `label_bridge/pick.rs`, a child module for the same reason.
mod pick;

/// F3/F4: editing generated labels through overrides — `label_bridge/auto.rs`, a child module for the same reason.
mod auto;

/// Ruling IT item 2: river names laid along their drawn runs -- `label_bridge/line.rs`, a child module for the same reason.
mod line;

/// `LABEL_MANAGER_SCOPE.md` LM-1 and LM-2 (Ruling JK): the Label manager's read model and its bulk verbs --
/// `label_bridge/manager.rs`, a child module for the same reason.
mod manager;

/// `LABEL_MANAGER_SCOPE.md` LM-3, LM-5 and LM-6 (Ruling JK, Ruling JL): the per-world style, placement and lock store and
/// its one resolver -- `label_bridge/style.rs`, pure Rust; public so the save (`project_bridge.rs`) can carry it.
pub mod style;

/// The `#[func]` surface over [`style`] (`label_bridge/style_api.rs`), a child module for the reason `generate.rs` gives.
mod style_api;

// Re-exported so `lib.rs` can build a drag loop (`label_resize_size`/
// `label_rotate_deg`/`label_arc_value` are pure per-call math, no session to
// hold on this side — the caller keeps `cx`/`cy`/`start_size`/`start_dist`/
// `grab_angle_deg` locally between pointer events, the same way it already
// must for the sibling `icon_resize` call).
pub use cartalith_civ::labels::{label_arc_value as arc_value, label_resize_size as resize_size, label_rotate_deg as rotate_deg};

/// What writing one style field did — the same three-way shape
/// `sculpt_bridge::Outcome`/`icon_bridge`'s own outcomes use, kept as this
/// module's own type for the same "importable standalone" reason
/// `sculpt_bridge.rs` documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Stored exactly as given.
    Applied,
    /// Stored, but clamped to the field's own range.
    Clamped,
    /// Not stored — non-finite value, or (for `size_mode`) an unrecognised key.
    Rejected,
}

/// The placed-label list plus the edit session — the reference's
/// `state.labels` and `_civSelectedLabel`/`_civLabelEditSnapshot`, together —
/// **plus** the generated pass's own output beside them.
///
/// ## Two lists, not one
///
/// `labels` is what the Label tool created and what `label_select`/
/// `label_set`/`label_delete` edit; [`generated`](Self::generated) is what
/// [`cartalith_civ::labels::generate_labels`] last produced from the world's
/// own named features. They are kept apart deliberately. Appending generated
/// labels to `labels` would make every index the edit session, the undo trail
/// and `place_search.gd` hold shift the next time the pass ran, and a
/// hand-edited label would be silently replaced by a regenerate. The renderer
/// sees one list — [`WorldGen::labels_render_list`] concatenates them — and
/// nothing else does.
pub struct LabelBridge {
    /// The hand-placed labels, in creation order; indices into this list are what the edit session, selection and GDScript callers hold. Never holds generated labels (see `generated`).
    pub labels: Vec<MapLabel>,
    /// The single-label edit session (revert snapshot) that follows `selection.primary()`; never mutate it directly, go through `sync_session`.
    pub session: LabelEditSession,
    /// Which hand-placed labels are selected — [`crate::selection::
    /// SelectionSet`], step one of the owner's selection-sets ruling.
    ///
    /// ## This is the source of truth; `session` is its primary, kept in step
    ///
    /// [`LabelEditSession`] is sealed in `cartalith-civ` and holds two things
    /// that only make sense for *one* label: the index being edited and the
    /// style snapshot `label_cancel_edit` reverts to. So it stays exactly as
    /// it is and keeps owning the edit session — but it no longer decides
    /// *what is selected*. Every mutation here goes through this set and then
    /// calls [`LabelBridge::sync_session`], which re-points the session at
    /// `selection.primary()`. `LabelEditSession::select` is a no-op when the
    /// index is unchanged, which is what keeps a snapshot alive across a
    /// re-click on the label already being edited — the reference's own
    /// *"re-clicking an ALREADY-selected label does not retake the
    /// snapshot"*, preserved by routing through `sync_session` rather than
    /// clearing and re-selecting.
    ///
    /// **Moving the primary ends the session, including by Ctrl-click.** A
    /// toggle-add makes the new member primary (the shell's own grid does the
    /// same — `asset_library_window.gd` moves `_focused_uid` on a Ctrl-click),
    /// so the session follows it and the previous label's revert snapshot is
    /// gone. That is not new: a plain click on a second label has always done
    /// exactly this. There is no multi-label edit session, and step one does
    /// not invent one.
    ///
    /// The invariant — `session.selected() == selection.primary()` after
    /// every public call — is asserted directly by this module's own
    /// `the_session_tracks_the_sets_primary_through_every_mutation` test.
    pub selection: SelectionSet,
    /// The last generated run, or `None` if the pass has never been run over
    /// this world. `None` and "ran and placed nothing" are different claims —
    /// [`cartalith_civ::landmark::LandmarkStore::last`]'s own distinction, for
    /// the same reason: the panel must read `--`, not `0`.
    pub generated: Option<GeneratedLabels>,
    /// The five class type specs in force, [`LABEL_TYPOGRAPHY_DEFAULTS`] until
    /// a caller overrides them.
    ///
    /// **Reset with the rest of this struct on every `generate()`**, because
    /// `WorldGen::absorb` replaces the whole `LabelBridge`. That is not a lost
    /// setting in practice and the shape is deliberate: the CARTO panel must
    /// call [`WorldGen::labels_generate`] after a world change anyway (the old
    /// world's continents and settlements no longer exist), and that call
    /// carries the panel's own dial values, so the table is restored by the one
    /// action that has to happen regardless. Holding it anywhere that survived
    /// `absorb` would mean a second source of truth for a design value.
    pub typography: [LabelTypography; 5],
    /// What the last [`WorldGen::labels_generate`] was asked for. Retained so
    /// a re-run without options repeats the last one rather than silently
    /// reverting to defaults.
    pub gen_settings: LabelGenSettings,
    /// F3 (owner findings 2026-11-21): the user's edits to **generated** labels, keyed by [`auto_key`]. An override is a
    /// full edited copy of the generated label (rename, move, restyle) plus a `hidden` flag; it replaces the generated
    /// label where it is drawn and picked, so there is never a second label. Kept in this bridge (not in `generated`)
    /// because a regenerate rebuilds `generated` and the key, built from the candidate's own class, name and cell, finds
    /// the same label again. A `BTreeMap` so the undo snapshot compares and saves in a stable order.
    pub overrides: std::collections::BTreeMap<String, AutoOverride>,
    /// Ruling IF (owner, 2026-11-29: *"I want the auto placed ones to follow the same editable logic"*): one row per named
    /// settlement of the last labelling run, `(tid, label)`, the label stamped exactly as `generate_labels` stamps a
    /// settlement-class candidate. **Why it exists:** the map draws every settlement's name with its pin
    /// (`map_overlay.gd::_settlement_plan_step`), while `generated` holds only the settlement candidates the engine's cull
    /// kept (158 of 240 on the default world, `map_overlay.gd`'s `LABEL_CLASS_LOD` note), so the rest had no key and could
    /// not be edited. These rows give every pin name an [`auto_key`] the override store (`overrides`) accepts, by the same
    /// rule as a generated row. They are **never drawn by the label pass and never reserve space**: they are left out of
    /// [`Self::render_order_keyed`] (so `labels_render_list`, the icon reservation and `auto_hit` see exactly what they saw
    /// before); only [`Self::auto_all`], [`Self::auto_base`] and [`Self::pin_names`] read them. Rebuilt by every labelling
    /// run, never saved (the overrides are).
    pub pins: Vec<(i64, MapLabel)>,
    /// Ruling IT item 2 (rest; Ruling IU item 9): one row per river name the map lays along its run
    /// (`WorldGen::river_label_lines`), `((head, mouth), label)`: the run's head and mouth cells (its identity across a
    /// rebuild) and a water-class label at the mouth cell's centre carrying the generated name. **Why it exists:** a river's
    /// name is drawn by `map_overlay.gd`'s line labels, not by the label pass, so it had no [`auto_key`] and the Label tool
    /// could not rename or hide it. These rows give it one the override store accepts, by the same rule as a pin-name row
    /// ([`Self::pins`]): never drawn by the label pass, never reserving space, left out of [`Self::render_order_keyed`];
    /// read only by [`Self::auto_all`], [`Self::auto_base`] and [`Self::river_names`]. Rebuilt by every
    /// `river_label_lines` call, never saved (the overrides are). Empty with `labels_follow_lines` off.
    pub rivers: Vec<((u32, u32), MapLabel)>,
    /// Ruling JI (owner, 2026-12-07): the line each named major range's name follows, `((anchor x, anchor y), points)`,
    /// both in grid cells: the anchor is the range's generated landmark-class row's own point (how
    /// `WorldGen::follow_label_lines` finds its line), the points the spine from `cartalith_civ::labels::range_features`.
    /// Written by every labelling run, never saved (the row's edits are overrides). Empty with `labels_follow_lines` off.
    pub ranges: Vec<((f64, f64), Vec<(f64, f64)>)>,
    /// `LABEL_MANAGER_SCOPE.md` section 4.1 (Ruling JK): the course of each river in [`Self::rivers`], by the same
    /// `(head, mouth)` id, as the trace gave it (`River::pts`, grid cells). Read only by [`Self::manager_rows`], so the
    /// Label manager names a river's faction by the plurality of its course ([`crate::name_style_bridge::river_owner`],
    /// the rule its name was chosen by) without a second network trace. Written with `rivers` by every
    /// `river_label_lines` call, never saved.
    pub river_pts: std::collections::BTreeMap<(u32, u32), Vec<(f64, f64)>>,
    /// `LABEL_MANAGER_SCOPE.md` LM-3, LM-5, LM-6 (Ruling JK): the user's per-world label style, placements and locks
    /// ([`style::LabelStyleStore`]); empty until the user sets something, so a world that never touched it draws and saves
    /// as before. Saved in `annotations/labels.json`'s `style` member with the class slots of [`Self::typography`] that
    /// differ from the shipped table; part of the labels undo snapshot, so every write is one undo step.
    pub style: style::LabelStyleStore,
    /// R1.5 OG-11d: this world's lakes are counted over a planet's date line (`labels::lake_features_styled`'s `wrap`), one
    /// lake with one name. `true` in every world made, generated again or turned since; `false` in a planet opened from an
    /// older project, which keeps the lake names it had until then. Saved as `LabelsDoc::joined_lakes`. Means nothing on a
    /// region.
    pub joined_lakes: bool,
    /// The sides of the rivers over the date line that have a line label ([`RiverJoin`]), filed with [`Self::rivers`] by
    /// `river_label_lines` and settled with the lakes ([`lake`]). Never saved; empty on a region.
    pub river_joins: Vec<RiverJoin>,
    /// OG-11d: the lakes of the last labelling run and which edit each of their labels shows ([`lake`]). Worked out, never
    /// saved; `None` before a run and when the run named no lakes.
    lakes: Option<lake::Lakes>,
}

/// One side of a river over the date line: its identity (`(head, mouth)`, as [`LabelBridge::rivers`]), its row under the
/// river's one name, and the name it had by itself.
pub type RiverJoin = ((u32, u32), MapLabel, String);

/// One user edit over a generated label: the edited copy and whether it is hidden. See [`LabelBridge::overrides`].
#[derive(Debug, Clone, PartialEq)]
pub struct AutoOverride {
    /// The label as the user left it (a clone of the generated one until the first edit).
    pub label: MapLabel,
    /// Hidden labels are neither drawn nor picked, and stay listed so they can be shown again.
    pub hidden: bool,
    /// OG-11d, lake labels only: the user reset the label at this point while this edit waited on the same lake. While its
    /// origin and the point are on one lake the edit waits on, so that Reset holds. `None` for every other edit.
    pub quiet: Option<(f64, f64)>,
}

/// The identity of a generated label across regenerates: class, name and cell of the **generated** label. Two
/// candidates sharing all three would be the same label to a reader, so they share an override too.
pub fn auto_key(lb: &MapLabel) -> String {
    format!("{}|{}|{:.2}|{:.2}", lb.class.key(), lb.name, lb.x, lb.y)
}

impl LabelBridge {
    /// A fresh, empty bridge over a newly generated world — called once per
    /// `generate()`/`generate_sized()` (`WorldGen::absorb`), matching
    /// `IconEditor::new`'s own "a hand-placed icon's x/y are grid-cell
    /// coordinates over one particular world, meaningless carried over to a
    /// differently-sized one" reasoning. No dimensions to remember here
    /// (unlike `SculptEditor`'s draft buffers): a label's own `x`/`y` are
    /// already absolute grid coordinates, and every geometry call below
    /// takes the current `grid_w` as a parameter rather than storing it.
    pub fn new() -> Self {
        LabelBridge {
            labels: Vec::new(),
            session: LabelEditSession::new(),
            selection: SelectionSet::new(),
            generated: None,
            typography: LABEL_TYPOGRAPHY_DEFAULTS,
            // **Culling on, where `LabelGenSettings::default()` has it off.**
            // The workspace's standing rule for anything that changes what the
            // engine emits: off in the engine's own defaults, on at the shell's
            // boundary. Here the shell side is also the design's — the toggle
            // is drawn checked (`parts.js:387`) — and `_regenerate_labels()`
            // sends the panel's own state on every run, so this is what a
            // freshly generated world looks like before the panel speaks.
            gen_settings: LabelGenSettings { cull: Some(LabelCullMetrics::default()), ..Default::default() },
            overrides: Default::default(),
            pins: Vec::new(),
            rivers: Vec::new(),
            ranges: Vec::new(),
            river_pts: Default::default(),
            style: Default::default(),
            joined_lakes: true,
            river_joins: Vec::new(),
            lakes: None,
        }
    }

    /// Drops everything the last labelling run made and keeps what the user made: the labels, the edits of generated
    /// ones, the styles and the type table. For a regenerate (`regen_bridge.rs`): the rows describe the outgoing world,
    /// and the next labelling run makes the new one's.
    pub fn forget_generated(&mut self) {
        self.generated = None;
        self.lakes = None;
        self.pins.clear();
        self.rivers.clear();
        self.river_joins.clear();
        self.ranges.clear();
        self.river_pts.clear();
    }

    /// `LABEL_MANAGER_SCOPE.md` LM-3 (Q4, one source): re-stamps the size of every generated row and every settlement
    /// pin-name row from its class slot in [`Self::typography`], as `generate_labels` and [`Self::pin_label`] stamp them,
    /// so a class size the Label manager (or an undo of one) changed is drawn at once rather than at the next labelling
    /// run. Touches nothing else: the engine's own cull boxes stay the last run's until the next run, and the shell's live
    /// cull, which measures what is drawn, decides what fits meanwhile. Never touches an override or a hand label.
    pub fn restamp_class_sizes(&mut self) {
        let ty = self.typography;
        if let Some(g) = self.generated.as_mut() {
            for lb in g.labels.iter_mut() {
                lb.size = ty[lb.class.index()].size;
            }
        }
        for (_, lb) in self.pins.iter_mut() {
            lb.size = ty[lb.class.index()].size;
        }
        self.restamp_lakes();
    }

    /// Run the generated pass over already-swept candidates and retain the
    /// result, replacing any previous run. Mirrors
    /// [`cartalith_civ::landmark::LandmarkStore::run`].
    ///
    /// Takes candidates rather than a
    /// [`cartalith_civ::labels::LabelWorld`] on purpose: the sweep reads
    /// `WorldGen`'s own fields and this writes one of them, so a caller that
    /// passed a world would be holding `&self` and `&mut self` at once. Sweep,
    /// then place.
    ///
    /// **The hand-placed list is handed to the pass as reservations**, which is
    /// the whole of "a hand-placed label is never culled by a generated one" on
    /// this side of the wall: `generate_labels` may suppress a generated label
    /// that lands on one, and can do nothing else with them. This is also why
    /// they are measured here rather than in the pass — a reservation's
    /// tracking comes from *this* bridge's live typography table, the same
    /// table `labels_render_list` stamps on the label when it draws it.
    ///
    /// Ruling JI: a named range's candidate (a landmark-class candidate at one of [`Self::ranges`]' anchors) is **not
    /// culled here**: its name is laid along the range's spine by the shell's live pass, which checks every glyph against
    /// what is drawn, so the point box this culler measures says nothing about where it will stand (the first build culled
    /// them with the rest: on a New World with three qualifying ranges, 0 range rows survived, 2026-12-07 desktop drive). It is stamped as a kept landmark-class
    /// label and appended after the run, counted as drawn; with the Landmark class off it is left out like the rest.
    /// With [`Self::ranges`] empty (the switch off) the pass is exactly as before.
    pub fn place(&mut self, candidates: &[cartalith_civ::labels::LabelCandidate]) -> &GeneratedLabels {
        let reserved = self.reserved_rects();
        let is_range = |c: &cartalith_civ::labels::LabelCandidate| c.class == LabelClass::Landmark && self.ranges.iter().any(|(a, _)| *a == (c.x, c.y));
        let (lines, rest): (Vec<_>, Vec<_>) = if self.ranges.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            candidates.iter().cloned().partition(is_range)
        };
        let mut g = cartalith_civ::labels::generate_labels(if self.ranges.is_empty() { candidates } else { &rest }, &self.gen_settings, &self.typography, &reserved);
        let li = LabelClass::Landmark.index();
        g.counts[li].available += lines.len();
        if self.gen_settings.enabled[li] {
            let ty = self.typography[li];
            for c in lines.into_iter().filter(|c| !c.name.is_empty()) {
                let mut lb = MapLabel::new(c.x, c.y, c.name);
                lb.class = LabelClass::Landmark;
                lb.size = ty.size;
                lb.size_mode = self.gen_settings.size_mode;
                lb.color = Some(ty.ink.to_string());
                lb.weight = c.weight;
                g.labels.push(lb);
                g.counts[li].drawn += 1;
            }
        }
        // An override ranks as the label it replaces. A saved override is read back with weight 0 (`label_from_dto`: the
        // save carries no candidate weight), and the shell's zoom floor ranks a generated row by its weight within its class
        // (`map_overlay.gd::_label_weight_bias`), so a reopened edit sat at the lightest rank and was not drawn at the zoom it
        // was made at (owner report 2026-11-28, "changes don't stick"). The pass that just ran says what each key weighs now.
        for lb in &g.labels {
            if let Some(o) = self.overrides.get_mut(&auto_key(lb)) {
                o.label.weight = lb.weight;
            }
        }
        self.generated = Some(g);
        self.generated.as_ref().expect("just assigned")
    }

    /// Ruling IF: remembers every named settlement's pin-name row (see [`Self::pins`]). `tids[i]` is settlement `i`'s
    /// `tid`; the settlement-class candidates are in settlement order (`labels::label_candidates` pushes one per
    /// settlement), so the n-th is settlement n. A candidate with no `tid` (a shorter list) is skipped, never given a
    /// stand-in id. Stamped with the class's typography and the run's size mode, as `generate_labels` stamps a kept one,
    /// so a culled settlement's row and a kept one's are the same label and the form shows the same defaults.
    ///
    /// A settlement whose row's key moved since the last run (renamed, or its anchor moved) takes its edit with it:
    /// the override under the old key is re-filed under the new one, matched by `tid` ([`Self::refile_pin_edit`]).
    pub fn remember_pins(&mut self, candidates: &[cartalith_civ::labels::LabelCandidate], tids: &[i64]) {
        let old = std::mem::take(&mut self.pins);
        self.pins = candidates
            .iter()
            .filter(|c| c.class == LabelClass::Settlement)
            .zip(tids)
            .filter(|(c, _)| !c.name.is_empty())
            .map(|(c, &tid)| (tid, self.pin_label(c.x, c.y, c.name.clone(), c.weight)))
            .collect();
        for (tid, was) in &old {
            if let Some(now) = self.pins.iter().find(|(t, _)| t == tid).map(|(_, lb)| lb.clone()) {
                self.refile_pin_edit(was, &now);
            }
        }
    }

    /// A pin-name row at `(x, y)`, stamped as `generate_labels` stamps a kept settlement-class label (the class's
    /// typography and the run's size mode), so a culled settlement's row and a kept one's are the same label.
    fn pin_label(&self, x: f64, y: f64, name: String, weight: f64) -> MapLabel {
        self.stamped(LabelClass::Settlement, x, y, name, weight)
    }

    /// A row of `class` as `generate_labels` stamps a kept one.
    fn stamped(&self, class: LabelClass, x: f64, y: f64, name: String, weight: f64) -> MapLabel {
        let ty = self.typography[class.index()];
        let mut lb = MapLabel::new(x, y, name);
        lb.class = class;
        lb.size = ty.size;
        lb.size_mode = self.gen_settings.size_mode;
        lb.color = Some(ty.ink.to_string());
        lb.weight = weight;
        lb
    }

    /// Ruling IF: the user's edit of a settlement's name row, re-filed from the key of `was` (the row as it stood) to the
    /// key of `now` (the same settlement's row after a rename or an anchor move), so the move, size and hide survive.
    /// The edited text follows the new name only when it was still the old one: a name the user retyped with the Label
    /// tool is their label (Ruling IF: a label rename is not a settlement rename) and is kept. Never overwrites an edit
    /// already filed under the new key, and does nothing when the key did not move.
    fn refile_pin_edit(&mut self, was: &MapLabel, now: &MapLabel) {
        let (old_key, new_key) = (auto_key(was), auto_key(now));
        if old_key == new_key || self.overrides.contains_key(&new_key) {
            return;
        }
        if let Some(mut o) = self.overrides.remove(&old_key) {
            if o.label.name == was.name {
                o.label.name = now.name.clone();
            }
            self.overrides.insert(new_key, o);
        }
    }

    /// Ruling IF: settlement `tid` was renamed (`at` `None`) or added (`at` its label anchor, as `label_candidates`
    /// would place it) outside the labelling pass, by the place editor, a re-roll or the Settlement tool. Its name row
    /// follows at once, so the pin draws it, the Label tool can pick it and an edit made to it keeps its key across the
    /// next run, a save and a reopen. A rename renames the row (and the run's kept row with the same key) and re-files
    /// its edit ([`Self::refile_pin_edit`]). An add appends a row only once a labelling pass has run (before one, no
    /// settlement has a row, and the pin draws its record's name). Never touches another settlement's row.
    pub fn sync_pin(&mut self, tid: i64, name: &str, at: Option<(f64, f64)>, weight: f64) {
        if name.is_empty() {
            return;
        }
        if let Some(j) = self.pins.iter().position(|(t, _)| *t == tid) {
            let was = self.pins[j].1.clone();
            if was.name == name {
                return;
            }
            self.pins[j].1.name = name.to_string();
            let now = self.pins[j].1.clone();
            let old_key = auto_key(&was);
            for g in self.generated.iter_mut().flat_map(|g| g.labels.iter_mut()).filter(|g| auto_key(g) == old_key) {
                g.name = name.to_string();
            }
            self.refile_pin_edit(&was, &now);
        } else if let Some((x, y)) = at
            && self.generated.is_some()
        {
            let lb = self.pin_label(x, y, name.to_string(), weight);
            self.pins.push((tid, lb));
        }
    }

    /// Ruling IF: each pin-name row as `(tid, key, label as it should look, hidden, edited, the row's own unedited
    /// label)`, the override applied as [`Self::auto_all`] applies it. What the settlement pins draw their names from
    /// (`WorldGen::settlement_name_rows`).
    pub fn pin_names(&self) -> impl Iterator<Item = (i64, String, &MapLabel, bool, bool, &MapLabel)> {
        self.pins.iter().map(|(tid, base)| {
            let key = auto_key(base);
            match self.overrides.get(&key) {
                Some(o) => (*tid, key, &o.label, o.hidden, true, base),
                None => (*tid, key, base, false, false, base),
            }
        })
    }

    /// Ruling IT item 2 (rest): replaces the river-name rows ([`Self::rivers`]) with `rows`. A river whose row's key moved
    /// (its name changed with the culture that holds it, `WorldGen::river_style_names`) takes its edit with it, matched by
    /// `(head, mouth)` ([`Self::refile_pin_edit`]'s rule: a retyped name is kept). Never touches another row's edit.
    pub fn remember_rivers(&mut self, rows: Vec<((u32, u32), MapLabel)>) {
        let old = std::mem::replace(&mut self.rivers, rows);
        for (id, was) in &old {
            if let Some(now) = self.rivers.iter().find(|(i, _)| i == id).map(|(_, lb)| lb.clone()) {
                self.refile_pin_edit(was, &now);
            }
        }
    }

    /// Ruling IT item 2 (rest): each river-name row as `(key, label as it should look, hidden, edited)`, the override
    /// applied as [`Self::auto_all`] applies it. What the line labels draw a river's name from (`WorldGen::river_name_rows`).
    pub fn river_names(&self) -> impl Iterator<Item = (String, &MapLabel, bool, bool)> {
        self.rivers.iter().map(|(_, base)| {
            let key = auto_key(base);
            match self.edit_of(&key) {
                Some(o) => (key, &o.label, o.hidden, true),
                None => (key, base, false, false),
            }
        })
    }

    /// Every hand-placed label's estimated footprint, or an empty list when
    /// culling is off — measuring boxes nothing will compare against is work
    /// nobody asked for, and `generate_labels` ignores the slice in that case
    /// anyway.
    fn reserved_rects(&self) -> Vec<LabelRect> {
        let Some(m) = self.gen_settings.cull.as_ref() else { return Vec::new() };
        self.labels
            .iter()
            // A hidden hand label (Ruling JK, `MapLabel::hidden`) is not drawn, so it holds no space.
            .filter(|lb| !lb.name.is_empty() && !lb.hidden)
            .map(|lb| label_cull_rect(lb, self.typography[lb.class.index()].tracking, m))
            .collect()
    }

    /// Drop the generated run. Call when the world moves underneath it, so the
    /// panel reads `--` rather than counts from a world that no longer exists.
    pub fn invalidate_generated(&mut self) {
        self.lakes = None;
        self.generated = None;
    }

    /// Generated labels first, hand-placed ones second — the order the renderer
    /// draws in, so a name the user typed is never buried under a generated
    /// one.
    pub fn render_order(&self) -> impl Iterator<Item = (&MapLabel, bool)> {
        self.render_order_keyed().map(|(_, lb, g)| (lb, g))
    }

    /// [`Self::render_order`] with each generated row's [`auto_key`] (`None` for a hand-placed one), so the shell can tell
    /// the engine which generated rows its live collision cull suppressed (`auto_hit`'s `skip`).
    ///
    /// A hidden hand-placed label ([`MapLabel::hidden`], Ruling JK) is left out like a hidden generated one, so nothing that
    /// reads this order (the renderer, the icon reservation) draws or reserves it. `labels_render_list` therefore stamps
    /// each hand row with its `label_list()` index, because a row's rank among the hand rows is no longer its index.
    pub fn render_order_keyed(&self) -> impl Iterator<Item = (Option<String>, &MapLabel, bool)> {
        self.auto_visible()
            .map(|(k, lb)| (Some(k), lb, true))
            .chain(self.labels.iter().filter(|lb| !lb.hidden).map(|lb| (None, lb, false)))
    }

    /// The hand-placed labels [`Self::render_order_keyed`] yields, as their `label_list()` indices, in the same order.
    /// What `labels_render_list` stamps on each hand row as `index`. Never includes a hidden label.
    pub fn shown_hand_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.labels.iter().enumerate().filter(|(_, lb)| !lb.hidden).map(|(i, _)| i)
    }

    /// Every generated label with its [`auto_key`] and the label as it should look: the user's override where one exists,
    /// the generated label otherwise, **including hidden ones** (the panel lists them so they can be shown again).
    ///
    /// Ruling IF: followed by the pin-name rows ([`Self::pins`]) the run's cull left out, so every settlement name the map
    /// draws can be listed, read and edited by its key; a kept settlement is listed once, as its generated row.
    pub fn auto_all(&self) -> impl Iterator<Item = (String, &MapLabel, bool)> {
        let kept: std::collections::HashSet<String> = self.auto_gen().map(|(k, ..)| k).collect();
        self.auto_gen()
            .chain(self.pin_names().filter(move |(_, k, ..)| !kept.contains(k)).map(|(_, k, lb, hidden, ..)| (k, lb, hidden)))
            // Ruling IT item 2 (rest): the river names the line labels draw, so a hidden one is listed and can be shown again.
            .chain(self.river_names().map(|(k, lb, hidden, _)| (k, lb, hidden)))
    }

    /// The generated run's own rows only ([`Self::auto_all`] without the pin-name rows), the user's overrides applied,
    /// hidden ones included.
    fn auto_gen(&self) -> impl Iterator<Item = (String, &MapLabel, bool)> {
        self.generated.iter().flat_map(|g| g.labels.iter()).map(|g| {
            let key = auto_key(g);
            match self.edit_of(&key) {
                Some(o) => (key, &o.label, o.hidden),
                None => (key, g, false),
            }
        })
    }

    /// The generated run's rows without the hidden ones (never the pin-name rows, which the label pass does not draw): what
    /// the label pass draws and what `auto_hit` can reach.
    pub fn auto_visible(&self) -> impl Iterator<Item = (String, &MapLabel)> {
        self.auto_gen().filter(|(_, _, hidden)| !*hidden).map(|(k, lb, _)| (k, lb))
    }

    /// The generated label `key` names, if the current run holds it: a row of the run, or (Ruling IF) a settlement's
    /// pin-name row ([`Self::pins`]).
    fn auto_base(&self, key: &str) -> Option<&MapLabel> {
        // Ruling IF: a pin-name row the cull left out is a base too, so its name can be edited.
        // Ruling IT item 2 (rest): so is a river-name row ([`Self::rivers`]).
        self.generated
            .iter()
            .flat_map(|g| g.labels.iter())
            .chain(self.pins.iter().map(|(_, lb)| lb))
            .chain(self.rivers.iter().map(|(_, lb)| lb))
            .find(|g| auto_key(g) == key)
    }

    /// The editable copy for `key`: the existing override, or a fresh one cloned from the generated label.
    /// `None` when the current run does not hold `key` (a stale key must not invent an override).
    /// After writing through it, call [`Self::settle_lakes`]: a lake label shows the settled edit, not the stored one. A
    /// lake's name is changed by [`Self::rename_lake`], not here.
    pub fn auto_edit(&mut self, key: &str) -> Option<&mut AutoOverride> {
        if self.is_lake_label(key) {
            return self.lake_edit(key);
        }
        if !self.overrides.contains_key(key) {
            let base = self.auto_base(key)?.clone();
            self.overrides.insert(key.to_string(), AutoOverride { label: base, hidden: false, quiet: None });
        }
        self.overrides.get_mut(key)
    }

    /// Drops the override for `key` (the label returns to its generated look); `false` if there was none.
    pub fn auto_reset(&mut self, key: &str) -> bool {
        if self.is_lake_label(key) {
            return self.reset_lake(key);
        }
        self.overrides.remove(key).is_some()
    }

    /// Drops `key`'s override when it no longer says anything: the label is shown and equal, field for field, to the
    /// generated one. Called after a Show ([`Self::manager_set_hidden`], `auto_label_set({hidden: false})`), so Hide then
    /// Show of a label nobody edited leaves the world as it was: the row is not marked edited, Reset has nothing to offer
    /// and `annotations/labels.json` carries no override for it (the verifier's defect D7, 2026-12-07,
    /// `docs/evidence/label-manager-verify-2026-12-07/`). `true` if it dropped one. Never drops a hidden override, an
    /// override whose label differs from the generated one in any field, or the override of a key the current run does
    /// not hold (its base is unknown here, so it is kept for the run that has it).
    pub fn auto_prune(&mut self, key: &str) -> bool {
        if self.is_lake_label(key) {
            return self.prune_lake(key);
        }
        let says_nothing = match (self.overrides.get(key), self.auto_base(key)) {
            (Some(o), Some(base)) => !o.hidden && o.label == *base,
            _ => false,
        };
        says_nothing && self.overrides.remove(key).is_some()
    }

    /// The topmost visible generated label whose box contains `(gx, gy)` — [`Self::pick_all`]'s one-box-at-a-time scan
    /// over the generated labels, so the containment rule is `label_hit_test`'s. Selects nothing.
    ///
    /// `skip` holds the keys of generated rows the shell's live collision cull is not drawing (`map_overlay.gd`
    /// `_ensure_live_label_cull`): a label that is not on the map must not answer a tap, and must not hide the kept
    /// label beneath it.
    pub fn auto_hit(&self, gx: f64, gy: f64, px_per_cell: f64, zoom: f64, skip: &[String]) -> Option<String> {
        let none = LabelHandles::default();
        let all: Vec<(String, &MapLabel)> = self.auto_visible().filter(|(k, _)| !skip.contains(k)).collect();
        all.into_iter().rev().find_map(|(k, lb)| {
            let b = [shell_label_box(lb, px_per_cell, zoom)];
            cartalith_civ::labels::label_hit_test(&b, &none, gx, gy).is_some_and(|h| h.index.is_some()).then_some(k)
        })
    }

    /// `state.labels.push({...}); _civSelectLabel(lb)` — the click-on-empty-
    /// ground branch (reference line 9771). Stored as given, even an empty
    /// name: the reference's own `if(name&&name.trim())` gate is the
    /// prompt-cancelled check on the *caller's* side (a GDScript dialog),
    /// not an engine rule — nothing in `MapLabel` forbids an empty string,
    /// and rejecting one here would just be a second, redundant gate a
    /// caller could not tell apart from the first.
    pub fn create(&mut self, x: f64, y: f64, name: impl Into<String>) -> usize {
        self.labels.push(MapLabel::new(x, y, name));
        let index = self.labels.len() - 1;
        self.selection.replace(index);
        self.sync_session();
        index
    }

    /// The label a single-selection operation acts on — the set's primary.
    /// What `label_get_selected` reports, and what `session.selected()` held
    /// alone before the set existed (the two are equal after every call here;
    /// see [`LabelBridge::selection`]'s own doc comment).
    pub fn selected(&self) -> Option<usize> {
        self.selection.primary()
    }

    /// Re-points the edit session at the set's primary. The one place
    /// `session.select` is called from, which is what makes the invariant in
    /// [`LabelBridge::selection`]'s doc comment hold by construction rather
    /// than by every caller remembering.
    fn sync_session(&mut self) {
        let primary = self.selection.primary();
        self.session.select(&self.labels, primary);
    }

    /// Applies one click at `index` in `mode`, then re-points the session.
    /// `false` for an out-of-range `index` (the selection is left untouched —
    /// same policy as every other rejected index in this bridge).
    pub fn select(&mut self, index: usize, mode: SelectMode) -> bool {
        if index >= self.labels.len() {
            return false;
        }
        self.selection.apply(mode, index);
        self.sync_session();
        true
    }

    /// Drops the selection and ends the edit session — `label_select(-1)`'s
    /// own long-standing "select nothing".
    pub fn deselect(&mut self) {
        self.selection.clear();
        self.sync_session();
    }

    /// Replaces the whole selection from a caller-supplied list, dropping any
    /// index past the end of `labels` (`SelectionSet::set_from`'s contract).
    /// Returns whether every requested index was in range.
    pub fn select_set(&mut self, indices: impl IntoIterator<Item = usize>) -> bool {
        let all_valid = self.selection.set_from(indices, self.labels.len());
        self.sync_session();
        all_valid
    }

    /// `_civConfirmLabel()` — ends the edit session **and** the selection.
    /// Both halves were already true before the set existed: `session.confirm`
    /// clears `selected`, which was the whole selection. Clearing the set here
    /// is what keeps that unchanged rather than leaving a set behind whose
    /// primary the session no longer names.
    pub fn confirm_edit(&mut self) {
        self.session.confirm();
        self.selection.clear();
    }

    /// `_civCancelLabel()` — reverts the primary's seven style fields and ends
    /// the session and the selection, for the same reason `confirm_edit` does.
    /// Returns whether anything was actually reverted.
    pub fn cancel_edit(&mut self) -> bool {
        let reverted = self.session.cancel(&mut self.labels);
        self.selection.clear();
        reverted
    }

    /// Removes a label. `false` for an out-of-range `index`.
    ///
    /// Unlike `IconEditor::delete` (a plain `Option<usize>` it can freely
    /// decrement), [`LabelEditSession`] is deliberately sealed — `selected`/
    /// `snapshot` are private, reachable only through `select`, which
    /// **retakes the snapshot** whenever the passed index differs from the
    /// one already selected. Re-pointing a shifted selection at its new
    /// index through that same call would therefore silently discard and
    /// retake the in-progress edit's revert snapshot — the exact bug
    /// `LabelEditSession`'s own doc comment says the reference fixed once
    /// already (re-selecting must not retake the snapshot). So: any delete
    /// at or before the current selection clears the session outright
    /// (`select(.., None)`) rather than risk that. A safe, conservative
    /// default a caller can always recover from with one more
    /// `label_select` — silently mis-tracking which label a live snapshot
    /// belongs to is not recoverable at all.
    ///
    /// **With a set, that rule now governs the primary and takes the rest with
    /// it.** Only the primary carries a snapshot, so only the primary can hit
    /// the bug above — but a delete that disturbs it clears the *whole*
    /// selection rather than leaving a headless set behind. At zero or one
    /// member that is byte-identical to the rule this comment already
    /// described; with more it is the same conservative default, and one
    /// `label_select_set` recovers it.
    pub fn delete(&mut self, index: usize) -> bool {
        if index >= self.labels.len() {
            return false;
        }
        let primary_disturbed = self.selection.primary().is_some_and(|sel| sel >= index);
        self.labels.remove(index);
        self.selection.retain_after_remove(index);
        if primary_disturbed {
            self.selection.clear();
        }
        self.sync_session();
        true
    }

    /// Drops every label and ends any edit session.
    pub fn clear_all(&mut self) {
        self.labels.clear();
        self.selection.clear();
        self.sync_session();
    }

    /// `_civLabelDrag`'s per-move assignment (reference line 9718):
    /// `label.x = gx; label.y = gy`, unclamped, no selection side effect —
    /// the reference calls this on every `pointermove` sample of a box-drag
    /// and only selects once, on release (`WorldGen::label_move`'s own doc
    /// comment has the full sequencing). `false` for an out-of-range
    /// `index` or a non-finite `x`/`y` (silently dropped, not stored, the
    /// same "never let a NaN in" policy every setter in this workspace's
    /// bridge layer shares).
    pub fn move_to(&mut self, index: usize, x: f64, y: f64) -> bool {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let Some(lb) = self.labels.get_mut(index) else { return false };
        lb.x = x;
        lb.y = y;
        true
    }

    /// Box-only hit test (`cartalith_civ::labels::label_hit_test` with an
    /// empty [`LabelHandles`], reducing it to exactly the box scan —
    /// reusing the tested function rather than re-implementing the
    /// back-to-front "topmost wins" scan). Selects the hit label, matching
    /// `IconEditor::hit_test`'s own "a hit test through this tool also
    /// selects" convention. `None` on a miss.
    ///
    /// See the module doc's "text measurement" section: every label's box
    /// is measured at `meas_w = 0.0` here — a disclosed placeholder, not a
    /// claim about the label's real rendered width.
    ///
    /// `px_per_cell` sizes the box — see [`shell_label_box`]. `zoom` is the live camera
    /// zoom, which shrinks a `Fixed` label's box exactly as the shell draws it
    /// (Ruling AP, 2026-09-23 — see [`shell_label_box`]). `mode` is what
    /// the hit does to the selection set — [`SelectMode::Replace`] is the
    /// plain click this always did; a miss leaves the selection alone in
    /// every mode (`IconEditor::hit_test`'s own note on why a modified click
    /// on empty ground is not a deselect gesture).
    pub fn hit_test(&mut self, gx: f64, gy: f64, px_per_cell: f64, zoom: f64, mode: SelectMode) -> Option<usize> {
        // Ruling JK: a hidden label is not on the map, so it answers no click. `pick_all` is the same one-box-at-a-time
        // `label_hit_test` scan, topmost first, with hidden labels skipped; its first answer is the topmost hit.
        let index = *self.pick_all(gx, gy, px_per_cell, zoom).first()?;
        self.selection.apply(mode, index);
        self.sync_session();
        Some(index)
    }

    /// Every label whose box contains `(gx, gy)`, topmost first — the
    /// **read-only** pick `MAP_CONTEXT_SCOPE.md` CM-1's `hits[]` needs.
    ///
    /// [`Self::hit_test`] cannot serve it: it *selects* what it hits and
    /// answers only the topmost label, so a right-click that asked it
    /// "what is here" would move the selection and hide every label beneath
    /// the first. This asks the same question of each box on its own —
    /// `label_hit_test` over a one-box slice, so the containment rule is that
    /// function's, not a second copy — and touches neither `selection` nor
    /// `session`. The order is `label_hit_test`'s own back-to-front scan, so
    /// the first entry is exactly the label a plain click would select.
    ///
    /// `zoom` is the live camera zoom — see [`shell_label_box`].
    pub fn pick_all(&self, gx: f64, gy: f64, px_per_cell: f64, zoom: f64) -> Vec<usize> {
        let none = LabelHandles::default();
        (0..self.labels.len())
            .rev()
            // Ruling JK: a hidden hand label (`MapLabel::hidden`) is not drawn, so it is not picked.
            .filter(|&i| !self.labels[i].hidden)
            .filter(|&i| {
                let b = [shell_label_box(&self.labels[i], px_per_cell, zoom)];
                cartalith_civ::labels::label_hit_test(&b, &none, gx, gy).is_some_and(|h| h.index.is_some())
            })
            .collect()
    }

    /// The five on-canvas handle circles for label `index`'s current box —
    /// see [`handle_circles`]. `None` for an out-of-range `index`.
    ///
    /// `px_per_cell` sizes the box itself ([`shell_label_box`]); `env` is
    /// what [`handle_circles`] reads for the handles' own radius term
    /// (`env.zoom_scale`, `env.grid_w`, `env.icon_scale`). Since Ruling AP
    /// (2026-09-23) `env.zoom_scale` ALSO reaches the box: a `Fixed` label's
    /// box shrinks by `1 / max(zoom, 0.35)` ([`shell_label_unit`]), so the
    /// handles sit on the box the shell draws. Note the two zoom clamps differ
    /// on purpose: the handle radius uses `civ_zoom_k`'s `[0.35, 5]`, the box
    /// the shell's uncapped-above `1 / max(zoom, 0.35)`. The handles' radius
    /// and stem floors follow the same unit ([`shell_handle_circles`]), so a
    /// `Fixed` label's handles keep their proportion to its box at every zoom.
    pub fn handles(&self, index: usize, px_per_cell: f64, env: &LabelViewEnv) -> Option<LabelHandles> {
        let lb = self.labels.get(index)?;
        let box_ = shell_label_box(lb, px_per_cell, env.zoom_scale);
        Some(shell_handle_circles(lb, &box_, env))
    }

    /// `arc_label_layout` for label `index`'s current text/arc/size, given
    /// **real** measured glyph data (see the module doc's "text
    /// measurement" section — this is the one call in this file that
    /// cannot fall back to a placeholder). `None` for an out-of-range
    /// `index`.
    pub fn glyph_layout(&self, index: usize, env: &LabelViewEnv, char_widths: &[f64], total_w: f64) -> Option<ArcLayout> {
        let lb = self.labels.get(index)?;
        let fsz = label_font_size(lb, env);
        Some(arc_label_layout(char_widths, total_w, lb.arc, fsz))
    }
}

impl Default for LabelBridge {
    /// Same as [`LabelBridge::new`]; lets the bridge sit in a `Default`-built field.
    fn default() -> Self {
        Self::new()
    }
}

/// `LABEL_MANAGER_SCOPE.md` section 4.1 (Ruling JK, Q2 at its default): the Label manager's **category** of a label, finer
/// than the engine's five [`LabelClass`]es. It is derived from where a row comes from, never stored: Water splits into lake
/// (a generated row) and river (a [`LabelBridge::rivers`] row), Landmark into range (a generated row standing at a
/// [`LabelBridge::ranges`] anchor) and landmark (the rest), and a label the user placed is `Hand` whatever its class.
///
/// The declaration order is the list's group order (section 4.2, "Group by Type") and `code()` is what crosses to the
/// shell, so the two cannot disagree. Must never be saved: a category is a reading of the world, not a fact about a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LabelKind {
    /// A continent's name (class Continental).
    Continental,
    /// A province's name (class Region).
    Region,
    /// A settlement's name: a generated row or a pin-name row (class Settlement).
    Settlement,
    /// A lake's name: a generated Water row.
    Lake,
    /// A river's name: a [`LabelBridge::rivers`] row.
    River,
    /// A major range's name: a generated Landmark row at a [`LabelBridge::ranges`] anchor.
    Range,
    /// Any other generated Landmark row.
    Landmark,
    /// A label the user placed with the Label tool.
    Hand,
}

impl LabelKind {
    /// Every category, in group order.
    pub const ALL: [LabelKind; 8] = [
        LabelKind::Continental,
        LabelKind::Region,
        LabelKind::Settlement,
        LabelKind::Lake,
        LabelKind::River,
        LabelKind::Range,
        LabelKind::Landmark,
        LabelKind::Hand,
    ];

    /// The category's key (`label_manager_rows`' `kind_keys`), the scope's own words.
    pub fn key(self) -> &'static str {
        match self {
            LabelKind::Continental => "continental",
            LabelKind::Region => "region",
            LabelKind::Settlement => "settlement",
            LabelKind::Lake => "lake",
            LabelKind::River => "river",
            LabelKind::Range => "range",
            LabelKind::Landmark => "landmark",
            LabelKind::Hand => "hand",
        }
    }

    /// Position in [`Self::ALL`]: the byte `label_manager_rows`' `kind` column carries.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The category of a **generated** row of class `class` standing at `(x, y)`: Water is a lake (a river is never a row
    /// of the generated run; it comes from [`LabelBridge::rivers`]), Landmark is a range when `(x, y)` is one of the
    /// `ranges` anchors (Ruling JI's rule: `LabelBridge::place` and `follow_label_lines` find a range's row by its anchor),
    /// a landmark otherwise. Pure.
    pub fn of_generated(class: LabelClass, x: f64, y: f64, ranges: &[((f64, f64), Vec<(f64, f64)>)]) -> LabelKind {
        match class {
            LabelClass::Continental => LabelKind::Continental,
            LabelClass::Region => LabelKind::Region,
            LabelClass::Settlement => LabelKind::Settlement,
            LabelClass::Water => LabelKind::Lake,
            LabelClass::Landmark if ranges.iter().any(|(a, _)| *a == (x, y)) => LabelKind::Range,
            LabelClass::Landmark => LabelKind::Landmark,
        }
    }
}

/// The key prefix of a hand-placed row in the Label manager: `h:<index>`, `index` its `label_list()` index. A generated
/// row's key is its [`auto_key`], which starts with a class key and a `|`, so the two never collide.
pub const HAND_KEY_PREFIX: &str = "h:";

/// The Label manager key of hand-placed label `index`.
pub fn hand_key(index: usize) -> String {
    format!("{HAND_KEY_PREFIX}{index}")
}

/// The hand-placed index a manager key names, or `None` for a generated row's key or anything malformed.
pub fn parse_hand_key(key: &str) -> Option<usize> {
    key.strip_prefix(HAND_KEY_PREFIX)?.parse().ok()
}

/// One row of the Label manager (`LABEL_MANAGER_SCOPE.md` section 4.1): every label the map can show is exactly one row.
#[derive(Debug)]
pub struct ManagerRow<'a> {
    /// The row's identity: a generated row's [`auto_key`] (what the override store holds), a hand row's [`hand_key`].
    pub key: String,
    /// Its category.
    pub kind: LabelKind,
    /// The label as it should look: the user's override over a generated row where one exists, else the row itself.
    pub label: &'a MapLabel,
    /// The row as the generator (or the user, for a hand label) placed it: its anchor is where the faction is read.
    pub base: &'a MapLabel,
    /// Hidden by the user (an override's flag, or a hand label's [`MapLabel::hidden`]); the row stays listed.
    pub hidden: bool,
    /// A generated row with an override over it. Always `false` for a hand row (it has nothing to be reset to).
    pub edited: bool,
    /// The line its faction is read along: a river's course ([`LabelBridge::river_pts`]) or a range's spine
    /// ([`LabelBridge::ranges`]); `None` for a point label (its anchor is read instead).
    pub line: Option<&'a [(f64, f64)]>,
}

impl LabelBridge {
    /// `LABEL_MANAGER_SCOPE.md` LM-1: every label the map can show, once each, in the order the shell lists them before
    /// it groups: the generated run's rows, then the settlement pin-name rows the run's cull left out, then the river-name
    /// rows, then the hand-placed labels.
    ///
    /// **Counts close** (scope 4.1): a key already listed is never listed again, so a settlement the cull kept is one row
    /// (its generated row; its pin-name row has the same [`auto_key`], Ruling IF) and the category counts sum to the row
    /// count. Hidden rows are included (listed so they can be shown again). Reads only; deterministic over the bridge's own
    /// state, so the same world and the same edits give the same rows.
    pub fn manager_rows(&self) -> Vec<ManagerRow<'_>> {
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut out = Vec::new();
        let over = |key: &str, base| self.shown_over(key, base);
        for g in self.generated.iter().flat_map(|g| g.labels.iter()) {
            let key = auto_key(g);
            let kind = LabelKind::of_generated(g.class, g.x, g.y, &self.ranges);
            let line = if kind == LabelKind::Range {
                self.ranges.iter().find(|(a, _)| *a == (g.x, g.y)).map(|(_, p)| p.as_slice())
            } else {
                None
            };
            let (label, hidden, edited) = over(&key, g);
            if seen.insert(key.clone()) {
                out.push(ManagerRow { key, kind, label, base: g, hidden, edited, line });
            }
        }
        for (_, base) in &self.pins {
            let key = auto_key(base);
            let (label, hidden, edited) = over(&key, base);
            if seen.insert(key.clone()) {
                out.push(ManagerRow { key, kind: LabelKind::Settlement, label, base, hidden, edited, line: None });
            }
        }
        for (id, base) in &self.rivers {
            let key = auto_key(base);
            let (label, hidden, edited) = over(&key, base);
            let line = self.river_pts.get(id).map(|p| p.as_slice());
            if seen.insert(key.clone()) {
                out.push(ManagerRow { key, kind: LabelKind::River, label, base, hidden, edited, line });
            }
        }
        for (i, lb) in self.labels.iter().enumerate() {
            out.push(ManagerRow { key: hand_key(i), kind: LabelKind::Hand, label: lb, base: lb, hidden: lb.hidden, edited: false, line: None });
        }
        out
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Hide / Show over manager `keys`: a hand row's [`MapLabel::hidden`] is set; a
    /// generated row gets (or keeps) an override with `hidden` set, as `auto_label_set({hidden})` writes, and stays listed.
    /// Show on a generated row with no override does nothing (it is already shown, and an override filed for it would mark
    /// it edited with nothing edited), and Show on a row whose override held nothing but the hiding drops that override
    /// ([`Self::auto_prune`]). A key this world does not hold is skipped. Returns how many rows changed. Never removes a
    /// label.
    pub fn manager_set_hidden(&mut self, keys: &[String], hidden: bool) -> usize {
        let mut n = 0;
        for k in keys {
            if let Some(i) = parse_hand_key(k) {
                if let Some(lb) = self.labels.get_mut(i)
                    && lb.hidden != hidden
                {
                    lb.hidden = hidden;
                    n += 1;
                }
            } else if (hidden || self.edit_of(k).is_some())
                && let Some(o) = self.auto_edit(k)
                && o.hidden != hidden
            {
                o.hidden = hidden;
                n += 1;
                self.settle_lakes();
                if !hidden {
                    self.auto_prune(k);
                }
            }
        }
        n
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Reset over manager `keys`: drops the override of every generated row listed
    /// (it returns to the generator's look and place, shown); hand rows are skipped (nothing to reset to). Returns how
    /// many overrides were dropped. The row itself is never removed.
    pub fn manager_reset(&mut self, keys: &[String]) -> usize {
        keys.iter().filter(|k| parse_hand_key(k).is_none()).filter(|k| self.auto_reset(k)).count()
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Delete over manager `keys`: removes the **hand-placed** labels named, highest
    /// index first so no index shifts under a later one, and ends the selection when any went. Generated rows in `keys`
    /// are left alone (the caller counts them). Returns how many labels were removed.
    pub fn manager_delete(&mut self, keys: &[String]) -> usize {
        let mut idx: Vec<usize> = keys.iter().filter_map(|k| parse_hand_key(k)).collect();
        idx.sort_unstable_by(|a, b| b.cmp(a));
        idx.dedup();
        let n = idx.into_iter().filter(|&i| self.delete(i)).count();
        if n > 0 {
            self.deselect();
        }
        n
    }

    /// The generated row `base` (key `key`) as it should look: `(the override's label, its hidden flag, true)` when the user
    /// has one, `(base, false, false)` otherwise. The rule [`Self::auto_all`] applies, for one row.
    fn shown_over<'s>(&'s self, key: &str, base: &'s MapLabel) -> (&'s MapLabel, bool, bool) {
        match self.edit_of(key) {
            Some(o) => (&o.label, o.hidden, true),
            None => (base, false, false),
        }
    }
}

/// `LABEL_MANAGER_SCOPE.md` section 4.1's faction rule, one rule for every row (Q11 at its default): the faction holding
/// the territory raster at the row's anchor, or, for a row read along a line (a river's course, a range's spine), the
/// faction holding most of the line ([`crate::name_style_bridge::river_owner`], the rule a river's and a range's name were
/// chosen by, so the list agrees with the name). A region keeps its own province's faction (`province`, when one matched
/// and is held). `None` is **Unclaimed**: no faction holds the cell or any point, the world has no territory, or the raster
/// is the wrong size. Never answers `Some(0)` or a negative id (`territory` uses `0` for unowned).
///
/// `province` is [`province_faction`]'s answer for a region row.
pub fn row_faction(row: &ManagerRow<'_>, province: Option<i32>, territory: &[i32], gw: usize, gh: usize) -> Option<i32> {
    if row.kind == LabelKind::Region
        && let Some(f) = province.filter(|f| *f > 0)
    {
        return Some(f);
    }
    let anchor = [(row.base.x, row.base.y)];
    let pts: &[(f64, f64)] = match row.line {
        Some(l) if !l.is_empty() => l,
        _ => &anchor,
    };
    crate::name_style_bridge::river_owner(pts, territory, gw, gh).filter(|f| *f > 0)
}

/// The faction of the province a region label names, for [`row_faction`]: a region's label is its province's name at
/// its seat (`label_candidates`), and carries no province id, so the province is found **by name** among `provinces`
/// (`(name, faction)` pairs in the civ's province order). The first province with that name answers, whatever it is, so
/// two provinces sharing a name give both labels the first one's faction (a known limit of matching by name; the
/// generator's names are distinct in practice). `None` when no province has the name: the row then falls back to the
/// territory under its anchor. Returns the faction as stored, `0` (unowned) included: [`row_faction`] is what refuses a
/// non-positive id. Pure.
pub fn province_faction<'a>(provinces: impl IntoIterator<Item = (&'a str, i32)>, name: &str) -> Option<i32> {
    provinces.into_iter().find(|(n, _)| *n == name).map(|(_, f)| f)
}

/// `map_overlay.gd::LABEL_ZOOM_BASE_PX_PER_CELL`/`LABEL_FONT_PX_MIN`/
/// `LABEL_FONT_PX_MAX` — **that file is the source of truth for all three**,
/// mirrored here rather than left as literals so a change on that side has
/// one required update on this one too, the same duplication-with-a-named-
/// source `map_overlay.gd`'s own `ARC_STRAIGHT_THRESHOLD`/`ARC_RADIUS_FLOOR_K`/
/// `ARC_SPREAD_DIVISOR` already use for the reverse direction (this crate's
/// constant mirrored into the shell). See [`shell_label_box`].
pub const SHELL_LABEL_ZOOM_BASE_PX_PER_CELL: f64 = 2.0;
/// Mirror of `map_overlay.gd::LABEL_FONT_PX_MIN`: a judgement floor on the nominal label font px so text stays legible; that file owns the value.
pub const SHELL_LABEL_FONT_PX_MIN: f64 = 8.0;
/// Mirror of `map_overlay.gd::LABEL_FONT_PX_MAX`: a judgement ceiling on the nominal label font px; that file owns the value.
pub const SHELL_LABEL_FONT_PX_MAX: f64 = 96.0;

/// The zoom floor of `map_overlay.gd::_civ_zoom_k()` (`1 / max(zoom, 0.35)`) --
/// **that function is the source of truth**, and the 0.35 is the reference's own
/// `_civZoomK` low clamp (`Cartalith Gen1 v2.11.html`).
///
/// Mirrored, not reused from [`cartalith_civ::labels::civ_zoom_k`]: that one
/// also clamps zoom-IN at 5.0 (the reference's old `lodMaxZoom`), and this
/// shell's deep zoom runs to 160-240 with the cap deliberately removed
/// (`map_overlay.gd`'s `_civ_zoom_k` doc). Borrowing the civ clamp would have the
/// hit box stop shrinking at zoom 5 while the drawn label kept shrinking.
pub const SHELL_ZOOM_K_FLOOR: f64 = 0.35;

/// `map_overlay.gd::_label_unit()` for the engine side: the factor a label's
/// whole local-space layout is multiplied by -- `1 / max(zoom, 0.35)` for a
/// `Fixed` label (which holds a constant on-screen size, Ruling AP,
/// 2026-09-23) and exactly `1.0` for a `Zoom` one (which grows with the map and
/// must stay bit-identical to before). Must never return anything but a finite
/// positive number: a NaN or non-positive `zoom` falls back to `1.0` rather than
/// collapsing or inflating a hit box.
pub fn shell_label_unit(mode: LabelSizeMode, zoom: f64) -> f64 {
    match mode {
        LabelSizeMode::Zoom => 1.0,
        LabelSizeMode::Fixed if zoom.is_finite() && zoom > 0.0 => 1.0 / zoom.max(SHELL_ZOOM_K_FLOOR),
        LabelSizeMode::Fixed => 1.0,
    }
}

/// The label hit box and manipulation handles' own font-size model —
/// `map_overlay.gd::_label_font_px`'s formula, **not**
/// [`cartalith_civ::labels::label_font_size`]. `LARGE_ITEM_RULINGS.md`
/// Ruling AG (2026-09-23): `map_overlay.gd`'s own model (introduced
/// `fd9de7c`, 2026-09-01) is the more recent of the two competing models —
/// the engine's `label_font_size` (`29d0f50`/`611c5fa`, 2026-08-18) predates
/// it — so [`LabelBridge::hit_test`] and [`LabelBridge::handles`] size their
/// box against *this* function now, not that one. `label_font_size` itself
/// is untouched: it stays the literal, golden-pinned port of `_civLabelBox`'s
/// own `fsz` (`golden_parity_labels.rs`), and remains what
/// [`LabelBridge::glyph_layout`] sizes against — nothing in this shell calls
/// `WorldGen::label_glyph_layout` yet (`map_overlay.gd`'s own doc comment on
/// `ARC_STRAIGHT_THRESHOLD` has the full reasoning), so there is no live
/// mismatch there to unify.
///
/// `px_per_cell` is `map_overlay.gd::displayed_rect().size.x / _gw` —
/// `ViewportHost::label_px_per_cell()` on the Godot side — this control's own
/// LOCAL, pre-camera pixels-per-cell. **`px_per_cell` is deliberately not the
/// live camera zoom**: `_label_font_px`'s formula (the NOMINAL size, which is
/// all `px_per_cell` feeds) never reads `_camera_zoom`; the box geometry that
/// sizes hit-testing and handles lives in this control's own local space, same
/// as the reference-ported box does in grid-cell space.
///
/// **`zoom` is the live camera zoom, and it is a separate term (Ruling AP,
/// 2026-09-23).** A `Fixed` label holds a constant ON-SCREEN size, so
/// `map_overlay.gd::_draw_labels` draws it at `_label_font_px * _label_unit()`
/// local px, with `_label_unit() = 1 / max(zoom, 0.35)`
/// ([`shell_label_unit`]). The box takes the same factor, applied after the
/// nominal size's clamp exactly as the draw does, so the clickable box and the
/// handles' positions shrink with the drawn text instead of staying at the
/// zoom-1 size (a `Fixed` box used to stay `zoom`x too large on screen). A
/// `Zoom` label's box is unchanged. The cell/pixel conflation disclosed on
/// `LabelBridge::hit_test` is untouched: the box is still exact only at
/// `px_per_cell == 1`.
///
/// `meas_w` is not a parameter here for the same reason [`LabelBridge::
/// hit_test`]/[`LabelBridge::handles`] never had one: no live `Font` reaches
/// this crate (the module doc's "text measurement" section), so the box
/// narrows to a font-height square, exactly as it already did through
/// `label_font_size`.
///
/// **`px`/`py` are `lb.x`/`lb.y` exactly, with no added half cell.**
/// `map_overlay.gd::_draw_labels` and `_draw_icon_glyph`'s own doc comment
/// (`_point_to_screen`, "continuous full-resolution coordinates ... no
/// `+0.5` centering, unlike `_cell_to_screen`'s settlement markers") is what
/// actually draws a label: `_point_to_screen(Vector2(lb["x"], lb["y"]),
/// rect)`, an identity mapping with no offset of its own. This function used
/// to add `+0.5` here, which put the hit box and every handle half a cell
/// down-right of the glyph the shell had just drawn — found 2026-09-28
/// (`OUTSTANDING_WORK.md` "Map-data residuals", item 1, left by `fd54736`).
/// That commit already fixed the *drawn* half of this: a generated or
/// legacy-imported label's `x`/`y` bakes `cartalith_civ::labels::
/// CELL_CENTRE` (0.5) in once, at creation
/// (`labels.rs::generate`/`legacy_import.rs`), and a hand-placed one is
/// created from the click's own continuous grid position
/// (`cartography_workspace.gd::_on_label_click` -> `label_create`) — neither
/// needs a second half cell added downstream. `cartalith_civ::labels::
/// label_box`'s own `lb.x + 0.5` is a *different* function serving the
/// reference's `_civLabelBox` identity-mapped hit-test path (see that
/// function's own doc comment) and is not called from this shell; the two
/// must not be unified by adding this crate's own `+0.5` back.
pub fn shell_label_box(lb: &MapLabel, px_per_cell: f64, zoom: f64) -> LabelBox {
    let raw = match lb.size_mode {
        LabelSizeMode::Fixed => lb.size,
        LabelSizeMode::Zoom => lb.size * px_per_cell / SHELL_LABEL_ZOOM_BASE_PX_PER_CELL,
    };
    // `map_overlay.gd`'s own `int(clampf(px, MIN, MAX))` truncates; the clamp
    // floor is positive, so truncation and `floor` agree.
    let fsz = raw.clamp(SHELL_LABEL_FONT_PX_MIN, SHELL_LABEL_FONT_PX_MAX).floor();
    // The nominal size above is what `map_overlay.gd` lays the label out at; its
    // drawn local-space size is that times `_label_unit()` (Ruling AP). Applied
    // AFTER the clamp and floor, exactly as `_draw_labels` applies `lu` after
    // `_label_font_px`'s own clamp -- clamping `fsz / zoom` instead would pin a
    // deep-zoom label at the minimum px and make it grow again.
    let unit = shell_label_unit(lb.size_mode, zoom);
    let side = f64::max(0.0, fsz * LABEL_BOX_LINE_HEIGHT) * 1.25 * unit;
    LabelBox { px: lb.x, py: lb.y, side, fsz: fsz * unit }
}

/// The reference's `drawCivLayer` selection-box handle geometry (lines
/// 15810-15875), transcribed rather than sliced — it is inline canvas
/// drawing code, not a callable function. Every local offset is rotated by
/// the label's own `angle` before translating to the box centre
/// (`box_.px`/`.py`), exactly the reference's `rot(lx,ly)` closure, so the
/// whole manipulation box (resize/rotate/arc handles, confirm/cancel
/// buttons) turns together with the label.
///
/// `lsc` here is the render pass's own constant
/// (`Math.max(1,GW/512)*_civZoomK()*_civIconScale()`, reference line
/// 15673) — **not** `label_font_size`'s own per-label `lsc`, which also
/// depends on that label's `size_mode` (line 15285, inside `_civLabelBox`).
/// The reference draws every label's handles at the same screen-constant
/// scale regardless of that label's own fixed/zoom size mode; ported as
/// written, not "fixed" to track each label's mode, since that would be a
/// behavioural change with no reference basis. **The shell does not call this
/// directly:** [`shell_handle_circles`] does, which scales a `Fixed` label's
/// floors by the label unit so its handles follow its shrinking box (Ruling AP
/// follow-up, 2026-10-05). This stays the transcription it tests pin.
pub fn handle_circles(lb: &MapLabel, box_: &LabelBox, env: &LabelViewEnv) -> LabelHandles {
    let base = f64::max(1.0, env.grid_w as f64 / 512.0) * env.icon_scale;
    handle_circles_scaled(lb, box_, base * civ_zoom_k(env.zoom_scale), 1.0)
}

/// [`handle_circles`] as this shell must call it: the handle radii follow the
/// label's own on-screen unit, so a handle keeps its proportion to the box it
/// sits on (Ruling AP follow-up, 2026-10-05).
///
/// **Why.** Since Ruling AP a `Fixed` label's box shrinks by
/// [`shell_label_unit`] (`1 / max(zoom, 0.35)`) to hold a constant on-screen
/// size, but the reference's handle radii do not follow it: their floors
/// (`4`, `6` and the stem's `10` cells) are constants and their `lsc` term is
/// clamped at `civ_zoom_k`'s zoom 5. At deep zoom the handles kept their
/// zoom-1 size around a box that had shrunk to a fraction of it.
///
/// **What it does.** For a `Fixed` label every floor is multiplied by `unit`
/// and `lsc` becomes `base * unit` (the uncapped-above unit: equal to
/// `civ_zoom_k` for zoom in `[0.35, 5]`, still shrinking beyond). The result
/// is the zoom-1 handle set scaled uniformly by `unit`, exactly as the box is.
/// For a `Zoom` label `unit` is `1.0` and `lsc` is `civ_zoom_k`'s, so the
/// output is bit-identical to [`handle_circles`].
///
/// **Never** applies `unit` to a `Zoom` label (it grows with the map and its
/// handles must not change), and never alters [`handle_circles`] itself: that
/// stays the reference's transcription.
pub fn shell_handle_circles(lb: &MapLabel, box_: &LabelBox, env: &LabelViewEnv) -> LabelHandles {
    match lb.size_mode {
        // Control flow, not arithmetic, guarantees a `Zoom` label is unchanged.
        LabelSizeMode::Zoom => handle_circles(lb, box_, env),
        LabelSizeMode::Fixed => {
            let unit = shell_label_unit(LabelSizeMode::Fixed, env.zoom_scale);
            let base = f64::max(1.0, env.grid_w as f64 / 512.0) * env.icon_scale;
            handle_circles_scaled(lb, box_, base * unit, unit)
        }
    }
}

/// The shared body of [`handle_circles`] and [`shell_handle_circles`]: the
/// reference's handle formulas with the render-pass constant `lsc` supplied
/// and a `floor_unit` multiplying every floor (`4`, `6`, the stem's `10`). At
/// `floor_unit == 1.0` it is the reference's own arithmetic exactly.
fn handle_circles_scaled(lb: &MapLabel, box_: &LabelBox, lsc: f64, floor_unit: f64) -> LabelHandles {
    let th = lb.angle * std::f64::consts::PI / 180.0;
    let (ca, sa) = (th.cos(), th.sin());
    let rot = |lx: f64, ly: f64| (box_.px + lx * ca - ly * sa, box_.py + lx * sa + ly * ca);

    let side = box_.side;

    // Resize: bottom-right corner of the (rotated) box.
    let hr = f64::max(4.0 * floor_unit, 3.2 * lsc);
    let (hx, hy) = rot(side / 2.0, side / 2.0);

    // Rotate: a stem from the top edge's centre, further out.
    let stem_len = f64::max(10.0 * floor_unit, side * 0.25);
    let rr = f64::max(4.0 * floor_unit, 3.2 * lsc);
    let (rx, ry) = rot(0.0, -side / 2.0 - stem_len);

    // Arc/curve: a diamond offset left of the top edge.
    let ar = f64::max(4.0 * floor_unit, 3.4 * lsc);
    let (ax, ay) = rot(-side * 0.28, -side / 2.0);

    // Confirm/cancel: the top two corners, inset by their own radius.
    let br = f64::max(6.0 * floor_unit, 4.2 * lsc);
    let (bx0, by0) = rot(-side / 2.0 + br + 2.0 * lsc, -side / 2.0 - br - 2.0 * lsc);
    let (bx1, by1) = rot(side / 2.0 - br - 2.0 * lsc, -side / 2.0 - br - 2.0 * lsc);

    LabelHandles {
        // The reference's own hit-test radii bake in the *displayed*
        // circle's own further slack (`_civLabelHandle={..,r:hr*1.6,..}`
        // etc, reference lines 15841/15851/15862) — not the drawn radius
        // alone (`hr`/`rr`/`ar`), which is only the fill/stroke size.
        resize: Some(HandleCircle { x: hx, y: hy, r: hr * 1.6 }),
        rotate: Some(HandleCircle { x: rx, y: ry, r: rr * 1.5 }),
        arc: Some(HandleCircle { x: ax, y: ay, r: ar * 1.5 }),
        // check/cross use their drawn radius directly for the stored hit
        // circle -- `_civLabelHitTest`'s own `*1.3` slack (reference line
        // 15301-15302, `LABEL_BUTTON_SLACK` in `labels.rs`) is applied at
        // hit-test time, not baked into the stored radius, unlike the three
        // above.
        check: Some(HandleCircle { x: bx0, y: by0, r: br }),
        cross: Some(HandleCircle { x: bx1, y: by1, r: br }),
    }
}

// ---------------------------------------------------------------------------
// Style-field setters — `label_set`'s per-key targets. Position (`x`/`y`) is
// deliberately absent: `LabelStyleSnapshot` excludes it for the same reason
// (dragging to reposition commits immediately, only the form fields are
// revertible) and `move_to` above is its own, separate call.
// ---------------------------------------------------------------------------

/// Stores the label's text verbatim (any string, including empty); always `Applied`. Must not trim or reject: see [`LabelBridge::create`] on empty names.
pub fn set_text(lb: &mut MapLabel, text: String) -> Outcome {
    lb.name = text;
    Outcome::Applied
}

/// Clamped to [`LABEL_SIZE_MIN`]/[`LABEL_SIZE_MAX`] — the same range the
/// resize handle itself clamps to (`label_resize_size`), so a direct
/// numeric-field edit and a drag can never disagree about the reachable
/// range.
pub fn set_size(lb: &mut MapLabel, size: f64) -> Outcome {
    if !size.is_finite() {
        return Outcome::Rejected;
    }
    let clamped = size.clamp(LABEL_SIZE_MIN, LABEL_SIZE_MAX);
    lb.size = clamped;
    if clamped == size { Outcome::Applied } else { Outcome::Clamped }
}

/// Clamped to `[-1, 1]`. `arc_label_layout` itself also clamps at layout
/// time (`labels.rs`'s own note: "clamped at layout time rather than on
/// assignment because the reference clamps at use") — this is a second,
/// defensive clamp at the write boundary, the same input-hygiene policy
/// every other setter in this workspace's bridge layer already applies
/// (`sculpt_bridge::set_feature_param`, `params::set`). It does not change
/// what `arc_label_layout` does with an in-range value; it only stops a
/// wildly out-of-range `Dictionary` value from being stored unclamped at
/// all, which the reference's own UI (a bounded slider) would never send
/// but a malformed API call could.
pub fn set_arc(lb: &mut MapLabel, arc: f64) -> Outcome {
    if !arc.is_finite() {
        return Outcome::Rejected;
    }
    let clamped = arc.clamp(-1.0, 1.0);
    lb.arc = clamped;
    if clamped == arc { Outcome::Applied } else { Outcome::Clamped }
}

/// Unrestricted degrees — rotation is periodic (`handle_circles`/
/// `label_rotate_deg` both take `cos`/`sin` of it), so unlike `size`/`arc`
/// there is no reachable-range floor/ceiling to clamp to. Only non-finite
/// is rejected.
pub fn set_angle(lb: &mut MapLabel, angle: f64) -> Outcome {
    if !angle.is_finite() {
        return Outcome::Rejected;
    }
    lb.angle = angle;
    Outcome::Applied
}

/// `"fixed"` / `"zoom"` (`get_label_size_modes`'s own keys, mirroring
/// `sculpt_get_freehand_modes`' pattern). Any other key -> `Rejected`.
pub fn set_size_mode(lb: &mut MapLabel, mode_key: &str) -> Outcome {
    lb.size_mode = match mode_key {
        "fixed" => LabelSizeMode::Fixed,
        "zoom" => LabelSizeMode::Zoom,
        _ => return Outcome::Rejected,
    };
    Outcome::Applied
}

/// The raw CSS font string (`DCC_SHELL_SPEC.md`'s "font role" tool-options
/// control — see this crate's own report on why a named-role vocabulary
/// isn't modelled here: `MapLabel` only ever carried the literal string the
/// reference's own `lb.font||'Georgia, serif'` reads, and inventing a
/// role->string table would be new engine semantics this binding is
/// chartered not to add). Empty string resets to `None`, which renders as
/// [`cartalith_civ::labels::DEFAULT_LABEL_FONT`] — the same "no override"
/// meaning the reference's own `||` fallback gives an absent `lb.font`.
pub fn set_font(lb: &mut MapLabel, font: String) -> Outcome {
    lb.font = if font.is_empty() { None } else { Some(font) };
    Outcome::Applied
}

/// As `set_font`, for `color` (resets to
/// [`cartalith_civ::labels::DEFAULT_LABEL_COLOR`] on an empty string).
pub fn set_color(lb: &mut MapLabel, color: String) -> Outcome {
    lb.color = if color.is_empty() { None } else { Some(color) };
    Outcome::Applied
}

/// Unit tests for the bridge state and geometry; no Godot runtime needed.
#[cfg(test)]
mod tests {
    use super::*;

    /// A default view: 512-wide grid, zoom 1, icon scale 1 (so `lsc` is 1).
    fn env() -> LabelViewEnv {
        LabelViewEnv { grid_w: 512, zoom_scale: 1.0, icon_scale: 1.0 }
    }

    /// `shell_label_box`'s own scale input for `hit_test`'s tests below —
    /// chosen so a default (`size: 16.0`, `Zoom` mode) label's box comes out
    /// with the identical `side` (`26.0`) `env()` used to give it through
    /// `label_font_size`, so these tests keep asserting the same geometry
    /// they always did rather than picking a value that happens to still
    /// pass.
    const PX_PER_CELL: f64 = 2.0;

    /// Protects: the fix at `shell_label_box`'s own doc comment
    /// (`OUTSTANDING_WORK.md` "Map-data residuals", item 1, left by
    /// `fd54736`): the box centre is `lb.x`/`lb.y` exactly, matching
    /// `map_overlay.gd::_draw_labels`'s `_point_to_screen(Vector2(lb["x"],
    /// lb["y"]), rect)` -- an identity mapping with no `+0.5` of its own.
    /// Before the fix this asserted `11.5, 21.5`; the mutant that restores
    /// `+ 0.5` must fail this.
    #[test]
    fn shell_label_box_centre_has_no_added_half_cell() {
        let lb = MapLabel::new(11.0, 21.0, "Whitfell");
        let box_ = shell_label_box(&lb, PX_PER_CELL, 1.0);
        assert_eq!((box_.px, box_.py), (11.0, 21.0), "the box sits exactly where _point_to_screen draws the glyph");
    }

    /// A size-16 label of the given mode at `(100, 100)`. At `PX_PER_CELL`
    /// (2.0) a `Zoom` one has the nominal `side` of exactly 26.0
    /// (`16 * 1.3 * 1.25`), the same number the other tests here use.
    fn sized(mode: LabelSizeMode) -> MapLabel {
        let mut lb = MapLabel::new(100.0, 100.0, "Whitfell");
        lb.size = 16.0;
        lb.size_mode = mode;
        lb
    }

    /// Protects: Ruling AP (2026-09-23), the engine half: a `Fixed` label holds
    /// a constant on-screen size, so `map_overlay.gd` draws it at
    /// `_label_font_px * 1 / max(zoom, 0.35)` local px and its box must shrink
    /// by the same factor -- `side` is `26 / zoom` at zoom 1, 4 and 8 (the
    /// literals below, not recomputed from the function under test), and so
    /// is the on-screen box (`side * zoom`) constant at 26. Mutants that must
    /// fail this: dropping the `unit` factor from `side` (the pre-fix box,
    /// 26 at every zoom), or applying it to the `Zoom` branch too.
    #[test]
    fn a_fixed_labels_box_shrinks_with_zoom_so_its_screen_size_is_constant() {
        let lb = sized(LabelSizeMode::Fixed);
        for (zoom, want_side) in [(1.0, 26.0), (4.0, 6.5), (8.0, 3.25), (160.0, 0.1625)] {
            let b = shell_label_box(&lb, PX_PER_CELL, zoom);
            assert!((b.side - want_side).abs() < 1e-12, "zoom {zoom}: side {} want {want_side}", b.side);
            assert!((b.side * zoom - 26.0).abs() < 1e-9, "zoom {zoom}: the on-screen box must hold 26 px");
        }
    }

    /// Protects: the low clamp, which is the reference's `_civZoomK` floor and
    /// `map_overlay.gd::_civ_zoom_k`'s: below zoom 0.35 the unit stops
    /// growing, so a fixed label shrinks on screen from there (side 26/0.35 at
    /// every zoom below it) rather than inflating without bound. Also pins
    /// that the HIGH side is NOT capped at 5 as `civ_zoom_k`'s is: zoom 8
    /// above is 3.25, not 26/5.
    #[test]
    fn a_fixed_labels_box_stops_growing_below_the_zoom_floor() {
        let lb = sized(LabelSizeMode::Fixed);
        let at_floor = 26.0 / 0.35;
        for zoom in [0.35, 0.2, 0.01] {
            let b = shell_label_box(&lb, PX_PER_CELL, zoom);
            assert!((b.side - at_floor).abs() < 1e-9, "zoom {zoom}: side {}", b.side);
        }
    }

    /// Protects: the unchanged half of Ruling AP: a `Zoom` label (grows with
    /// the map) has the same box at every camera zoom, 26.0 exactly -- the
    /// bit-identical-to-before guarantee. Fails if the unit leaks into the
    /// `Zoom` branch.
    #[test]
    fn a_zoom_labels_box_ignores_the_camera_zoom() {
        let lb = sized(LabelSizeMode::Zoom);
        for zoom in [0.2, 1.0, 4.0, 160.0] {
            assert_eq!(shell_label_box(&lb, PX_PER_CELL, zoom).side, 26.0, "zoom {zoom}");
        }
    }

    /// Protects: the unit's safety rail: a NaN, infinite, zero or negative zoom
    /// (a view that has not been sized yet) must not produce a NaN / infinite /
    /// negative box that `label_hit_test` would then compare against.
    #[test]
    fn a_degenerate_zoom_falls_back_to_the_unscaled_box() {
        let lb = sized(LabelSizeMode::Fixed);
        for zoom in [f64::NAN, f64::INFINITY, 0.0, -3.0] {
            assert_eq!(shell_label_box(&lb, PX_PER_CELL, zoom).side, 26.0, "zoom {zoom}");
        }
    }

    /// Protects: the hit-test half end to end: at zoom 4 a fixed label at
    /// (100, 100) has a 6.5-unit box, so a click 5 units out (inside the zoom-1
    /// box of half-side 13, outside the zoom-4 one of 3.25) misses, a click 2
    /// units out hits, and a `Zoom` label's box answers the 5-unit click at
    /// every zoom. `pick_all` must agree with `hit_test`, and `handles` must sit
    /// on the same box: the resize handle is the box's (side/2, side/2) corner.
    #[test]
    fn hit_test_pick_all_and_handles_follow_the_fixed_labels_shrunken_box() {
        let mut b = LabelBridge::new();
        b.create(100.0, 100.0, "A");
        b.labels[0].size = 16.0;
        b.labels[0].size_mode = LabelSizeMode::Fixed;
        b.deselect();
        assert_eq!(b.pick_all(105.0, 100.0, PX_PER_CELL, 1.0), vec![0], "inside the zoom-1 box");
        assert!(b.pick_all(105.0, 100.0, PX_PER_CELL, 4.0).is_empty(), "outside the zoom-4 box");
        assert_eq!(b.pick_all(102.0, 100.0, PX_PER_CELL, 4.0), vec![0]);
        assert_eq!(b.hit_test(105.0, 100.0, PX_PER_CELL, 4.0, SelectMode::Replace), None);
        assert_eq!(b.hit_test(102.0, 100.0, PX_PER_CELL, 4.0, SelectMode::Replace), Some(0));
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 4.0, icon_scale: 1.0 };
        let h = b.handles(0, PX_PER_CELL, &env).expect("label 0 exists");
        let r = h.resize.expect("resize handle");
        assert!((r.x - 103.25).abs() < 1e-9 && (r.y - 103.25).abs() < 1e-9, "resize handle at the zoom-4 box corner, got {:?}", (r.x, r.y));
        b.labels[0].size_mode = LabelSizeMode::Zoom;
        assert_eq!(b.pick_all(105.0, 100.0, PX_PER_CELL, 4.0), vec![0], "a Zoom label's box does not shrink");
    }

    // ---- LabelBridge: create / delete / clear_all ----

    /// Protects: `create` appends the label and selects it, so the session follows.
    #[test]
    fn create_pushes_and_selects_the_new_label() {
        let mut b = LabelBridge::new();
        let i = b.create(3.0, 4.0, "Aldar");
        assert_eq!(i, 0);
        assert_eq!(b.labels.len(), 1);
        assert_eq!(b.labels[0].name, "Aldar");
        assert_eq!(b.session.selected(), Some(0));
    }

    /// Protects: `create` stores an empty name rather than gating it (the caller owns the prompt-cancelled check).
    #[test]
    fn create_accepts_an_empty_name() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "");
        assert_eq!(b.labels[0].name, "");
    }

    /// Protects: `delete` returns false for an out-of-range index.
    #[test]
    fn delete_out_of_range_fails_and_changes_nothing() {
        let mut b = LabelBridge::new();
        assert!(!b.delete(0));
    }

    /// Protects: deleting the selected label removes it and ends the session.
    #[test]
    fn delete_the_selected_label_clears_the_session() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A");
        assert!(b.delete(0));
        assert!(b.labels.is_empty());
        assert_eq!(b.session.selected(), None);
    }

    /// Protects: a delete at or before the selection clears it instead of re-pointing the revert snapshot at a shifted index.
    #[test]
    fn delete_before_the_selection_also_clears_it_rather_than_mis_point() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A"); // index 0
        b.create(1.0, 1.0, "B"); // index 1, now selected
        assert_eq!(b.session.selected(), Some(1));
        assert!(b.delete(0));
        assert_eq!(b.labels.len(), 1);
        assert_eq!(b.labels[0].name, "B");
        // Conservative: cleared, not silently re-pointed at the shifted index.
        assert_eq!(b.session.selected(), None);
    }

    /// Protects: a delete after the selected index leaves the selection intact.
    #[test]
    fn delete_after_the_selection_leaves_it_untouched() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A"); // index 0
        b.create(1.0, 1.0, "B"); // index 1, `create` selects it too
        // Re-select A: `delete` at/before the selection always clears it
        // (see `LabelBridge::delete`'s own doc comment), so this test needs
        // A selected, not whichever label was created last.
        b.select(0, SelectMode::Replace);
        assert_eq!(b.session.selected(), Some(0));
        assert!(b.delete(1));
        assert_eq!(b.session.selected(), Some(0));
        assert_eq!(b.labels[0].name, "A");
    }

    /// Protects: `clear_all` empties the list and ends the session.
    #[test]
    fn clear_all_drops_everything_and_the_session() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A");
        b.clear_all();
        assert!(b.labels.is_empty());
        assert_eq!(b.session.selected(), None);
    }

    // ---- move_to ----

    /// Protects: `move_to` writes x/y without any selection side effect (mid-drag).
    #[test]
    fn move_to_sets_position_without_touching_selection() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A");
        b.deselect(); // as a mid-drag really would be until release
        assert!(b.move_to(0, 5.0, 6.0));
        assert_eq!((b.labels[0].x, b.labels[0].y), (5.0, 6.0));
        assert_eq!(b.session.selected(), None);
    }

    /// Protects: `move_to` rejects NaN coordinates and bad indices without storing anything.
    #[test]
    fn move_to_rejects_non_finite_and_out_of_range() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "A");
        assert!(!b.move_to(0, f64::NAN, 1.0));
        assert_eq!(b.labels[0].x, 0.0);
        assert!(!b.move_to(5, 1.0, 1.0));
    }

    // ---- hit_test ----

    /// Protects: `hit_test` on a label's box selects it and returns its index.
    #[test]
    fn hit_test_selects_the_hit_label() {
        let mut b = LabelBridge::new();
        b.create(10.0, 10.0, "A");
        b.deselect();
        let hit = b.hit_test(10.5, 10.5, PX_PER_CELL, 1.0, SelectMode::Replace);
        assert_eq!(hit, Some(0));
        assert_eq!(b.session.selected(), Some(0));
        assert_eq!(b.selected(), Some(0));
    }

    /// Protects: `pick_all` returns every box under the point topmost first and, unlike `hit_test`, never changes selection or session.
    #[test]
    fn pick_all_lists_every_overlapping_label_topmost_first_and_selects_nothing() {
        let mut b = LabelBridge::new();
        b.create(10.0, 10.0, "A"); // 0
        b.create(10.2, 10.2, "B"); // 1, on top of A
        b.create(200.0, 200.0, "C"); // 2, far away
        b.select(2, SelectMode::Replace);
        assert_eq!(b.pick_all(10.5, 10.5, PX_PER_CELL, 1.0), vec![1, 0]);
        // The first entry is what a plain click would have selected.
        assert_eq!(b.clone_hit(10.5, 10.5), Some(1));
        assert_eq!(b.selected(), Some(2), "a pick is not a click");
        assert_eq!(b.session.selected(), Some(2));
        assert!(b.pick_all(-500.0, -500.0, PX_PER_CELL, 1.0).is_empty());
    }

    impl LabelBridge {
        /// What `hit_test` would answer, run on a throwaway copy so the
        /// comparison above cannot be satisfied by the pick's own side effects.
        fn clone_hit(&self, gx: f64, gy: f64) -> Option<usize> {
            let mut c = LabelBridge::new();
            for lb in &self.labels {
                c.create(lb.x, lb.y, &lb.name);
            }
            c.hit_test(gx, gy, PX_PER_CELL, 1.0, SelectMode::Replace)
        }
    }

    /// Protects: a `hit_test` miss returns `None` (far-away point).
    #[test]
    fn hit_test_a_miss_returns_none_and_selects_nothing() {
        let mut b = LabelBridge::new();
        b.create(10.0, 10.0, "A");
        assert_eq!(b.hit_test(-500.0, -500.0, PX_PER_CELL, 1.0, SelectMode::Replace), None);
    }

    // ---- the selection set (step one of the selection-sets ruling) ----

    /// A bridge with three hand-placed labels `L0..L2` at x = 10, 20, 30 (the last created is selected).
    fn three_labels() -> LabelBridge {
        let mut b = LabelBridge::new();
        for k in 0..3 {
            b.create(10.0 * (k + 1) as f64, 10.0, format!("L{k}"));
        }
        b
    }

    /// Protects: `session.selected() == selection.primary()` after every public call that can move either.
    /// The invariant [`LabelBridge::selection`]'s own doc comment states, over
    /// every public call that can move either half. Revert any `sync_session`
    /// call and this fails.
    #[test]
    fn the_session_tracks_the_sets_primary_through_every_mutation() {
        let mut b = LabelBridge::new();
        macro_rules! agree {
            ($what:expr) => {
                assert_eq!(b.session.selected(), b.selection.primary(), "after {}", $what);
            };
        }
        b.create(10.0, 10.0, "A");
        agree!("create");
        b.create(20.0, 10.0, "B");
        agree!("create again");
        b.select(0, SelectMode::Replace);
        agree!("select replace");
        b.select(1, SelectMode::Toggle);
        agree!("select toggle on");
        b.select(1, SelectMode::Toggle);
        agree!("select toggle off");
        b.select(1, SelectMode::Extend);
        agree!("select extend");
        b.select_set([0, 1]);
        agree!("select_set");
        b.hit_test(10.5, 10.5, PX_PER_CELL, 1.0, SelectMode::Toggle);
        agree!("hit_test");
        b.confirm_edit();
        agree!("confirm_edit");
        b.select_set([0, 1]);
        b.cancel_edit();
        agree!("cancel_edit");
        b.select_set([0, 1]);
        b.delete(0);
        agree!("delete");
        b.deselect();
        agree!("deselect");
        b.select_set([0]);
        b.clear_all();
        agree!("clear_all");
    }

    /// Protects: re-selecting the primary never retakes the revert snapshot, so `cancel_edit` reverts to the session start.
    /// The reference's own *"re-clicking an ALREADY-selected label does not
    /// retake the snapshot"*, still true now that every selection change goes
    /// through the set. Write `sync_session` as clear-then-select and this
    /// fails: `cancel_edit` would revert to the half-edited text.
    #[test]
    fn re_selecting_the_primary_does_not_retake_the_edit_snapshot() {
        let mut b = LabelBridge::new();
        b.create(10.0, 10.0, "L0");
        b.labels[0].name = "edited".into();
        b.select(0, SelectMode::Replace);
        b.hit_test(10.5, 10.5, PX_PER_CELL, 1.0, SelectMode::Replace);
        b.select(0, SelectMode::Extend);
        assert_eq!(b.selected(), Some(0), "three re-selections, still the same session");
        assert!(b.cancel_edit(), "the snapshot survived");
        assert_eq!(b.labels[0].name, "L0", "reverted to the session's start, not the edit");
    }

    /// Protects: a toggle-add makes the new member primary and the edit session follows it (no multi-label session).
    /// A toggle-add makes the new member primary, so the edit session moves
    /// with it — exactly what a plain click on a second label always did. The
    /// previous label's snapshot is gone, and this asserts that rather than
    /// pretending a multi-label edit session exists.
    #[test]
    fn a_toggle_add_moves_the_primary_and_with_it_the_edit_session() {
        let mut b = three_labels();
        b.select(0, SelectMode::Replace);
        b.labels[0].name = "edited".into();
        b.select(2, SelectMode::Toggle);
        assert_eq!(b.selection.sorted(), vec![0, 2]);
        assert_eq!(b.selected(), Some(2), "the new member is primary");
        assert_eq!(b.session.selected(), Some(2), "and the session followed it");
        b.select(2, SelectMode::Toggle); // back off; 0 is primary again
        assert_eq!(b.selected(), Some(0));
        b.cancel_edit();
        assert_eq!(b.labels[0].name, "edited", "the round trip restarted 0's session");
    }

    /// Protects: `select` returns false for a bad index and leaves the selection set unchanged.
    #[test]
    fn select_rejects_an_out_of_range_index_and_leaves_the_set_alone() {
        let mut b = three_labels();
        b.select_set([0, 1]);
        assert!(!b.select(9, SelectMode::Replace));
        assert_eq!(b.selection.sorted(), vec![0, 1]);
    }

    /// Protects: `select_set` drops out-of-range indices and returns false when any were dropped.
    #[test]
    fn select_set_drops_an_out_of_range_index_and_reports_it() {
        let mut b = three_labels();
        assert!(!b.select_set([1, 42]));
        assert_eq!(b.selection.sorted(), vec![1]);
        assert!(b.select_set([0, 2]));
        assert_eq!(b.selection.sorted(), vec![0, 2]);
        assert_eq!(b.selected(), Some(2));
    }

    /// Protects: `SelectMode::Extend` selects the inclusive range from the anchor to the clicked label.
    #[test]
    fn an_extend_hit_covers_the_range_from_the_anchor() {
        let mut b = three_labels();
        b.select(0, SelectMode::Replace);
        assert!(b.select(2, SelectMode::Extend));
        assert_eq!(b.selection.sorted(), vec![0, 1, 2]);
        assert_eq!(b.selected(), Some(2));
    }

    /// Protects: a `hit_test` miss never alters a multi-selection, in any mode.
    #[test]
    fn a_hit_test_miss_leaves_a_multi_selection_alone_in_every_mode() {
        for mode in [SelectMode::Replace, SelectMode::Toggle, SelectMode::Extend] {
            let mut b = three_labels();
            b.select_set([0, 1]);
            assert_eq!(b.hit_test(-500.0, -500.0, PX_PER_CELL, 1.0, mode), None);
            assert_eq!(b.selection.sorted(), vec![0, 1], "mode {mode:?} lost the selection on a miss");
        }
    }

    /// Protects: deleting at or below the primary's index clears the whole set (the old single-selection rule, extended).
    #[test]
    fn deleting_below_the_primary_clears_the_whole_set_as_the_scalar_rule_did() {
        // `LabelBridge::delete`'s conservative rule, now over a set: the
        // primary carries the revert snapshot, so a delete that disturbs its
        // index ends the session rather than silently re-point it.
        let mut b = three_labels();
        b.select_set([1, 2]); // primary 2
        assert!(b.delete(0));
        assert!(b.selection.sorted().is_empty());
        assert_eq!(b.session.selected(), None);
    }

    /// Protects: deleting an index above the primary leaves the set and primary intact.
    #[test]
    fn deleting_above_the_primary_keeps_the_rest_of_the_set() {
        let mut b = three_labels();
        b.select_set([0, 1]); // primary 1
        assert!(b.delete(2));
        assert_eq!(b.selection.sorted(), vec![0, 1]);
        assert_eq!(b.selected(), Some(1));
    }

    /// Protects: `confirm_edit`/`cancel_edit` clear the whole selection set, not only the session.
    #[test]
    fn confirm_and_cancel_end_the_whole_selection_not_just_the_session() {
        let mut b = three_labels();
        b.select_set([0, 1, 2]);
        b.confirm_edit();
        assert!(b.selection.sorted().is_empty());
        assert_eq!(b.selected(), None);

        b.select_set([0, 1]);
        b.cancel_edit();
        assert!(b.selection.sorted().is_empty());
    }

    // ---- glyph_layout ----

    /// Protects: `glyph_layout` returns `None` for an out-of-range index.
    #[test]
    fn glyph_layout_out_of_range_is_none() {
        let b = LabelBridge::new();
        assert_eq!(b.glyph_layout(0, &env(), &[10.0], 10.0), None);
    }

    /// Protects: an arc of 0 gives `ArcLayout::Straight`.
    #[test]
    fn glyph_layout_straight_below_the_arc_threshold() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "Hi"); // arc defaults to 0.0
        let layout = b.glyph_layout(0, &env(), &[10.0, 9.0], 18.0).expect("in range");
        assert_eq!(layout, ArcLayout::Straight);
    }

    /// Protects: an arched label yields one placed glyph per supplied width.
    #[test]
    fn glyph_layout_one_glyph_per_width_when_arched() {
        let mut b = LabelBridge::new();
        b.create(0.0, 0.0, "Hi");
        set_arc(&mut b.labels[0], 0.5);
        let ArcLayout::Arc(g) = b.glyph_layout(0, &env(), &[10.0, 9.0], 18.0).expect("in range") else {
            panic!("expected an arc")
        };
        assert_eq!(g.len(), 2);
    }

    // ---- handle_circles ----

    /// Protects: `handle_circles` at angle 0 reproduces the reference's handle positions and radii (hand-worked literals at lsc 4).
    #[test]
    fn handle_circles_at_zero_angle_match_the_reference_formulas() {
        let lb = MapLabel::new(0.0, 0.0, "A"); // angle defaults to 0
        let box_ = LabelBox { px: 100.0, py: 50.0, side: 40.0, fsz: 16.0 };
        // grid_w=2048 -> base=4; zoom_scale=1 -> civ_zoom_k=1 -> lsc=4.
        let env = LabelViewEnv { grid_w: 2048, zoom_scale: 1.0, icon_scale: 1.0 };
        let h = handle_circles(&lb, &box_, &env);

        let resize = h.resize.expect("resize handle");
        assert!((resize.x - 120.0).abs() < 1e-9);
        assert!((resize.y - 70.0).abs() < 1e-9);
        assert!((resize.r - 20.48).abs() < 1e-9); // hr=max(4,3.2*4)=12.8, *1.6

        let rotate = h.rotate.expect("rotate handle");
        assert!((rotate.x - 100.0).abs() < 1e-9);
        assert!((rotate.y - 20.0).abs() < 1e-9); // py - side/2 - stem_len = 50-20-10
        assert!((rotate.r - 19.2).abs() < 1e-9); // rr=12.8, *1.5

        let arc = h.arc.expect("arc handle");
        assert!((arc.x - 88.8).abs() < 1e-9); // px - side*0.28 = 100-11.2
        assert!((arc.y - 30.0).abs() < 1e-9); // py - side/2 = 50-20
        assert!((arc.r - 20.4).abs() < 1e-9); // ar=13.6, *1.5

        let check = h.check.expect("check button");
        assert!((check.x - 104.8).abs() < 1e-9);
        assert!((check.y - 5.2).abs() < 1e-9);
        assert!((check.r - 16.8).abs() < 1e-9); // br=max(6,4.2*4)=16.8

        let cross = h.cross.expect("cross button");
        assert!((cross.x - 95.2).abs() < 1e-9);
        assert!((cross.y - 5.2).abs() < 1e-9);
        assert!((cross.r - 16.8).abs() < 1e-9);
    }

    /// Protects: handle offsets rotate with the label's angle (resize corner at 90 degrees).
    #[test]
    fn handle_circles_rotate_with_the_label_at_ninety_degrees() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        lb.angle = 90.0;
        let box_ = LabelBox { px: 100.0, py: 50.0, side: 40.0, fsz: 16.0 };
        let env = LabelViewEnv { grid_w: 2048, zoom_scale: 1.0, icon_scale: 1.0 };
        let h = handle_circles(&lb, &box_, &env);
        // rot(lx,ly) at th=90 degrees -> (px - ly, py + lx).
        let resize = h.resize.expect("resize handle");
        assert!((resize.x - (100.0 - 20.0)).abs() < 1e-9);
        assert!((resize.y - (50.0 + 20.0)).abs() < 1e-9);
    }

    /// Protects: the Ruling AP follow-up (2026-10-05): a `Fixed` label's handle
    /// set is its zoom-1 set scaled uniformly by `1 / zoom`, so a handle keeps
    /// its proportion to the box it sits on at every zoom. The literals are the
    /// zoom-1 geometry worked by hand for a size-16 label at `PX_PER_CELL` 2
    /// (`side` 26, `lsc` 1 at grid_w 512): resize centre `(+13, +13)` r `6.4`
    /// (`max(4, 3.2) * 1.6`); rotate centre `(0, -23)` (`-13 - max(10, 6.5)`)
    /// r `6.0`; arc centre `(-7.28, -13)` r `6.0`; check centre `(-5, -21)`
    /// r `6.0` (`max(6, 4.2)`). Zoom 8, 30 and 160 sit past `civ_zoom_k`'s cap
    /// of 5, which is what exposes an `lsc` that is still clamped. Mutants that
    /// must fail this: dropping `floor_unit` from any floor, passing `1.0` for
    /// the unit, or taking `lsc` from `civ_zoom_k` for a `Fixed` label.
    #[test]
    fn a_fixed_labels_handles_scale_with_its_box_at_every_zoom() {
        let lb = sized(LabelSizeMode::Fixed);
        for zoom in [1.0, 4.0, 8.0, 30.0, 160.0] {
            let env = LabelViewEnv { grid_w: 512, zoom_scale: zoom, icon_scale: 1.0 };
            let box_ = shell_label_box(&lb, PX_PER_CELL, zoom);
            let h = shell_handle_circles(&lb, &box_, &env);
            let near = |got: f64, want: f64, what: &str| {
                assert!((got * zoom - want).abs() < 1e-9, "zoom {zoom}: {what} {got} * zoom != {want}");
            };
            let (resize, rotate, arc, check) = (h.resize.unwrap(), h.rotate.unwrap(), h.arc.unwrap(), h.check.unwrap());
            near(resize.x - 100.0, 13.0, "resize dx");
            near(resize.y - 100.0, 13.0, "resize dy");
            near(resize.r, 6.4, "resize r");
            near(rotate.y - 100.0, -23.0, "rotate stem dy");
            near(rotate.r, 6.0, "rotate r");
            near(arc.x - 100.0, -7.28, "arc dx");
            near(arc.r, 6.0, "arc r");
            near(check.x - 100.0, -5.0, "check dx");
            near(check.y - 100.0, -21.0, "check dy");
            near(check.r, 6.0, "check r");
        }
    }

    /// Protects: the unchanged half: a `Zoom` label's handles through the shell
    /// entry point are bit-identical to the reference transcription
    /// [`handle_circles`] at every zoom (they grow with the map), and at deep
    /// zoom carry the literal floor-bound radii (`4 * 1.6 = 6.4` resize,
    /// `6` check) -- fails if the label unit leaks into the `Zoom` branch.
    #[test]
    fn a_zoom_labels_handles_are_unchanged_by_the_label_unit() {
        let lb = sized(LabelSizeMode::Zoom);
        for zoom in [0.2, 1.0, 8.0, 30.0, 160.0] {
            let env = LabelViewEnv { grid_w: 512, zoom_scale: zoom, icon_scale: 1.0 };
            let box_ = shell_label_box(&lb, PX_PER_CELL, zoom);
            assert_eq!(shell_handle_circles(&lb, &box_, &env), handle_circles(&lb, &box_, &env), "zoom {zoom}");
        }
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 30.0, icon_scale: 1.0 };
        let h = shell_handle_circles(&lb, &shell_label_box(&lb, PX_PER_CELL, 30.0), &env);
        assert!((h.resize.unwrap().r - 6.4).abs() < 1e-9);
        assert!((h.check.unwrap().r - 6.0).abs() < 1e-9);
    }

    /// Protects: the entry point the shell calls: `LabelBridge::handles` must
    /// route through `shell_handle_circles`, so a fixed label's resize handle
    /// at zoom 8 sits `13 / 8` from its centre with radius `6.4 / 8`, not the
    /// zoom-1 `6.4` the plain transcription would give.
    #[test]
    fn the_bridges_handles_use_the_scaled_floors() {
        let mut b = LabelBridge::new();
        b.create(100.0, 100.0, "Whitfell");
        b.labels[0].size = 16.0;
        b.labels[0].size_mode = LabelSizeMode::Fixed;
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 8.0, icon_scale: 1.0 };
        let h = b.handles(0, PX_PER_CELL, &env).expect("in range");
        let resize = h.resize.unwrap();
        assert!((resize.r - 0.8).abs() < 1e-9, "r {}", resize.r);
        assert!((resize.x - (100.0 + 13.0 / 8.0)).abs() < 1e-9, "x {}", resize.x);
    }

    /// Protects: the confirm-button radius floors at 6 when `lsc` is small (extreme zoom input).
    #[test]
    fn handle_circles_never_shrink_below_their_own_floor_at_low_zoom() {
        // grid_w=512, zoom_scale clamped to [0.35,5] by civ_zoom_k -- pushed
        // far past 5 so lsc collapses toward its minimum and the max(4,...)/
        // max(6,...) floors take over.
        let lb = MapLabel::new(0.0, 0.0, "A");
        let box_ = LabelBox { px: 0.0, py: 0.0, side: 10.0, fsz: 16.0 };
        let env = LabelViewEnv { grid_w: 512, zoom_scale: 1000.0, icon_scale: 1.0 };
        let h = handle_circles(&lb, &box_, &env);
        assert!((h.check.unwrap().r - 6.0).abs() < 1e-9);
    }

    // ---- style setters ----

    /// Protects: `set_size` clamps to the size range and reports `Clamped` vs `Applied`.
    #[test]
    fn set_size_clamps_and_reports_it() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        assert_eq!(set_size(&mut lb, 999.0), Outcome::Clamped);
        assert_eq!(lb.size, LABEL_SIZE_MAX);
        assert_eq!(set_size(&mut lb, -5.0), Outcome::Clamped);
        assert_eq!(lb.size, LABEL_SIZE_MIN);
        assert_eq!(set_size(&mut lb, 20.0), Outcome::Applied);
        assert_eq!(lb.size, 20.0);
    }

    /// Protects: `set_size` rejects NaN and leaves the stored size unchanged.
    #[test]
    fn set_size_rejects_non_finite_and_leaves_the_field_alone() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        lb.size = 20.0;
        assert_eq!(set_size(&mut lb, f64::NAN), Outcome::Rejected);
        assert_eq!(lb.size, 20.0);
    }

    /// Protects: `set_arc` clamps to [-1, 1] and reports `Clamped`.
    #[test]
    fn set_arc_clamps_to_unit_range() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        assert_eq!(set_arc(&mut lb, 5.0), Outcome::Clamped);
        assert_eq!(lb.arc, 1.0);
        assert_eq!(set_arc(&mut lb, -5.0), Outcome::Clamped);
        assert_eq!(lb.arc, -1.0);
    }

    /// Protects: `set_angle` stores any finite angle unclamped and rejects non-finite.
    #[test]
    fn set_angle_accepts_any_finite_degree_value() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        assert_eq!(set_angle(&mut lb, 720.0), Outcome::Applied);
        assert_eq!(lb.angle, 720.0);
        assert_eq!(set_angle(&mut lb, f64::INFINITY), Outcome::Rejected);
        assert_eq!(lb.angle, 720.0);
    }

    /// Protects: `set_size_mode` maps "fixed"/"zoom" and rejects any other key.
    #[test]
    fn set_size_mode_round_trips_both_keys() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        assert_eq!(set_size_mode(&mut lb, "fixed"), Outcome::Applied);
        assert_eq!(lb.size_mode, LabelSizeMode::Fixed);
        assert_eq!(set_size_mode(&mut lb, "zoom"), Outcome::Applied);
        assert_eq!(lb.size_mode, LabelSizeMode::Zoom);
        assert_eq!(set_size_mode(&mut lb, "nope"), Outcome::Rejected);
    }

    // ---- the generated list beside the hand-placed one ----

    /// A weight-1 generated-pass candidate of `class` at `(x, 0)`.
    fn gen_cand(class: cartalith_civ::labels::LabelClass, name: &str, x: f64) -> cartalith_civ::labels::LabelCandidate {
        cartalith_civ::labels::LabelCandidate { class, name: name.to_string(), x, y: 0.0, weight: 1.0 }
    }

    /// Protects: a new bridge has `generated == None` (panel reads `--`, not `0`), default typography and an empty render order.
    #[test]
    fn a_fresh_bridge_has_not_run_the_pass_and_says_so() {
        let b = LabelBridge::new();
        assert!(b.generated.is_none(), "`--`, not `0` -- see the field's own doc comment");
        assert_eq!(b.typography, LABEL_TYPOGRAPHY_DEFAULTS);
        assert_eq!(b.render_order().count(), 0);
    }

    /// Protects: Ruling JI: a named range's row survives the engine's point-box cull (its name is laid along its spine by
    /// the shell), while an ordinary landmark at the same overlap is suppressed; with no ranges the range-named candidate
    /// is culled like any other. Three overlapping landmark candidates, the one at the range's anchor named as a range.
    /// MUTATION: dropping the `partition` (culling every candidate) suppresses the range row.
    #[test]
    fn a_range_row_is_not_culled_by_its_point_box() {
        let land = cartalith_civ::labels::LabelClass::Landmark;
        let cands = [gen_cand(land, "Falls", 5.3), gen_cand(land, "The Ash Range", 5.0), gen_cand(land, "Ridge", 5.6)];
        let names = |b: &LabelBridge| b.generated.as_ref().unwrap().labels.iter().map(|l| l.name.clone()).collect::<Vec<_>>();
        let mut b = LabelBridge::new();
        b.place(&cands);
        assert_eq!(names(&b).len(), 1, "with the cull on, one of three overlapping names survives: {:?}", names(&b));
        b.ranges = vec![((5.0, 0.0), vec![(4.0, 0.0), (6.0, 0.0)])];
        b.place(&cands);
        assert!(names(&b).contains(&"The Ash Range".to_string()), "{:?}", names(&b));
        let c = b.generated.as_ref().unwrap().counts[land.index()];
        assert_eq!((c.available, c.drawn, c.suppressed), (3, 2, 1));
    }

    /// Protects: `place` leaves the hand-placed list, its indices and the edit session untouched.
    #[test]
    fn placing_generated_labels_never_touches_the_hand_placed_list() {
        let mut b = LabelBridge::new();
        // Culling off: this pins the *list separation*, and a hand-placed
        // label's box reaching the pass is the one legitimate way the two
        // lists touch. `a_hand_placed_label_takes_space_from_the_pass_and_never
        // _the_reverse` below is where that coupling is pinned instead.
        b.gen_settings.cull = None;
        b.create(1.0, 1.0, "Mine");
        assert_eq!(b.session.selected(), Some(0));
        let g = b.place(&[
            gen_cand(cartalith_civ::labels::LabelClass::Continental, "Landmass", 5.0),
            gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Town", 6.0),
        ]);
        assert_eq!(g.labels.len(), 2);
        // The three things a second list must not disturb: the edit list, its
        // indices, and the live edit session.
        assert_eq!(b.labels.len(), 1);
        assert_eq!(b.labels[0].name, "Mine");
        assert_eq!(b.session.selected(), Some(0));
    }

    /// Protects: `render_order` yields generated labels first and hand-placed last.
    #[test]
    fn the_render_order_puts_hand_placed_labels_over_generated_ones() {
        let mut b = LabelBridge::new();
        b.gen_settings.cull = None; // ordering, not culling -- see the test above.
        b.create(1.0, 1.0, "Mine");
        b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0)]);
        let seq: Vec<(String, bool)> = b.render_order().map(|(lb, g)| (lb.name.clone(), g)).collect();
        assert_eq!(seq, vec![("Auto".to_string(), true), ("Mine".to_string(), false)]);
    }

    /// Protects: F3/F4: an edit over a generated label replaces it (never adds one), a hide removes it from the render
    /// order and the pick but keeps it listed, a move is what the pick then finds, and a regenerate keeps the edit.
    #[test]
    fn an_override_replaces_a_generated_label_and_survives_a_regenerate() {
        let mut b = LabelBridge::new();
        b.gen_settings.cull = None;
        let cand = gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0);
        b.place(&[cand.clone()]);
        let key = b.auto_all().next().unwrap().0;
        {
            let o = b.auto_edit(&key).unwrap();
            o.label.name = "Renamed".into();
            o.label.x = 40.0;
        }
        assert_eq!(b.render_order().map(|(l, _)| l.name.clone()).collect::<Vec<_>>(), vec!["Renamed"]);
        assert_eq!(b.auto_hit(40.0, 0.0, 2.0, 1.0, &[]).as_deref(), Some(key.as_str()), "found where it was moved to");
        assert_eq!(b.auto_hit(5.0, 0.0, 2.0, 1.0, &[]), None, "nothing is left at the generated cell");
        assert_eq!(b.auto_hit(40.0, 0.0, 2.0, 1.0, &[key.clone()]), None, "a row the live cull suppressed answers no tap");
        b.auto_edit(&key).unwrap().hidden = true;
        assert_eq!(b.render_order().count(), 0);
        assert_eq!(b.auto_all().count(), 1, "a hidden label stays listed so it can be shown again");
        b.place(&[cand]);
        assert_eq!(b.auto_all().next().unwrap().1.name, "Renamed", "the key finds the same label after a regenerate");
        assert!(b.auto_reset(&key));
        assert_eq!(b.render_order().next().unwrap().0.name, "Auto");
        assert!(b.auto_edit("nope|x|0.00|0.00").is_none(), "a stale key invents nothing");
    }

    /// Protects: Ruling IF: every settlement's pin name gets a key, the culled ones included; a culled one is listed once,
    /// can be edited and hidden through the override store like a kept one, and never joins the label pass's render order
    /// (so nothing it draws or the icons reserve moves); a kept one is listed once, not twice.
    #[test]
    fn every_pin_name_is_editable_and_the_culled_ones_stay_out_of_the_render_order() {
        let mut b = LabelBridge::new();
        // Culling on (the shell's default): two settlements on one point, so the lighter is suppressed by the pass.
        let big = cartalith_civ::labels::LabelCandidate { class: LabelClass::Settlement, name: "Big".into(), x: 5.0, y: 5.0, weight: 900.0 };
        let small = cartalith_civ::labels::LabelCandidate { class: LabelClass::Settlement, name: "Small".into(), x: 5.0, y: 5.0, weight: 10.0 };
        let lake = cartalith_civ::labels::LabelCandidate { class: LabelClass::Water, name: "Mere".into(), x: 40.0, y: 40.0, weight: 1.0 };
        let cands = [big, small, lake];
        b.remember_pins(&cands, &[11, 22]);
        b.place(&cands);
        assert_eq!(b.generated.as_ref().unwrap().labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["Big", "Mere"]);
        let render: Vec<String> = b.render_order().map(|(l, _)| l.name.clone()).collect();
        assert_eq!(render, vec!["Big", "Mere"], "the culled pin name is not drawn by the label pass");
        let all: Vec<String> = b.auto_all().map(|(_, l, _)| l.name.clone()).collect();
        assert_eq!(all, vec!["Big", "Mere", "Small"], "each settlement listed once, the culled one after the run");
        let rows: Vec<(i64, String)> = b.pin_names().map(|(tid, _, l, ..)| (tid, l.name.clone())).collect();
        assert_eq!(rows, vec![(11, "Big".to_string()), (22, "Small".to_string())]);
        let key = "settlement|Small|5.00|5.00";
        {
            let o = b.auto_edit(key).expect("a culled pin name is editable");
            o.label.name = "Renamed".into();
            o.hidden = true;
        }
        let (_, _, lb, hidden, edited, base) = b.pin_names().nth(1).unwrap();
        assert_eq!((lb.name.as_str(), hidden, edited, base.name.as_str()), ("Renamed", true, true, "Small"));
        assert_eq!(b.render_order().count(), 2, "an edited pin name still stays out of the label pass");
        b.remember_pins(&cands, &[11, 22]);
        b.place(&cands);
        assert_eq!(b.pin_names().nth(1).unwrap().2.name, "Renamed", "the edit survives a regenerate");
    }

    /// Protects: Ruling IF's leftover (`OUTSTANDING_WORK.md`, "Ruling IF leftovers"): a settlement renamed or added outside
    /// the labelling pass has a name row at once, under the key the next run gives it, and a rename keeps the Label tool's
    /// move and hide while the edited text follows the new name; a name the user retyped with the Label tool is kept. A
    /// run that re-keys a row (here: a rename the bridge was not told about) re-files the edit by `tid`.
    #[test]
    fn a_renamed_or_added_settlement_has_its_name_row_at_once_and_keeps_its_edit() {
        let mut b = LabelBridge::new();
        let cand = |name: &str, x: f64| cartalith_civ::labels::LabelCandidate { class: LabelClass::Settlement, name: name.into(), x, y: 5.0, weight: 100.0 };
        b.sync_pin(33, "Early", Some((1.0, 1.0)), 1.0);
        assert_eq!(b.pin_names().count(), 0, "before any run no settlement has a row, so an add makes none");
        let cands = [cand("Oldham", 5.0), cand("Other", 60.0)];
        b.remember_pins(&cands, &[11, 22]);
        b.place(&cands);
        {
            let o = b.auto_edit("settlement|Oldham|5.00|5.00").unwrap();
            o.label.x = 9.0;
            o.hidden = true;
        }
        b.sync_pin(11, "Newham", None, 100.0);
        let (tid, key, lb, hidden, edited, base) = b.pin_names().next().unwrap();
        assert_eq!((tid, key.as_str(), lb.name.as_str(), lb.x, hidden, edited, base.name.as_str()), (11, "settlement|Newham|5.00|5.00", "Newham", 9.0, true, true, "Newham"));
        assert_eq!(b.auto_all().filter(|(_, l, _)| l.name == "Newham").count(), 1, "the run's kept row was renamed with it, so it is listed once");
        assert!(!b.overrides.contains_key("settlement|Oldham|5.00|5.00"), "no edit is left under the old name");
        b.remember_pins(&[cand("Newham", 5.0), cand("Other", 60.0)], &[11, 22]);
        b.place(&[cand("Newham", 5.0), cand("Other", 60.0)]);
        assert_eq!(b.pin_names().next().unwrap().2.x, 9.0, "the next run finds the same edit under the new key");
        // A name retyped with the Label tool is the user's label: a settlement rename keeps it.
        b.auto_edit("settlement|Other|60.00|5.00").unwrap().label.name = "My label".into();
        b.sync_pin(22, "Otherton", None, 100.0);
        assert_eq!(b.pin_names().nth(1).unwrap().2.name, "My label");
        // A rename the bridge was not told about: the next run re-files the edit by `tid`.
        b.remember_pins(&[cand("Newham", 5.0), cand("Thirdby", 60.0)], &[11, 22]);
        let r = b.pin_names().nth(1).unwrap();
        assert_eq!((r.1.as_str(), r.2.name.as_str(), r.4), ("settlement|Thirdby|60.00|5.00", "My label", true));
        // An add after a run appends a row at the anchor given, editable at once.
        b.sync_pin(44, "Freshwick", Some((30.5, 7.5)), 50.0);
        let r = b.pin_names().nth(2).unwrap();
        assert_eq!((r.0, r.1.as_str(), r.4), (44, "settlement|Freshwick|30.50|7.50", false));
        assert!(b.auto_edit("settlement|Freshwick|30.50|7.50").is_some(), "the new row takes an edit before any run");
        b.sync_pin(44, "", None, 50.0);
        assert_eq!(b.pin_names().nth(2).unwrap().2.name, "Freshwick", "an empty name renames nothing");
    }

    /// Protects: Ruling IT item 2 (rest): a river name filed by `river_label_lines` takes an edit through its key (rename,
    /// hide) like any generated label, is listed by `auto_all` (so a hidden one can be shown again) and never enters the
    /// label pass's render order; a rebuild that re-names the river (its culture changed) re-files the edit by
    /// `(head, mouth)`, keeping a retyped name.
    #[test]
    fn a_river_name_takes_an_edit_and_keeps_it_across_a_rebuild() {
        let mut b = LabelBridge::new();
        let river = |name: &str| {
            let mut lb = MapLabel::new(7.5, 3.5, name);
            lb.class = LabelClass::Water;
            lb
        };
        b.remember_rivers(vec![((1, 2), river("Avon")), ((3, 4), river("Ouse"))]);
        assert_eq!(b.render_order_keyed().count(), 0, "a river name is drawn by the line labels, never by the label pass");
        assert_eq!(b.auto_all().count(), 2);
        {
            let o = b.auto_edit("water|Avon|7.50|3.50").unwrap();
            o.label.name = "Sabrina".into();
            o.hidden = true;
        }
        let (k, lb, hidden, edited) = b.river_names().next().unwrap();
        assert_eq!((k.as_str(), lb.name.as_str(), hidden, edited), ("water|Avon|7.50|3.50", "Sabrina", true, true));
        assert!(b.auto_all().any(|(k, _, h)| k == "water|Avon|7.50|3.50" && h), "a hidden river name is still listed");
        // The culture that holds the second river changed its generated name: an untouched row simply follows; the edited
        // first river keeps its retyped name and its hide under the new key.
        b.remember_rivers(vec![((1, 2), river("Afon")), ((3, 4), river("Usk"))]);
        let rows: Vec<_> = b.river_names().map(|(k, lb, h, e)| (k, lb.name.clone(), h, e)).collect();
        assert_eq!(rows[0], ("water|Afon|7.50|3.50".to_string(), "Sabrina".to_string(), true, true));
        assert_eq!(rows[1], ("water|Usk|7.50|3.50".to_string(), "Usk".to_string(), false, false));
        assert!(b.auto_edit("water|Ouse|7.50|3.50").is_none(), "a stale key invents no override");
        b.remember_rivers(Vec::new());
        assert_eq!(b.auto_all().count(), 0, "the switch off files no river");
    }

    /// Protects: an override read back from a save (weight 0, `label_from_dto`) ranks as its generated label again once the
    /// pass runs, so the shell's weight-ranked zoom floor draws a reopened edit where it drew it before the save.
    #[test]
    fn a_reloaded_override_takes_its_generated_labels_weight_from_the_next_run() {
        let mut b = LabelBridge::new();
        b.gen_settings.cull = None;
        let mut cand = gen_cand(cartalith_civ::labels::LabelClass::Water, "Lake", 5.0);
        cand.weight = 368.0;
        b.place(&[cand.clone()]);
        let key = b.auto_all().next().unwrap().0;
        b.auto_edit(&key).unwrap().label.weight = 0.0; // as `label_from_dto` restores it
        assert_eq!(b.auto_all().next().unwrap().1.weight, 0.0, "set-up: the override has lost its weight");
        b.place(&[cand]);
        assert_eq!(b.auto_all().next().unwrap().1.weight, 368.0);
    }

    /// Protects: `place` hands hand-placed labels to the pass as reservations: a colliding generated label yields, never the reverse.
    /// The lane's second hard rule, at the boundary that actually supplies the
    /// reservations. The engine-side half is
    /// `labels::tests::a_hand_placed_label_is_never_culled_by_a_generated_one`;
    /// this pins that `place` really hands them over, which is the wiring that
    /// could silently go missing.
    #[test]
    fn a_hand_placed_label_takes_space_from_the_pass_and_never_the_reverse() {
        let mut b = LabelBridge::new();
        assert!(b.gen_settings.cull.is_some(), "the shell's own default is culling on");
        b.create(5.0, 0.0, "Author's own name");
        let g = b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0)]);
        assert!(g.labels.is_empty(), "the generated label lands on the hand-placed one and yields");
        assert_eq!(g.counts[cartalith_civ::labels::LabelClass::Settlement.index()].suppressed, 1);
        // The hand-placed label is untouched -- still there, still index 0.
        assert_eq!(b.labels.len(), 1);
        assert_eq!(b.labels[0].name, "Author's own name");
        // Move it out of the way and the same candidate is placed.
        b.move_to(0, 400.0, 400.0);
        let g2 = b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0)]);
        assert_eq!(g2.labels.len(), 1);
        assert_eq!(g2.counts[cartalith_civ::labels::LabelClass::Settlement.index()].suppressed, 0);
    }

    /// Protects: an unnamed hand-placed label reserves no space (it draws nothing).
    /// An unnamed hand-placed label draws nothing (`_draw_labels` skips an
    /// empty string), so it must not reserve anything either — otherwise a
    /// label the user created and has not typed into yet silently blanks a
    /// patch of the map.
    #[test]
    fn an_empty_hand_placed_label_reserves_no_space() {
        let mut b = LabelBridge::new();
        b.create(5.0, 0.0, "");
        assert!(b.reserved_rects().is_empty());
        assert_eq!(b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0)]).labels.len(), 1);
    }

    /// Protects: `reserved_rects` is empty when culling is off.
    /// Measuring boxes for a comparison that will not happen is work nobody
    /// asked for, and the pass ignores the slice anyway.
    #[test]
    fn no_reservations_are_measured_while_culling_is_off() {
        let mut b = LabelBridge::new();
        b.create(5.0, 0.0, "Mine");
        assert_eq!(b.reserved_rects().len(), 1);
        b.gen_settings.cull = None;
        assert!(b.reserved_rects().is_empty());
    }

    /// Protects: a second `place` replaces the previous generated run.
    #[test]
    fn re_running_the_pass_replaces_its_output_rather_than_appending() {
        let mut b = LabelBridge::new();
        b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "A", 1.0)]);
        b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "B", 2.0)]);
        let g = b.generated.as_ref().expect("ran twice");
        assert_eq!(g.labels.len(), 1);
        assert_eq!(g.labels[0].name, "B");
    }

    /// Protects: `invalidate_generated` drops only the generated run.
    #[test]
    fn clearing_the_generated_run_leaves_hand_placed_labels_alone() {
        let mut b = LabelBridge::new();
        b.create(1.0, 1.0, "Mine");
        b.place(&[gen_cand(cartalith_civ::labels::LabelClass::Settlement, "Auto", 5.0)]);
        b.invalidate_generated();
        assert!(b.generated.is_none());
        assert_eq!(b.labels.len(), 1);
        assert_eq!(b.render_order().count(), 1);
    }

    /// Protects: a typography-table override changes the next generated run for its class only.
    #[test]
    fn a_typography_override_reaches_the_next_run() {
        let mut b = LabelBridge::new();
        let region = cartalith_civ::labels::LabelClass::Region;
        b.typography[region.index()].set_field("size", 30.0);
        b.place(&[gen_cand(region, "Marches", 1.0)]);
        assert_eq!(b.generated.as_ref().unwrap().labels[0].size, 30.0);
        // ...and the other four classes are untouched by it.
        assert_eq!(b.typography[cartalith_civ::labels::LabelClass::Water.index()].size, 15.0);
    }

    /// Protects: an empty font/colour string resets to the default (no override).
    #[test]
    fn set_font_and_color_empty_string_resets_to_the_default() {
        let mut lb = MapLabel::new(0.0, 0.0, "A");
        set_font(&mut lb, "Comic Sans".to_string());
        assert_eq!(lb.font_or_default(), "Comic Sans");
        set_font(&mut lb, "".to_string());
        assert_eq!(lb.font_or_default(), cartalith_civ::labels::DEFAULT_LABEL_FONT);

        set_color(&mut lb, "#ff0000".to_string());
        assert_eq!(lb.color_or_default(), "#ff0000");
        set_color(&mut lb, "".to_string());
        assert_eq!(lb.color_or_default(), cartalith_civ::labels::DEFAULT_LABEL_COLOR);
    }
}

/// The cull-box versus drawn-box measurement behind the font-clamp fix, and the
/// pin that keeps this crate's mirror of the clamp equal to `cartalith-civ`'s.
#[cfg(test)]
mod cull_vs_drawn_tests {
    use super::*;
    use cartalith_civ::labels::{
        generate_labels, label_candidates, LabelClass, LabelWorld, LABEL_CLASSES, LABEL_FONT_PX_MAX,
        LABEL_FONT_PX_MIN, LABEL_TYPOGRAPHY_DEFAULTS, LAKE_LABEL_MIN_CELLS,
    };

    /// Protects: the civ crate's clamp constants (used by the culler) and this
    /// crate's `SHELL_LABEL_FONT_PX_*` (used by hit boxes) are one pair of
    /// numbers, and both equal `map_overlay.gd`'s literals 8 and 96. A change to
    /// one copy without the other is the two-models-over-one-quantity failure.
    #[test]
    fn the_culler_and_the_hit_box_clamp_the_same_font() {
        assert_eq!(SHELL_LABEL_FONT_PX_MIN, 8.0);
        assert_eq!(SHELL_LABEL_FONT_PX_MAX, 96.0);
        assert_eq!(LABEL_FONT_PX_MIN, 8.0);
        assert_eq!(LABEL_FONT_PX_MAX, 96.0);
        assert_eq!(SHELL_LABEL_ZOOM_BASE_PX_PER_CELL, LabelCullMetrics::default().zoom_base_px_per_cell);
        // And the two models agree on the font px a label is drawn at, across
        // the floor, the unclamped middle and the ceiling.
        for ppc in [0.464, 2.0, 2.5, 4.0, 40.0] {
            let mut lb = MapLabel::new(0.0, 0.0, "Ashfen");
            lb.size = 15.0;
            let drawn = shell_label_box(&lb, ppc, 1.0).fsz;
            let r = label_cull_rect(&lb, 0.0, &LabelCullMetrics { px_per_cell: Some(ppc), ..Default::default() });
            assert!((r.h * ppc - drawn * LABEL_BOX_LINE_HEIGHT).abs() < 1e-9, "ppc {ppc}: {} vs {drawn}", r.h * ppc);
        }
    }

    /// Drawn screen-space (local px) box of a label: the font `shell_label_box`
    /// reports, text width from the same advance and tracking, height the 1.3 line.
    fn drawn_box(lb: &MapLabel, tracking: f64, ppc: f64) -> (f64, f64, f64, f64) {
        let fsz = shell_label_box(lb, ppc, 1.0).fsz;
        let n = lb.name.chars().count() as f64;
        let w = fsz * (n * cartalith_civ::labels::DEFAULT_LABEL_ADVANCE_RATIO + tracking * (n - 1.0).max(0.0));
        (lb.x * ppc, lb.y * ppc, w, fsz * LABEL_BOX_LINE_HEIGHT)
    }

    /// Protects: nothing by assertion -- it is a measurement of generated-vs-generated overlapping pairs by
    /// class pair, and survivors per class, culled the old way (`None`) and the new
    /// way, over the shell's default world. Run with
    /// `cargo test -p cartalith-godot --lib cull_vs_drawn -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement: generates a 2048x1311 world"]
    fn measure_generated_overlap_before_and_after() {
        let mut p = crate::params::defaults();
        p.gw = 2048;
        p.gh = 1311;
        p.tect.seed = 483920;
        p.map_width_km = 1200.0;
        p.sea_level = 0.42;
        p.use_gpu = false;
        p.civ.villages = true;
        let ws = cartalith_engine::generate_terrain(&p);
        let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        let civ = crate::compute_civilisation(
            &ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill,
        );
        let world = LabelWorld {
            continents: civ.continents.as_slice(),
            provinces: civ.province_list.as_slice(),
            settlements: civ.settlements.as_slice(),
            settlement_at: &[],
            landmarks: &[],
            water: Some(civ.water_bodies.as_slice()),
            gw: p.gw,
            gh: p.gh,
            lake_min_cells: LAKE_LABEL_MIN_CELLS,
            lake_style: None,
            lakes_wrap: false,
            ranges: &[],
        };
        let cands = label_candidates(&world);
        for ppc in [0.464, 0.928, 1.856] {
            for (tag, cull) in [
                ("before(legacy)", LabelCullMetrics::default()),
                ("after(px/cell)", LabelCullMetrics { px_per_cell: Some(ppc), ..Default::default() }),
            ] {
                let s = LabelGenSettings { cull: Some(cull), ..Default::default() };
                let g = generate_labels(&cands, &s, &LABEL_TYPOGRAPHY_DEFAULTS, &[]);
                let boxes: Vec<_> = g
                    .labels
                    .iter()
                    .map(|l| (l.class, drawn_box(l, LABEL_TYPOGRAPHY_DEFAULTS[l.class.index()].tracking, ppc)))
                    .collect();
                let mut pairs = std::collections::BTreeMap::<String, usize>::new();
                let mut total = 0;
                for i in 0..boxes.len() {
                    for j in i + 1..boxes.len() {
                        let (a, b) = (boxes[i].1, boxes[j].1);
                        if (a.0 - b.0).abs() * 2.0 < a.2 + b.2 && (a.1 - b.1).abs() * 2.0 < a.3 + b.3 {
                            *pairs.entry(format!("{}-{}", boxes[i].0.key(), boxes[j].0.key())).or_default() += 1;
                            total += 1;
                        }
                    }
                }
                let kept: Vec<String> =
                    LABEL_CLASSES.iter().map(|c| format!("{}={}", c.key(), g.counts[c.index()].drawn)).collect();
                println!("MEAS ppc={ppc} {tag}: overlaps={total} {pairs:?} survivors: {}", kept.join(" "));
            }
        }
        let _ = LabelClass::Water;
    }
}

/// `LABEL_MANAGER_SCOPE.md` LM-1 and LM-2 (Ruling JK): the Label manager's read model (categories, the settlement merge,
/// the faction rule) and its verbs, over a constructed world whose every answer is written out as a literal.
#[cfg(test)]
mod manager_tests {
    use super::*;
    use cartalith_civ::labels::LabelCandidate;

    /// Territory of a 200 x 60 grid: faction 2 west of x 50, unowned (0) from 50 to 100, faction 7 east of 100.
    const GW: usize = 200;
    /// The grid's height in cells (see `GW`): a constructed fixture, not a
    /// measurement, small enough that every expected faction is a literal.
    const GH: usize = 60;
    /// The territory raster described above `GW`, row-major, one faction id per
    /// cell (0 unowned). The manager's faction rule reads it, so the three bands
    /// must never move without rewriting the literal answers below.
    fn territory() -> Vec<i32> {
        (0..GW * GH).map(|i| match i % GW { x if x < 50 => 2, x if x < 100 => 0, _ => 7 }).collect()
    }

    /// A generated label candidate of `class` named `name` at `(x, y)` with cull
    /// weight `weight`; shorthand only, it sets nothing else.
    fn cand(class: LabelClass, name: &str, x: f64, y: f64, weight: f64) -> LabelCandidate {
        LabelCandidate { class, name: name.into(), x, y, weight }
    }

    /// One of every category, far apart so the cull keeps them, plus two settlements on one point (the cull keeps the
    /// heavier, so the lighter one is a pin-name row only), a river row and two hand labels, one hidden.
    fn world() -> LabelBridge {
        let mut b = LabelBridge::new();
        // A range's anchor, its spine mostly inside faction 7 (the anchor itself is unowned).
        b.ranges = vec![((70.5, 5.5), vec![(105.0, 5.0), (110.0, 5.0), (60.0, 5.0)])];
        let cands = [
            cand(LabelClass::Continental, "Aldremar", 150.5, 20.5, 5000.0),
            cand(LabelClass::Region, "Ostrel", 120.5, 40.5, 300.0),
            cand(LabelClass::Settlement, "Big", 5.5, 5.5, 900.0),
            cand(LabelClass::Settlement, "Small", 5.5, 5.5, 10.0),
            cand(LabelClass::Water, "Mere", 40.5, 40.5, 50.0),
            cand(LabelClass::Landmark, "Teeth", 70.5, 5.5, 1.0),
            cand(LabelClass::Landmark, "Barrow", 70.5, 40.5, 1.0),
        ];
        b.remember_pins(&cands, &[11, 22]);
        b.place(&cands);
        let mut river = MapLabel::new(60.5, 30.5, "Ashvane");
        river.class = LabelClass::Water;
        b.remember_rivers(vec![((1, 2), river)]);
        b.river_pts.insert((1, 2), vec![(10.0, 30.0), (20.0, 30.0), (60.0, 30.0)]);
        b.labels.push(MapLabel::new(180.5, 50.5, "Here be wyrms"));
        let mut hid = MapLabel::new(55.5, 50.5, "Dead Man's Ford");
        hid.hidden = true;
        b.labels.push(hid);
        b
    }

    /// Each row as `(key, category, faction)`, the faction by the manager's rule with province "Ostrel" held by 3.
    fn listing(b: &LabelBridge) -> Vec<(String, &'static str, Option<i32>)> {
        let t = territory();
        b.manager_rows()
            .iter()
            .map(|r| {
                let province = (r.base.name == "Ostrel").then_some(3);
                (r.key.clone(), r.kind.key(), row_faction(r, province, &t, GW, GH))
            })
            .collect()
    }

    /// Protects: LM-1's category rule, the settlement merge and the faction rule, pinned against the constructed world
    /// (literals, not the function's own output): lake and range split off Water and Landmark; the kept settlement is one
    /// row and the culled one is listed once after the run; the region takes its province's faction (3) over the
    /// territory under it (7); the river and the range take the plurality of their line (2 and 7) over their unowned
    /// anchors; an unowned point is Unclaimed (`None`), never `Some(0)`; hand rows are `h:<index>`, hidden ones included.
    /// MUTATIONS: Water mapped to River, the range guard dropped, the pin-row `seen` check removed (Big listed twice), the
    /// line rule or the province rule removed -- each turns a row below red.
    #[test]
    fn every_label_is_one_row_with_its_category_and_faction() {
        let got = listing(&world());
        let want: Vec<(String, &str, Option<i32>)> = vec![
            ("continental|Aldremar|150.50|20.50".into(), "continental", Some(7)),
            ("region|Ostrel|120.50|40.50".into(), "region", Some(3)),
            ("settlement|Big|5.50|5.50".into(), "settlement", Some(2)),
            ("water|Mere|40.50|40.50".into(), "lake", Some(2)),
            ("landmark|Barrow|70.50|40.50".into(), "landmark", None),
            // A range's row is appended after the run (`LabelBridge::place`, Ruling JI), so it lists after the landmarks.
            ("landmark|Teeth|70.50|5.50".into(), "range", Some(7)),
            ("settlement|Small|5.50|5.50".into(), "settlement", Some(2)),
            ("water|Ashvane|60.50|30.50".into(), "river", Some(2)),
            ("h:0".into(), "hand", Some(7)),
            ("h:1".into(), "hand", None),
        ];
        assert_eq!(got, want);
    }

    /// Protects: LM-0's "counts close": every row has a key, keys are unique, and the category counts sum to the row count;
    /// a settlement the cull kept is not listed twice (two settlements, two settlement rows, not three).
    #[test]
    fn the_category_counts_close_and_each_settlement_is_one_row() {
        let b = world();
        let rows = b.manager_rows();
        let keys: std::collections::HashSet<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys.len(), rows.len(), "keys are unique");
        assert!(rows.iter().all(|r| !r.key.is_empty()));
        let per: usize = LabelKind::ALL.iter().map(|k| rows.iter().filter(|r| r.kind == *k).count()).sum();
        assert_eq!(per, rows.len());
        assert_eq!(rows.iter().filter(|r| r.kind == LabelKind::Settlement).count(), 2);
    }

    /// Protects: the read model is deterministic: two builds of the same world list the same rows in the same order.
    #[test]
    fn two_builds_of_one_world_list_identical_rows() {
        assert_eq!(listing(&world()), listing(&world()));
    }

    /// Protects: a row's key is the key the override store answers to (`auto_edit` accepts every generated row's key and
    /// refuses a hand key), so Hide, Reset and the Label tool reach the same label the list shows.
    #[test]
    fn a_generated_rows_key_is_the_override_stores_key() {
        let mut b = world();
        let keys: Vec<(String, LabelKind)> = b.manager_rows().iter().map(|r| (r.key.clone(), r.kind)).collect();
        for (k, kind) in keys {
            assert_eq!(b.auto_edit(&k).is_some(), kind != LabelKind::Hand, "{k}");
        }
    }

    /// Protects: a world with no territory (no civilisation) lists every row as Unclaimed, never as faction 0, and an
    /// all-unowned territory does the same.
    #[test]
    fn with_no_territory_every_row_is_unclaimed() {
        let b = world();
        let zeros = vec![0; GW * GH];
        for r in b.manager_rows() {
            assert_eq!(row_faction(&r, None, &[], GW, GH), None, "{}", r.key);
            assert_eq!(row_faction(&r, None, &zeros, GW, GH), None, "{}", r.key);
        }
    }

    /// Protects: scope 4.3's Hide / Show: a generated row hides through an override and stays listed (hidden, edited); a
    /// hand row hides through `MapLabel::hidden`, leaves the render order and stops answering a pick, and is shown again;
    /// Show on a generated row with no override files nothing. MUTATION: dropping the `hidden ||` guard files an override
    /// on Show.
    #[test]
    fn hide_and_show_never_remove_a_row() {
        let mut b = world();
        let n0 = b.manager_rows().len();
        assert_eq!(b.manager_set_hidden(&["water|Mere|40.50|40.50".into(), "h:0".into()], true), 2);
        let rows = b.manager_rows();
        assert_eq!(rows.len(), n0, "hiding removes no row");
        let mere = rows.iter().find(|r| r.key == "water|Mere|40.50|40.50").unwrap();
        assert!(mere.hidden && mere.edited);
        assert!(rows.iter().find(|r| r.key == "h:0").unwrap().hidden);
        let drawn: Vec<&str> = b.render_order().map(|(l, _)| l.name.as_str()).collect();
        assert!(!drawn.contains(&"Mere") && !drawn.contains(&"Here be wyrms"), "{drawn:?}");
        assert_eq!(b.shown_hand_indices().count(), 0, "both hand labels are hidden now");
        assert!(b.pick_all(180.5, 50.5, 1.0, 1.0).is_empty(), "a hidden hand label is not picked");
        assert_eq!(b.manager_set_hidden(&["h:0".into()], false), 1);
        assert_eq!(b.pick_all(180.5, 50.5, 1.0, 1.0), vec![0]);
        assert_eq!(b.shown_hand_indices().collect::<Vec<_>>(), vec![0]);
        assert_eq!(b.manager_set_hidden(&["landmark|Barrow|70.50|40.50".into()], false), 0);
        assert!(!b.overrides.contains_key("landmark|Barrow|70.50|40.50"), "Show filed no override");
    }

    /// Protects: the verifier's defect D7 (2026-12-07): Hide then Show of a generated label nobody edited leaves no
    /// override behind (the row is unedited again and the save carries nothing for it), while a label that WAS edited keeps
    /// its override through the same Hide and Show, and a still-hidden one is never dropped. MUTATION: removing the
    /// `self.auto_prune(k)` call in `manager_set_hidden` leaves Mere's override (first assert); `auto_prune` without its
    /// `o.label == *base` test drops the renamed Barrow's (the "Cairn" assert).
    #[test]
    fn show_drops_an_override_that_only_hid() {
        let mut b = world();
        let before = b.overrides.clone();
        let mere = "water|Mere|40.50|40.50".to_string();
        let barrow = "landmark|Barrow|70.50|40.50".to_string();
        assert_eq!(b.manager_set_hidden(&[mere.clone()], true), 1);
        assert!(b.overrides.contains_key(&mere), "hidden: the override is what hides it");
        assert!(!b.auto_prune(&mere), "a hidden override is never pruned");
        assert_eq!(b.manager_set_hidden(&[mere.clone()], false), 1);
        assert!(!b.overrides.contains_key(&mere), "Hide then Show left an override behind");
        assert_eq!(b.overrides, before, "the overrides are what they were before the Hide");
        let row = b.manager_rows().into_iter().find(|r| r.key == mere).unwrap();
        assert!(!row.hidden && !row.edited);
        // An edited label: the override survives Hide and Show, edit intact.
        b.auto_edit(&barrow).unwrap().label.name = "Cairn".into();
        assert_eq!(b.manager_set_hidden(&[barrow.clone()], true), 1);
        assert_eq!(b.manager_set_hidden(&[barrow.clone()], false), 1);
        let o = b.overrides.get(&barrow).expect("an edited label keeps its override");
        assert!(o.label.name == "Cairn" && !o.hidden);
        // A key the run does not hold: nothing to compare against, so nothing is dropped.
        assert!(!b.auto_prune("water|Nowhere|1.00|1.00"));
    }

    /// Protects: `province_faction`, the by-name lookup behind a region row's faction (the verifier's D14: it was inline
    /// in the `#[func]` and untested): the FIRST province with the name answers, a name no province has is `None` (not a
    /// faction), and an unowned province's `0` is passed on for `row_faction` to refuse. MUTATION: `rfind` for `find`
    /// answers 9 for "Vale"; `==` turned to `!=` answers 3 for "Vale" and something for "Nowhere".
    #[test]
    fn a_region_finds_its_province_by_name_first_match_wins() {
        let provinces = [("Marches", 3), ("Vale", 5), ("Vale", 9), ("Waste", 0)];
        assert_eq!(province_faction(provinces, "Vale"), Some(5));
        assert_eq!(province_faction(provinces, "Marches"), Some(3));
        assert_eq!(province_faction(provinces, "Nowhere"), None);
        assert_eq!(province_faction(provinces, "Waste"), Some(0));
        assert_eq!(province_faction([], "Vale"), None);
    }

    /// Protects: a hidden hand label reserves no space from the generated pass (it is not drawn).
    #[test]
    fn a_hidden_hand_label_reserves_no_space() {
        let b = world();
        assert_eq!(b.reserved_rects().len(), 1, "only the shown hand label reserves");
    }

    /// Protects: scope 4.3's Reset: it drops a generated row's override (the row is listed after it, unedited, shown) and
    /// never touches a hand row.
    #[test]
    fn reset_drops_an_override_and_keeps_the_row() {
        let mut b = world();
        b.manager_set_hidden(&["water|Mere|40.50|40.50".into(), "h:1".into()], true);
        assert_eq!(b.manager_reset(&["water|Mere|40.50|40.50".into(), "h:1".into()]), 1);
        let rows = b.manager_rows();
        let mere = rows.iter().find(|r| r.key == "water|Mere|40.50|40.50").unwrap();
        assert!(!mere.hidden && !mere.edited);
        assert!(rows.iter().find(|r| r.key == "h:1").unwrap().hidden, "Reset leaves a hand label alone");
    }

    /// Protects: scope 4.3's Delete: it removes exactly the hand labels named, highest index first (deleting `h:0` and
    /// `h:1` together removes both, not `h:0` and then whatever slid into index 1), never a generated row, and ends the
    /// selection. MUTATION: sorting ascending deletes index 0 then finds no index 1.
    #[test]
    fn delete_removes_only_the_hand_labels_named() {
        let mut b = world();
        b.labels.push(MapLabel::new(190.5, 10.5, "Third"));
        b.select(2, SelectMode::Replace);
        let gen_before = b.manager_rows().iter().filter(|r| r.kind != LabelKind::Hand).count();
        assert_eq!(b.manager_delete(&["h:0".into(), "h:1".into(), "water|Mere|40.50|40.50".into()]), 2);
        assert_eq!(b.labels.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["Third"]);
        assert_eq!(b.manager_rows().iter().filter(|r| r.kind != LabelKind::Hand).count(), gen_before);
        assert_eq!(b.selected(), None);
    }

    /// Protects: the key vocabulary: a hand key round-trips, a generated key is never read as a hand index.
    #[test]
    fn hand_keys_round_trip_and_generated_keys_are_not_hand_keys() {
        assert_eq!(parse_hand_key(&hand_key(12)), Some(12));
        assert_eq!(parse_hand_key("water|Mere|40.50|40.50"), None);
        assert_eq!(parse_hand_key("h:x"), None);
    }
}
