//! Knowledge links (`MARKDOWN_VAULT_INTEGRATION.md` §11, §26, §27).
//!
//! A [`KnowledgeLink`] is the whole relationship between one Cartalith entity
//! and one Markdown document. §36's engineering principle — "neither side
//! should silently become the other" — is why this type holds *references*
//! and a working copy, never the vault's own content as world data.
//!
//! ## Where this is stored (corrected 2026-09-02)
//!
//! §25 and §26 ask for a separate JSON layer, and this is it: [`LinkStore`]
//! is one JSON document, and `cartalith-godot`'s `project_bridge.rs` writes
//! it into the project archive's `vault.json` slot and reads it back through
//! [`LinkStore::from_json`].
//!
//! **The paragraph that used to stand here said the opposite, and it was
//! stale.** It read: *"`cartalith-io`'s save format is the reference HTML
//! app's own `.zip` … it carries no civ data at all … There is therefore no
//! entity in a loaded save for a link inside that save to point at."* That
//! stopped being true on 2026-08-25, when `DECISIONS.md` §7h replaced the
//! flat reference archive with the project tree — `cartalith_io::
//! DOCUMENT_SLOTS` lists `entities/settlements.json` and `vault.json` side by
//! side, so the entity a link points at and the link itself now travel in one
//! file. `MARKDOWN_VAULT_SCOPE.md` milestone 3 is that move; it does not
//! change one line of this module, which is the point of the crate boundary.
//!
//! What is still true and still worth stating: this crate holds *references*,
//! not the vault's content as world data, and a vault's **location** is never
//! in here (§5) — which is also what makes the vault block in
//! `DCC_SHELL_SPEC.md` §9 (note links written into exported GeoJSON and
//! tiles) something to leave alone rather than build.
//!
//! ## Entity identity is only as stable as the entity
//!
//! Recorded here rather than discovered later:
//!
//! | Entity | Key | Stability |
//! |---|---|---|
//! | Settlement | `NamedSettlement::tid` | Stable across edits, renames and moves within a session. Also across save/load and a same-seed regenerate (`regenerate_sized`), which matches a settlement to its place; not across a `generate()`, which makes another world. |
//! | Province | `Province::id` | Re-derived by every `civ_recompute()`; a province that gains or loses a seed settlement can change id. |
//! | Continent | landmass component index | Re-derived from the height field; any terrain edit that merges or splits a landmass renumbers it. |
//! | Faction | `faction_roster` row index | Stable while the roster is; `civ_remove_faction` renumbers the rows above the one removed. |
//! | Culture | `CIV_CULTURES` index | **Stable absolutely.** Seven compile-time rows, the same seven in every world, so a culture link survives a regenerate and a save/load — the only kind here that does. |
//! | Landmark | [`landmark_entity_id`] over `Landmark::key()` | Stable for as long as the landmark keeps its kind and its cell — which is what `key()` is built to guarantee, across a re-run at the same seed, a cap change and a kind being disarmed. **Not** across a terrain edit that moves the feature, and not across a `generate()` at a different seed. |
//!
//! **Landmark is the one kind whose id is not an id the engine issued.** Every
//! row above addresses an entity the world model numbers; a landmark's own
//! `Landmark::id` is documented as *"a position in `LandmarkResult::landmarks`"*
//! and "nothing outside one run's own list may store it", so storing it would
//! have re-pointed every note the first time a cap moved. [`landmark_entity_id`]
//! derives the id from `Landmark::key()` instead, and the resolver walks the
//! run recomputing keys rather than indexing — which is why a note survives a
//! re-run that moves *other* landmarks.
//!
//! So every link also stores [`KnowledgeLink::entity_label`] — the entity's
//! name at link time. It is not the key and nothing resolves by it; it exists
//! so that when a key goes stale the UI can say *"this note was linked to
//! Nareth"* and let a person re-bind, which is §32's "stop and ask the user
//! rather than guessing" applied to identity rather than to content.

use crate::timelines::EventsDoc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The entity kinds this port can genuinely address
/// (`MARKDOWN_VAULT_SCOPE.md` milestone 0's verification).
///
/// **Six of them, and this sentence used to say three.** `Faction` and
/// `Culture` were both added on 2026-08-25, each with its own doc comment
/// below, and the count above them was not moved with them — so the header
/// disagreed with the variants it introduces for twelve days. `Landmark`
/// joined on 2026-09-06 and moved the number in the same edit. Counted from
/// the definition on 2026-09-06:
/// `awk '/^pub enum EntityKind \{/,/^\}/' links.rs | grep -cE '^    [A-Z][A-Za-z]+,$'`
/// → `6`. **Ruling EQ item 2 (2026-11-11) added `Label` and `Icon`: the count is
/// now `8`.** **Ruling EW item 4 (2026-11-14) added `Poi`: the count is now
/// `9`.** A tenth needs this number moved in the same change.
///
/// §3 of the design also lists POIs and region labels. **POIs were not a
/// ported concept until Ruling EW item 4**: `civ_tools_bridge.rs`'s module doc
/// and `GUI_GAP_REGISTER.md` CV-01 recorded that as a deliberate decision, and
/// `place_editor_window.gd` told the user so, until the owner reversed it on
/// 2026-11-13 (*"Yes, user-placed POIs"*). `Poi` is now a variant, which is
/// the "one variant plus a `key()` case" change below; region labels are
/// still not one. The enum is `#[non_exhaustive]`-in-spirit: §3's own
/// requirement is that "additional Cartalith entity types can be added later
/// without redesigning the storage model", and adding a variant here plus a
/// `key()` case is that whole change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Settlement,
    Province,
    Continent,
    /// `GUI_GAP_REGISTER.md` **CV-22**, added 2026-08-25 — and the proof of
    /// the paragraph above: one variant, one `as_str` arm, one `parse` arm.
    /// A faction is `CivData::faction_roster`'s own row, addressed by its
    /// 1-based id exactly as a province is.
    Faction,
    /// `GUI_GAP_REGISTER.md` **CV-02**, added 2026-08-25 for the owner's
    /// *"the user can add cultural data … to the respective entity"*.
    ///
    /// A culture is `cartalith_civ::CIV_CULTURES[id]` — one of **seven**
    /// compile-time rows (reference line 14607), addressed by its **0-based
    /// index**. It is not generated, so unlike every other kind here its id
    /// is not derived from a world: see the stability table in this module's
    /// own doc, where it is the only row that survives a regenerate *and* a
    /// save/load. That is a property worth having rather than an accident —
    /// a person's essay on the Riverlands stays attached to the Riverlands.
    Culture,
    /// Owner ruling 13, 2026-09-06. A generated landmark —
    /// `cartalith_civ::landmark::Landmark` — addressed by
    /// [`landmark_entity_id`] over its `key()`.
    ///
    /// **This was correctly declined once**, on 2026-09-05, because a
    /// landmark had no stable identity to hang a note on: `Landmark::id` is a
    /// position in the result vector and `Landmark::seed` takes no kind, so
    /// two same-class kinds on one cell hash equal. `Landmark::key()` landed
    /// on 2026-09-06 and is the thing that was missing; re-verified at the
    /// symbol before this variant was added, and it is
    /// `format!("{}@{},{}", self.kind, self.x, self.y)`.
    ///
    /// Unlike every other kind here, the landmark a note points at may simply
    /// not be in the current run. `LandmarkStore::invalidate()` is called
    /// from `WorldGen`'s `absorb`, `center_landmasses` and `load_save`
    /// (measured 2026-09-06 —
    /// `grep -n "landmark_store.invalidate" crates/cartalith-godot/src/lib.rs`
    /// gives three hits and `generate`/`generate_sized` reach it through
    /// `absorb`), and only two things write it back: the dock's own Run
    /// button, and `project_open` restoring the archive's
    /// `LandmarksDoc.results`.
    ///
    /// That gap is an **absent entity, never an error and never a
    /// deletion**: `WorldGen::entity_values` answers an empty map, the panel
    /// shows the stored `entity_label`, and nothing in this crate removes a
    /// link because its target went away.
    Landmark,
    /// Ruling EQ item 2 (2026-11-11): a hand-placed map label
    /// (`cartalith_civ::labels::MapLabel`), addressed by [`label_entity_id`]
    /// over its cell. Like a landmark it has no id the engine issued -- the
    /// shell holds an index that shifts on every delete -- so the identity is
    /// its position. A **move re-points the link** (`LinkStore::reassign_entity`
    /// from `label_move`); a delete leaves the link as an absent entity, never
    /// deleted. Old vaults carry no such link, so they are unchanged.
    Label,
    /// Ruling EQ item 2: a placed map icon (`cartalith_assets::ManualIcon`),
    /// addressed by [`icon_entity_id`] over its cell, with the same move and
    /// delete rules as [`EntityKind::Label`].
    Icon,
    /// Ruling EW item 4 (CL-11, 2026-11-13: *"Yes, user-placed POIs"*), which **reverses CV-01**: a user-placed point of
    /// interest (`cartalith_civ::poi::Poi`), addressed by its **stored, never-reissued id** (`Poi::id`), not by a hash of
    /// its cell as a label and an icon are. A move or rename therefore leaves its note bound, and a delete leaves the
    /// link as an absent entity that no later POI can inherit.
    Poi,
}

/// The wire key of a hand-placed label: `label@<x>,<y>` over the label's grid
/// position, written with Rust's shortest round-trip `f64` text, which is also
/// how the archive stores the position, so a saved and reopened label keeps
/// its key (Ruling EQ item 2). The text is the identity; [`label_entity_id`]
/// is only how it is written down as an integer (see [`landmark_entity_id`]).
pub fn label_key(x: f64, y: f64) -> String {
    format!("label@{x},{y}")
}

/// The wire key of a placed icon: `icon@<x>,<y>`, as [`label_key`].
pub fn icon_key(x: f64, y: f64) -> String {
    format!("icon@{x},{y}")
}

/// The `entity_id` a label is filed under: [`landmark_entity_id`]'s 52 bits of
/// the content hash, over [`label_key`]. A label and a landmark cannot collide
/// because their keys start with different words.
pub fn label_entity_id(x: f64, y: f64) -> i64 {
    landmark_entity_id(&label_key(x, y))
}

/// The `entity_id` an icon is filed under: [`landmark_entity_id`]'s 52 bits
/// over [`icon_key`].
pub fn icon_entity_id(x: f64, y: f64) -> i64 {
    landmark_entity_id(&icon_key(x, y))
}

/// The `entity_id` a landmark is filed under: 52 bits of
/// [`crate::provider::content_hash`] over `cartalith_civ::landmark::
/// Landmark::key()` — `"waterfall@120,64"`.
///
/// ## Why a derived integer rather than the string itself
///
/// `SAVEFILE_COMPAT.md` §13.3.3 fixes `entity_id` as an **integer**, and
/// §13.3.8 forbids string-encoded integers outright; `KnowledgeLink`,
/// `LinkStore::links_for`, `LinkStore::mint_id`, [`entity_key`] and **16**
/// `#[func]`s across the gdext boundary are all `i64` (measured 2026-09-06 by
/// walking every `#[func]` in `vault_bridge.rs` whose signature contains
/// `entity_id: i64`, which catches the two that wrap their arguments and a
/// line-oriented grep does not — that grep says 15). A landmark's identity is
/// a string, so exactly one of the two has to give. Deriving the id keeps
/// the format legal and the whole existing resolution path untouched, and it
/// keeps **one** identity rather than two — the string is still the identity,
/// this is only how it is written down.
///
/// ## The 52 bits, and why not 64
///
/// `SAVEFILE_COMPAT.md` §14.1 caps an integer in this archive at 2^53: a JSON
/// number is a `double` in the reference implementation and anything above
/// that stops round-tripping. Thirteen hex digits is 52 bits, one clear bit
/// under the cap, which is why the constant is 13 and not 16.
///
/// ## Collisions are possible and are handled, not argued away
///
/// 52 bits over the couple of hundred landmarks a world places is a birthday
/// probability around 5e-12, but "unlikely" is not "cannot", and a collision
/// would attach someone's note to the wrong feature. So the resolver —
/// `cartalith_godot::vault_bridge::landmark_with_entity_id` — refuses an
/// ambiguous id rather than taking the first match, which turns a collision
/// into an unresolved link the user can re-bind instead of a silent
/// mis-attachment.
///
/// This is the same trick [`VaultRef::new`] already plays on a vault's
/// display name, with the same hash.
pub fn landmark_entity_id(key: &str) -> i64 {
    let hex = crate::provider::content_hash(key);
    i64::from_str_radix(&hex[..LANDMARK_ID_HEX_DIGITS], 16)
        .expect("content_hash is 16 lowercase hex digits; LANDMARK_ID_HEX_DIGITS of them fit in an i64")
}

/// Hex digits of [`crate::provider::content_hash`] that become a landmark's
/// `entity_id`. 13 x 4 = **52 bits**, one bit under `SAVEFILE_COMPAT.md`
/// §14.1's 2^53 ceiling.
const LANDMARK_ID_HEX_DIGITS: usize = 13;

/// The `entity_kind` **as the document says it**: a kind this build knows, or
/// the exact text a newer writer used.
///
/// ## Why this type exists at all
///
/// Until 2026-09-06 [`KnowledgeLink::entity_kind`] was a bare [`EntityKind`]
/// with a derived `Deserialize`, so a value outside the six failed that link,
/// which failed [`LinkStore::from_json`], which made `project_open` warn and
/// leave **every link in the project** out of the opened document. Reproduced
/// before it was fixed, by doctoring one link's `"settlement"` to `"river"` in
/// a two-link store:
///
/// ```text
/// unknown variant `river`, expected one of `settlement`, `province`,
/// `continent`, `faction`, `culture`, `landmark` at line 6 column 6
/// ```
///
/// `SAVEFILE_COMPAT.md` §13.3.3 says of `entity_kind`: *"An unrecognised value
/// MUST NOT drop the link."*
///
/// ## Preserved-but-inert, not dropped — and the format decided that, not this
/// module
///
/// §13.3.5 gives an unknown `entity_kind` its own row in the resolution table
/// — *"`entity_kind` is a value this reader does not know → **unresolved** —
/// show `entity_label` and offer a re-bind"* — and closes: *"A reader that
/// cannot use a link keeps it, reports it, and **writes it back
/// byte-equivalent**."* So the choice was made in the format document; the
/// only thing left was to obey it.
///
/// It is also the choice that survives the round trip, which is the argument
/// that would have picked it anyway. A drop is lossy in one direction only:
/// open a project in a build that predates a kind, re-save it, and a person's
/// filing is gone from the archive that was its only copy — silently, with no
/// undo, at exactly the moment they did nothing but look at it. Keeping the
/// row costs one `String` and lets the newer build read its own links back.
///
/// `IconsDoc` in `cartalith-godot`'s `project_bridge.rs` drops a row whose
/// `family` does not resolve, and that is right **there** for a reason that
/// does not carry: an icon whose family is unknown has nothing left to be —
/// no place to draw it, no text to show. A link keeps its `entity_label`, its
/// path and its imported prose whatever its kind says, so there is something
/// to keep it *as*. The shape borrowed from that load site is the one that
/// matters: **an unresolvable value costs its own row and nothing else**, and
/// the comment says who reports it.
///
/// ## What is still a parse failure, stated rather than left to be found
///
/// A **non-string** `entity_kind` — `null`, `7`, an object — still fails the
/// store. §13.3.3 types the member as a string MUST, so that is a malformed
/// document rather than a newer one, and the tolerance here is deliberately
/// scoped to §13.3.3's own sentence. The same is true of a missing
/// `entity_kind`: absent is not unrecognised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkKind {
    /// One of the six [`EntityKind`] variants this build resolves.
    Known(EntityKind),
    /// A kind this build does not know, held **verbatim** so that
    /// [`LinkStore::to_json`] writes back the text it read.
    Unknown(String),
}

impl LinkKind {
    /// The wire text, whichever half this is. Not `&'static str`: an
    /// [`LinkKind::Unknown`] borrows its own `String`, which is the whole
    /// point of keeping it.
    pub fn as_str(&self) -> &str {
        match self {
            LinkKind::Known(k) => k.as_str(),
            LinkKind::Unknown(s) => s.as_str(),
        }
    }

    /// The kind this build can resolve against, or `None` for a value it does
    /// not know. `None` is what makes the link **inert**:
    /// [`LinkStore::links_for`] never matches it, so no panel binds a note to
    /// an entity on a guess.
    pub fn known(&self) -> Option<EntityKind> {
        match self {
            LinkKind::Known(k) => Some(*k),
            LinkKind::Unknown(_) => None,
        }
    }
}

impl From<EntityKind> for LinkKind {
    /// A resolvable kind is always [`LinkKind::Known`] — this is the
    /// conversion `link()` fixtures and callers that build a link from a
    /// live [`EntityKind`] use.
    fn from(k: EntityKind) -> Self {
        LinkKind::Known(k)
    }
}

/// So that `link.entity_kind == EntityKind::Settlement` still reads as it did
/// before this type existed. A [`LinkKind::Unknown`] equals no [`EntityKind`],
/// which is the inertness the format asks for.
impl PartialEq<EntityKind> for LinkKind {
    /// True only for [`LinkKind::Known`] holding this exact kind.
    fn eq(&self, other: &EntityKind) -> bool {
        self.known() == Some(*other)
    }
}

impl Serialize for LinkKind {
    /// Writes the wire text — [`LinkKind::Unknown`]'s own string is written
    /// back exactly, which is the byte-equivalence §13.3.5 asks for.
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LinkKind {
    /// A recognised string becomes [`LinkKind::Known`]; anything else is
    /// held verbatim as [`LinkKind::Unknown`] rather than failing the read
    /// (this type's own doc explains why a derived impl could not do this).
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(match EntityKind::parse(&s) {
            Some(k) => LinkKind::Known(k),
            None => LinkKind::Unknown(s),
        })
    }
}

impl EntityKind {
    /// The wire text this kind is stored and matched by — the reverse of
    /// [`EntityKind::parse`].
    pub fn as_str(self) -> &'static str {
        match self {
            EntityKind::Settlement => "settlement",
            EntityKind::Province => "province",
            EntityKind::Continent => "continent",
            EntityKind::Faction => "faction",
            EntityKind::Culture => "culture",
            EntityKind::Landmark => "landmark",
            EntityKind::Label => "label",
            EntityKind::Icon => "icon",
            EntityKind::Poi => "poi",
        }
    }

    /// The kind `s` names, or `None` for anything else — including the six
    /// variants' own `Debug` spelling, which is deliberately not accepted
    /// here so the wire format has exactly one spelling per kind.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "settlement" => Some(EntityKind::Settlement),
            "province" => Some(EntityKind::Province),
            "continent" => Some(EntityKind::Continent),
            "faction" => Some(EntityKind::Faction),
            "culture" => Some(EntityKind::Culture),
            "landmark" => Some(EntityKind::Landmark),
            "label" => Some(EntityKind::Label),
            "icon" => Some(EntityKind::Icon),
            "poi" => Some(EntityKind::Poi),
            _ => None,
        }
    }
}

/// The stable string an entity is addressed by, in Cartalith and in the
/// Markdown block's own `entity="…"` attribute: `settlement:42`.
pub fn entity_key(kind: EntityKind, id: i64) -> String {
    format!("{}:{id}", kind.as_str())
}

/// What part of the document a link points at (§11).
///
/// §11 also lists `TextRange` and `MarkdownBlock`. Both need a source anchor
/// that survives the author editing the text above it — a byte offset does
/// not, and a block reference (`^abc123`) is an Obsidian construct the
/// owner's clarification put out of core. V1 ships the two selections §11
/// itself prioritises and says so, rather than shipping a `TextRange` that
/// silently points at the wrong paragraph after one edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Selection {
    WholeDocument,
    Heading { value: String },
}

/// `SAVEFILE_COMPAT.md` §13.3.6: *"An unrecognised `type` MUST be read as
/// `whole_document` and reported. It MUST NOT cost the link, and it MUST NOT
/// cost the document."*
///
/// The derived `Deserialize` did the opposite. A `selection` shape a newer
/// writer added made this one link fail, which made `LinkStore::from_json`
/// fail, which made `project_open`'s `if let Ok(store)` skip the vault
/// entirely — **every link in the project discarded to protect against one
/// narrower selection than this build expected.** That is `GUI_GAP_REGISTER.md`
/// KV-04's failure shape exactly, one layer up: a whole knowledge layer lost
/// silently, on open, with `ok == true`.
///
/// Written by hand rather than with `#[serde(other)]` for one reason: `other`
/// needs a third variant, and a third variant would be re-serialised on the
/// next save as its own name, writing a selection type no reader knows. Folding
/// straight onto `WholeDocument` means what this build read is exactly what it
/// writes back — which is the honest record of what it understood.
impl<'de> Deserialize<'de> for Selection {
    /// A recognised `type` reads as its variant; anything else folds onto
    /// [`Selection::WholeDocument`] rather than failing the link (see this
    /// impl's own doc for why a hand-written reader, not `#[serde(other)]`).
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        match v.get("type").and_then(|t| t.as_str()) {
            Some("heading") => Ok(Selection::Heading {
                // A `heading` with no `value` is a heading selecting nothing,
                // which resolves to nothing — not a reason to lose the link.
                value: v.get("value").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            }),
            _ => Ok(Selection::WholeDocument),
        }
    }
}

impl Selection {
    /// The human-readable form used in [`LinkStore::mint_id`]'s seed and
    /// anywhere the UI names what a link points at.
    pub fn label(&self) -> String {
        match self {
            Selection::WholeDocument => "Whole document".to_string(),
            Selection::Heading { value } => format!("## {value}"),
        }
    }
}

/// §27's five states, plus the local-edit state §15 adds.
///
/// Ordered by how much the user needs to know: [`LinkStatus::Connected`] is
/// the quiet one, everything above it wants saying out loud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkStatus {
    /// The project knows about the vault, but this device has not bound it.
    Unbound,
    /// Bound, but the file is not there (§32 "file deleted"/"file moved").
    Missing,
    /// The file's timestamp or hash differs from what was imported.
    Stale,
    /// The source is unreachable but the imported text is held locally.
    Cached,
    /// The user has edited the working copy and not written it back.
    LocalChanges,
    /// Source present and matching.
    Connected,
}

impl LinkStatus {
    /// The wire/log text for this status, `snake_case` to match the
    /// `#[serde(rename_all)]` above.
    pub fn as_str(self) -> &'static str {
        match self {
            LinkStatus::Unbound => "unbound",
            LinkStatus::Missing => "missing",
            LinkStatus::Stale => "stale",
            LinkStatus::Cached => "cached",
            LinkStatus::LocalChanges => "local_changes",
            LinkStatus::Connected => "connected",
        }
    }
}

/// The note's own **structured** information, copied into Cartalith's JSON.
///
/// ## Why this exists, and what changed
///
/// Milestone 1 already copied a note's *prose*: [`KnowledgeLink::imported_text`]
/// holds what was read and [`LinkStore::to_json`] writes it out, so the
/// design's §35 criterion 8 ("import text into Cartalith") has been satisfied
/// since 2026-08-24. What it did **not** copy was anything a program can read.
/// The owner's 2026-08-25 direction — *"the user can add cultural data or
/// settlement data to the respective entity … The information then gets copied
/// to a json"* — is about data, not paragraphs: a note that says
/// `**Size / Population:** 8,420` should leave Cartalith holding
/// `population = 8,420`, not a string containing that sentence.
///
/// So a link now carries two small maps taken from the same read, and
/// `MARKDOWN_VAULT_SCOPE.md` milestone 6 records the reasoning.
///
/// ## Two maps, not one merged map
///
/// A note's YAML frontmatter and its `**Name:**` template lines are different
/// authoring surfaces and can legitimately disagree — `type: town` in the
/// frontmatter and `**Type:** City` in the body. Merging them needs a
/// precedence rule nobody asked for, and picking one silently is exactly the
/// guess §32 forbids. They are kept apart and the consumer decides.
///
/// ## Freshness is the link's, not its own
///
/// **There is deliberately no second staleness idea here.** This is captured
/// in the same read as [`KnowledgeLink::imported_text`], from the same bytes,
/// under the same [`KnowledgeLink::source_hash`] — so §27's existing
/// vocabulary already answers "is this copy current": a link that reports
/// [`LinkStatus::Stale`] has a stale copy, and *Reload source* refreshes both
/// halves together. Adding a per-map timestamp would let the two disagree,
/// which is a state the UI would then have to explain.
///
/// ## Scoped to the whole document, always
///
/// Even for a `Heading` selection. Frontmatter is document metadata by
/// definition, and a settlement note's `**Population:**` line commonly lives
/// under a `### General Info` heading the user did not attach. One rule,
/// stated once, rather than a selection-dependent one that surprises.
///
/// ## Every value is a string, and that is a decision
///
/// `population: 8420` in a note's frontmatter is stored here as the **five
/// characters** `"8420"`, never as a number. Two reasons, one of which this
/// project has already paid for:
///
/// 1. **KV-04, 2026-08-25.** Godot's `JSON` has a single number type and it is
///    `f64`, so a round trip floated `entity_id` to `1.0` and
///    `source_modified` to `1787605785.0`; serde refused both and the shell
///    discarded every link on every boot. The owner has since said the new
///    save format will also be implemented in the HTML app, and JavaScript has
///    exactly the same defect — every JSON number is a double, and an integer
///    above 2^53 cannot round-trip at all. A map of strings cannot be
///    corrupted by a layer that floats numbers, which is why this one is.
/// 2. It is also simply **what the note said**. `8,420`, `~8000` and `8420`
///    are three different things a person wrote, and parsing them into one
///    number would be Cartalith deciding what the author meant. Whoever
///    consumes a value decides how to read it; the copy preserves it.
///
/// The same rule is why [`KnowledgeLink::source_hash`] has always been hex
/// text rather than a `u64`. It is the precedent, not a new idea.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedData {
    /// Flat scalar keys from the leading YAML block.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub frontmatter: BTreeMap<String, String>,
    /// `**Name:** value` lines from the author's own template.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

impl ImportedData {
    /// Everything readable as data in one document. Never fails: a note with
    /// no frontmatter and no field lines yields an empty value, which is a
    /// legitimate answer and not an error.
    pub fn from_document(text: &str) -> Self {
        ImportedData {
            frontmatter: crate::markdown::frontmatter_fields(text).into_iter().collect(),
            fields: crate::markdown::field_values(text).into_iter().collect(),
        }
    }

    /// True when neither map has a row — the gate `#[serde(skip_serializing_if)]`
    /// uses to leave `imported_data` out of the wire form entirely.
    pub fn is_empty(&self) -> bool {
        self.frontmatter.is_empty() && self.fields.is_empty()
    }

    /// Row count across both maps, for a UI summary line.
    pub fn len(&self) -> usize {
        self.frontmatter.len() + self.fields.len()
    }

    /// `(origin, key, value)` rows in a stable order — frontmatter first,
    /// then template fields. `origin` is `"frontmatter"` or `"field"`, and it
    /// is carried rather than dropped because a consumer that cannot say
    /// where a value came from cannot let a person correct it.
    pub fn rows(&self) -> Vec<(&'static str, &str, &str)> {
        self.frontmatter
            .iter()
            .map(|(k, v)| ("frontmatter", k.as_str(), v.as_str()))
            .chain(self.fields.iter().map(|(k, v)| ("field", k.as_str(), v.as_str())))
            .collect()
    }
}

/// A vault as the *project* knows it — an id and a name, no path (§5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultRef {
    pub id: String,
    pub display_name: String,
}

impl VaultRef {
    /// A vault id derived from the display name, so the same logical vault
    /// connected on a second device under a different path lands on the same
    /// id (§35 criterion 2) without either device having to have seen the
    /// other's project file first.
    pub fn new(display_name: &str) -> Self {
        VaultRef {
            id: format!("vault_{}", crate::provider::content_hash(display_name.trim())),
            display_name: display_name.trim().to_string(),
        }
    }
}

/// One entity-to-document relationship.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeLink {
    pub link_id: String,
    /// The kind as the document says it. [`LinkKind`] rather than
    /// [`EntityKind`] so that a value a newer writer used survives a read and
    /// a write unchanged (`SAVEFILE_COMPAT.md` §13.3.3, §13.3.5) instead of
    /// failing the whole store.
    pub entity_kind: LinkKind,
    /// The entity's own id (`tid` for a settlement). See the module doc's
    /// stability table.
    pub entity_id: i64,
    /// The entity's name when the link was made — for re-binding a stale
    /// key, never for resolving one.
    pub entity_label: String,
    pub vault_id: String,
    pub relative_path: String,
    pub selection: Selection,
    /// Seconds since the epoch, as of the last import or refresh.
    #[serde(default)]
    pub source_modified: u64,
    #[serde(default)]
    pub source_hash: String,
    /// What was read from the vault. `None` means "linked but never
    /// imported" — a legitimate state (§27 distinguishes it from Cached).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported_text: Option<String>,
    /// The Cartalith-side working copy, present only once it diverges (§15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_text: Option<String>,
    /// The note's structured information, copied into Cartalith's own JSON —
    /// the owner's 2026-08-25 direction. Captured with `imported_text`, from
    /// the same read, under the same `source_hash`. See [`ImportedData`].
    ///
    /// Empty for a link written by a build before 2026-08-25; *Reload source*
    /// fills it. That is why it is `#[serde(default)]` rather than a
    /// format-version bump — an old sidecar loads and simply has no data yet.
    #[serde(default, skip_serializing_if = "ImportedData::is_empty")]
    pub imported_data: ImportedData,
}

impl KnowledgeLink {
    /// This link's `kind:id`, built from the **stored** kind text — so an
    /// unresolvable link still reports the key its writer meant
    /// (`river:2`), rather than one this build invented.
    pub fn entity_key(&self) -> String {
        format!("{}:{}", self.entity_kind.as_str(), self.entity_id)
    }

    /// The text the UI should show and the write-back should send: the
    /// working copy if there is one, otherwise what was imported.
    pub fn working_text(&self) -> &str {
        self.edited_text.as_deref().or(self.imported_text.as_deref()).unwrap_or("")
    }

    /// True when the working copy diverges from what was imported —
    /// includes the case of an edit with no import at all, which is still a
    /// change the user has made that write-back must not lose.
    pub fn has_local_changes(&self) -> bool {
        match (&self.edited_text, &self.imported_text) {
            (Some(e), Some(i)) => e != i,
            (Some(_), None) => true,
            _ => false,
        }
    }

    /// This link's state given what the provider currently reports.
    ///
    /// `current` is `None` when the vault is not bound on this device or the
    /// file is not there; the caller distinguishes those two because only it
    /// knows whether a binding exists.
    pub fn status(&self, bound: bool, current: Option<crate::provider::FileMeta>, current_hash: Option<&str>) -> LinkStatus {
        if !bound {
            return LinkStatus::Unbound;
        }
        let Some(meta) = current else {
            return if self.imported_text.is_some() { LinkStatus::Cached } else { LinkStatus::Missing };
        };
        // The hash is authoritative when both sides have one: a file touched
        // by a sync client has a new mtime and identical bytes, and calling
        // that "stale" would train the user to ignore the warning. The
        // timestamp is the fallback, which is §14's own ordering.
        let changed = match current_hash {
            Some(h) if !self.source_hash.is_empty() => h != self.source_hash,
            _ => meta.modified != self.source_modified,
        };
        if changed {
            return LinkStatus::Stale;
        }
        if self.has_local_changes() {
            return LinkStatus::LocalChanges;
        }
        LinkStatus::Connected
    }
}

/// Every vault reference and every link a project holds — §26's save-file
/// model, as its own JSON document.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkStore {
    #[serde(default)]
    pub vaults: Vec<VaultRef>,
    #[serde(default)]
    pub links: Vec<KnowledgeLink>,
    /// §21's map snapshots, keyed [`snapshot_key`] and valued with the
    /// image's path **relative to the vault root** — the same convention
    /// [`KnowledgeLink::relative_path`] uses and for the same reason (§5: a
    /// device path is not project data).
    ///
    /// Keyed by *entity*, not by link. A snapshot is a picture of a place and
    /// exists whether or not anyone has attached a note to it; a settlement
    /// with three notes has one immediate map, not three.
    ///
    /// `#[serde(default)]` plus `skip_serializing_if`, not a
    /// [`STORE_VERSION`] bump — the same call milestone 6 made for
    /// `imported_data`, and for the same reason: an older store simply has no
    /// snapshots yet, and a document with none writes no member at all rather
    /// than an empty object every reader then has to ignore.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub snapshots: BTreeMap<String, String>,
    /// What the user chose for each timeline found in a note
    /// (`CHRONOS_TIMELINE_DESIGN.md` §4.4, `SAVEFILE_COMPAT.md` 13.3 `timelines[]`).
    /// Additive: an older store has none and writes none, and an unknown member in
    /// an older reader is ignored -- the same arrangement as `snapshots`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timelines: Vec<crate::timelines::TimelineDecision>,
    /// Ruling HF: the world's timeline start year **only when the user set it** (`None` = follow the
    /// vault's lowest year). Additive, like `snapshots`: absent members are not written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tl_start: Option<i64>,
    /// Ruling HF: the world's timeline end year only when the user set it; see [`Self::tl_start`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tl_end: Option<i64>,
}

/// The key one entity's snapshot at one radius is filed under:
/// `settlement:42|local`.
///
/// `|` because [`entity_key`] already spends the `:` and a radius name is
/// lowercase ASCII — so the key splits unambiguously at the last `|` and
/// there is nothing to escape.
pub fn snapshot_key(entity_key: &str, radius: &str) -> String {
    format!("{entity_key}|{radius}")
}

/// The `version` written into the store, so a later format can recognise an
/// earlier one rather than mis-parsing it.
pub const STORE_VERSION: u32 = 1;

/// The store plus its format `version`, wired to serde with `#[serde(flatten)]`
/// so a [`LinkStore`]'s own members sit at the JSON document's top level
/// beside `version` rather than nested under a `store` key.
#[derive(Serialize, Deserialize)]
struct Envelope {
    version: u32,
    #[serde(flatten)]
    store: LinkStore,
}

impl LinkStore {
    /// Whether this store has nothing worth filing — the question a caller
    /// deciding *"do I write a `vault.json` into this archive at all?"* is
    /// actually asking.
    ///
    /// It exists because that caller was asking a narrower one, and it is
    /// **the gate `project_bridge.rs` uses as of `52666b9`** — the call site
    /// reads `if !self.vault.store.is_empty()`. Before that commit it read
    /// `!self.vault.store.links.is_empty()`, one member of a three-member
    /// store, and [`LinkStore::snapshots`] is keyed by **entity, not by
    /// link**: its own doc says a snapshot "exists whether or not anyone has
    /// attached a note to it", and `vault_bridge.rs`'s `vault_snapshot`
    /// requires no link to file one. A project whose only vault state was a
    /// generated map therefore had `links.is_empty() == true`, wrote no
    /// document, and lost the snapshot map on save — with no second copy
    /// anywhere, since `shell/vault_store.gd` stops writing the `store` half
    /// of the sidecar for exactly the sessions that have a project open.
    ///
    /// Three members, three ways to have something to say, so the predicate
    /// belongs to the store rather than to whichever caller last guessed at
    /// it. [`ImportedData::is_empty`] is the same shape one layer down.
    ///
    /// **A new member of [`LinkStore`] has to be added to this conjunction in
    /// the same change that adds it.** Nothing structural forces that — the
    /// gate asks this one function, so a member missing from here is a member
    /// that silently does not survive a save, which is precisely the defect
    /// above. `a_store_holding_only_a_snapshot_is_not_an_empty_store` asserts
    /// each member alone for that reason.
    ///
    /// Note what it costs to be right here: a store holding only a
    /// [`VaultRef`] is **not** empty, so connecting a vault and linking
    /// nothing does write a small document. That is §26's own save-file
    /// model — `markdownVault: {vaultId, displayName}` is listed there
    /// beside `knowledgeLinks` — and it is the portable half of the split in
    /// `vault_store.gd`'s header table, not the device binding, which is
    /// never in here (§5).
    pub fn is_empty(&self) -> bool {
        self.vaults.is_empty() && self.links.is_empty() && self.snapshots.is_empty() && self.timelines.is_empty()
            && self.tl_start.is_none()
            && self.tl_end.is_none()
    }

    /// The pretty-printed `vault.json` document: this store's own members
    /// beside the current [`STORE_VERSION`].
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&Envelope { version: STORE_VERSION, store: self.clone() })
            .expect("a LinkStore always serializes")
    }

    /// Reads a `vault.json` document back. An empty string is an empty
    /// store (the sidecar the shell creates before anything is linked),
    /// never a parse error.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        // An empty file is an empty store, not a parse failure -- the shell
        // creates the sidecar before anything has been linked.
        if s.trim().is_empty() {
            return Ok(LinkStore::default());
        }
        Ok(serde_json::from_str::<Envelope>(s)?.store)
    }

    /// The bound vault with this id, if any is registered.
    pub fn vault(&self, id: &str) -> Option<&VaultRef> {
        self.vaults.iter().find(|v| v.id == id)
    }

    /// The vault-relative path of one entity's snapshot at one radius, if one
    /// has been generated. `None` is the normal state and is what keeps the
    /// Map fields out of `export::offer`'s list until there is an image to
    /// point at — §20's "must not expose information that the entity does not
    /// possess", enforced by the data rather than by the panel.
    pub fn snapshot(&self, entity_key: &str, radius: &str) -> Option<&str> {
        self.snapshots.get(&snapshot_key(entity_key, radius)).map(String::as_str)
    }

    /// Files a freshly written snapshot. Overwrites, deliberately: a second
    /// snapshot at the same radius is a *newer picture of the same place*,
    /// and keeping the first would leave the note pointing at a stale map.
    pub fn set_snapshot(&mut self, entity_key: &str, radius: &str, rel: &str) {
        self.snapshots.insert(snapshot_key(entity_key, radius), rel.to_string());
    }

    /// Registers a vault, returning its id, and puts it **first**. Re-connecting a vault with the same
    /// display name is idempotent (one entry, the same id).
    ///
    /// First, because every reader that means "the vault in use" reads `vaults.first()` (`vault_info`'s name, the
    /// timeline decisions' vault id, the export heading). Pushed to the end, a vault connected while an earlier one
    /// was still registered (a device-local store remembers a folder that is gone) was never first: the vault window
    /// named the old vault over the new folder's address and the timeline scan asked the old, unbound one, so the
    /// "vault timelines new" badge never came until a relaunch (6T pass 2026-12-13, defects 5 and 6). Must never
    /// drop or duplicate an entry: links name their vault by id, so every registered vault stays.
    pub fn add_vault(&mut self, display_name: &str) -> String {
        let v = VaultRef::new(display_name);
        match self.vaults.iter().position(|e| e.id == v.id) {
            Some(i) => {
                let e = self.vaults.remove(i);
                self.vaults.insert(0, e);
            }
            None => self.vaults.insert(0, v.clone()),
        }
        v.id
    }

    /// Every link attached to one entity. Matches on the **resolved**
    /// [`EntityKind`], so a link whose stored kind is [`LinkKind::Unknown`]
    /// never matches — it is inert until re-bound, per [`LinkKind::known`].
    pub fn links_for(&self, kind: EntityKind, id: i64) -> Vec<&KnowledgeLink> {
        self.links.iter().filter(|l| l.entity_kind == kind && l.entity_id == id).collect()
    }

    /// Every link whose `entity_kind` is a value this build does not know.
    ///
    /// `SAVEFILE_COMPAT.md` §13.3.5 asks for three things of such a link and
    /// this crate does two of them structurally — it is **kept**
    /// ([`LinkStore::from_json`] no longer fails) and it is **written back
    /// byte-equivalent** ([`LinkKind::Unknown`] holds the text). The third is
    /// *"report it"*, and a report needs someone to report to, which a
    /// storage crate does not have. This is the list that someone reads:
    /// `cartalith_godot::vault_bridge`'s `vault_restore_state` warns from it,
    /// and `vault_all_links` already hands the raw
    /// [`KnowledgeLink::entity_kind`] text and [`KnowledgeLink::entity_label`]
    /// straight to the vault window's overview.
    ///
    /// Empty is the normal answer and the common one; a non-empty list means
    /// this project was last written by a build that knows a kind this one
    /// does not.
    pub fn unresolvable_links(&self) -> Vec<&KnowledgeLink> {
        self.links.iter().filter(|l| l.entity_kind.known().is_none()).collect()
    }

    /// The link with this id, by shared reference.
    pub fn get(&self, link_id: &str) -> Option<&KnowledgeLink> {
        self.links.iter().find(|l| l.link_id == link_id)
    }

    /// The link with this id, by mutable reference — used to update a
    /// link's working copy or imported data in place.
    pub fn get_mut(&mut self, link_id: &str) -> Option<&mut KnowledgeLink> {
        self.links.iter_mut().find(|l| l.link_id == link_id)
    }

    /// Adds a link, replacing any existing link from the same entity to the
    /// same file and selection — attaching the same section twice is a
    /// mis-click, not a second relationship.
    pub fn attach(&mut self, mut link: KnowledgeLink) -> String {
        // Drop the superseded link *before* minting, or `mint_id` collides
        // with the very link it is about to replace and re-attaching the same
        // section would walk the id up `_2`, `_3`, … on every click.
        self.links.retain(|l| {
            !(l.entity_kind == link.entity_kind
                && l.entity_id == link.entity_id
                && l.relative_path == link.relative_path
                && l.selection == link.selection)
        });
        if link.link_id.is_empty() {
            link.link_id = self.mint_id(&link);
        }
        let id = link.link_id.clone();
        self.links.push(link);
        id
    }

    /// Ruling EQ item 2: re-points every link of `kind` filed under `from` at
    /// `to`, so a note follows a label or icon that was moved (its identity is
    /// its cell). Returns how many links moved. Does nothing, and returns 0,
    /// when `from == to` or no link is filed under `from`. A link already
    /// filed under `to` for the same file and selection is superseded exactly
    /// as [`LinkStore::attach`] supersedes it.
    pub fn reassign_entity(&mut self, kind: EntityKind, from: i64, to: i64) -> usize {
        self.reassign_entities(kind, &BTreeMap::from([(from, to)]))
    }

    /// [`Self::reassign_entity`] for marks that all move at one moment (`moves`: from, to). All at once, because a mark can
    /// land where another stood: one after the other, the first one's notes would travel on with the second.
    pub fn reassign_entities(&mut self, kind: EntityKind, moves: &BTreeMap<i64, i64>) -> usize {
        let goes = |l: &KnowledgeLink| if l.entity_kind == kind { moves.get(&l.entity_id).copied().filter(|to| *to != l.entity_id) } else { None };
        let moving: Vec<(KnowledgeLink, i64)> = self.links.iter().filter_map(|l| Some((l.clone(), goes(l)?))).collect();
        self.links.retain(|l| goes(l).is_none());
        let n = moving.len();
        for (mut l, to) in moving {
            l.entity_id = to;
            // A fresh id is minted from the new coordinates, as for any attach.
            l.link_id.clear();
            self.attach(l);
        }
        n
    }

    /// Files everything that names a mark of `kind` under its new number, all at one moment (`moves`: from, to): its notes
    /// ([`Self::reassign_entities`]), map pictures, timeline choices, and the events imported on it. What names a mark that
    /// is not in `moves` stays as it is. For a turned map, where every mark gets another number (FX-08b).
    pub fn refile_marks(&mut self, events: &mut EventsDoc, kind: EntityKind, moves: &BTreeMap<i64, i64>) {
        self.reassign_entities(kind, moves);
        let refile = |key: String| {
            // `label:7|local` ([`snapshot_key`]): the radius stays.
            let (name, radius) = key.split_once('|')?;
            let id = name.strip_prefix(kind.as_str())?.strip_prefix(':')?.parse().ok()?;
            Some(snapshot_key(&entity_key(kind, *moves.get(&id)?), radius))
        };
        self.snapshots = std::mem::take(&mut self.snapshots).into_iter().map(|(k, v)| (refile(k.clone()).unwrap_or(k), v)).collect();
        let refile = |k: Option<&str>, id: &mut Option<i64>| {
            if k == Some(kind.as_str()) && let Some(to) = id.and_then(|i| moves.get(&i)) {
                *id = Some(*to);
            }
        };
        self.timelines.iter_mut().for_each(|d| refile(d.entity_kind.as_deref(), &mut d.entity_id));
        events.events.iter_mut().for_each(|e| refile(Some(&e.entity_kind), &mut e.entity_id));
    }

    /// Removes the link with this id. Returns whether anything was removed,
    /// so a caller can tell a stale id from a successful detach.
    pub fn detach(&mut self, link_id: &str) -> bool {
        let before = self.links.len();
        self.links.retain(|l| l.link_id != link_id);
        self.links.len() != before
    }

    /// A deterministic id from the link's own coordinates, with a counter
    /// suffix only if that collides. No RNG and no clock: two devices
    /// attaching the same section to the same settlement produce the same
    /// link id, which is what makes a project file mergeable by hand.
    fn mint_id(&self, link: &KnowledgeLink) -> String {
        let seed = format!(
            "{}:{}:{}:{}",
            link.entity_kind.as_str(),
            link.entity_id,
            link.relative_path,
            link.selection.label()
        );
        let base = format!("link_{}", crate::provider::content_hash(&seed));
        if self.get(&base).is_none() {
            return base;
        }
        (2..)
            .map(|n| format!("{base}_{n}"))
            .find(|c| self.get(c).is_none())
            .expect("an unbounded counter always finds a free id")
    }
}

/// Tests for the entity-kind/link-kind tolerance rules (§13.3.3, §13.3.5,
/// §13.3.6), the store's JSON round trip and `is_empty` gate, and the
/// snapshot map -- each checked against a real fixture this build's own
/// writer produced, not a hand-typed one, so a wire-shape change is caught
/// where it would actually bite a reader.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::FileMeta;

    /// Protects: Ruling HF's saved start/end: a user-set range survives `to_json`/`from_json` (so a world
    /// reopens with it), an unset side is absent from the document rather than `0`, and a store holding only a
    /// range is not "empty" (or `vault.json` would be dropped and the override with it).
    #[test]
    fn timeline_range_override_round_trips_and_is_omitted_when_unset() {
        let mut st = LinkStore::default();
        assert!(st.is_empty());
        st.tl_start = Some(4200);
        assert!(!st.is_empty());
        let json = st.to_json();
        assert!(json.contains("\"tl_start\": 4200") && !json.contains("tl_end"), "{json}");
        let back = LinkStore::from_json(&json).unwrap();
        assert_eq!((back.tl_start, back.tl_end), (Some(4200), None));
        assert!(LinkStore::default().to_json().find("tl_").is_none());
    }

    /// A settled fixture link (settlement, heading selection, one imported
    /// paragraph) that every test below starts from and mutates as needed.
    fn link() -> KnowledgeLink {
        KnowledgeLink {
            link_id: String::new(),
            entity_kind: EntityKind::Settlement.into(),
            entity_id: 42,
            entity_label: "Nareth".into(),
            vault_id: "vault_x".into(),
            relative_path: "Locations/Nareth.md".into(),
            selection: Selection::Heading { value: "The Old Quarter".into() },
            source_modified: 1000,
            source_hash: "aaaa".into(),
            imported_text: Some("## The Old Quarter\n\nNarrow streets.\n".into()),
            edited_text: None,
            imported_data: ImportedData::default(),
        }
    }

    /// Protects: (6T pass 2026-12-13, defects 5 and 6) the vault connected last is `vaults[0]`, the one every
    /// `first()` reader takes for the vault in use, whether it is new or was registered before, and re-connecting
    /// keeps one entry per vault. Before the fix a second vault was pushed behind a stale first one.
    #[test]
    fn the_vault_connected_last_is_first() {
        let mut s = LinkStore::default();
        let old = s.add_vault("CartalithScratchVault12");
        let new = s.add_vault("CartalithScratchVault13");
        assert_eq!(s.vaults[0].display_name, "CartalithScratchVault13");
        assert_eq!(s.vaults[0].id, new);
        assert_eq!(s.vaults.len(), 2, "the old vault stays registered: links name it by id");
        assert_eq!(s.add_vault("CartalithScratchVault12"), old);
        assert_eq!(s.vaults[0].display_name, "CartalithScratchVault12", "re-connecting an old vault puts it first again");
        assert_eq!(s.vaults.len(), 2, "re-connecting adds no second entry");
    }

    /// Protects: a store with a vault and a link round-trips through
    /// `to_json`/`from_json` unchanged, connecting the same vault twice is
    /// idempotent, and an empty document parses as an empty store.
    #[test]
    fn the_store_round_trips_through_json() {
        let mut s = LinkStore::default();
        let vid = s.add_vault("Elaris");
        assert_eq!(s.add_vault("Elaris"), vid, "re-connecting is idempotent");
        let mut l = link();
        l.vault_id = vid;
        let id = s.attach(l);
        let back = LinkStore::from_json(&s.to_json()).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.get(&id).unwrap().entity_key(), "settlement:42");
        assert_eq!(LinkStore::from_json("").unwrap(), LinkStore::default());
    }

    /// Protects: the snapshot map survives `to_json`/`from_json`, a second
    /// snapshot at the same radius overwrites rather than duplicating, a
    /// store with no snapshots writes **no member at all**, and a document
    /// written before this member existed still parses.
    ///
    /// Milestone 2's snapshots ride the store that milestone 3 puts in the
    /// project archive, so this asserts both halves at once: the map survives
    /// `to_json`/`from_json` (which is what `project_bridge.rs` writes into
    /// and reads out of `vault.json`), a store with no snapshots writes **no
    /// member at all** rather than an empty object, and a document written
    /// before this member existed still parses.
    #[test]
    fn snapshots_round_trip_and_an_older_store_without_them_still_parses() {
        let mut s = LinkStore::default();
        assert!(!s.to_json().contains("snapshots"), "an empty map writes no member");

        s.set_snapshot("settlement:42", "local", ".cartalith/maps/settlement_42_local.png");
        s.set_snapshot("continent:1", "regional", ".cartalith/maps/continent_1_regional.png");
        // A second snapshot at the same radius is a newer picture of the same
        // place, not a second entry.
        s.set_snapshot("settlement:42", "local", ".cartalith/maps/settlement_42_local_v2.png");
        assert_eq!(s.snapshots.len(), 2);

        let back = LinkStore::from_json(&s.to_json()).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.snapshot("settlement:42", "local"), Some(".cartalith/maps/settlement_42_local_v2.png"));
        assert_eq!(back.snapshot("settlement:42", "immediate"), None, "an ungenerated radius is absent, not empty");
        assert_eq!(back.snapshot("settlement:43", "local"), None);

        // An older store parses, and so does an empty one. The *installed
        // base* — a pre-snapshot document that actually has something in it —
        // is `LEGACY_STORE` and its own test below; two empty arrays would
        // pass whatever `from_json` did to the members.
        assert_eq!(LinkStore::from_json(r#"{"version":1,"vaults":[],"links":[]}"#).unwrap(), LinkStore::default());
    }

    /// A `vault.json` as a build before 2026-09-02 wrote it — `version`,
    /// `vaults`, `links`, and **no `snapshots` member**, because
    /// [`LinkStore::snapshots`] did not exist (`git show
    /// 2972689:…/links.rs`, where `LinkStore` is two fields).
    ///
    /// Verbatim `to_json` output, which is what makes it a fixture rather
    /// than a guess — `a_pre_snapshot_document_still_opens_and_still_resolves`
    /// re-derives it and asserts byte equality, so a change to the wire shape
    /// of any member fails there rather than silently rewriting the meaning of
    /// this string.
    const LEGACY_STORE: &str = r###"{
  "version": 1,
  "vaults": [
    {
      "id": "vault_f4dce017eb51232b",
      "display_name": "Elaris"
    }
  ],
  "links": [
    {
      "link_id": "link_7a79cb0395536f7e",
      "entity_kind": "settlement",
      "entity_id": 42,
      "entity_label": "Nareth",
      "vault_id": "vault_f4dce017eb51232b",
      "relative_path": "Locations/Nareth.md",
      "selection": {
        "type": "heading",
        "value": "The Old Quarter"
      },
      "source_modified": 1000,
      "source_hash": "aaaa",
      "imported_text": "## The Old Quarter\n\nNarrow streets.\n"
    }
  ]
}"###;

    /// Protects: `LEGACY_STORE` (no `snapshots` member) still opens, its link
    /// still resolves everything it resolved before, and re-saving it writes
    /// the identical bytes -- backward compatibility measured on the
    /// installed base rather than on a new save round-tripped against itself.
    ///
    /// The three things a person with a pre-milestone-2 project cares about,
    /// in order: the document still opens; every link in it still resolves
    /// exactly what it resolved (id, entity, vault, selection, imported text,
    /// status); and opening it does **not** silently rewrite its shape — an
    /// archive with no snapshots must still be written back with no
    /// `snapshots` member, or every old project gains a diff on first open.
    #[test]
    fn a_pre_snapshot_document_still_opens_and_still_resolves() {
        let old = LinkStore::from_json(LEGACY_STORE).expect("a pre-snapshot vault.json still opens");

        // Still resolves what it resolved.
        assert_eq!(old.vault("vault_f4dce017eb51232b").map(|v| v.display_name.as_str()), Some("Elaris"));
        let found = old.links_for(EntityKind::Settlement, 42);
        assert_eq!(found.len(), 1, "the one link in the document");
        let l = found[0];
        assert_eq!(l.link_id, "link_7a79cb0395536f7e");
        assert_eq!(l.entity_key(), "settlement:42");
        assert_eq!(l.vault_id, "vault_f4dce017eb51232b");
        assert_eq!(l.relative_path, "Locations/Nareth.md");
        assert_eq!(l.selection, Selection::Heading { value: "The Old Quarter".into() });
        assert_eq!(l.working_text(), "## The Old Quarter\n\nNarrow streets.\n");
        assert!(!l.has_local_changes());
        assert!(old.get("link_7a79cb0395536f7e").is_some());
        assert_eq!(
            l.status(true, Some(FileMeta { modified: 1000, len: 36 }), Some("aaaa")),
            LinkStatus::Connected,
            "an unchanged source is still Connected under the new store"
        );

        // The new member is absent, not empty-valued: nothing to show, and
        // `snapshot()` says so with `None` rather than an empty path.
        assert!(old.snapshots.is_empty());
        assert_eq!(old.snapshot("settlement:42", "local"), None);
        // ...and the document is worth writing, so opening and saving does
        // not drop it (`is_empty` gates that write).
        assert!(!old.is_empty());

        // Byte-identical both ways: this build re-derives the fixture, so the
        // fixture is what an older build wrote; and re-saving an opened
        // legacy project adds no member to its `vault.json`.
        let mut rebuilt = LinkStore::default();
        let vid = rebuilt.add_vault("Elaris");
        assert_eq!(vid, "vault_f4dce017eb51232b");
        let mut l = link();
        l.vault_id = vid;
        rebuilt.attach(l);
        assert_eq!(rebuilt.to_json(), LEGACY_STORE, "the wire shape of a snapshot-less store has not moved");
        assert_eq!(old.to_json(), LEGACY_STORE, "opening a legacy store and saving it writes the same bytes");
        assert!(!old.to_json().contains("snapshots"));
    }

    /// Protects: `LinkStore::is_empty` -- the predicate `project_bridge.rs`'s
    /// `vault.json` gate calls, wired at `52666b9`.
    ///
    /// Each of the three members is asserted **alone**, so dropping any one
    /// conjunct from [`LinkStore::is_empty`] turns exactly one case red. The
    /// snapshot-only case is the live one: it is the state a person reaches
    /// by generating a map for a settlement they have not linked a note to,
    /// and the superseded gate (`!store.links.is_empty()`) called it nothing
    /// to write and dropped the snapshot on save.
    #[test]
    fn a_store_holding_only_a_snapshot_is_not_an_empty_store() {
        assert!(LinkStore::default().is_empty(), "nothing filed is empty");

        let mut snap_only = LinkStore::default();
        snap_only.set_snapshot("settlement:42", "local", ".cartalith/maps/settlement_42_local.png");
        assert!(snap_only.links.is_empty(), "the superseded gate read this store as empty");
        assert!(!snap_only.is_empty(), "and a generated map is not nothing");

        let mut vault_only = LinkStore::default();
        vault_only.add_vault("Elaris");
        assert!(!vault_only.is_empty(), "a connected vault is §26's markdownVault member");

        let mut link_only = LinkStore::default();
        link_only.attach(link());
        assert!(!link_only.is_empty());

        // And the snapshot-only store survives the document it would be
        // written as, which is the whole point of writing it: a project saved
        // in this state and reopened still knows where its map is.
        let back = LinkStore::from_json(&snap_only.to_json()).expect("re-reads");
        assert_eq!(
            back.snapshot("settlement:42", "local"),
            Some(".cartalith/maps/settlement_42_local.png")
        );
        assert!(!back.is_empty());
    }

    /// Protects: attaching the same entity/file/selection twice replaces the
    /// existing link (same id, updated label) instead of duplicating it, and
    /// `detach` removes it exactly once.
    #[test]
    fn attaching_the_same_section_twice_replaces_rather_than_duplicates() {
        let mut s = LinkStore::default();
        let a = s.attach(link());
        let mut second = link();
        second.entity_label = "Nareth (renamed)".into();
        let b = s.attach(second);
        assert_eq!(a, b, "the id is a function of the link's own coordinates");
        assert_eq!(s.links.len(), 1);
        assert_eq!(s.links[0].entity_label, "Nareth (renamed)");
        assert!(s.detach(&a));
        assert!(!s.detach(&a));
    }

    /// Protects: two different selections of the same file to the same
    /// entity are two separate links, and `links_for` is scoped to the
    /// right entity kind and id.
    #[test]
    fn a_different_section_of_the_same_file_is_a_different_link() {
        let mut s = LinkStore::default();
        s.attach(link());
        let mut other = link();
        other.selection = Selection::WholeDocument;
        s.attach(other);
        assert_eq!(s.links_for(EntityKind::Settlement, 42).len(), 2);
        assert_eq!(s.links_for(EntityKind::Province, 42).len(), 0);
    }

    /// Protects: every `LinkStatus` §27 names, including that a matching
    /// hash outranks a changed timestamp (Connected, not Stale) and a
    /// changed hash outranks a local edit (Stale, not LocalChanges).
    #[test]
    fn status_covers_every_state_the_design_names() {
        let l = link();
        let same = FileMeta { modified: 1000, len: 40 };
        assert_eq!(l.status(false, Some(same), Some("aaaa")), LinkStatus::Unbound);
        assert_eq!(l.status(true, None, None), LinkStatus::Cached);
        let mut never_imported = link();
        never_imported.imported_text = None;
        assert_eq!(never_imported.status(true, None, None), LinkStatus::Missing);
        assert_eq!(l.status(true, Some(same), Some("aaaa")), LinkStatus::Connected);
        assert_eq!(l.status(true, Some(same), Some("bbbb")), LinkStatus::Stale);
        // A touched-but-identical file is Connected, not Stale -- the hash
        // outranks the timestamp when both are known.
        let touched = FileMeta { modified: 2000, len: 40 };
        assert_eq!(l.status(true, Some(touched), Some("aaaa")), LinkStatus::Connected);
        // With no hash on either side the timestamp decides.
        let mut no_hash = link();
        no_hash.source_hash = String::new();
        assert_eq!(no_hash.status(true, Some(touched), None), LinkStatus::Stale);

        let mut edited = link();
        edited.edited_text = Some("## The Old Quarter\n\nRebuilt.\n".into());
        assert!(edited.has_local_changes());
        assert_eq!(edited.status(true, Some(same), Some("aaaa")), LinkStatus::LocalChanges);
        assert_eq!(edited.status(true, Some(same), Some("bbbb")), LinkStatus::Stale, "a changed source outranks a local edit");
    }

    /// Protects: every `EntityKind` variant's wire name, both directions
    /// (`as_str` and `parse`), against literal strings rather than each
    /// other.
    ///
    /// Every variant's wire name, both directions.
    ///
    /// This loop covered **three of five** until 2026-09-06 — it was written
    /// when `EntityKind` had three variants and was not extended when
    /// `Faction` and `Culture` landed on 2026-08-25, so
    /// `EntityKind::Faction`'s `as_str`/`parse` pair was asserted **nowhere in
    /// the workspace** — `git grep 'parse("faction")' -- crates/` returned one
    /// hit, the arm itself, and `git grep 'Faction.as_str()' -- crates/`
    /// returned none. `vault_bridge.rs` covers culture in both directions and
    /// settlement/continent through `parse` only; faction, neither.
    ///
    /// The strings are **literals**, not `k.as_str()` compared against itself.
    /// The old form inverted `as_str` with `parse`, so it held under any
    /// *consistent* rename: renaming `"province"` to `"provinces"` in both
    /// arms together left it green, measured 2026-09-06, and the same mutant
    /// is red against the table below.
    #[test]
    fn entity_keys_and_kinds_round_trip() {
        // Derived from the definition, not from memory. Adding a variant to
        // `EntityKind` breaks the build at three exhaustive matches --
        // `template::suggested_path` in this crate, and
        // `cartalith_godot::vault_bridge`'s `entity_values` and `entity_cell`
        // -- so the compiler routes you to the resolution paths. Confirmed
        // again on 2026-09-06 by adding `Landmark`: `cargo build -p
        // cartalith-vault` named `template.rs`, and `cargo build -p
        // cartalith-godot` named those two and nothing else. It does not
        // route you here, nor to `export::FIELDS`' `kinds` arrays, which are
        // slices and accept a new variant silently: add both in the same
        // change, or the new kind's wire name goes unasserted the way
        // faction's did.
        let wire: &[(EntityKind, &str)] = &[
            (EntityKind::Settlement, "settlement"),
            (EntityKind::Province, "province"),
            (EntityKind::Continent, "continent"),
            (EntityKind::Faction, "faction"),
            (EntityKind::Culture, "culture"),
            (EntityKind::Landmark, "landmark"),
            (EntityKind::Label, "label"),
            (EntityKind::Icon, "icon"),
            (EntityKind::Poi, "poi"),
        ];
        for (k, s) in wire {
            assert_eq!(k.as_str(), *s, "as_str drifted from the wire name");
            assert_eq!(EntityKind::parse(s), Some(*k), "parse does not invert as_str");
        }
        // Ruling EW item 4 reversed CV-01: `poi` is a kind now (it was asserted `None` here until 2026-11-14), and
        // the spelling that is still not one is the variant's own `Debug` text.
        assert_eq!(EntityKind::parse("Poi"), None, "only the wire spelling parses");
        assert_eq!(EntityKind::parse("region"), None, "a region label is still not a ported concept");
        // This assertion used to read `parse("landmark") == None`, with the
        // comment *"owner ruling 13 asks for one, and ruling 10's
        // persistence -- the stable id it would be keyed by -- is not
        // built."* Both halves are now false: `Landmark::key()` landed
        // 2026-09-06 and `LandmarksDoc.results` persists the run, so the
        // decline that sentence recorded no longer holds and the row above
        // replaces it.
        assert_eq!(EntityKind::parse("Settlement"), None, "the wire name is lowercase");
        assert_eq!(entity_key(EntityKind::Continent, 2), "continent:2");
        assert_eq!(entity_key(EntityKind::Faction, 1), "faction:1");
    }
    /// Protects: [`landmark_entity_id`]'s two properties, against
    /// **literals**: the
    /// exact value for a known key, and the 52-bit width `SAVEFILE_COMPAT.md`
    /// §14.1 requires.
    ///
    /// The literals are the point. `assert!(id < 1 << LANDMARK_ID_HEX_DIGITS * 4)`
    /// would hold for every value of the constant; these do not. Mutation,
    /// measured 2026-09-06:
    ///
    /// * `13` -> `12`: the exact-value assertions go red, and so does the
    ///   "at least one key reaches past 2^48" floor.
    /// * `13` -> `14`: the exact-value assertions go red, and so does the
    ///   `< 2^52` ceiling, which is §14.1's rule itself.
    #[test]
    fn a_landmark_id_is_fifty_two_bits_of_its_key() {
        // FNV-1a of "waterfall@120,64" is bfad749b8f506f12; the id is its
        // first thirteen hex digits, 0xbfad749b8f506.
        assert_eq!(landmark_entity_id("waterfall@120,64"), 3_372_027_305_587_974);
        assert_eq!(landmark_entity_id("peak@0,0"), 1_703_234_371_990_620);
        // One cell over is a different id -- the key is the whole identity.
        assert_ne!(landmark_entity_id("waterfall@120,64"), landmark_entity_id("waterfall@120,65"));
        assert_ne!(landmark_entity_id("waterfall@120,64"), landmark_entity_id("peak@120,64"));

        // §14.1's ceiling, and a floor that fails if the id is narrowed.
        let keys = ["waterfall@120,64", "peak@0,0", "mine@7,7", "harbour@4095,4095", ""];
        for k in keys {
            let id = landmark_entity_id(k);
            assert!(id > 0, "{k}: an id is positive");
            assert!(id < 4_503_599_627_370_496, "{k}: 2^52, one bit under §14.1's 2^53");
        }
        assert!(
            keys.iter().any(|k| landmark_entity_id(k) >= 281_474_976_710_656),
            "at least one key reaches past 2^48, so shrinking the digit count is not free"
        );

        // And the entity key the Markdown block carries.
        assert_eq!(
            entity_key(EntityKind::Landmark, landmark_entity_id("waterfall@120,64")),
            "landmark:3372027305587974"
        );
    }

    /// Protects: owner ruling 13's round trip: a landmark link is written, read back
    /// and written again **byte for byte**, and the store it travelled in is
    /// unchanged.
    ///
    /// Byte-identity rather than `==` on the struct, because
    /// `SAVEFILE_COMPAT.md` §13.3.5's closing rule is about the *file*: "a
    /// reader that cannot use a link keeps it, reports it, and writes it back
    /// byte-equivalent."
    #[test]
    fn a_landmark_link_round_trips_byte_for_byte() {
        let mut s = LinkStore::default();
        let vid = s.add_vault("Elaris");
        let id = landmark_entity_id("waterfall@120,64");
        let link_id = s.attach(KnowledgeLink {
            link_id: String::new(),
            entity_kind: EntityKind::Landmark.into(),
            entity_id: id,
            entity_label: "Waterfall (120, 64)".into(),
            vault_id: vid,
            relative_path: "Landmarks/Waterfall (120, 64).md".into(),
            selection: Selection::Heading { value: "Cultural Significance".into() },
            source_modified: 1700,
            source_hash: "abc".into(),
            imported_text: Some("## Cultural Significance\n\nThe falls are sung of.\n".into()),
            edited_text: None,
            imported_data: ImportedData::default(),
        });
        // A snapshot is keyed by the entity key, and a landmark is in
        // `export::PLACED`, so it can have one.
        s.set_snapshot(&entity_key(EntityKind::Landmark, id), "local", ".cartalith/maps/lm.png");

        let first = s.to_json();
        let back = LinkStore::from_json(&first).expect("a landmark link parses");
        assert_eq!(back, s);
        assert_eq!(back.to_json(), first, "a second write is byte-identical");

        let l = back.get(&link_id).expect("the link survives the trip");
        assert_eq!(l.entity_kind, EntityKind::Landmark);
        assert_eq!(l.entity_id, id);
        assert_eq!(l.entity_key(), "landmark:3372027305587974");
        assert_eq!(back.links_for(EntityKind::Landmark, id).len(), 1);
        // Addressed by kind as well as by id: the same number under another
        // kind is a different entity.
        assert!(back.links_for(EntityKind::Settlement, id).is_empty());
        assert_eq!(
            back.snapshot(&entity_key(EntityKind::Landmark, id), "local"),
            Some(".cartalith/maps/lm.png")
        );
        // The wire really says `landmark`, not a serde default.
        assert!(first.contains("\"entity_kind\": \"landmark\""), "{first}");
    }

    /// Protects: Ruling EQ item 2: a label's and an icon's ids against
    /// **literals** (FNV-1a 64 of the key, first 13 hex digits, computed
    /// independently of this crate), that the key text is `label@x,y` with
    /// Rust's shortest `f64` form (an integral value drops its `.0`), that a
    /// label and an icon in one cell do not share an id, and that the new
    /// kinds' wire names round-trip.
    #[test]
    fn a_label_and_an_icon_are_filed_by_their_cell() {
        assert_eq!(label_key(12.5, 40.0), "label@12.5,40");
        assert_eq!(icon_key(7.0, 9.25), "icon@7,9.25");
        assert_eq!(label_entity_id(12.5, 40.0), 2_895_414_627_777_334);
        assert_eq!(label_entity_id(12.5, 41.0), 2_895_414_359_341_878);
        assert_eq!(icon_entity_id(12.5, 40.0), 3_974_666_430_238_492);
        assert_eq!(icon_entity_id(7.0, 9.25), 3_864_475_331_504_343);
        assert_ne!(label_entity_id(12.5, 40.0), icon_entity_id(12.5, 40.0));
        assert_eq!(EntityKind::parse("label"), Some(EntityKind::Label));
        assert_eq!(EntityKind::parse("icon"), Some(EntityKind::Icon));
        assert_eq!(EntityKind::Label.as_str(), "label");
        assert_eq!(EntityKind::Icon.as_str(), "icon");
    }

    /// A link row of `kind` to note `path` in vault `vid` with a fixed label, an empty link id (the store issues it) and the other fields at defaults.
    fn link_for(kind: EntityKind, id: i64, vid: &str, path: &str) -> KnowledgeLink {
        KnowledgeLink {
            link_id: String::new(),
            entity_kind: kind.into(),
            entity_id: id,
            entity_label: "A label".into(),
            vault_id: vid.into(),
            relative_path: path.into(),
            selection: Selection::WholeDocument,
            source_modified: 1,
            source_hash: "h".into(),
            imported_text: None,
            edited_text: None,
            imported_data: ImportedData::default(),
        }
    }

    /// Protects: Ruling EQ item 2's compatibility rule: a store with no label
    /// or icon link (an old vault) re-serialises byte for byte; a label link
    /// round-trips byte for byte and says `label` on the wire; and
    /// `reassign_entity` moves a note with its label (the link is found under
    /// the new id and not the old, other kinds under the same number are not
    /// touched, and a no-op reports 0).
    #[test]
    fn label_links_round_trip_and_follow_a_move() {
        let mut old = LinkStore::default();
        let vid = old.add_vault("Elaris");
        old.attach(link_for(EntityKind::Landmark, 5, &vid, "Landmarks/a.md"));
        let before = old.to_json();
        assert_eq!(LinkStore::from_json(&before).unwrap().to_json(), before, "an old vault is unchanged");
        assert!(!before.contains("\"label\""), "premise: no label link in the old document");

        let mut s = old.clone();
        let from = label_entity_id(12.5, 40.0);
        s.attach(link_for(EntityKind::Label, from, &vid, "Labels/Old Town.md"));
        let other = s.attach(link_for(EntityKind::Settlement, from, &vid, "Settlements/x.md"));
        let json = s.to_json();
        assert!(json.contains("\"entity_kind\": \"label\""), "{json}");
        assert_eq!(LinkStore::from_json(&json).unwrap().to_json(), json, "byte for byte");

        let to = label_entity_id(13.0, 41.0);
        assert_eq!(s.reassign_entity(EntityKind::Label, from, to), 1);
        assert!(s.links_for(EntityKind::Label, from).is_empty(), "no longer under the old cell");
        let moved = s.links_for(EntityKind::Label, to);
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].relative_path, "Labels/Old Town.md");
        assert_eq!(moved[0].entity_id, to);
        assert!(s.get(&other).is_some(), "a settlement filed under the same number is not touched");
        assert_eq!(s.reassign_entity(EntityKind::Label, from, to), 0, "nothing left under the old id");
        assert_eq!(s.reassign_entity(EntityKind::Label, to, to), 0, "same id is a no-op");
    }

    /// Protects: everything filed under a mark's number follows it when all marks move at once: a mark that lands where
    /// another stood takes only its own along. Other kinds under the same number stay.
    #[test]
    fn what_is_filed_under_a_mark_follows_it() {
        let mut store = LinkStore::default();
        for (key, rel) in [("label:1", "a.png"), ("label:2", "b.png"), ("settlement:1", "c.png")] {
            store.set_snapshot(key, "local", rel);
        }
        let decision = |kind: &str, id: i64| {
            serde_json::from_value(serde_json::json!({"vault_id": "v", "relative_path": "N.md", "form": "chronos", "ordinal": 0,
                "block_hash": "h", "decision": "link", "entity_kind": kind, "entity_id": id})).expect("a decision")
        };
        store.timelines = vec![decision("label", 1), decision("settlement", 1), decision("label", 9)];
        store.refile_marks(&mut EventsDoc::default(), EntityKind::Label, &BTreeMap::from([(1, 2), (2, 3)]));
        let kept: Vec<(&str, &str)> = store.snapshots.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(kept, vec![("label:2|local", "a.png"), ("label:3|local", "b.png"), ("settlement:1|local", "c.png")]);
        assert_eq!(store.timelines.iter().map(|d| d.entity_id).collect::<Vec<_>>(), vec![Some(2), Some(1), Some(9)]);
    }

    /// Protects: Ruling EW item 4 (CL-11): a `poi` link says `poi` on the wire and round-trips byte for byte; a store with
    /// no POI link (every older vault) re-serialises unchanged; and the link is addressed by the POI's STORED id, so
    /// nothing re-points it when the POI moves (`reassign_entity` is never needed, unlike a label or an icon), while a link
    /// for a POI that is gone stays in the store (an absent entity, never a deletion).
    #[test]
    fn a_poi_link_is_filed_by_its_stored_id_and_survives_a_move() {
        let mut old = LinkStore::default();
        let vid = old.add_vault("Elaris");
        old.attach(link_for(EntityKind::Landmark, 5, &vid, "Landmarks/a.md"));
        let before = old.to_json();
        assert_eq!(LinkStore::from_json(&before).unwrap().to_json(), before, "an old vault is unchanged");
        assert!(!before.contains("\"poi\""), "premise: no POI link in the old document");

        let mut s = old.clone();
        s.attach(link_for(EntityKind::Poi, 4, &vid, "Pins/Gilded Mug.md"));
        // The same number under another kind is a different entity.
        s.attach(link_for(EntityKind::Settlement, 4, &vid, "Settlements/x.md"));
        let json = s.to_json();
        assert!(json.contains("\"entity_kind\": \"poi\""), "{json}");
        assert_eq!(LinkStore::from_json(&json).unwrap().to_json(), json, "byte for byte");
        let found = s.links_for(EntityKind::Poi, 4);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].relative_path, "Pins/Gilded Mug.md");
        assert!(s.links_for(EntityKind::Poi, 5).is_empty(), "another POI's id has no link");
        // A POI that was deleted: nothing here removes its link.
        assert_eq!(LinkStore::from_json(&json).unwrap().links_for(EntityKind::Poi, 4).len(), 1);
    }

    /// Protects: **non-destruction.** Owner ruling 13's second requirement: a note for
    /// a landmark that is no longer generated is an *absent entity*, and
    /// nothing in this crate may turn that into a deletion.
    ///
    /// The resolution half of it -- that a surviving landmark still resolves
    /// after a re-run moves the others -- is `cartalith_godot::vault_bridge`'s
    /// `a_landmark_note_survives_a_rerun_that_moves_the_others`, because the
    /// walk over a `Vec<Landmark>` lives there. This is the storage half:
    /// whatever the resolver answers, the link is still in the file.
    #[test]
    fn a_landmark_link_survives_its_landmark_going_away() {
        let mut s = LinkStore::default();
        let vid = s.add_vault("Elaris");
        let gone = landmark_entity_id("waterfall@120,64");
        let kept = landmark_entity_id("peak@8,9");
        for (id, label, rel) in [
            (gone, "Waterfall (120, 64)", "Landmarks/Waterfall.md"),
            (kept, "Peak (8, 9)", "Landmarks/Peak.md"),
        ] {
            s.attach(KnowledgeLink {
                link_id: String::new(),
                entity_kind: EntityKind::Landmark.into(),
                entity_id: id,
                entity_label: label.into(),
                vault_id: vid.clone(),
                relative_path: rel.into(),
                selection: Selection::WholeDocument,
                source_modified: 1,
                source_hash: "h".into(),
                imported_text: Some("body\n".into()),
                edited_text: None,
                imported_data: ImportedData::default(),
            });
        }
        let before = s.to_json();

        // The world is regenerated and the waterfall is not placed again.
        // Nothing calls anything: there is no "prune links whose entity is
        // gone" path, and this asserts that absence rather than describing
        // it. `git grep -n "retain" -- crates/cartalith-vault/src/links.rs`
        // returns two code hits on 2026-09-06 (plus this comment), both
        // inside `attach`/`detach`,
        // which are the two acts a user performs on purpose.
        let after = LinkStore::from_json(&before).expect("re-opens");
        assert_eq!(after.to_json(), before, "opening and saving changes no byte");
        assert_eq!(after.links.len(), 2, "the unresolvable link is kept");
        let orphan = after.links_for(EntityKind::Landmark, gone);
        assert_eq!(orphan.len(), 1);
        // §13.3.5: what a person needs in order to re-bind by hand.
        assert_eq!(orphan[0].entity_label, "Waterfall (120, 64)");
        assert_eq!(orphan[0].working_text(), "body\n", "and their imported copy is still readable");
        // Detaching is still the only thing that removes one, and it removes
        // exactly one.
        let orphan_id = orphan[0].link_id.clone();
        let mut s2 = after.clone();
        assert!(s2.detach(&orphan_id));
        assert_eq!(s2.links.len(), 1);
        assert_eq!(s2.links_for(EntityKind::Landmark, kept).len(), 1);
    }

    /// A two-link `vault.json` **this build wrote**, with one link's
    /// `entity_kind` doctored from `"settlement"` to `"river"` -- the exact
    /// reproduction a verifier ran on 2026-09-06, and the shape of what a
    /// newer writer would leave behind.
    ///
    /// It is a real store rather than a hand-typed one:
    /// `a_newer_writers_entity_kind_costs_neither_the_link_nor_the_store`
    /// re-derives every byte of it from `to_json()` and `str::replace`, so the
    /// fixture cannot drift away from what the writer actually produces. Both
    /// links are ordinary settlements as far as *this* build's writer is
    /// concerned; only the doctored token makes the second one unreadable,
    /// which is precisely how the defect reaches a user.
    const NEWER_STORE: &str = r###"{
  "version": 1,
  "vaults": [
    {
      "id": "vault_f4dce017eb51232b",
      "display_name": "Elaris"
    }
  ],
  "links": [
    {
      "link_id": "link_7a79cb0395536f7e",
      "entity_kind": "settlement",
      "entity_id": 42,
      "entity_label": "Nareth",
      "vault_id": "vault_f4dce017eb51232b",
      "relative_path": "Locations/Nareth.md",
      "selection": {
        "type": "heading",
        "value": "The Old Quarter"
      },
      "source_modified": 1000,
      "source_hash": "aaaa",
      "imported_text": "## The Old Quarter\n\nNarrow streets.\n"
    },
    {
      "link_id": "link_68069fb4c0443c4c",
      "entity_kind": "river",
      "entity_id": 7,
      "entity_label": "The Silverflow",
      "vault_id": "vault_f4dce017eb51232b",
      "relative_path": "Rivers/The Silverflow.md",
      "selection": {
        "type": "whole_document"
      },
      "source_modified": 1200,
      "source_hash": "bbbb",
      "imported_text": "The Silverflow runs south.\n"
    }
  ]
}"###;

    /// Protects: `SAVEFILE_COMPAT.md` §13.3.3's MUST, and §13.3.5's
    /// disposition for it.
    ///
    /// Before 2026-09-06 an `entity_kind` outside the six failed that link,
    /// which failed [`LinkStore::from_json`] with *"unknown variant `river`,
    /// expected one of `settlement`, `province`, `continent`, `faction`,
    /// `culture`, `landmark`"* -- **taking the valid settlement link with
    /// it**, and `project_open` warned and opened the project with no
    /// knowledge layer at all. §13.3.6's fix one member down had been in
    /// since 2026-08-26; this member never got it.
    ///
    /// Four claims, in the order §13.3.5 makes them:
    ///
    /// 1. The store parses, and the link this build **can** read is untouched.
    /// 2. The one it cannot is **kept**, with the label and the prose a person
    ///    needs to re-bind it by hand.
    /// 3. It is **inert**: it matches no [`LinkStore::links_for`] query for any
    ///    kind this build knows, so nothing binds a note to an entity on a
    ///    guess. [`LinkStore::unresolvable_links`] is where it *is* visible.
    /// 4. It is written back **byte for byte**, so a project opened in an
    ///    older build and re-saved does not lose links that build never
    ///    understood. That is the whole reason the choice is preserve rather
    ///    than drop, and it is the assertion that fails if anyone changes it.
    #[test]
    fn a_newer_writers_entity_kind_costs_neither_the_link_nor_the_store() {
        // The fixture is this build's own output with one token changed --
        // derived here rather than trusted, so it stays a real store.
        let mut written = LinkStore::default();
        let vid = written.add_vault("Elaris");
        let mut a = link();
        a.vault_id = vid.clone();
        written.attach(a);
        written.attach(KnowledgeLink {
            link_id: String::new(),
            entity_kind: EntityKind::Settlement.into(),
            entity_id: 7,
            entity_label: "The Silverflow".into(),
            vault_id: vid,
            relative_path: "Rivers/The Silverflow.md".into(),
            selection: Selection::WholeDocument,
            source_modified: 1200,
            source_hash: "bbbb".into(),
            imported_text: Some("The Silverflow runs south.\n".into()),
            edited_text: None,
            imported_data: ImportedData::default(),
        });
        assert_eq!(
            written.to_json().replace(
                "\"entity_kind\": \"settlement\",\n      \"entity_id\": 7",
                "\"entity_kind\": \"river\",\n      \"entity_id\": 7"
            ),
            NEWER_STORE,
            "the fixture is what this build's writer produces, with one token doctored"
        );

        // 1. It parses at all -- this is the assertion that was red.
        let store = LinkStore::from_json(NEWER_STORE)
            .expect("an entity_kind from a newer writer must not fail the store");
        assert_eq!(store.links.len(), 2, "both links survive");
        assert_eq!(store.vaults.len(), 1);

        // ...and the readable link is exactly what it was.
        let known = store.links_for(EntityKind::Settlement, 42);
        assert_eq!(known.len(), 1, "the valid settlement link is not collateral damage");
        assert_eq!(known[0].link_id, "link_7a79cb0395536f7e");
        assert_eq!(known[0].entity_key(), "settlement:42");
        assert_eq!(known[0].working_text(), "## The Old Quarter\n\nNarrow streets.\n");
        assert_eq!(known[0].selection, Selection::Heading { value: "The Old Quarter".into() });

        // 2. The unreadable one is kept whole, not dropped and not guessed
        //    into a kind this build happens to have.
        let odd = store.get("link_68069fb4c0443c4c").expect("the unrecognised kind keeps its link");
        assert_eq!(odd.entity_kind, LinkKind::Unknown("river".to_string()));
        assert_eq!(odd.entity_kind.known(), None);
        assert_eq!(odd.entity_kind.as_str(), "river", "the wire text is held verbatim");
        assert_eq!(odd.entity_label, "The Silverflow", "§13.3.5: what a person re-binds by");
        assert_eq!(odd.entity_key(), "river:7", "the key its writer meant, not one we invented");
        assert_eq!(odd.working_text(), "The Silverflow runs south.\n");

        // 3. Inert: it answers no query for any kind this build knows, and it
        //    is not silently equal to the first variant either.
        for k in [
            EntityKind::Settlement,
            EntityKind::Province,
            EntityKind::Continent,
            EntityKind::Faction,
            EntityKind::Culture,
            EntityKind::Landmark,
            EntityKind::Label,
            EntityKind::Icon,
            EntityKind::Poi,
        ] {
            assert!(
                store.links_for(k, 7).is_empty(),
                "an unresolvable kind must not resolve as {}",
                k.as_str()
            );
            assert_ne!(odd.entity_kind, k, "LinkKind::Unknown equals no EntityKind");
        }
        // Where it *is* visible, which is how §13.3.5's "report it" is met.
        let flagged = store.unresolvable_links();
        assert_eq!(flagged.len(), 1);
        assert_eq!(flagged[0].link_id, "link_68069fb4c0443c4c");
        assert_eq!(flagged[0].entity_kind.as_str(), "river");

        // 4. Byte for byte, both directions. This is the assertion that makes
        //    preserve-but-inert different from drop: re-saving in this build
        //    hands the newer build back its own link, unchanged.
        assert_eq!(store.to_json(), NEWER_STORE, "opening and saving changes no byte");
        let again = LinkStore::from_json(&store.to_json()).expect("re-reads");
        assert_eq!(again, store);
        assert!(store.to_json().contains("\"entity_kind\": \"river\""), "the text is echoed, not swallowed");
        // A dropped link would have made this write shorter; it does not.
        assert_eq!(again.links.len(), 2);
        assert!(!store.is_empty(), "and the store is still worth writing");
    }

    /// Protects: the boundary of the tolerance above, stated rather than
    /// left to be discovered: §13.3.3 types `entity_kind` as a **string** MUST, so a
    /// non-string one is a malformed document rather than a newer one and is
    /// still a parse failure. Absent is not "unrecognised" either.
    ///
    /// Asserted so that a later widening is a deliberate change to this test
    /// and not a silent one.
    #[test]
    fn a_non_string_entity_kind_is_still_malformed() {
        for bad in ["7", "null", r#"{"kind":"river"}"#] {
            let json = format!(
                r#"{{"version":1,"vaults":[],"links":[
                    {{"link_id":"a","vault_id":"v","relative_path":"a.md","entity_kind":{bad},
                     "entity_id":1,"entity_label":"Nareth","selection":{{"type":"whole_document"}}}}]}}"#
            );
            assert!(LinkStore::from_json(&json).is_err(), "{bad} is not a kind name");
        }
        // ...and a missing member is the same: the field has no `default`.
        let absent = r#"{"version":1,"vaults":[],"links":[
            {"link_id":"a","vault_id":"v","relative_path":"a.md",
             "entity_id":1,"entity_label":"Nareth","selection":{"type":"whole_document"}}]}"#;
        assert!(LinkStore::from_json(absent).is_err());
    }

    /// Protects: `SAVEFILE_COMPAT.md` §13.3.6, and the reason it is a MUST.
    ///
    /// Before 2026-08-26 an unrecognised `selection.type` failed that link,
    /// which failed `from_json`, which made `project_open`'s `if let Ok(..)`
    /// skip the vault entirely. One selection shape from a newer writer cost
    /// **every link in the project**, silently, on open. KV-04's exact shape
    /// one layer up.
    #[test]
    fn an_unrecognised_selection_costs_neither_the_link_nor_the_store() {
        let json = r#"{"version":1,"vaults":[],"links":[
            {"link_id":"a","vault_id":"v","relative_path":"a.md","entity_kind":"settlement",
             "entity_id":1,"entity_label":"Nareth","selection":{"type":"whole_document"}},
            {"link_id":"b","vault_id":"v","relative_path":"b.md","entity_kind":"settlement",
             "entity_id":2,"entity_label":"Eldra","selection":{"type":"text_range","from":10,"to":20}},
            {"link_id":"c","vault_id":"v","relative_path":"c.md","entity_kind":"settlement",
             "entity_id":3,"entity_label":"Farsahspan","selection":{"type":"heading","value":"History"}}
        ]}"#;
        let store = LinkStore::from_json(json).expect("a newer writer's selection must not fail the store");
        assert_eq!(store.links.len(), 3, "every link survives, including the unrecognised one");
        // The unrecognised one is READ AS whole_document, per §13.3.6 -- not
        // dropped, and not guessed into a heading.
        assert_eq!(store.links[1].selection, Selection::WholeDocument);
        // The two this build does know are untouched.
        assert_eq!(store.links[0].selection, Selection::WholeDocument);
        assert_eq!(store.links[2].selection, Selection::Heading { value: "History".to_string() });

        // And what it writes back is what it understood -- no invented type
        // string escapes into a file another reader has to cope with.
        let round = LinkStore::from_json(&store.to_json()).expect("re-reads");
        assert_eq!(round.links.len(), 3);
        assert!(!store.to_json().contains("text_range"), "the shape we could not read is not echoed back");

        // A `heading` missing its value is a heading selecting nothing, which
        // resolves to nothing -- still not a reason to lose the link.
        let partial = r#"{"version":1,"vaults":[],"links":[
            {"link_id":"d","vault_id":"v","relative_path":"d.md","entity_kind":"faction",
             "entity_id":1,"entity_label":"House Vare","selection":{"type":"heading"}}]}"#;
        let store = LinkStore::from_json(partial).expect("still parses");
        assert_eq!(store.links[0].selection, Selection::Heading { value: String::new() });
    }
}
