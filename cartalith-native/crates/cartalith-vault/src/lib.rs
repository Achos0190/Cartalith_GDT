//! Markdown Vault integration — the engine half.
//!
//! `MARKDOWN_VAULT_SCOPE.md` is this crate's scope document and
//! `MARKDOWN_VAULT_INTEGRATION.md` is the owner-supplied design it implements.
//! This is a **new feature, not a port**: nothing in `reference/Cartalith Gen1
//! v2.10.html` does any of it, so it sits outside `DECISIONS.md` §7d's parity
//! contract entirely and there is no golden fixture to match. What replaces
//! golden parity here is the round-trip discipline the tests enforce
//! throughout: *a write that changes nothing must produce a byte-identical
//! document, and a write that changes one section must leave every other byte
//! alone.*
//!
//! ## The modules
//!
//! | Module | Owns |
//! |---|---|
//! | [`markdown`] | Section spans, section replacement, author-template field lines |
//! | [`block`] | The machine-owned `CARTALITH:BEGIN/END` block (§23, §24) |
//! | [`chronos`] | Authored dated events from a note's ` ```chronos ` blocks (SP-3, Ruling AM) |
//! | [`links`] | [`links::KnowledgeLink`], [`links::LinkStore`], the six status states (§11, §26, §27) |
//! | [`private`] | The ONE "is this note private?" rule both LLM features share (Ruling DP) |
//! | [`provider`] | The desktop filesystem vault (§6), path containment, atomic writes, moves |
//! | [`export`] | The exportable-field registry and the block renderer (§19, §20) |
//! | [`backlinks`] | The persisted backlink index, broken links, orphans and mention candidates (VA-01) |
//! | [`template`] | Obsidian's template folder and placeholders (Ruling BF) |
//! | [`notelinks`] | Link syntax, the one link resolver, the shortest link, rename planning |
//! | [`noteedit`] | The editor's helpers: headings, tasks, tags, word count, unlinked mentions |
//! | [`frontmatter`] | Aliases, and setting or removing one property without moving another byte |
//! | [`suggest`] | Ranking `[[` suggestions |
//!
//! [`VaultSession`] is the one type that puts them together, and the only one
//! `cartalith-godot`'s `vault_bridge.rs` needs to hold. The last four were
//! added for the note editor (`VAULT_EDITOR_PROPOSAL.md` §6, allowed by the
//! owner on 2026-10-31); they are pure functions over a note's text, and the
//! editor's changed text still goes back to disk only through
//! [`VaultSession::write_file`]'s hash guard.
//!
//! ## The V1 promise, stated once
//!
//! §17: *"All writes to the Markdown Vault are explicit user actions… Reading
//! can be automatic/on-demand. Writing cannot."* Every read method on
//! [`VaultSession`] is safe to call from a panel rebuild. Every write method
//! takes an `expect_hash` argument, which the caller can only have obtained
//! from a preview of the current file — so a source that changed between the
//! preview and the confirmation cannot be overwritten (§16 step 3).
//!
//! ## Obsidian's syntax, exactly (Ruling BF)
//!
//! The owner's 2026-08-18 clarification made the target a generic Markdown
//! vault, and this section used to say there was no wikilink generation, no
//! block reference and no vault-config read. Ruling BF (2026-09-27) replaced
//! that for syntax: *Obsidian's own syntax and structure, exactly, with no
//! Cartalith variant.* So [`template`] reads `.obsidian/templates.json`, and
//! the editor's helpers read and write `[[wikilinks]]`, `![[embeds]]`,
//! `#^block` references, tags, tasks and properties as Obsidian does. Still
//! not here: an `obsidian://` scheme. An Obsidian construct this crate does
//! not understand is preserved as opaque bytes, which is §10's actual
//! requirement.

pub mod backlinks;
pub mod block;
pub mod chronos;
pub mod embed;
pub mod export;
pub mod frontmatter;
pub mod gif;
pub mod links;
pub mod markdown;
pub mod noteedit;
pub mod notelinks;
pub mod private;
pub mod provider;
pub mod suggest;
pub mod timelines;
pub mod template;
mod textscan;

pub use backlinks::{Backlink, BacklinkIndex, LinkForm, RefreshStats, excerpt};
pub use block::{BlockAction, BlockError};
pub use links::{EntityKind, ImportedData, KnowledgeLink, LinkKind, LinkStatus, LinkStore, Selection, VaultRef};
pub use markdown::{FieldFill, FieldOutcome, Section, SectionError};
pub use provider::{FileMeta, FsVault, VaultError, VaultProvider};
pub use template::Template;

/// Why an operation refused. Every variant maps to something §32 requires be
/// handled explicitly, and none of them has a destructive fallback.
#[derive(Debug)]
pub enum Error {
    /// No vault is bound on this device (§27 "Unbound").
    NotBound,
    NoSuchLink(String),
    Vault(VaultError),
    Section(SectionError),
    Block(BlockError),
    /// §16 step 3: the file on disk is not the file the preview was taken
    /// from. Carries both hashes so the UI can say so precisely.
    SourceChanged { expected: String, actual: String },
    /// The link has no imported or edited text to write back.
    NothingToWrite,
    /// `create_from_template` will not write over a note that already
    /// exists (`GUI_GAP_REGISTER.md` VA-02). Creating a file is safe
    /// precisely because it cannot destroy one.
    AlreadyExists(String),
    /// An authored event that cannot be written as a Chronos line that reads
    /// back identically ([`chronos::to_line`]'s reason).
    InvalidEvent(String),
    /// A rename refused before anything was planned or written
    /// ([`notelinks::RenameError`] says which rule).
    Rename(notelinks::RenameError),
    /// The vault holds more notes than [`LIST_CAP`], so a rename could not
    /// see every link to the note and would leave some silently broken; it
    /// refuses instead. Carries the cap.
    TooManyNotes(usize),
}

impl Error {
    /// A short machine-readable class for a refused whole-file write, so a UI can offer the right
    /// choices without parsing prose (VE-4): `"conflict"` (the file changed outside Cartalith),
    /// `"missing"` (the note is gone), `"readonly"`, `"unavailable"` (no vault bound, or its folder
    /// is gone), `"exists"`, or `"io"` for anything else. Never `""`: an unclassified error is
    /// `"io"`, so a caller never has to guess what an empty string means.
    pub fn write_kind(&self) -> &'static str {
        use std::io::ErrorKind;
        match self {
            Error::SourceChanged { .. } => "conflict",
            Error::NotBound | Error::Vault(VaultError::RootUnavailable(_)) => "unavailable",
            Error::AlreadyExists(_) => "exists",
            Error::Vault(VaultError::Io(e)) => match e.kind() {
                ErrorKind::NotFound => "missing",
                ErrorKind::PermissionDenied => "readonly",
                _ => "io",
            },
            _ => "io",
        }
    }
}

impl std::fmt::Display for Error {
    /// A one-line, user-facing message per variant -- what a panel shows
    /// when an operation refuses rather than the `Debug` form.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotBound => write!(f, "no Markdown vault is connected on this device"),
            Error::NoSuchLink(id) => write!(f, "no such link: {id}"),
            Error::Vault(e) => write!(f, "{e}"),
            Error::Section(e) => write!(f, "{e}"),
            Error::Block(e) => write!(f, "{e}"),
            Error::SourceChanged { .. } => write!(
                f,
                "the source file changed since this preview was taken; re-open it and check before writing"
            ),
            Error::NothingToWrite => write!(f, "nothing has been imported for this link yet"),
            Error::AlreadyExists(p) => write!(f, "\"{p}\" already exists -- attach to it instead of creating it"),
            Error::InvalidEvent(why) => write!(f, "{why}"),
            Error::Rename(e) => write!(f, "{e}"),
            Error::TooManyNotes(cap) => write!(
                f,
                "this vault holds more than {cap} notes, so Cartalith cannot check every link before a rename; rename it in Obsidian instead"
            ),
        }
    }
}

impl std::error::Error for Error {}

impl From<VaultError> for Error {
    /// Wraps a filesystem-vault error so `?` composes across the crate
    /// boundary without the caller matching on the lower-level type.
    fn from(e: VaultError) -> Self {
        Error::Vault(e)
    }
}
impl From<SectionError> for Error {
    /// Wraps a section-parsing/replacement error the same way.
    fn from(e: SectionError) -> Self {
        Error::Section(e)
    }
}
impl From<BlockError> for Error {
    /// Wraps a `CARTALITH:` block error the same way.
    fn from(e: BlockError) -> Self {
        Error::Block(e)
    }
}
impl From<notelinks::RenameError> for Error {
    /// Wraps a rename refusal the same way.
    fn from(e: notelinks::RenameError) -> Self {
        Error::Rename(e)
    }
}

/// What a field-fill preview carries: the document as it would be, the hash
/// of the source it was computed from, and one `(template field, outcome)`
/// row per field considered — which is the part the user has to see before
/// confirming, since "skipped, you had already filled it" is the answer as
/// often as "written".
pub type FieldFillPreview = (String, String, Vec<(String, FieldOutcome)>);

/// The bound on any single vault walk, shared by browsing, the backlink
/// refresh, [`VaultSession::search`] and the retrieval index
/// (`cartalith-knowledge`) so §31's "do not load the entire vault" is one
/// number rather than four.
///
/// **12 000, raised from 2 000 on 2026-10-26** (owner answer K9,
/// `RAG_KNOWLEDGE_BASE_RESEARCH.md` s.10: the owner's vault holds "roughly 2 000
/// to 10 000 notes", and 2 000 silently truncated the top of that range). A
/// labelled judgement, not an engine limit: headroom above the stated maximum.
/// The cold-build time and memory at 2 000, 5 000 and 10 000 notes are measured
/// in `docs/evidence/rag-2026-10-26/REPORT.md`. Shell call sites that pass an
/// explicit `2000` (`vault_window.gd`) still cap those screens at 2 000; the
/// Rust defaults (`vault_list_files`, `vault_refresh_backlinks` with a
/// non-positive limit) follow this constant.
pub const LIST_CAP: usize = 12_000;

/// One tag of the vault and the notes carrying it ([`VaultSession::tag_index`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagEntry {
    /// The tag without its `#`, as first spelled.
    pub tag: String,
    /// The notes (vault-relative paths, listing order) that carry it, each once.
    pub notes: Vec<String>,
}

/// What [`VaultSession::tag_index`] found, and how much of the vault it looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagIndex {
    /// Most-used first, then by name.
    pub tags: Vec<TagEntry>,
    /// Notes actually opened.
    pub scanned: usize,
    /// Notes the vault lists (up to [`LIST_CAP`]); `scanned < total` means the index is partial.
    pub total: usize,
}

// ---------------------------------------------------------------- searching

/// One note a search matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub rel: String,
    /// The query is in this note's **path**. A certain match, found without
    /// opening the file.
    pub in_name: bool,
    /// One line of context around the first occurrence in the body, or `""`
    /// for a name-only hit.
    pub excerpt: String,
}

/// What [`VaultSession::search`] found, and what it was able to look at.
///
/// `indexed` is the field a caller must not skip. Content search runs off the
/// backlink index's word fingerprints, so with no index there is no content
/// search — and *"nothing in the vault says this"* and *"I did not look"* are
/// opposite statements to put in front of a person. The same distinction
/// [`BacklinkIndex::is_built`] already forces on every other reader.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchResults {
    pub hits: Vec<SearchHit>,
    /// Whether the body of any note could be searched at all.
    pub indexed: bool,
    /// How many notes were actually opened. Zero for a pure name search.
    pub scanned: usize,
    /// `limit` or `max_reads` cut the answer short, so there may be more.
    pub truncated: bool,
}

/// Which confirmation dialogs the user has said *"don't ask me again"* to.
///
/// The owner's 2026-08-25 direction: *"it's an explicit action with a prompt
/// confirmation (the prompt should have an option to confirm always)"*.
///
/// ## What "always" may and may not skip
///
/// It suppresses **the dialog**, never the guard. Every write still takes an
/// `expect_hash` obtained from a preview computed moments earlier, so a note
/// edited between the two still refuses. Removing the prompt removes a
/// keystroke; it cannot remove the thing that stops Cartalith overwriting
/// somebody's evening's work. A caller with a preference set must therefore
/// still call the preview — it is where the hash comes from — and simply not
/// show it.
///
/// ## Three flags, not one
///
/// Replacing a section the user just typed, regenerating a machine-owned
/// block, and writing into the author's own template lines are three
/// different risks, and one switch that turned off all three would be a
/// worse offer than three that are each obviously scoped. `always_field_fill`
/// in particular sits against `MARKDOWN_VAULT_INTEGRATION.md`'s own header
/// (*"offered and explicitly confirmed, never silent"*); it is honoured
/// because the owner asked for it, and it is safe because
/// [`FieldFill::OnlyIfEmpty`] still refuses an occupied field whether anyone
/// is watching or not. The reconciliation is recorded in
/// `MARKDOWN_VAULT_SCOPE.md` milestone 6 rather than left implicit.
///
/// ## Device state, not project data
///
/// Kept off [`LinkStore`] deliberately. The store is portable project data
/// (§5) and one person's "stop asking me" must not travel into another
/// person's copy of a project. This follows the split
/// [`BacklinkIndex`] already established: its own JSON, its own file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WritePrefs {
    /// Skip the confirmation on *Insert updated section into source*.
    #[serde(default)]
    pub always_section: bool,
    /// Skip the confirmation on *Write Cartalith block*.
    #[serde(default)]
    pub always_block: bool,
    /// Skip the confirmation on *Fill the note's own fields*.
    #[serde(default)]
    pub always_field_fill: bool,
}

impl WritePrefs {
    /// The three names a UI passes: `"section"`, `"block"`, `"field_fill"`.
    /// An unknown name is `false` and setting one returns `false`, never a
    /// default — a typo must not silently disarm a confirmation.
    pub fn get(&self, path: &str) -> bool {
        match path {
            "section" => self.always_section,
            "block" => self.always_block,
            "field_fill" => self.always_field_fill,
            _ => false,
        }
    }

    /// The mirror of [`WritePrefs::get`]: sets one of the three named
    /// preferences and returns whether the name was recognised.
    pub fn set(&mut self, path: &str, value: bool) -> bool {
        match path {
            "section" => self.always_section = value,
            "block" => self.always_block = value,
            "field_fill" => self.always_field_fill = value,
            _ => return false,
        }
        true
    }

    /// The device-local sidecar this is saved as. Never fails outwardly: a
    /// serialisation error (which `WritePrefs`'s own shape cannot actually
    /// produce) falls back to `"{}"` rather than losing the write.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// An empty or blank document is the default (ask every time), which is
    /// the safe direction to fail in.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        if s.trim().is_empty() {
            return Ok(WritePrefs::default());
        }
        serde_json::from_str(s)
    }
}

/// What renaming one note would do, from [`VaultSession::rename_preview`]:
/// the plan, and the hash that lets [`VaultSession::rename`] refuse when
/// anything the plan read has changed since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenamePreview {
    pub plan: notelinks::RenamePlan,
    /// One hash over the rename and every note it would write (the note
    /// itself, and each note whose links change), as read for this preview.
    /// Hand it to [`VaultSession::rename`] unchanged.
    pub hash: String,
    /// Notes opened to build the plan: the note itself and each note whose
    /// indexed links a rename could change.
    pub read: usize,
    /// Notes that could not be opened, by the index refresh or by this
    /// preview, and so were not checked for links. A count to show, never
    /// assumed to be zero.
    pub unreadable: usize,
    /// Entity links ([`KnowledgeLink`]) to the note, which will follow it.
    pub knowledge_links: usize,
}

/// What [`VaultSession::migrate_pins_folder`] did (Ruling IN item 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinsMigration {
    /// No `Points of interest` folder holding notes, and no link naming one: nothing to do, nothing said.
    NotNeeded,
    /// The folder was renamed to `Pins`: how many notes moved, how many entity links followed, and how many notes' link
    /// rewrites failed (each of those is left as it was, still naming the old path).
    Moved { notes: usize, relinked: usize, failed: usize },
    /// Both folders hold notes: left exactly as they are.
    BothExist,
    /// Only the links were stale (the folder was renamed elsewhere): this many were re-pointed. No file changed.
    Relinked(usize),
    /// The vault refused; the reason, for the status line.
    Skipped(String),
}

impl PinsMigration {
    /// The sentence the vault window shows; `""` for [`Self::NotNeeded`] (no "nothing happened" noise).
    pub fn status_text(&self) -> String {
        let (old, new) = (template::POI_FOLDER_OLD, template::POI_FOLDER);
        match self {
            Self::NotNeeded => String::new(),
            Self::Moved { notes, relinked, failed } => {
                let mut s = format!("The folder \"{old}\" was renamed to \"{new}\" ({notes} note(s), {relinked} link(s) followed).");
                if *failed > 0 {
                    s.push_str(&format!(" {failed} note(s) could not have their links rewritten and still name the old path."));
                }
                s
            }
            Self::BothExist => format!("This vault has both \"{old}\" and \"{new}\" folders, so both were left as they are. Merge them by hand to use one."),
            Self::Relinked(n) => format!("{n} link(s) to \"{old}\" notes were re-pointed at \"{new}\" (the folder was already renamed)."),
            Self::Skipped(why) => format!("The folder \"{old}\" was not renamed to \"{new}\": {why}"),
        }
    }
}

/// What [`VaultSession::rename`] did. The note itself has moved whenever
/// this is returned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenameOutcome {
    /// The note's new path.
    pub to: String,
    /// Each note whose links were rewritten, by its path after the rename,
    /// with how many links changed in it.
    pub written: Vec<(String, usize)>,
    /// Each note whose links could not be rewritten after the move, by its
    /// path after the rename, with why. Its links still name the old path.
    pub failed: Vec<(String, String)>,
    /// Entity links re-pointed at the new path.
    pub relinked: usize,
}

/// The hash [`VaultSession::rename`] compares with its preview's: the
/// rename itself, then the path and content hash of every note it would
/// write — the note and each note whose links change — as read for the plan
/// (`files` is in path order, so the hash is too).
fn rename_guard(old: &str, new: &str, files: &[(String, String)], plan: &notelinks::RenamePlan) -> String {
    let mut s = format!("{old}\n{new}\n");
    for (path, text) in files {
        if plan.moves.iter().any(|(o, _)| o == path) || plan.files.iter().any(|f| &f.path == path) {
            s.push_str(path);
            s.push('\t');
            s.push_str(&provider::content_hash(text));
            s.push('\n');
        }
    }
    provider::content_hash(&s)
}

/// A project's links plus, when this device has one, the binding that makes
/// them readable.
///
/// The split is §5's: [`LinkStore`] is portable project data, `binding` is a
/// device-local path this type never writes into the store. Opening a project
/// on a machine that has never seen the vault yields a session with links and
/// no binding — every link reports [`LinkStatus::Unbound`], every read
/// refuses, and the map still works (§27's requirement that Cartalith remain
/// usable without the vault).
pub struct VaultSession {
    pub store: LinkStore,
    /// `Box<dyn VaultProvider>` rather than `FsVault` directly — this is the
    /// seam `provider`'s module doc describes: a Storage-Access-Framework
    /// provider built in a different crate binds here exactly the way
    /// [`FsVault`] does, through [`VaultSession::connect_provider`].
    binding: Option<Box<dyn VaultProvider>>,
    /// `GUI_GAP_REGISTER.md` **VA-01**'s reverse index. Built only when asked
    /// for, invalidated per file by `(modified, len)`, and persisted beside
    /// the link store rather than inside it -- see
    /// [`backlinks`](crate::backlinks)' module doc for why that is not the
    /// "second store to keep in step" the register warned about.
    ///
    /// Empty until [`VaultSession::refresh_backlinks`] runs. Every reader
    /// below distinguishes "not built" from "nothing found", because on
    /// screen those are opposite statements.
    pub backlinks: BacklinkIndex,
    /// The user's *"don't ask me again"* choices. Device state — see
    /// [`WritePrefs`] for why it is not in `store`.
    pub prefs: WritePrefs,
    /// The events imported onto the map's timeline (`CHRONOS_TIMELINE_DESIGN.md` §5, CT-5): the
    /// payload of `history/events.json`. World state like `store.links` -- cleared with it when a
    /// world is replaced -- and kept beside the link store because every row names a vault note.
    /// An import **never edits the note** it read.
    pub events: timelines::EventsDoc,
    /// What the last [`Self::migrate_pins_folder`] has to say to the user (`""` when it had nothing to do). Device state like
    /// the binding: never saved. [`Self::pins_status`] reads it for the vault window.
    pins_status: String,
}

impl Default for VaultSession {
    /// Delegates to [`VaultSession::new`] so the two never drift apart.
    fn default() -> Self {
        Self::new()
    }
}

impl VaultSession {
    /// An unbound session with an empty store — the state a brand-new
    /// project starts in.
    pub fn new() -> Self {
        VaultSession {
            store: LinkStore::default(),
            binding: None,
            backlinks: BacklinkIndex::new(),
            prefs: WritePrefs::default(),
            events: timelines::EventsDoc::default(),
            pins_status: String::new(),
        }
    }

    /// Rebuilds a session's [`LinkStore`] from a saved `vault.json` document.
    /// The binding, backlink index and write prefs are device-local and
    /// never come from the project file, so they start fresh here exactly as
    /// they do in [`VaultSession::new`].
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        Ok(VaultSession {
            store: LinkStore::from_json(s)?,
            binding: None,
            backlinks: BacklinkIndex::new(),
            prefs: WritePrefs::default(),
            events: timelines::EventsDoc::default(),
            pins_status: String::new(),
        })
    }

    /// Scans up to `max_reads` notes of the bound vault starting at note number `offset` for
    /// timelines (CT-3, [`timelines::scan`]). Returns the scan and the **next offset** (`None` when
    /// the whole list is covered), so a vault of thousands is walked over several calls rather than
    /// one stall. Reads only; writes nothing, ever.
    pub fn scan_timelines(&self, offset: usize, max_reads: usize) -> Result<(timelines::Scan, Option<usize>), Error> {
        let all = self.list(usize::MAX)?;
        let slice: Vec<String> = all.iter().skip(offset).take(max_reads).cloned().collect();
        let got = timelines::scan(&slice, max_reads, |p| self.read(p).ok());
        let end = offset + slice.len();
        Ok((got, if end < all.len() { Some(end) } else { None }))
    }

    /// The store's own JSON — what a project saves into `vault.json`.
    pub fn to_json(&self) -> String {
        self.store.to_json()
    }

    /// Binds a directory on this device and registers the vault in the store,
    /// returning its `vaultId`. `display_name` defaults to the directory's
    /// own name, which is what a user calls their vault.
    pub fn connect(&mut self, root: &str, display_name: Option<&str>) -> Result<String, Error> {
        let vault = FsVault::new(root);
        if !vault.available() {
            return Err(Error::Vault(VaultError::RootUnavailable(vault.root().to_path_buf())));
        }
        let name = display_name
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                vault
                    .root()
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Vault".to_string())
            });
        let id = self.store.add_vault(&name);
        self.binding = Some(Box::new(vault));
        self.migrate_pins_folder();
        Ok(id)
    }

    /// Binds an already-constructed provider under a device-chosen display
    /// name, exactly as [`Self::connect`] does for a filesystem path — the
    /// extension point a platform integration this crate cannot itself
    /// implement uses (`provider`'s module doc: a Storage-Access-Framework
    /// vault is `cartalith-godot`'s to build, not this crate's).
    ///
    /// Refuses a provider that reports itself unavailable, for the same
    /// reason `connect` refuses a missing directory: a binding that cannot
    /// be reached the moment it is registered will not become reachable a
    /// moment later either, and registering it anyway would hand back a
    /// `vault_id` for a vault every subsequent read reports as
    /// [`Error::NotBound`] — worse than refusing up front, because it looks
    /// like it worked.
    pub fn connect_provider(
        &mut self,
        provider: Box<dyn VaultProvider>,
        display_name: Option<&str>,
    ) -> Result<String, Error> {
        if !provider.available() {
            return Err(Error::Vault(VaultError::Io(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                format!("\"{}\" is not reachable", provider.describe()),
            ))));
        }
        let name = display_name
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| provider.describe());
        let id = self.store.add_vault(&name);
        self.binding = Some(provider);
        self.migrate_pins_folder();
        Ok(id)
    }

    /// Ruling IN item 4 (owner, 2026-11-30): the pins' folder is `Pins`, not `Points of interest`. Run by [`Self::connect`] and
    /// [`Self::connect_provider`], so every way a vault is opened (picker, restore at launch, Android grant) passes through it.
    ///
    /// - The old folder holds notes and no `Pins` folder does: one [`Self::folder_rename`] (never a merge, never an overwrite; it
    ///   moves the folder first, rewrites the links other notes hold to it, and re-points this store's links), under its own
    ///   preview hash, so a note that changed in the instant between the plan and the write is left alone and listed.
    /// - Both hold notes: **neither is touched**; [`Self::pins_status`] says so.
    /// - Only `Pins` holds notes but this store's links still name the old paths (the vault was migrated on another device first):
    ///   the links are re-pointed where the `Pins` note exists. Nothing on disk changes.
    /// - A rename the vault refuses (a provider that cannot move folders, a name taken by an empty folder): left as it was, and
    ///   [`Self::pins_status`] carries the reason. Never retried in a loop, never deletes anything.
    ///
    /// Reads the vault's note list once, so a vault with no old folder pays one listing.
    pub fn migrate_pins_folder(&mut self) -> PinsMigration {
        let got = self.migrate_pins_inner();
        self.pins_status = got.status_text();
        got
    }

    /// The user-facing sentence for the last migration, or `""` when there was nothing to say.
    pub fn pins_status(&self) -> &str {
        &self.pins_status
    }

    /// The migration itself, without the status sentence ([`VaultSession::migrate_pins_folder`] sets that). Lists the vault's notes once and compares
    /// the old and new pins folders: only the old holds notes, the folder is renamed with its links rewritten (a refusal is [`PinsMigration::Skipped`]);
    /// both hold notes, nothing is touched; neither, only stale entity links are re-pointed. Never deletes a note, and an unlistable or unbound vault is
    /// [`PinsMigration::NotNeeded`], not an error.
    fn migrate_pins_inner(&mut self) -> PinsMigration {
        let (old, new) = (template::POI_FOLDER_OLD, template::POI_FOLDER);
        let Ok(paths) = self.bound().and_then(|v| Ok(v.list_markdown(LIST_CAP)?)) else {
            return PinsMigration::NotNeeded;
        };
        // Case-insensitive on the folder only: Windows and macOS treat `pins` and `Pins` as one folder.
        let under = |dir: &str, p: &str| p.get(..dir.len()).is_some_and(|h| h.eq_ignore_ascii_case(dir)) && p[dir.len()..].starts_with('/');
        let (has_old, has_new) = (paths.iter().any(|p| under(old, p)), paths.iter().any(|p| under(new, p)));
        match (has_old, has_new) {
            (true, true) => PinsMigration::BothExist,
            (true, false) => match self.folder_rename_preview(old, new).and_then(|p| self.folder_rename(old, new, &p.hash).map(|o| (p, o))) {
                Ok((p, o)) => PinsMigration::Moved { notes: p.plan.moves.len(), relinked: o.relinked, failed: o.failed.len() },
                Err(e) => PinsMigration::Skipped(e.to_string()),
            },
            (false, _) => {
                let mut n = 0;
                for l in self.store.links.iter_mut() {
                    let Some(rest) = l.relative_path.strip_prefix(&format!("{old}/")) else { continue };
                    let to = format!("{new}/{rest}");
                    if paths.contains(&to) {
                        l.relative_path = to;
                        n += 1;
                    }
                }
                if n > 0 { PinsMigration::Relinked(n) } else { PinsMigration::NotNeeded }
            }
        }
    }

    /// Unbinds this device's provider. The store and its links are
    /// untouched — every link now reports [`LinkStatus::Unbound`] rather
    /// than being removed (§27: Cartalith stays usable without the vault).
    pub fn disconnect(&mut self) {
        self.binding = None;
    }

    /// True when a provider is bound and currently reports itself reachable.
    pub fn is_bound(&self) -> bool {
        self.binding.as_deref().is_some_and(|v| v.available())
    }

    /// The bound provider, if any — for a caller that wants to inspect it
    /// directly rather than go through the read/write methods below.
    pub fn vault(&self) -> Option<&dyn VaultProvider> {
        self.binding.as_deref()
    }

    /// The bound, currently-available provider, or [`Error::NotBound`] —
    /// the single gate every read/write method below goes through so that
    /// "no vault" and "vault stopped answering" are handled identically.
    fn bound(&self) -> Result<&dyn VaultProvider, Error> {
        self.binding.as_deref().filter(|v| v.available()).ok_or(Error::NotBound)
    }

    /// Markdown files in the bound vault (§9, bounded — see
    /// [`FsVault::list_markdown`]).
    pub fn list(&self, limit: usize) -> Result<Vec<String>, Error> {
        Ok(self.bound()?.list_markdown(limit)?)
    }

    /// One file's whole text from the bound vault.
    pub fn read(&self, rel: &str) -> Result<String, Error> {
        Ok(self.bound()?.read(rel)?)
    }

    /// The whole file's raw text and its current content hash, in one read —
    /// the browse panel's edit path for a note that has no link and so no
    /// working copy of its own. The caller edits `text` directly and hands
    /// `hash` back to [`Self::write_file`] unchanged; there is no import step
    /// here the way [`Self::attach`] has one, because there is no link to
    /// hold the result.
    pub fn read_for_edit(&self, rel: &str) -> Result<(String, String), Error> {
        let text = self.bound()?.read(rel)?;
        let hash = provider::content_hash(&text);
        Ok((text, hash))
    }

    /// A whole-file write for a note that is not attached to any entity —
    /// the browse panel's simpler cousin of [`Self::write_section`]: no
    /// section splice, no link to update. Same `expect_hash` contract:
    /// `expect_hash` must be the hash [`Self::read_for_edit`] returned, and a
    /// file that changed since then refuses with [`Error::SourceChanged`]
    /// and writes nothing. Returns the hash of what was just written, so the
    /// caller can guard its next write without an extra read.
    pub fn write_file(&self, rel: &str, text: &str, expect_hash: &str) -> Result<String, Error> {
        let v = self.bound()?;
        let actual = provider::content_hash(&v.read(rel)?);
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        // VE-4: an unchanged note is not written. The guard has just proved the file holds exactly
        // the text the caller read, so a write of that same text would only move the file's
        // modification time (waking every sync tool and editor watching the folder) for no change.
        // Compared by hash, the same 64-bit FNV the guard uses.
        let new_hash = provider::content_hash(text);
        if new_hash == actual {
            return Ok(new_hash);
        }
        v.write(rel, text)?;
        Ok(new_hash)
    }

    /// Creates a note that does not exist yet, atomically (the provider's own write). VE-4's two
    /// callers: **Keep both** (the user's text saved beside the version that won) and **Recreate**
    /// (the note was deleted outside Cartalith). Refuses with [`Error::AlreadyExists`] rather than
    /// overwriting, so it cannot destroy a note any more than [`Self::create_from_template`] can.
    pub fn create_file(&self, rel: &str, text: &str) -> Result<String, Error> {
        let v = self.bound()?;
        if v.exists(rel) {
            return Err(Error::AlreadyExists(rel.to_string()));
        }
        v.write(rel, text)?;
        Ok(provider::content_hash(text))
    }

    /// Writes a **generated** file (Ruling GT, L3: `_cartalith/Consolidated timeline.md`): creates it if
    /// it is missing, rewrites it if it exists **and `is_ours(existing)` says Cartalith generated it**, and
    /// otherwise leaves it byte-for-byte alone and returns `Ok(false)`. The refusal is a result, not an
    /// error, because it is an answer the caller must show ("a note of yours already has that name"),
    /// never a failure to retry. This is the one function that may replace a file without the user having
    /// edited it, so the ownership test is its caller's explicit argument and not a default.
    pub fn write_generated(&self, rel: &str, text: &str, is_ours: impl Fn(&str) -> bool) -> Result<bool, Error> {
        let v = self.bound()?;
        if !v.exists(rel) {
            self.create_file(rel, text)?;
            return Ok(true);
        }
        let (existing, hash) = self.read_for_edit(rel)?;
        if !is_ours(&existing) {
            return Ok(false);
        }
        self.write_file(rel, text, &hash)?;
        Ok(true)
    }

    // ---------------------------------------------------- backlinks (VA-01)

    /// Bring the backlink index up to date, reading only the notes whose
    /// `(modified, len)` moved since the last refresh.
    ///
    /// The only thing that ever writes the index. There is no watcher and no
    /// background pass — a person presses **Refresh**, and this is what that
    /// does.
    pub fn refresh_backlinks(&mut self, limit: usize) -> Result<RefreshStats, Error> {
        let vault = self.binding.as_deref().filter(|v| v.available()).ok_or(Error::NotBound)?;
        Ok(self.backlinks.refresh(vault, limit)?)
    }

    /// Throw the index away so the next refresh re-reads everything —
    /// **Rebuild**.
    pub fn rebuild_backlinks(&mut self) {
        self.backlinks.clear();
    }

    // ------------------------------------------------------- tags (VE-5)

    /// Every tag in the vault and the notes that carry it, for the editor's Tags index: a tag is read
    /// by [`noteedit::tags`] (frontmatter `tags` and inline `#tag`, code and links skipped), tags are
    /// grouped case-insensitively (Obsidian's rule; the first spelling met is shown), a note is listed
    /// once per tag however often it says it, and the result is most-used first, then by name.
    ///
    /// **Bounded and honest, as [`Self::search`] is:** it opens at most `max_reads` notes (the listing
    /// itself is capped at [`LIST_CAP`]) and says how many it opened ([`TagIndex::scanned`]) of how many
    /// exist ([`TagIndex::total`]), so the caller can say "scanned 300 of 1 200" and never present a
    /// partial count as the whole. Notes that cannot be read are skipped and not counted as scanned.
    pub fn tag_index(&self, max_reads: usize) -> Result<TagIndex, Error> {
        let paths = self.list(LIST_CAP)?;
        let total = paths.len();
        let mut scanned = 0usize;
        let mut groups: Vec<(String, TagEntry)> = Vec::new();
        for rel in paths.iter().take(max_reads) {
            let Ok(text) = self.read(rel) else { continue };
            scanned += 1;
            for t in noteedit::tags(&text) {
                let key = t.tag.to_lowercase();
                let i = match groups.iter().position(|(k, _)| *k == key) {
                    Some(i) => i,
                    None => {
                        groups.push((key, TagEntry { tag: t.tag.clone(), notes: Vec::new() }));
                        groups.len() - 1
                    }
                };
                if !groups[i].1.notes.contains(rel) {
                    groups[i].1.notes.push(rel.clone());
                }
            }
        }
        let mut tags: Vec<TagEntry> = groups.into_iter().map(|(_, e)| e).collect();
        tags.sort_by(|a, b| b.notes.len().cmp(&a.notes.len()).then_with(|| a.tag.to_lowercase().cmp(&b.tag.to_lowercase())));
        Ok(TagIndex { tags, scanned, total })
    }

    // ------------------------------------------- links and rename (VE-6)

    /// Which note `target`, written in the note at `source`, names — by
    /// [`notelinks::Resolver`], the resolver the backlink index uses, over
    /// the bound vault's notes as listed now. No file is opened.
    pub fn resolve_link(&self, source: &str, target: &str) -> Result<notelinks::Resolution, Error> {
        let paths = self.list(LIST_CAP)?;
        Ok(notelinks::Resolver::new(&paths).resolve(target, source))
    }

    /// Every note as a `[[` suggestion: its file name without `.md` as the
    /// name, its path, kind `note`, and its aliases from the backlink index —
    /// so aliases appear once the index is built, as fresh as its last
    /// refresh. Lists the vault; no file is opened.
    pub fn note_candidates(&self) -> Result<Vec<suggest::Candidate>, Error> {
        Ok(self
            .list(LIST_CAP)?
            .into_iter()
            .map(|path| suggest::Candidate {
                name: template::title_of(&path).to_string(),
                aliases: self.backlinks.notes.get(&path).map(|r| r.aliases.clone()).unwrap_or_default(),
                kind: "note".to_string(),
                path,
            })
            .collect())
    }

    /// What renaming (or moving) the note `old` to `new` would do, computed
    /// and written nowhere except the backlink index.
    ///
    /// 1. Refuses a vault that cannot move files ([`VaultProvider::can_move`]),
    ///    so nobody confirms a plan that cannot happen.
    /// 2. Refreshes the backlink index: a rename must see every link, and the
    ///    refresh opens only notes whose `(modified, len)` moved (every note,
    ///    once, in a vault never indexed). A person asked for this rename, so
    ///    it is not the unasked-for scan the index forbids.
    /// 3. Refuses a vault of more than [`LIST_CAP`] notes
    ///    ([`Error::TooManyNotes`]): a listing that stopped early would hide
    ///    links the rename then leaves broken.
    /// 4. Opens the note and only the notes whose indexed links the rename
    ///    could change ([`notelinks::rename_candidates`]), and plans with
    ///    [`notelinks::rename_plan_in`]. The note itself must be readable;
    ///    another note that cannot be opened is counted in
    ///    [`RenamePreview::unreadable`] and left unchecked.
    pub fn rename_preview(&mut self, old: &str, new: &str) -> Result<RenamePreview, Error> {
        Ok(self.plan_rename(old, new)?.0)
    }

    /// [`Self::rename_preview`], also returning the notes it read
    /// (`(path, text)`, in path order) so [`Self::rename`] can guard each
    /// write by what was read.
    fn plan_rename(&mut self, old: &str, new: &str) -> Result<(RenamePreview, Vec<(String, String)>), Error> {
        self.plan_rename_of(old, new, false)
    }

    /// [`Self::plan_rename`] for a note (`dir` false) or for the folder `old`
    /// (`dir` true): the same refresh, the same size rule, the same planner
    /// ([`notelinks::folder_rename_plan_in`] applies the note rule to every
    /// note inside the folder), the same hash guard.
    fn plan_rename_of(&mut self, old: &str, new: &str, dir: bool) -> Result<(RenamePreview, Vec<(String, String)>), Error> {
        {
            let v = self.bound()?;
            if !v.can_move() {
                return Err(Error::Vault(provider::cannot_move(&v.describe())));
            }
        }
        let stats = self.refresh_backlinks(LIST_CAP + 1)?;
        if stats.seen > LIST_CAP {
            return Err(Error::TooManyNotes(LIST_CAP));
        }
        let v = self.bound()?;
        let paths = v.list_markdown(LIST_CAP)?;
        // The files a folder move carries that are not notes; a link to one is
        // rewritten like a note link, so the index's attachment targets join
        // each note's note-link targets when choosing which notes to open.
        let attachments = v.list_attachments(LIST_CAP)?;
        let index = self.backlinks.notes.iter().map(|(p, r)| {
            (p.as_str(), r.links.iter().map(|l| l.target.as_str()).chain(r.attachments.iter().map(|t| t.as_str())))
        });
        let candidates = if dir {
            notelinks::folder_rename_candidates(old, new, &paths, &attachments, index)?
        } else {
            notelinks::rename_candidates(old, new, &paths, &attachments, index)?
        };
        let moving = |rel: &str| if dir { rel.strip_prefix(old).is_some_and(|r| r.starts_with('/')) } else { rel == old };
        let mut files: Vec<(String, String)> = Vec::with_capacity(candidates.len());
        let mut unreadable = stats.unreadable;
        for rel in candidates {
            match v.read(&rel) {
                Ok(text) => files.push((rel, text)),
                // A note that moves must be readable: its own relative links move with it.
                Err(e) if moving(&rel) => return Err(e.into()),
                Err(_) => unreadable += 1,
            }
        }
        let plan = if dir {
            notelinks::folder_rename_plan_in(old, new, &paths, &attachments, &files)?
        } else {
            notelinks::rename_plan_in(old, new, &paths, &attachments, &files)?
        };
        let hash = rename_guard(old, new, &files, &plan);
        let knowledge_links = self.store.links.iter().filter(|l| plan.moves.iter().any(|(o, _)| *o == l.relative_path)).count();
        Ok((RenamePreview { plan, hash, read: files.len(), unreadable, knowledge_links }, files))
    }

    /// Renames (or moves) the note `old` to `new` and rewrites every link
    /// its preview planned — only if nothing the preview read has changed:
    /// `expect_hash` is [`RenamePreview::hash`], the plan is computed again
    /// here, and a different hash refuses with [`Error::SourceChanged`],
    /// writing nothing.
    ///
    /// The note moves first, through [`VaultProvider::move_file`], so a
    /// refused move writes nothing at all. Then each note's new text is
    /// written through the same re-read-and-compare guard as
    /// [`Self::write_file`]: a note that changed in the moment since is left
    /// as it is and listed in [`RenameOutcome::failed`], never overwritten.
    /// Then every [`KnowledgeLink`] to the old path is re-pointed at the new
    /// one. Its hashes are left alone: when the note's own text was rewritten,
    /// [`Self::status`] truthfully reports that the source changed. Last, the
    /// backlink index is refreshed; if that fails, the next refresh puts it
    /// right, since it re-stats every note anyway.
    pub fn rename(&mut self, old: &str, new: &str, expect_hash: &str) -> Result<RenameOutcome, Error> {
        let (preview, files) = self.plan_rename_of(old, new, false)?;
        self.apply_rename(preview, files, old, new, expect_hash, false)
    }

    /// What renaming (or moving) the **folder** `old` to `new` would do:
    /// [`Self::rename_preview`]'s plan for every note inside it at once
    /// ([`notelinks::folder_rename_plan_in`]). `new` is the folder's whole new
    /// path, so a move into another folder is `Dest/Name`. Refuses what the
    /// planner refuses (into itself, a name that exists, a folder with no
    /// notes) before anything is written.
    pub fn folder_rename_preview(&mut self, old: &str, new: &str) -> Result<RenamePreview, Error> {
        Ok(self.plan_rename_of(old, new, true)?.0)
    }

    /// Renames (or moves) the folder `old` to `new` with every link rewrite
    /// its preview planned, under the same hash guard and in the same order as
    /// [`Self::rename`]: the folder moves first (one [`VaultProvider::move_dir`]
    /// call), so a refused move writes nothing; then each note's links are
    /// rewritten, a changed one left alone and listed; then every entity link
    /// ([`KnowledgeLink`]) to a note inside the folder follows it. The undo is
    /// this call with the two paths swapped, so it is one step.
    pub fn folder_rename(&mut self, old: &str, new: &str, expect_hash: &str) -> Result<RenameOutcome, Error> {
        let (preview, files) = self.plan_rename_of(old, new, true)?;
        self.apply_rename(preview, files, old, new, expect_hash, true)
    }

    /// The write half of [`Self::rename`] and [`Self::folder_rename`], which
    /// differ only in how the files move and in how many paths the plan names.
    fn apply_rename(
        &mut self,
        preview: RenamePreview,
        files: Vec<(String, String)>,
        old: &str,
        new: &str,
        expect_hash: &str,
        dir: bool,
    ) -> Result<RenameOutcome, Error> {
        if preview.hash != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual: preview.hash });
        }
        let v = self.bound()?;
        if dir {
            v.move_dir(old, new)?;
        } else {
            v.move_file(old, new)?;
        }
        let moved_to = |p: &str| preview.plan.moves.iter().find(|(o, _)| o == p).map(|(_, n)| n.clone()).unwrap_or_else(|| p.to_string());
        let mut out = RenameOutcome { to: new.to_string(), ..Default::default() };
        for f in preview.plan.files.iter() {
            let at = moved_to(&f.path);
            let at = at.as_str();
            let Some((_, original)) = files.iter().find(|(p, _)| *p == f.path) else {
                out.failed.push((at.to_string(), "it was not read for the plan, so it was left as it was".to_string()));
                continue;
            };
            match v.read(at).map(|now| provider::content_hash(&now) == provider::content_hash(original)) {
                Ok(true) => match v.write(at, &f.text) {
                    Ok(()) => out.written.push((at.to_string(), f.links)),
                    Err(e) => out.failed.push((at.to_string(), e.to_string())),
                },
                Ok(false) => out.failed.push((at.to_string(), "it changed during the rename, so its links were left as they were".to_string())),
                Err(e) => out.failed.push((at.to_string(), e.to_string())),
            }
        }
        for l in self.store.links.iter_mut() {
            if let Some((_, n)) = preview.plan.moves.iter().find(|(o, _)| *o == l.relative_path) {
                l.relative_path = n.clone();
                out.relinked += 1;
            }
        }
        // Every note this rename touched is re-read by the refresh below, not trusted to its stat
        // (see `BacklinkIndex::forget`): without this an undo within the same second plans from stale links.
        for (o, n) in &preview.plan.moves {
            self.backlinks.forget(o);
            self.backlinks.forget(n);
        }
        for (path, _) in &out.written {
            self.backlinks.forget(path);
        }
        let _ = self.refresh_backlinks(LIST_CAP + 1);
        Ok(out)
    }

    /// Every note that references this entity, by either route.
    ///
    /// Two routes, and the second is the one a note-to-note index alone would
    /// miss:
    ///
    /// 1. the entity's **own** linked notes (from [`LinkStore`]) are looked
    ///    up in the reverse index, giving every note that links to them;
    /// 2. every note carrying a `CARTALITH:BEGIN entity="settlement:42"`
    ///    block for this entity — which finds it even when the entity has no
    ///    note of its own, because a province's note can describe a
    ///    settlement nobody has written a page for.
    ///
    /// Returns `(relative_path, form, count)` with `form` `None` for an
    /// entity-block reference, which is not a link and should not be drawn as
    /// one. Sorted by path, deduplicated.
    pub fn entity_backlinks(
        &self,
        kind: EntityKind,
        id: i64,
    ) -> Vec<(String, Option<LinkForm>, usize)> {
        let mut by_path: std::collections::BTreeMap<String, (Option<LinkForm>, usize)> =
            Default::default();
        for l in self.store.links_for(kind, id) {
            for b in self.backlinks.backlinks_to(&l.relative_path) {
                let e = by_path.entry(b.source).or_insert((Some(b.form), 0));
                e.1 += b.count;
                if e.0.is_none() {
                    e.0 = Some(b.form);
                }
            }
        }
        for rel in self.backlinks.notes_referencing_entity(&links::entity_key(kind, id)) {
            by_path.entry(rel).or_insert((None, 1));
        }
        // The entity's own note is not a backlink to itself.
        for l in self.store.links_for(kind, id) {
            by_path.remove(&l.relative_path);
        }
        by_path.into_iter().map(|(k, (f, c))| (k, f, c)).collect()
    }

    /// Notes that name `name` in prose and do not link to this entity.
    ///
    /// The index narrows the vault to a handful of **candidates** by word
    /// fingerprint; this then opens only those and confirms with a real
    /// case-insensitive search, returning one excerpt per hit. A candidate
    /// that does not really contain the name is dropped silently — that is
    /// the Bloom filter's expected false positive and the reason the read
    /// exists.
    ///
    /// `max` bounds the reads, so even a name that filters badly cannot open
    /// the whole vault. Returns `(relative_path, excerpt)`.
    pub fn entity_mentions(
        &self,
        kind: EntityKind,
        id: i64,
        name: &str,
        max: usize,
    ) -> Vec<(String, String)> {
        if name.trim().len() < 3 || !self.backlinks.is_built() {
            return Vec::new();
        }
        // Everything already linked is excluded before any file is opened.
        let mut exclude: Vec<String> =
            self.store.links_for(kind, id).into_iter().map(|l| l.relative_path.clone()).collect();
        for (rel, _, _) in self.entity_backlinks(kind, id) {
            exclude.push(rel);
        }
        let needle = name.to_lowercase();
        let mut out = Vec::new();
        for rel in self.backlinks.mention_candidates(name, &exclude) {
            if out.len() >= max {
                break;
            }
            let Ok(text) = self.read(&rel) else { continue };
            let hay = text.to_lowercase();
            let Some(at) = hay.find(&needle) else { continue };
            out.push((rel, excerpt(&text, at, needle.len())));
        }
        out
    }

    /// Every note that links to `rel` directly, with no entity indirection —
    /// the path-keyed half of VA-01 for a note that is being **browsed**
    /// rather than attached to anything (`vault_window.gd::_build_browse_
    /// preview`'s own gap note, 2026-09-23: "`cartalith_vault::backlinks::
    /// Backlinks::backlinks_to` *is* path-keyed and exists in the engine,
    /// but no `#[func]` wrapper exposes it"). A thin rename of
    /// [`BacklinkIndex::backlinks_to`]'s own return shape into the
    /// `(path, form, count)` tuple [`entity_backlinks`](Self::entity_backlinks)
    /// already uses, so the two read the same on screen.
    pub fn file_backlinks(&self, rel: &str) -> Vec<(String, LinkForm, usize)> {
        self.backlinks.backlinks_to(rel).into_iter().map(|b| (b.source, b.form, b.count)).collect()
    }

    /// Notes that name this file's own title in prose and do not link to it —
    /// the file-keyed analogue of [`entity_mentions`](Self::entity_mentions),
    /// for the same browsed-note gap.
    ///
    /// There is no persisted "title" for a browsed file to search by — only
    /// its path — so the name is derived from the file's own stem, with `-`
    /// and `_` read as the spaces an author's prose would use
    /// (`Verenoth-Landing.md` -> `"Verenoth Landing"`). That is a derivation
    /// from data the file already has, not an invented field: nothing here
    /// stores or displays a title the vault was never given.
    pub fn file_mentions(&self, rel: &str, max: usize) -> Vec<(String, String)> {
        let stem = rel.rsplit('/').next().unwrap_or(rel);
        let stem = stem.strip_suffix(".md").unwrap_or(stem);
        let name: String =
            stem.chars().map(|c| if c == '-' || c == '_' { ' ' } else { c }).collect();
        if name.trim().len() < 3 || !self.backlinks.is_built() {
            return Vec::new();
        }
        // Everything already linked-from is excluded before any file is
        // opened, same rule as `entity_mentions`.
        let mut exclude: Vec<String> =
            self.file_backlinks(rel).into_iter().map(|(rel2, _, _)| rel2).collect();
        exclude.push(rel.to_string());
        let needle = name.trim().to_lowercase();
        let mut out = Vec::new();
        for cand in self.backlinks.mention_candidates(&name, &exclude) {
            if out.len() >= max {
                break;
            }
            let Ok(text) = self.read(&cand) else { continue };
            let hay = text.to_lowercase();
            let Some(at) = hay.find(&needle) else { continue };
            out.push((cand, excerpt(&text, at, needle.len())));
        }
        out
    }

    // ------------------------------------------------------------ searching

    /// Find notes by name and, where the index allows it, by content.
    ///
    /// The owner's 2026-08-25 direction — *"Search for it in the vault"* —
    /// and the piece milestone 1 genuinely did not have: browsing listed
    /// every note, [`Self::headings`] listed one note's headings, and
    /// [`Self::entity_mentions`] searched **for one entity's own name**.
    /// Nothing let a person type a word.
    ///
    /// ## Two halves, and they are not equally certain
    ///
    /// 1. **Name.** A case-insensitive substring of the vault-relative path.
    ///    Certain, and costs no file read at all — it filters the same
    ///    bounded listing the file picker already uses.
    /// 2. **Content.** Narrowed by the backlink index's word fingerprints to
    ///    a handful of candidates, then confirmed by actually opening at most
    ///    `max_reads` of them. False positives from the Bloom filter are
    ///    dropped silently; false negatives are impossible, which is the
    ///    property that makes this a search rather than a suggestion.
    ///
    /// Content search **requires the index**. With no index
    /// [`SearchResults::indexed`] is `false` and the caller must say so
    /// rather than report an empty result as an absence — the alternative is
    /// opening every note in the vault on every keystroke, which is precisely
    /// what §31 forbids and what the index exists to avoid.
    ///
    /// A query under three characters is name-only for the same reason
    /// [`Self::entity_mentions`] declines one: every note would be a
    /// candidate, so confirming would mean reading the whole vault.
    ///
    /// Name hits come first and each note appears once.
    pub fn search(&self, query: &str, limit: usize, max_reads: usize) -> Result<SearchResults, Error> {
        let files = self.list(LIST_CAP)?;
        let q = query.trim();
        let mut out = SearchResults { indexed: self.backlinks.is_built(), ..Default::default() };
        if q.is_empty() || limit == 0 {
            return Ok(out);
        }
        let needle = q.to_lowercase();

        let mut named: Vec<String> = Vec::new();
        for rel in files {
            if rel.to_lowercase().contains(&needle) {
                named.push(rel);
            }
        }
        for rel in named.iter() {
            if out.hits.len() >= limit {
                out.truncated = true;
                return Ok(out);
            }
            out.hits.push(SearchHit { rel: rel.clone(), in_name: true, excerpt: String::new() });
        }

        if !out.indexed || q.chars().count() < 3 {
            return Ok(out);
        }
        for rel in self.backlinks.mention_candidates(q, &named) {
            if out.hits.len() >= limit || out.scanned >= max_reads {
                out.truncated = true;
                break;
            }
            let Ok(text) = self.read(&rel) else { continue };
            out.scanned += 1;
            let Some(at) = text.to_lowercase().find(&needle) else { continue };
            out.hits.push(SearchHit { rel, in_name: false, excerpt: excerpt(&text, at, needle.len()) });
        }
        Ok(out)
    }

    // -------------------------------------- the note's information, as data

    /// One note's frontmatter and template fields, read now and stored
    /// nowhere — what a search result or an attach dialog shows before
    /// anything is committed to.
    pub fn document_data(&self, rel: &str) -> Result<ImportedData, Error> {
        Ok(ImportedData::from_document(&self.read(rel)?))
    }

    /// Everything this entity's linked notes said about it, as
    /// `(relative_path, origin, key, value)`.
    ///
    /// **This is the owner's sentence, read back.** The user attached a note
    /// to a settlement; its information was copied into Cartalith's JSON at
    /// that moment; this is where it comes out. It reads the *copy*, never
    /// the disk, so it answers with the vault disconnected — which is §27's
    /// whole point and the reason copying was worth doing.
    ///
    /// Deliberately **not** deduplicated or merged across notes. Two notes on
    /// one settlement may disagree about its population, and picking a winner
    /// is a guess §32 forbids; `relative_path` is carried on every row so the
    /// disagreement is visible and attributable instead.
    pub fn entity_data(&self, kind: EntityKind, id: i64) -> Vec<(String, &'static str, String, String)> {
        let mut out = Vec::new();
        for l in self.store.links_for(kind, id) {
            for (origin, key, value) in l.imported_data.rows() {
                out.push((l.relative_path.clone(), origin, key.to_string(), value.to_string()));
            }
        }
        out
    }

    /// Authored events (`STORY_PLANNING_SCOPE.md` SP-3, Ruling AM): every
    /// ` ```chronos ` block in the notes attached to this entity, one
    /// `(relative_path, live, parsed)` per note.
    ///
    /// **Live first, the copy second.** The author edits these blocks in
    /// Obsidian, so the note is read from disk when the vault is bound —
    /// the whole note, since the block may sit outside the section the link
    /// selected. With no vault, or an unreadable file, it falls back to the
    /// link's saved working copy (`edited_text`, else `imported_text`) the
    /// way [`Self::entity_data`] answers disconnected, and `live` says which.
    /// Two links to one file are read once when live; saved copies are
    /// per-link, since they may hold different sections.
    pub fn entity_chronos(&self, kind: EntityKind, id: i64) -> Vec<(String, bool, chronos::Chronos)> {
        let mut out: Vec<(String, bool, chronos::Chronos)> = Vec::new();
        for l in self.store.links_for(kind, id) {
            let rel = &l.relative_path;
            if out.iter().any(|(r, live, _)| *live && r == rel) {
                continue;
            }
            match self.read(rel) {
                Ok(text) => out.push((rel.clone(), true, chronos::parse(&text))),
                Err(_) => {
                    let copy = l.edited_text.as_deref().or(l.imported_text.as_deref()).unwrap_or("");
                    out.push((rel.clone(), false, chronos::parse(copy)));
                }
            }
        }
        out
    }

    /// Writes one authored event into the note `rel` (SP-3, Ruling AM): the
    /// line [`chronos::to_line`] composes, placed by [`chronos::append_line`]
    /// — into the note's last ` ```chronos ` block, or a new one at the end.
    ///
    /// **The free-text body, never the machine block**: this is a whole-file
    /// write with the same guard as [`Self::write_file`], not
    /// [`Self::write_block`], whose block is replaced wholesale on the next
    /// Cartalith write (`STORY_PLANNING_SCOPE.md` §3). `expect_hash` is the
    /// hash [`Self::read_for_edit`] returned when the author was shown the
    /// events; a note that changed since refuses with
    /// [`Error::SourceChanged`] and writes nothing. Live disk only: with no
    /// vault there is nothing to write to, and a saved copy is not the note.
    ///
    /// A link to `rel` that was in step with the note just before the write
    /// (its hash was `expect_hash`, no local edit) is re-synced to the note
    /// after it, as [`Self::write_section`] re-syncs its own link — otherwise
    /// the author's own add would show as someone else's change (Stale). A
    /// link that was already stale, or holds a local edit, is left alone so
    /// its status stays true. Returns the new hash, for the next write.
    pub fn add_chronos_event(&mut self, rel: &str, event: &chronos::Event, expect_hash: &str) -> Result<String, Error> {
        let line = chronos::to_line(event).map_err(Error::InvalidEvent)?;
        let v = self.bound()?;
        let text = v.read(rel)?;
        let actual = provider::content_hash(&text);
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        let next = chronos::append_line(&text, &line)?;
        v.write(rel, &next)?;
        let in_step: Vec<String> = self
            .store
            .links
            .iter()
            .filter(|l| l.relative_path == rel && l.edited_text.is_none() && l.source_hash == actual)
            .map(|l| l.link_id.clone())
            .collect();
        for id in in_step {
            // The write has landed; a failed re-sync leaves the link Stale,
            // which is true, rather than reporting the write as failed.
            let _ = self.reload(&id);
        }
        Ok(provider::content_hash(&next))
    }

    /// The bound vault's template settings (Ruling BF): the folder from
    /// `.obsidian/templates.json`, else Templater's, else none -- and the
    /// `{{date}}`/`{{time}}` formats. Reads at most those two small files.
    pub fn template_config(&self) -> Result<template::Config, Error> {
        let v = self.bound()?;
        Ok(template::Config::read(|p| v.read(p).ok()))
    }

    /// The templates in the bound vault (`GUI_GAP_REGISTER.md` **VA-02**,
    /// Ruling BF): the `.md` files under the configured template folder, or
    /// -- only when no folder is configured -- every file whose path contains
    /// "template". Filtered out of the same bounded listing the file picker
    /// uses, so no second walk and no template file opened.
    pub fn templates(&self, limit: usize) -> Result<Vec<template::Template>, Error> {
        let cfg = self.template_config()?;
        Ok(template::discover(&self.list(limit)?, &cfg))
    }

    /// Creates `rel` from the template at `template_rel`, with Obsidian's
    /// placeholders filled (`{{title}}` is `rel`'s basename; `{{date}}` and
    /// `{{time}}` are `now` in the vault's formats) and the owner's
    /// `{{…Name}}`/`[Name]` tokens given `name` (`template::fill`).
    /// Templater's `<% … %>` and every other prompt survive verbatim.
    ///
    /// Refuses rather than overwrites: an existing `rel` is
    /// [`Error::AlreadyExists`], because the one thing that makes creating a
    /// note safe -- unlike editing one -- is that it cannot destroy an
    /// author's work. Returns the text written, so the caller can show it.
    ///
    /// Deliberately does **not** attach the new note. Attaching is a
    /// separate, already-previewed act with its own validation, and folding
    /// it in here would make one button do two writes.
    pub fn create_from_template(&self, template_rel: &str, rel: &str, name: &str, now: template::DateTime) -> Result<String, Error> {
        let v = self.bound()?;
        if v.exists(rel) {
            return Err(Error::AlreadyExists(rel.to_string()));
        }
        let cfg = self.template_config()?;
        let fill = template::Fill { title: template::title_of(rel), name, now, cfg: &cfg };
        let body = template::fill(&v.read(template_rel)?, &fill);
        v.write(rel, &body)?;
        Ok(body)
    }

    /// Obsidian's **Insert template** (Ruling BF): the template at
    /// `template_rel`, filled with `title` as `{{title}}` (and as the name
    /// tokens), inserted into `note_text` at `caret` (characters), its
    /// properties merged into the note's (`template::insert`). Writes
    /// nothing -- the editor holds the result until the author saves, through
    /// the same hash-guarded write as any other edit.
    pub fn insert_template(
        &self,
        template_rel: &str,
        note_text: &str,
        caret: usize,
        title: &str,
        now: template::DateTime,
    ) -> Result<(String, usize), Error> {
        let v = self.bound()?;
        let cfg = self.template_config()?;
        let fill = template::Fill { title, name: title, now, cfg: &cfg };
        let filled = template::fill(&v.read(template_rel)?, &fill);
        Ok(template::insert(note_text, caret, &filled))
    }

    /// The heading titles in one file, for the attach dialog's section list.
    pub fn headings(&self, rel: &str) -> Result<Vec<(u8, String)>, Error> {
        let text = self.read(rel)?;
        Ok(markdown::sections(&text).into_iter().map(|s| (s.level, s.title)).collect())
    }

    /// This link's state right now (§27). Never fails: an unreadable file is
    /// a *status*, not an error, because this is called on every panel
    /// rebuild.
    pub fn status(&self, link_id: &str) -> LinkStatus {
        let Some(l) = self.store.get(link_id) else { return LinkStatus::Missing };
        let Some(v) = self.binding.as_deref().filter(|v| v.available()) else {
            return l.status(false, None, None);
        };
        let meta = v.meta(&l.relative_path).ok();
        let hash = v.read(&l.relative_path).ok().map(|t| provider::content_hash(&t));
        l.status(true, meta, hash.as_deref())
    }

    /// Links an entity to a document (or one section of it), importing the
    /// text and recording the source's timestamp and hash.
    ///
    /// The selection is validated before the link is created: attaching a
    /// section that does not exist, or whose title is duplicated in the file,
    /// fails here rather than becoming a link that can never be read.
    ///
    /// The note's **structured** information is copied at the same moment,
    /// from the same bytes ([`ImportedData`]) — the owner's 2026-08-25
    /// direction. It is scoped to the whole document even for a heading
    /// selection, and its freshness is this link's own `source_hash`, so
    /// there is one staleness idea here and not two.
    pub fn attach(
        &mut self,
        kind: EntityKind,
        entity_id: i64,
        entity_label: &str,
        rel: &str,
        selection: Selection,
    ) -> Result<String, Error> {
        let v = self.bound()?;
        let text = v.read(rel)?;
        let imported = match &selection {
            Selection::WholeDocument => text.clone(),
            Selection::Heading { value } => markdown::section_text(&text, value)?,
        };
        let meta = v.meta(rel)?;
        let vault_id = self.store.vaults.first().map(|x| x.id.clone()).unwrap_or_default();
        Ok(self.store.attach(KnowledgeLink {
            link_id: String::new(),
            entity_kind: kind.into(),
            entity_id,
            entity_label: entity_label.to_string(),
            vault_id,
            relative_path: rel.to_string(),
            selection,
            source_modified: meta.modified,
            source_hash: provider::content_hash(&text),
            imported_data: ImportedData::from_document(&text),
            imported_text: Some(imported),
            edited_text: None,
        }))
    }

    /// §14's "Reload source": re-reads the selection, replacing the imported
    /// text and dropping any local edit. Destructive to the *working copy*
    /// only, which is why the UI offers it beside "Keep current copy".
    ///
    /// **The one path that refreshes the copied [`ImportedData`]**, and
    /// deliberately so: text, data and hash move together or not at all. A
    /// refresh-the-data-only call would let the fields be current while the
    /// prose was not, under a status that could only describe one of them.
    /// It is also what fills the copy on a link made before 2026-08-25.
    pub fn reload(&mut self, link_id: &str) -> Result<(), Error> {
        let v = self.binding.as_deref().filter(|x| x.available()).ok_or(Error::NotBound)?;
        let l = self.store.get(link_id).ok_or_else(|| Error::NoSuchLink(link_id.into()))?;
        let text = v.read(&l.relative_path)?;
        let imported = match &l.selection {
            Selection::WholeDocument => text.clone(),
            Selection::Heading { value } => markdown::section_text(&text, value)?,
        };
        let meta = v.meta(&l.relative_path)?;
        let hash = provider::content_hash(&text);
        let data = ImportedData::from_document(&text);
        let l = self.store.get_mut(link_id).expect("looked up above");
        l.imported_text = Some(imported);
        l.imported_data = data;
        l.edited_text = None;
        l.source_modified = meta.modified;
        l.source_hash = hash;
        Ok(())
    }

    /// Records the Cartalith-side working copy (§15). Setting it back to the
    /// imported text clears the divergence rather than storing a redundant
    /// copy.
    pub fn set_working_text(&mut self, link_id: &str, text: &str) -> Result<(), Error> {
        let l = self.store.get_mut(link_id).ok_or_else(|| Error::NoSuchLink(link_id.into()))?;
        l.edited_text = if l.imported_text.as_deref() == Some(text) { None } else { Some(text.to_string()) };
        Ok(())
    }

    /// The document as it *would* be after [`Self::write_section`], plus the
    /// hash of the source it was computed from.
    ///
    /// §16 steps 1-4 in one call. The hash comes back so the caller can hand
    /// it to the write as `expect_hash` — that pairing is what makes the
    /// preview and the write see the same file.
    pub fn preview_section_write(&self, link_id: &str) -> Result<(String, String), Error> {
        let v = self.bound()?;
        let l = self.store.get(link_id).ok_or_else(|| Error::NoSuchLink(link_id.into()))?;
        let working = l.working_text();
        if working.is_empty() {
            return Err(Error::NothingToWrite);
        }
        let text = v.read(&l.relative_path)?;
        let hash = provider::content_hash(&text);
        let next = match &l.selection {
            Selection::WholeDocument => working.to_string(),
            Selection::Heading { value } => markdown::replace_section(&text, value, working)?,
        };
        Ok((next, hash))
    }

    /// §15's "Insert Updated Text into Source" — the only V1 path that writes
    /// an edited section back.
    ///
    /// `expect_hash` must be the hash [`Self::preview_section_write`]
    /// returned. If the file changed in between, this refuses with
    /// [`Error::SourceChanged`] and writes nothing (§16: *"If the source
    /// changed in the meantime, Cartalith must not blindly overwrite it."*).
    ///
    /// On success the link's recorded timestamp and hash are refreshed and
    /// the working copy becomes the imported text, so the link is
    /// [`LinkStatus::Connected`] immediately after rather than reporting the
    /// change it just made as someone else's.
    pub fn write_section(&mut self, link_id: &str, expect_hash: &str) -> Result<(), Error> {
        let (next, actual) = self.preview_section_write(link_id)?;
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        let v = self.bound()?;
        let l = self.store.get(link_id).ok_or_else(|| Error::NoSuchLink(link_id.into()))?;
        let rel = l.relative_path.clone();
        v.write(&rel, &next)?;
        let meta = v.meta(&rel)?;
        let new_hash = provider::content_hash(&next);
        // Re-read the copy from the document that was just written. This is
        // the one write path that re-syncs the link's own hash, so it is the
        // one path that could otherwise leave a *stale copy under a
        // Connected status* — an edited section carrying a `**Population:**`
        // line is exactly that case.
        let new_data = ImportedData::from_document(&next);
        let l = self.store.get_mut(link_id).expect("looked up above");
        l.imported_data = new_data;
        // A rename *inside the edited text* moves the link with it (§32
        // "heading renamed"). The alternative is a link that was valid a
        // second ago and is broken by the user's own successful write —
        // Cartalith would then refuse to read a section it had just written.
        // Read from the working copy rather than from `next`, because `next`
        // is the whole document and its first heading is the document title.
        let renamed = match &l.selection {
            Selection::Heading { value } => markdown::sections(l.working_text())
                .into_iter()
                .next()
                .map(|s| s.title)
                .filter(|t| t != value),
            Selection::WholeDocument => None,
        };
        if let Some(title) = renamed {
            l.selection = Selection::Heading { value: title };
        }
        l.imported_text = Some(l.working_text().to_string());
        l.edited_text = None;
        l.source_modified = meta.modified;
        l.source_hash = new_hash;
        Ok(())
    }

    /// The document as it would be after [`Self::write_block`], plus the hash
    /// of the source and what the write would do (§23 rule 5, §24).
    pub fn preview_block_write(&self, rel: &str, entity_key: &str, body: &str) -> Result<(String, String, BlockAction), Error> {
        let v = self.bound()?;
        let text = if v.exists(rel) { v.read(rel)? } else { String::new() };
        let hash = provider::content_hash(&text);
        let (next, action) = block::upsert(&text, entity_key, body)?;
        Ok((next, hash, action))
    }

    /// Writes the machine-owned Cartalith block, creating the file if it does
    /// not exist. Same `expect_hash` contract as [`Self::write_section`].
    pub fn write_block(&mut self, rel: &str, entity_key: &str, body: &str, expect_hash: &str) -> Result<BlockAction, Error> {
        let (next, actual, action) = self.preview_block_write(rel, entity_key, body)?;
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        self.bound()?.write(rel, &next)?;
        Ok(action)
    }

    /// Removes an entity's block from a document (§32's "stale Cartalith
    /// block"), leaving every other byte alone.
    pub fn remove_block(&mut self, rel: &str, entity_key: &str, expect_hash: &str) -> Result<bool, Error> {
        let v = self.bound()?;
        let text = v.read(rel)?;
        let actual = provider::content_hash(&text);
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        let (next, removed) = block::remove(&text, entity_key)?;
        if removed {
            v.write(rel, &next)?;
        }
        Ok(removed)
    }

    /// Fills author-owned template fields (the owner's 2026-08-18 amendment
    /// to §23), reporting what each one did.
    ///
    /// `values` is keyed by [`export`] field key; [`export::AUTHOR_FIELDS`]
    /// maps those onto the template's own field names. Under
    /// [`FieldFill::OnlyIfEmpty`] an author-filled field is skipped, never
    /// overwritten — the constraint the amendment came with.
    pub fn preview_field_fill(
        &self,
        rel: &str,
        values: &dyn Fn(&str) -> Option<String>,
        policy: FieldFill,
    ) -> Result<FieldFillPreview, Error> {
        let v = self.bound()?;
        let text = v.read(rel)?;
        let hash = provider::content_hash(&text);
        let mut next = text;
        let mut report = Vec::new();
        for (key, author_name) in export::AUTHOR_FIELDS {
            let Some(value) = values(key).filter(|s| !s.trim().is_empty()) else { continue };
            let (t, outcome) = markdown::fill_field(&next, author_name, &value, policy);
            next = t;
            report.push(((*author_name).to_string(), outcome));
        }
        Ok((next, hash, report))
    }

    /// Writes the fields [`Self::preview_field_fill`] would fill, refusing
    /// (same `expect_hash` contract as [`Self::write_block`]) if the source
    /// changed since that preview was taken.
    pub fn write_field_fill(
        &mut self,
        rel: &str,
        values: &dyn Fn(&str) -> Option<String>,
        policy: FieldFill,
        expect_hash: &str,
    ) -> Result<Vec<(String, FieldOutcome)>, Error> {
        let (next, actual, report) = self.preview_field_fill(rel, values, policy)?;
        if actual != expect_hash {
            return Err(Error::SourceChanged { expected: expect_hash.to_string(), actual });
        }
        self.bound()?.write(rel, &next)?;
        Ok(report)
    }
}

/// Integration tests over [`VaultSession`] as a whole -- attach, read, write
/// back, chronos, backlinks, templates and search -- each against a real
/// scratch folder on disk so a round trip is exercised through the actual
/// filesystem provider, not a mock.
#[cfg(test)]
mod tests {
    use super::*;

    /// The whole point of the subsystem, as one test: a hand-authored note
    /// survives every write Cartalith can make to it.
    const HAND: &str = "---\ntags: [worldbuilding]\n---\n\n# Nareth\n\nA river town at the third ford. The author wrote this sentence.\n\n## History\n\nFounded in the third age by the Ashfall clans.\n\n## The Old Quarter\n\nNarrow streets, older than the walls.\n\n## Trade\n\nGrain downriver, salt up.\n";

    /// A fresh scratch directory under the OS temp dir, seeded with
    /// [`HAND`] at `Locations/Nareth.md`, unique per test (`tag` plus this
    /// process's id) so parallel tests never collide.
    fn scratch(tag: &str) -> std::path::PathBuf {
        // The directory is unique per CALL, not per tag: two tests once shared the tag "rename",
        // so one's `remove_dir_all` deleted the other's tree mid-run (SourceMissing, or "Access is
        // denied (os error 5)" on Windows where the other test held files open). Found 2026-11-08.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("cartalith-vault-it-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("Locations")).unwrap();
        std::fs::write(p.join("Locations/Nareth.md"), HAND).unwrap();
        p
    }

    /// Writes `text` at `rel` under `root`, creating folders (the migration tests' only fixture helper).
    fn put_at(root: &std::path::Path, rel: &str, text: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Protects: Ruling IN item 4. Connecting a vault whose pins live in `Points of interest` renames the folder to `Pins`
    /// with everything in it, rewrites the link another note holds to it, re-points the entity link, says so in
    /// `pins_status`, and a second connect finds nothing to do and says nothing. The literal folder names are the owner's.
    #[test]
    fn connecting_a_vault_renames_the_old_pins_folder_and_everything_that_named_it() {
        let root = scratch("pins-migrate");
        put_at(&root, "Points of interest/Gilded Mug.md", "A tavern.
");
        put_at(&root, "Points of interest/img/mug.png", "png");
        put_at(&root, "Journal/J.md", "See [[Points of interest/Gilded Mug]].
");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        assert!(root.join("Pins/Gilded Mug.md").exists(), "the first connect already moved the folder");
        assert!(!root.join("Points of interest").exists());
        assert_eq!(std::fs::read_to_string(root.join("Pins/img/mug.png")).unwrap(), "png", "the attachment moved with the folder");
        assert_eq!(std::fs::read_to_string(root.join("Journal/J.md")).unwrap(), "See [[Gilded Mug]].
", "the rewrite keeps the shortest link that still resolves");
        assert_eq!(
            s.pins_status(),
            "The folder \"Points of interest\" was renamed to \"Pins\" (1 note(s), 0 link(s) followed)."
        );
        let mut again = VaultSession::new();
        again.connect(root.to_str().unwrap(), None).unwrap();
        assert_eq!(again.pins_status(), "", "a vault already migrated says nothing");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: Ruling IN item 4's "never overwrite, never merge": a vault holding BOTH folders is left byte for byte as it was
    /// and the status says both were left.
    #[test]
    fn a_vault_with_both_pin_folders_is_left_alone_and_says_so() {
        let root = scratch("pins-both");
        put_at(&root, "Points of interest/Old.md", "old
");
        put_at(&root, "Pins/New.md", "new
");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("Points of interest/Old.md")).unwrap(), "old
");
        assert_eq!(std::fs::read_to_string(root.join("Pins/New.md")).unwrap(), "new
");
        assert!(!root.join("Pins/Old.md").exists(), "no merge");
        assert!(s.pins_status().contains("both \"Points of interest\" and \"Pins\" folders"), "{}", s.pins_status());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the entity link follows the folder. A project's store naming `Points of interest/X.md` while the vault already
    /// holds `Pins/X.md` (the folder was renamed on another device) is re-pointed on connect, and a link whose `Pins` note does
    /// not exist is left naming the old path (it would otherwise point at nothing).
    #[test]
    fn a_stale_pin_link_is_repointed_only_where_the_new_note_exists() {
        let root = scratch("pins-relink");
        put_at(&root, "Pins/Here.md", "here
");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let a = s.attach(EntityKind::Poi, 1, "Here", "Pins/Here.md", Selection::WholeDocument).unwrap();
        let b = s.attach(EntityKind::Poi, 2, "Gone", "Pins/Here.md", Selection::WholeDocument).unwrap();
        for l in s.store.links.iter_mut() {
            l.relative_path = if l.link_id == a { "Points of interest/Here.md".into() } else { "Points of interest/Gone.md".into() };
        }
        assert_eq!(s.migrate_pins_folder(), PinsMigration::Relinked(1));
        let path_of = |id: &str| s.store.links.iter().find(|l| l.link_id == id).unwrap().relative_path.clone();
        assert_eq!(path_of(&a), "Pins/Here.md");
        assert_eq!(path_of(&b), "Points of interest/Gone.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: SP-3 / Ruling AM, end to end: a `chronos` block written anywhere in a
    /// settlement's attached note -- outside the heading the link selected --
    /// is read live from disk; edited on disk, it is re-read with no reload;
    /// with the vault gone, it falls back to the saved copy and says so.
    #[test]
    fn an_entity_reads_its_authored_chronos_events_live_then_from_the_copy() {
        let root = scratch("chronos");
        let note = format!("{HAND}
```chronos
- [-250] Siege | the walls held
- [1100~1180] {{Rule}} Regency
oops
```
");
        std::fs::write(root.join("Locations/Nareth.md"), &note).unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        s.attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md",
            Selection::WholeDocument).unwrap();
        // A second link to the same file must not double the events.
        s.attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md",
            Selection::Heading { value: "History".into() }).unwrap();

        let got = s.entity_chronos(EntityKind::Settlement, 42);
        assert_eq!(got.len(), 1, "one file, read once");
        let (rel, live, c) = &got[0];
        assert_eq!((rel.as_str(), *live), ("Locations/Nareth.md", true));
        let names: Vec<&str> = c.events.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Siege", "Regency"]);
        assert_eq!(c.events[0].start, -250);
        assert_eq!(c.skipped, vec!["oops"]);
        assert!(s.entity_chronos(EntityKind::Settlement, 7).is_empty(), "another entity has none");

        // Edited on disk: read again, no reload needed.
        std::fs::write(root.join("Locations/Nareth.md"), note.replace("Siege", "Sack")).unwrap();
        assert_eq!(s.entity_chronos(EntityKind::Settlement, 42)[0].2.events[0].name, "Sack");

        // Disconnected: the saved copies answer, flagged not live. The
        // whole-document copy holds the block; the History-section copy does not.
        s.disconnect();
        let off = s.entity_chronos(EntityKind::Settlement, 42);
        assert_eq!(off.len(), 2);
        assert!(off.iter().all(|(_, live, _)| !live));
        assert_eq!(off[0].2.events[0].name, "Siege", "the copy is as attached");
        assert!(off[1].2.events.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: SP-3's write path, end to end against a real folder: a note with no
    /// block gets one, a second add lands in that block, the unmodified
    /// reader gives both back, the attached link stays Connected, and an
    /// edit made in between refuses the add without writing a byte -- the
    /// same shape as `a_browsed_files_edit_round_trips_and_refuses_a_concurrent_change`.
    #[test]
    fn an_authored_event_is_written_as_chronos_and_a_concurrent_edit_refuses_it() {
        let root = scratch("chronos-write");
        let path = root.join("Locations/Nareth.md");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let link = s.attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md",
            Selection::Heading { value: "History".into() }).unwrap();
        let e = |start, name: &str| chronos::Event {
            kind: chronos::Kind::Event, start, end: None, start_md: None, end_md: None, color: None, group: None,
            name: name.into(), description: None,
        };

        let (_, h0) = s.read_for_edit("Locations/Nareth.md").unwrap();
        let siege = chronos::Event { end: Some(-200), description: Some("the walls held".into()), ..e(-250, "Siege") };
        let h1 = s.add_chronos_event("Locations/Nareth.md", &siege, &h0).unwrap();
        let after1 = std::fs::read_to_string(&path).unwrap();
        assert_eq!(after1, format!("{HAND}\n```chronos\n- [-250~-200] Siege | the walls held\n```\n"));
        assert_eq!(s.status(&link), LinkStatus::Connected, "our own add is not someone else's change");

        let h2 = s.add_chronos_event("Locations/Nareth.md", &e(1100, "Regency"), &h1).unwrap();
        let after2 = std::fs::read_to_string(&path).unwrap();
        assert_eq!(after2.matches("```chronos").count(), 1, "appended into the block, not a second one");
        let got = s.entity_chronos(EntityKind::Settlement, 42);
        assert_eq!(got[0].2.events, vec![siege, e(1100, "Regency")]);
        assert!(got[0].2.skipped.is_empty());

        // The author edits the note elsewhere between the read and the add.
        let theirs = after2.replace("salt up.", "salt up, and wool.");
        std::fs::write(&path, &theirs).unwrap();
        assert!(matches!(
            s.add_chronos_event("Locations/Nareth.md", &e(1300, "Ghost"), &h2),
            Err(Error::SourceChanged { .. })
        ));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs, "not one byte written");

        // A value that cannot read back is refused before any read or write.
        let (_, h3) = s.read_for_edit("Locations/Nareth.md").unwrap();
        assert!(matches!(s.add_chronos_event("Locations/Nareth.md", &e(1, "a | b"), &h3), Err(Error::InvalidEvent(_))));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);

        s.disconnect();
        assert!(matches!(s.add_chronos_event("Locations/Nareth.md", &e(1, "x"), &h3), Err(Error::NotBound)));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: `GUI_GAP_REGISTER.md` **VA-01**, end to end against a real folder:
    /// a settlement's note gains a backlink from a note that links to it, a
    /// backlink from a note that carries its *entity block* and nothing else,
    /// and an unlinked mention from a note that names it in prose -- with the
    /// three kept apart, because on screen they mean different things.
    #[test]
    fn an_entity_finds_its_incoming_notes_by_link_by_block_and_by_mention() {
        let root = scratch("backlinks");
        std::fs::write(root.join("Chronicle.md"), "The lords of [[Nareth]] held the ford.
").unwrap();
        std::fs::write(
            root.join("Province.md"),
            format!(
                "# Vale

{} entity=\"settlement:42\" version=\"1\" -->
rows
{}
",
                block::BEGIN_PREFIX,
                block::END_MARKER
            ),
        )
        .unwrap();
        std::fs::write(root.join("Journal.md"), "Rode to Nareth before the thaw and slept badly.
")
            .unwrap();
        std::fs::write(root.join("Elsewhere.md"), "Nothing to do with any of it.
").unwrap();

        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let link_id = s
            .attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md",
                Selection::WholeDocument)
            .unwrap();
        assert!(!link_id.is_empty());

        // Nothing is built until somebody asks.
        assert!(!s.backlinks.is_built());
        assert!(s.entity_backlinks(EntityKind::Settlement, 42).is_empty());
        assert!(s.entity_mentions(EntityKind::Settlement, 42, "Nareth", 8).is_empty());

        let stats = s.refresh_backlinks(500).unwrap();
        assert_eq!(stats.seen, 5, "five notes in the folder");
        assert_eq!(stats.reread, 5, "a first build reads them all");

        let back = s.entity_backlinks(EntityKind::Settlement, 42);
        let paths: Vec<&str> = back.iter().map(|(p, _, _)| p.as_str()).collect();
        assert!(paths.contains(&"Chronicle.md"), "the wikilink is a backlink: {paths:?}");
        assert!(paths.contains(&"Province.md"), "the entity block is a backlink: {paths:?}");
        assert!(!paths.contains(&"Locations/Nareth.md"), "a note is not a backlink to itself");
        assert!(!paths.contains(&"Journal.md"), "a bare mention is not a backlink");
        // and the two are distinguishable: a block reference carries no form
        let chron = back.iter().find(|(p, _, _)| p == "Chronicle.md").unwrap();
        assert_eq!(chron.1, Some(LinkForm::Wiki));
        let prov = back.iter().find(|(p, _, _)| p == "Province.md").unwrap();
        assert_eq!(prov.1, None, "an entity block is not a link and must not be drawn as one");

        let mentions = s.entity_mentions(EntityKind::Settlement, 42, "Nareth", 8);
        let mpaths: Vec<&str> = mentions.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(mpaths, vec!["Journal.md"], "only the unlinked prose mention");
        assert!(
            mentions[0].1.contains("Nareth"),
            "the excerpt must show the hit: {:?}",
            mentions[0].1
        );

        // A second refresh over an untouched folder opens nothing.
        assert_eq!(s.refresh_backlinks(500).unwrap().reread, 0);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the path-keyed half of VA-01 (`file_backlinks`/`file_mentions`), for a
    /// note that is being **browsed** and is not attached to any entity —
    /// `vault_window.gd::_build_browse_preview`'s own named gap, closed here.
    /// No `attach()` call anywhere in this test: these two must work from the
    /// path alone.
    #[test]
    fn a_browsed_file_finds_its_backlinks_and_mentions_by_path_alone() {
        let root = scratch("file_backlinks");
        std::fs::create_dir_all(root.join("Locations")).unwrap();
        std::fs::write(
            root.join("Locations/Verenoth-Landing_Docks.md"),
            "Downstream barge terminus.
",
        )
        .unwrap();
        std::fs::write(
            root.join("Chronicle.md"),
            "The lords of [[Verenoth-Landing_Docks]] held the ford.
",
        )
        .unwrap();
        // Both separators the stem carries -- `-` and `_` -- must read as
        // spaces for the mention to be found: dropping either one drops a
        // token the fingerprint needs, and `mention_candidates` requires
        // every token to match. A fixture with only one separator would not
        // catch a mutant that stopped handling the other (mutation-tested:
        // dropping the `_` arm alone left this test green until this line
        // added the third word).
        std::fs::write(
            root.join("Journal.md"),
            "Rode through Verenoth Landing Docks before the thaw and slept badly.
",
        )
        .unwrap();
        std::fs::write(root.join("Elsewhere.md"), "Nothing to do with any of it.
").unwrap();

        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        // Nothing is built until somebody asks -- same rule as the entity half.
        assert!(!s.backlinks.is_built());
        assert!(s.file_backlinks("Locations/Verenoth-Landing_Docks.md").is_empty());
        assert!(s.file_mentions("Locations/Verenoth-Landing_Docks.md", 8).is_empty());

        let stats = s.refresh_backlinks(500).unwrap();
        assert_eq!(stats.seen, 5, "four notes written here plus `scratch()`'s own Nareth.md fixture");

        let back = s.file_backlinks("Locations/Verenoth-Landing_Docks.md");
        assert_eq!(back.len(), 1, "exactly one note links to it: {back:?}");
        assert_eq!(back[0].0, "Chronicle.md");
        assert_eq!(back[0].1, LinkForm::Wiki);
        assert_eq!(back[0].2, 1);

        let mentions = s.file_mentions("Locations/Verenoth-Landing_Docks.md", 8);
        let mpaths: Vec<&str> = mentions.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            mpaths,
            vec!["Journal.md"],
            "the `-`- and `_`-separated stem must be read as three words, and only the unlinked prose hit found"
        );
        assert!(
            mentions[0].1.contains("Verenoth"),
            "the excerpt must show the hit: {:?}",
            mentions[0].1
        );

        // The file is not a backlink or a mention of itself.
        assert!(!back.iter().any(|(p, _, _)| p == "Locations/Verenoth-Landing_Docks.md"));
        assert!(!mpaths.contains(&"Locations/Verenoth-Landing_Docks.md"));

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: `GUI_GAP_REGISTER.md` **VA-02**, end to end against a real folder:
    /// a template is found, a note is created from it at v3's own path, the
    /// author's prompts survive, an existing note is refused, and the new
    /// note is attachable by the ordinary path -- which is the proof that
    /// this creates a *real* note rather than a special one.
    #[test]
    fn a_note_is_created_from_a_template_and_never_over_one() {
        let root = scratch("template");
        std::fs::write(
            root.join("Settlement Template.md"),
            "## Settlement Profile: [Name]

**Former Names:** [If applicable]

### History

[Key events.]
",
        )
        .unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        let ts = s.templates(100).unwrap();
        assert_eq!(ts.len(), 1, "the hand-authored note is not a template");
        assert_eq!(ts[0].rel, "Settlement Template.md");

        let rel = template::suggested_path(EntityKind::Settlement, "Kel Var");
        assert_eq!(rel, "Settlements/Kel Var.md");
        let body = s.create_from_template(&ts[0].rel, &rel, "Kel Var", clock()).unwrap();
        assert!(body.starts_with("## Settlement Profile: Kel Var"));
        assert!(body.contains("[If applicable]"), "the author's own prompt is untouched");
        assert_eq!(s.read(&rel).unwrap(), body, "what was returned is what is on disk");

        // Refused, not overwritten -- and the file is byte-identical after.
        assert!(matches!(s.create_from_template(&ts[0].rel, &rel, "Someone Else", clock()), Err(Error::AlreadyExists(_))));
        assert_eq!(s.read(&rel).unwrap(), body);
        // The template itself is untouched too.
        assert!(s.read("Settlement Template.md").unwrap().contains("[Name]"));

        // An ordinary attach works on it, heading and all.
        let id = s
            .attach(EntityKind::Settlement, 7, "Kel Var", &rel, Selection::Heading { value: "History".into() })
            .unwrap();
        assert_eq!(s.status(&id), LinkStatus::Connected);
        assert!(s.store.get(&id).unwrap().working_text().contains("[Key events.]"));

        // And a faction, the kind CV-22 added, goes to its own folder.
        let frel = template::suggested_path(EntityKind::Faction, "Draumr League");
        s.create_from_template(&ts[0].rel, &frel, "Draumr League", clock()).unwrap();
        assert!(s.read(&frel).unwrap().contains("Draumr League"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: every template method refuses `Error::NotBound` on an
    /// unbound session rather than panicking or silently doing nothing.
    #[test]
    fn creating_a_note_needs_a_bound_vault() {
        let s = VaultSession::new();
        assert!(matches!(s.create_from_template("T.md", "Settlements/X.md", "X", clock()), Err(Error::NotBound)));
        assert!(matches!(s.templates(10), Err(Error::NotBound)));
        assert!(matches!(s.insert_template("T.md", "", 0, "X", clock()), Err(Error::NotBound)));
    }

    /// A fixed instant for every template test: Sunday 2010-02-14 15:25:50.
    fn clock() -> template::DateTime {
        template::DateTime::new(2010, 2, 14, 15, 25, 50).unwrap()
    }

    /// Protects: Ruling BF end to end on a real directory: the folder comes from a
    /// real `.obsidian/templates.json`, a file named "template" outside it is
    /// NOT offered, `{{title}}`/`{{date}}` fill with the vault's format, and
    /// Templater's `<% %>` survives -- read back from disk.
    #[test]
    fn obsidian_settings_choose_the_folder_and_the_date_format() {
        let root = scratch("obsidian-templates");
        std::fs::create_dir_all(root.join(".obsidian")).unwrap();
        std::fs::create_dir_all(root.join("Templates")).unwrap();
        std::fs::write(root.join(".obsidian/templates.json"), r#"{"folder":"Templates","dateFormat":"DD MMMM YYYY"}"#).unwrap();
        std::fs::write(root.join("Templates/Place.md"), "---\ntags: [place]\n---\n# {{title}}\nMade {{date}} {{time}} for {{Place_Name}}. <% tp.file.title %>\n").unwrap();
        std::fs::write(root.join("Old Template.md"), "not in the folder").unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        let cfg = s.template_config().unwrap();
        assert_eq!(cfg.source, template::Source::Obsidian);
        let ts = s.templates(100).unwrap();
        let rels: Vec<&str> = ts.iter().map(|t| t.rel.as_str()).collect();
        assert_eq!(rels, ["Templates/Place.md"]);

        let body = s.create_from_template("Templates/Place.md", "Settlements/Kel-Var.md", "Kel/Var", clock()).unwrap();
        let want = "---\ntags: [place]\n---\n# Kel-Var\nMade 14 February 2010 15:25 for Kel/Var. <% tp.file.title %>\n";
        assert_eq!(body, want);
        assert_eq!(std::fs::read_to_string(root.join("Settlements/Kel-Var.md")).unwrap(), want, "what is on disk");

        let note = "---\ntags: [town]\n---\nIntro\n";
        let (text, caret) = s.insert_template("Templates/Place.md", note, note.chars().count(), "Aldenmoor", clock()).unwrap();
        assert_eq!(
            text,
            "---\ntags:\n  - town\n  - place\n---\nIntro\n# Aldenmoor\nMade 14 February 2010 15:25 for Aldenmoor. <% tp.file.title %>\n"
        );
        assert_eq!(caret, text.chars().count());
        assert_eq!(std::fs::read_to_string(root.join("Templates/Place.md")).unwrap().lines().nth(3).unwrap(), "# {{title}}", "the template is untouched");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: §16's whole write path for one attached section: attach,
    /// edit the working copy, preview, write back -- and every other byte of
    /// the hand-authored note (frontmatter, other sections) survives intact.
    #[test]
    fn attach_edit_and_write_back_one_section_leaves_the_rest_of_the_note_alone() {
        let root = scratch("section");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), Some("Elaris")).unwrap();
        assert!(s.is_bound());
        assert_eq!(s.list(100).unwrap(), ["Locations/Nareth.md"]);

        let id = s
            .attach(
                EntityKind::Settlement,
                42,
                "Nareth",
                "Locations/Nareth.md",
                Selection::Heading { value: "The Old Quarter".into() },
            )
            .unwrap();
        assert_eq!(s.status(&id), LinkStatus::Connected);
        assert!(s.store.get(&id).unwrap().working_text().contains("Narrow streets"));

        s.set_working_text(&id, "## The Old Quarter\n\nRebuilt after the fire of 812.\n").unwrap();
        assert_eq!(s.status(&id), LinkStatus::LocalChanges);

        let (preview, hash) = s.preview_section_write(&id).unwrap();
        assert!(preview.contains("Rebuilt after the fire of 812."));
        s.write_section(&id, &hash).unwrap();
        assert_eq!(s.status(&id), LinkStatus::Connected, "the write is not reported as someone else's change");

        let on_disk = std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap();
        assert_eq!(on_disk, preview, "what was previewed is what landed");
        assert!(on_disk.contains("Rebuilt after the fire of 812."));
        assert!(!on_disk.contains("Narrow streets"));
        for kept in [
            "tags: [worldbuilding]",
            "A river town at the third ford. The author wrote this sentence.",
            "Founded in the third age by the Ashfall clans.",
            "Grain downriver, salt up.",
        ] {
            assert!(on_disk.contains(kept), "hand-authored content survived: {kept}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: §16 step 3's hash guard: a write refuses with
    /// `Error::SourceChanged` when the file changed since the preview, not
    /// one byte is written on refusal, and re-previewing against the new
    /// file succeeds without losing either side's edit.
    #[test]
    fn a_source_that_changed_since_the_preview_is_not_overwritten() {
        let root = scratch("conflict");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::Heading { value: "History".into() })
            .unwrap();
        s.set_working_text(&id, "## History\n\nMine.\n").unwrap();
        let (_, hash) = s.preview_section_write(&id).unwrap();

        // The author edits the note in their own editor, in between.
        let theirs = HAND.replace("Grain downriver, salt up.", "Grain downriver, salt up, and wool.");
        std::fs::write(root.join("Locations/Nareth.md"), &theirs).unwrap();
        assert_eq!(s.status(&id), LinkStatus::Stale);

        assert!(matches!(s.write_section(&id, &hash), Err(Error::SourceChanged { .. })));
        assert_eq!(std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap(), theirs, "not one byte written");

        // Re-previewing against the new file succeeds, and still only
        // touches the section.
        let (_, hash2) = s.preview_section_write(&id).unwrap();
        s.write_section(&id, &hash2).unwrap();
        let after = std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap();
        assert!(after.contains("Mine."));
        assert!(after.contains("and wool."), "the author's concurrent edit survived");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the browse panel's own write path -- no link, no section, just a
    /// whole file -- round trips, and carries the same hash-guard
    /// [`Error::SourceChanged`] discipline as [`VaultSession::write_section`]
    /// above, proved the same way: an edit lands between the read and the
    /// write, and the write must refuse rather than clobber it.
    #[test]
    fn a_browsed_files_edit_round_trips_and_refuses_a_concurrent_change() {
        let root = scratch("browse-edit");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        let (text, hash) = s.read_for_edit("Locations/Nareth.md").unwrap();
        assert_eq!(text, HAND, "read_for_edit hands back the raw file, not a section");

        // The ordinary path: nobody else touched the file, the write lands.
        let edited = text.replace("Narrow streets, older than the walls.", "Narrow streets, newly cobbled.");
        let new_hash = s.write_file("Locations/Nareth.md", &edited, &hash).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap(), edited);
        assert_ne!(new_hash, hash, "the file changed, so must its hash");

        // The conflict path: read again, then someone else's editor changes
        // the file before this session writes its own edit back.
        let (text2, hash2) = s.read_for_edit("Locations/Nareth.md").unwrap();
        let theirs = text2.replace("newly cobbled.", "cobbled last spring.");
        std::fs::write(root.join("Locations/Nareth.md"), &theirs).unwrap();

        let mine = text2.replace("newly cobbled.", "cobbled in my own edit.");
        assert!(matches!(s.write_file("Locations/Nareth.md", &mine, &hash2), Err(Error::SourceChanged { .. })));
        assert_eq!(std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap(), theirs, "not one byte of the external edit was overwritten");

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: VE-4's "an unchanged note is not written". The guard passes (same hash) and the text
    /// is byte-identical to the file, yet the file's modification time must not move and no temp file
    /// may be left, because a sync tool or Obsidian watching the folder would otherwise wake for no edit.
    #[test]
    fn writing_a_notes_own_text_back_touches_nothing() {
        let root = scratch("ve4-unchanged");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let p = root.join("Locations/Nareth.md");
        let (text, hash) = s.read_for_edit("Locations/Nareth.md").unwrap();
        let before = std::fs::metadata(&p).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(60));
        let h = s.write_file("Locations/Nareth.md", &text, &hash).unwrap();
        assert_eq!(h, hash, "the hash of an unchanged write is the hash it was given");
        assert_eq!(std::fs::metadata(&p).unwrap().modified().unwrap(), before, "mtime moved: the note was rewritten");
        // And a one-character change is still written (the skip is not a blanket no-op).
        s.write_file("Locations/Nareth.md", &format!("{text}x"), &hash).unwrap();
        assert!(std::fs::read_to_string(&p).unwrap().ends_with('x'));
        assert!(std::fs::metadata(&p).unwrap().modified().unwrap() > before);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: VE-4's three refusals that are not a conflict, each classed by `write_kind` and each
    /// leaving the disk exactly as it was: a read-only note (never replaced, on any host), a note
    /// deleted outside Cartalith (never silently recreated by an autosave), and a vault folder that is
    /// gone. A stray `.cartalith-tmp` after any of them is a failure.
    #[test]
    fn a_write_that_cannot_land_is_classed_and_leaves_the_disk_alone() {
        let root = scratch("ve4-refusals");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let rel = "Locations/Nareth.md";
        let p = root.join(rel);
        let (text, hash) = s.read_for_edit(rel).unwrap();
        let no_tmp = |dir: &std::path::Path| {
            std::fs::read_dir(dir).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".cartalith-tmp"))
        };

        // Read-only.
        let mut perm = std::fs::metadata(&p).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&p, perm.clone()).unwrap();
        let e = s.write_file(rel, &format!("{text}mine"), &hash).unwrap_err();
        perm.set_readonly(false);
        std::fs::set_permissions(&p, perm).unwrap();
        assert_eq!(e.write_kind(), "readonly", "{e}");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), text, "a read-only note was replaced");
        assert!(no_tmp(p.parent().unwrap()));

        // Deleted outside Cartalith.
        std::fs::remove_file(&p).unwrap();
        let e = s.write_file(rel, &format!("{text}mine"), &hash).unwrap_err();
        assert_eq!(e.write_kind(), "missing", "{e}");
        assert!(!p.exists(), "an autosave recreated a deleted note");
        // `create_file` is the deliberate way back, and it never overwrites.
        s.create_file(rel, "mine").unwrap();
        assert!(matches!(s.create_file(rel, "again"), Err(Error::AlreadyExists(_))));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "mine");
        assert_eq!(Error::AlreadyExists(String::new()).write_kind(), "exists");

        // The conflict class.
        let e = s.write_file(rel, "x", "0000000000000000").unwrap_err();
        assert_eq!(e.write_kind(), "conflict");

        // The vault folder vanishes.
        std::fs::remove_dir_all(&root).unwrap();
        let e = s.write_file(rel, &text, &hash).unwrap_err();
        assert_eq!(e.write_kind(), "unavailable", "{e}");
        assert!(!root.exists(), "a write recreated the vault folder");
    }

    /// Protects: Ruling GT's overwrite guard at the vault layer: `write_generated` creates a missing file,
    /// rewrites one its `is_ours` accepts, and leaves any other existing file byte-identical (`Ok(false)`),
    /// creating the folder it lives in.
    #[test]
    fn write_generated_never_replaces_a_file_it_does_not_own() {
        let root = scratch("generated");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let ours = |t: &str| t.starts_with("GEN");
        let rel = "_cartalith/Consolidated timeline.md";
        assert!(s.write_generated(rel, "GEN one", ours).unwrap());
        assert_eq!(std::fs::read_to_string(root.join(rel)).unwrap(), "GEN one");
        assert!(s.write_generated(rel, "GEN two", ours).unwrap(), "its own file is rewritten");
        assert_eq!(std::fs::read_to_string(root.join(rel)).unwrap(), "GEN two");
        std::fs::write(root.join(rel), "my own note").unwrap();
        assert!(!s.write_generated(rel, "GEN three", ours).unwrap(), "an unmarked file is refused");
        assert_eq!(std::fs::read_to_string(root.join(rel)).unwrap(), "my own note", "and left untouched");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: VE-4's Windows hazard, "rename over a file another program holds open". A process that
    /// opened the note without `FILE_SHARE_DELETE` (the way many editors and sync clients do) makes the
    /// rename fail; the write must then report an error, leave the original bytes, and remove its temp
    /// file, never truncate or half-write. Windows only: POSIX renames over an open file freely.
    #[cfg(windows)]
    #[test]
    fn a_note_another_program_holds_open_is_not_damaged_by_a_failed_write() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = scratch("ve4-locked");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let rel = "Locations/Nareth.md";
        let p = root.join(rel);
        let (text, hash) = s.read_for_edit(rel).unwrap();
        // 1 = FILE_SHARE_READ: readers allowed, delete/rename/write not.
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap();
        let r = s.write_file(rel, &format!("{text}mine"), &hash);
        drop(held);
        assert!(r.is_err(), "the rename over a held file should have been refused");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), text, "the held note changed");
        assert!(std::fs::read_dir(p.parent().unwrap()).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".cartalith-tmp")));
        // Once released, the same write goes through with the same hash.
        s.write_file(rel, &format!("{text}mine"), &hash).unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: §32's "heading renamed", from the one direction V1 can actually
    /// control: the user renames the heading *in Cartalith* and writes back.
    /// The link has to follow, or Cartalith immediately refuses to read a
    /// section it just wrote itself.
    #[test]
    fn renaming_a_heading_in_the_working_copy_moves_the_link_with_it() {
        let root = scratch("rename");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Settlement, 7, "Nareth", "Locations/Nareth.md", Selection::Heading { value: "History".into() })
            .unwrap();
        s.set_working_text(&id, "## Chronicle\n\nRewritten.\n").unwrap();
        let (_, hash) = s.preview_section_write(&id).unwrap();
        s.write_section(&id, &hash).unwrap();

        assert_eq!(s.store.get(&id).unwrap().selection, Selection::Heading { value: "Chronicle".into() });
        assert_eq!(s.status(&id), LinkStatus::Connected);
        // And the link still reads: a reload finds the renamed section.
        s.reload(&id).unwrap();
        assert!(s.store.get(&id).unwrap().working_text().contains("Rewritten."));
        let on_disk = std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap();
        assert!(on_disk.contains("## Chronicle"));
        assert!(!on_disk.contains("## History"));
        assert!(on_disk.contains("Narrow streets, older than the walls."), "the neighbouring section is untouched");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: `reload` throws away any local edit and re-reads the
    /// source, leaving the link in whatever status the source now reports.
    #[test]
    fn reload_discards_the_working_copy_and_re_syncs() {
        let root = scratch("reload");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Province, 3, "Lower Nareth", "Locations/Nareth.md", Selection::WholeDocument)
            .unwrap();
        s.set_working_text(&id, "clobbered").unwrap();
        assert!(s.store.get(&id).unwrap().has_local_changes());
        s.reload(&id).unwrap();
        assert!(!s.store.get(&id).unwrap().has_local_changes());
        assert_eq!(s.store.get(&id).unwrap().working_text(), HAND);
        assert_eq!(s.status(&id), LinkStatus::Connected);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: §23/§24's whole block lifecycle -- insert (`BlockAction::
    /// Inserted`), update in place (`Replaced`) and remove -- each leaving
    /// the rest of the hand-authored note untouched, ending with the file
    /// exactly as it was before the block existed.
    #[test]
    fn the_cartalith_block_is_written_updated_and_removed_without_disturbing_the_note() {
        let root = scratch("block");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let selected: Vec<String> = ["name", "settlement_type", "population"].iter().map(|x| x.to_string()).collect();
        let body = export::render_body("Cartalith", &selected, &|k| match k {
            "name" => Some("Nareth".into()),
            "settlement_type" => Some("Town".into()),
            "population" => Some("8,420".into()),
            _ => None,
        });

        let (_, hash, action) = s.preview_block_write("Locations/Nareth.md", "settlement:42", &body).unwrap();
        assert!(matches!(action, BlockAction::Inserted(_)));
        s.write_block("Locations/Nareth.md", "settlement:42", &body, &hash).unwrap();
        let v1 = std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap();
        assert!(v1.contains("- Population: 8,420"));
        assert!(v1.contains("Founded in the third age by the Ashfall clans."));

        let body2 = body.replace("8,420", "9,001");
        let (_, hash2, action2) = s.preview_block_write("Locations/Nareth.md", "settlement:42", &body2).unwrap();
        assert!(matches!(action2, BlockAction::Replaced(_)));
        s.write_block("Locations/Nareth.md", "settlement:42", &body2, &hash2).unwrap();
        let v2 = std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap();
        assert!(v2.contains("9,001") && !v2.contains("8,420"));
        assert!(v2.contains("Narrow streets, older than the walls."));

        let h3 = provider::content_hash(&v2);
        assert!(s.remove_block("Locations/Nareth.md", "settlement:42", &h3).unwrap());
        assert_eq!(std::fs::read_to_string(root.join("Locations/Nareth.md")).unwrap(), HAND, "the note is exactly what it was");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the owner's 2026-08-18 amendment: an author-owned field is
    /// filled when empty (including a bracketed placeholder), skipped when
    /// already occupied, the preview shows exactly what the write does, and
    /// nothing is silent -- every field gets a reported outcome.
    #[test]
    fn author_field_population_is_offered_and_never_silent() {
        let root = scratch("fields");
        std::fs::write(
            root.join("Locations/Template.md"),
            "## Settlement Profile: [Name]\n\n**Type:** [City / Town]  \n**Location:** Riverbend  \n\n- **Size / Population:**\n",
        )
        .unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let values = |k: &str| match k {
            "population" => Some("8,420".to_string()),
            "settlement_type" => Some("Town".to_string()),
            "region" => Some("Lower Nareth".to_string()),
            _ => None,
        };
        let (preview, hash, report) = s.preview_field_fill("Locations/Template.md", &values, FieldFill::OnlyIfEmpty).unwrap();
        let by_name: std::collections::BTreeMap<&str, FieldOutcome> =
            report.iter().map(|(n, o)| (n.as_str(), *o)).collect();
        assert_eq!(by_name["Size / Population"], FieldOutcome::Written);
        assert_eq!(by_name["Type"], FieldOutcome::Written, "a [placeholder] counts as empty");
        assert_eq!(by_name["Location"], FieldOutcome::SkippedOccupied, "the author already filled it");
        assert!(preview.contains("**Location:** Riverbend"), "and it is untouched");

        s.write_field_fill("Locations/Template.md", &values, FieldFill::OnlyIfEmpty, &hash).unwrap();
        let on_disk = std::fs::read_to_string(root.join("Locations/Template.md")).unwrap();
        assert_eq!(on_disk, preview);
        assert!(on_disk.contains("- **Size / Population:** 8,420"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: §27's "usable without the vault": a project opened on a
    /// device that has never seen the folder still has every link, still
    /// reports `LinkStatus::Unbound` rather than crashing, and still reads
    /// its cached text.
    #[test]
    fn a_project_opens_and_reports_honestly_with_no_vault_bound() {
        let root = scratch("unbound");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), Some("Elaris")).unwrap();
        let id = s
            .attach(EntityKind::Continent, 1, "Vantharis", "Locations/Nareth.md", Selection::WholeDocument)
            .unwrap();
        let json = s.to_json();

        // Another device: the project's links, none of its paths.
        let elsewhere = VaultSession::from_json(&json).unwrap();
        assert!(!elsewhere.is_bound());
        assert_eq!(elsewhere.status(&id), LinkStatus::Unbound);
        assert_eq!(elsewhere.store.links.len(), 1);
        assert_eq!(elsewhere.store.vaults[0].display_name, "Elaris");
        assert!(matches!(elsewhere.list(10), Err(Error::NotBound)));
        assert!(elsewhere.store.get(&id).unwrap().working_text().contains("Ashfall clans"), "cached text is still readable");
        let _ = std::fs::remove_dir_all(&root);
    }

    // ---- the owner's 2026-08-25 direction, requirement by requirement ----

    /// Protects: **Requirement 3.** A person types a word; the vault answers by name
    /// and by content, and says which of the two it could actually do.
    #[test]
    fn search_finds_notes_by_name_and_by_content_and_says_when_it_could_not_look() {
        let root = scratch("search");
        std::fs::write(root.join("Locations/Kelvhold.md"), "# Kelvhold\n\nA hill fort.\n").unwrap();
        std::fs::write(root.join("Customs.md"), "# Customs\n\nThe riverlands wed at the ford.\n").unwrap();
        std::fs::write(root.join("Elsewhere.md"), "# Elsewhere\n\nNothing relevant whatsoever.\n").unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        // Before the index exists, only names can be searched -- and that
        // must be *reported*, or an empty answer reads as an absence.
        let before = s.search("riverlands", 20, 20).unwrap();
        assert!(!before.indexed, "no index, so the body of no note was read");
        assert!(before.hits.is_empty());
        assert_eq!(before.scanned, 0, "and nothing was opened to find that out");

        // A name search works with no index at all, and opens nothing.
        let by_name = s.search("nareth", 20, 20).unwrap();
        assert_eq!(by_name.hits.len(), 1);
        assert_eq!(by_name.hits[0].rel, "Locations/Nareth.md");
        assert!(by_name.hits[0].in_name);
        assert_eq!(by_name.scanned, 0, "a name hit costs no file read");

        s.refresh_backlinks(500).unwrap();
        let hit = s.search("riverlands", 20, 20).unwrap();
        assert!(hit.indexed);
        assert_eq!(hit.hits.len(), 1, "{:?}", hit.hits);
        assert_eq!(hit.hits[0].rel, "Customs.md");
        assert!(!hit.hits[0].in_name);
        assert!(hit.hits[0].excerpt.to_lowercase().contains("riverlands"), "{:?}", hit.hits[0]);

        // A note matching by name is not also listed as a content hit.
        let both = s.search("kelvhold", 20, 20).unwrap();
        assert_eq!(both.hits.len(), 1, "one note, one row: {:?}", both.hits);
        assert!(both.hits[0].in_name);

        // No matches is empty and not an error -- the failure path.
        let none = s.search("zzzznotintheworld", 20, 20).unwrap();
        assert!(none.hits.is_empty());
        assert!(!none.truncated, "an honest empty answer is not a truncated one");
        // An empty query is empty, not "everything".
        assert!(s.search("   ", 20, 20).unwrap().hits.is_empty());
        // Two characters is name-only: confirming it would mean reading the
        // whole vault, which is what the index exists to avoid.
        let short = s.search("ri", 20, 20).unwrap();
        assert!(short.hits.iter().all(|h| h.in_name));
        assert_eq!(short.scanned, 0);
        // The cap is real.
        let capped = s.search("md", 1, 20).unwrap();
        assert!(capped.hits.len() <= 1);

        // And with no vault bound at all it refuses rather than lying.
        let elsewhere = VaultSession::from_json(&s.to_json()).unwrap();
        assert!(matches!(elsewhere.search("x", 10, 10), Err(Error::NotBound)));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: **Requirement 4.** Attaching a note copies its information into
    /// Cartalith's own JSON, it survives the round trip, and it reads back
    /// per entity with the vault disconnected.
    #[test]
    fn a_notes_information_is_copied_into_the_json_and_reads_back_without_the_vault() {
        let root = scratch("copy");
        std::fs::write(
            root.join("Locations/Kelvhold.md"),
            "---\ntype: hill fort\nculture: highland\n---\n\n# Kelvhold\n\n**Type:** Fort  \n**Ruling authority:** [Who?]\n\n## History\n\nOld.\n",
        )
        .unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), Some("Elaris")).unwrap();

        // Read a file's data before committing to anything -- what a search
        // result shows.
        let peek = s.document_data("Locations/Kelvhold.md").unwrap();
        assert_eq!(peek.frontmatter.get("culture").map(String::as_str), Some("highland"));

        // Attaching *one section* still copies the whole document's data,
        // because the fields live outside the section the user picked.
        let id = s
            .attach(EntityKind::Settlement, 42, "Kelvhold", "Locations/Kelvhold.md", Selection::Heading { value: "History".into() })
            .unwrap();
        let d = &s.store.get(&id).unwrap().imported_data;
        assert_eq!(d.frontmatter.get("type").map(String::as_str), Some("hill fort"));
        assert_eq!(d.fields.get("Type").map(String::as_str), Some("Fort"));
        assert!(!d.fields.contains_key("Ruling authority"), "an unanswered prompt is not data");
        assert_eq!(d.len(), 3);
        // Two surfaces, kept apart: the same word means different things.
        assert_ne!(d.frontmatter.get("type"), d.fields.get("Type"));

        // It is in the JSON -- which is the owner's sentence, literally.
        let json = s.to_json();
        assert!(json.contains("\"imported_data\""), "{json}");
        assert!(json.contains("hill fort"));

        // And it reads back on a device that has never seen the folder.
        let elsewhere = VaultSession::from_json(&json).unwrap();
        assert!(!elsewhere.is_bound());
        let rows = elsewhere.entity_data(EntityKind::Settlement, 42);
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert!(rows.iter().all(|(rel, _, _, _)| rel == "Locations/Kelvhold.md"), "provenance is carried");
        assert!(rows.iter().any(|(_, o, k, v)| *o == "frontmatter" && k == "culture" && v == "highland"));
        assert!(rows.iter().any(|(_, o, k, v)| *o == "field" && k == "Type" && v == "Fort"));
        assert!(elsewhere.entity_data(EntityKind::Settlement, 999).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the failure path the copy has to survive: a note whose frontmatter is
    /// malformed must still attach, and must contribute nothing rather than
    /// something wrong.
    #[test]
    fn a_note_with_malformed_frontmatter_still_attaches_and_copies_nothing_wrong() {
        let root = scratch("malformed");
        std::fs::write(
            root.join("Locations/Broken.md"),
            "---\ntype: town\nthis line has no colon\n  indented: value\ntype: city\n\n# Broken\n\nThe block above was never closed.\n",
        )
        .unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Settlement, 1, "Broken", "Locations/Broken.md", Selection::WholeDocument)
            .unwrap();
        let d = &s.store.get(&id).unwrap().imported_data;
        assert!(d.is_empty(), "an unterminated block is not frontmatter: {d:?}");
        assert!(s.store.get(&id).unwrap().working_text().contains("never closed"), "the prose came through regardless");
        assert_eq!(s.status(&id), LinkStatus::Connected, "a malformed note is not a broken link");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the copy tracks the link's own staleness and nothing else: a note that
    /// changed reports Stale, the copy is still the old one until *Reload*,
    /// and reload moves text, data and hash together.
    #[test]
    fn a_note_that_changed_after_the_copy_is_stale_until_reload_moves_both_halves() {
        let root = scratch("copystale");
        let note = "---\npopulation: 8420\n---\n\n# Nareth\n\n## History\n\nOld.\n";
        std::fs::write(root.join("Locations/Nareth.md"), note).unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::WholeDocument)
            .unwrap();
        assert_eq!(s.store.get(&id).unwrap().imported_data.frontmatter["population"], "8420");

        std::fs::write(root.join("Locations/Nareth.md"), note.replace("8420", "9001")).unwrap();
        assert_eq!(s.status(&id), LinkStatus::Stale, "one staleness idea, and it already covers the copy");
        assert_eq!(
            s.store.get(&id).unwrap().imported_data.frontmatter["population"], "8420",
            "the copy is Cartalith's until the user asks for the new one"
        );

        s.reload(&id).unwrap();
        assert_eq!(s.status(&id), LinkStatus::Connected);
        assert_eq!(s.store.get(&id).unwrap().imported_data.frontmatter["population"], "9001");
        assert!(s.store.get(&id).unwrap().working_text().contains("9001"), "text and data moved together");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: writing a section back re-syncs the link's hash, so it must re-sync
    /// the copy too — otherwise a field edited inside that section leaves a
    /// stale copy sitting under a Connected status.
    #[test]
    fn writing_a_section_back_refreshes_the_copy_it_just_invalidated() {
        let root = scratch("copywrite");
        std::fs::write(
            root.join("Locations/Nareth.md"),
            "# Nareth\n\n## Facts\n\n**Size / Population:** 8,420\n\n## Trade\n\nGrain.\n",
        )
        .unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s
            .attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::Heading { value: "Facts".into() })
            .unwrap();
        assert_eq!(s.store.get(&id).unwrap().imported_data.fields["Size / Population"], "8,420");

        s.set_working_text(&id, "## Facts\n\n**Size / Population:** 9,001\n").unwrap();
        let (_, hash) = s.preview_section_write(&id).unwrap();
        s.write_section(&id, &hash).unwrap();

        assert_eq!(s.status(&id), LinkStatus::Connected);
        assert_eq!(
            s.store.get(&id).unwrap().imported_data.fields["Size / Population"], "9,001",
            "no stale copy under a Connected status"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: **Requirement 5's missing half.** The "always" preference is real
    /// state, it round-trips, it is device state rather than project data,
    /// and a name nobody defined does not quietly disarm a confirmation.
    #[test]
    fn the_confirm_always_preference_persists_and_never_travels_with_a_project() {
        let root = scratch("prefs");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), Some("Elaris")).unwrap();
        s.attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::WholeDocument).unwrap();

        assert!(!s.prefs.get("section"), "every dialog is asked for by default");
        assert!(s.prefs.set("section", true));
        assert!(s.prefs.get("section"));
        assert!(!s.prefs.get("block"), "one switch, one dialog");
        assert!(!s.prefs.set("everything", true), "an undefined name changes nothing");
        assert!(!s.prefs.get("everything"));

        let round = WritePrefs::from_json(&s.prefs.to_json()).unwrap();
        assert_eq!(round, s.prefs);
        assert_eq!(WritePrefs::from_json("").unwrap(), WritePrefs::default(), "a blank file asks every time");
        assert!(WritePrefs::from_json("{\"nonsense\"").is_err());

        // It is not in the portable store, and does not come back with it.
        let json = s.to_json();
        assert!(!json.contains("always_section"), "prefs are device state: {json}");
        assert!(!VaultSession::from_json(&json).unwrap().prefs.get("section"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: **Requirement 2.** A culture is attachable, and its id is the only one
    /// in this system that a regenerate cannot move.
    #[test]
    fn a_culture_is_an_addressable_entity_with_a_permanent_id() {
        let root = scratch("culture");
        std::fs::write(root.join("Riverlands.md"), "---\nkind: culture\n---\n\n# The Riverlands\n\nThey wed at the ford.\n").unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let id = s.attach(EntityKind::Culture, 4, "riverlands", "Riverlands.md", Selection::WholeDocument).unwrap();
        assert_eq!(s.store.get(&id).unwrap().entity_key(), "culture:4");
        assert_eq!(EntityKind::parse("culture"), Some(EntityKind::Culture));
        assert_eq!(s.entity_data(EntityKind::Culture, 4).len(), 1);
        // A culture is not a settlement, however alike the ids look.
        assert!(s.store.links_for(EntityKind::Settlement, 4).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: attaching a heading that is not in the document fails the
    /// attach itself, with no half-made link left in the store.
    #[test]
    fn attaching_a_section_that_does_not_exist_fails_at_attach_time() {
        let root = scratch("badsec");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        assert!(matches!(
            s.attach(EntityKind::Settlement, 1, "x", "Locations/Nareth.md", Selection::Heading { value: "Nope".into() }),
            Err(Error::Section(SectionError::NotFound(_)))
        ));
        assert!(s.store.links.is_empty(), "no half-made link left behind");
        let _ = std::fs::remove_dir_all(&root);
    }

    // ---- milestone 4: `VaultSession` does not care what backs a provider ----

    /// An in-memory stand-in for a `content://` tree — no `std::fs` under it
    /// at all, the way `cartalith-godot`'s real Storage-Access-Framework
    /// provider will have none either. `Rc` so a test can hold a second
    /// handle to the same map and mutate it "from outside Cartalith",
    /// standing in for another app writing through the same SAF grant.
    #[derive(Debug, Default, Clone)]
    struct FakeProvider {
        files: std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<String, String>>>,
    }

    impl FakeProvider {
        /// A fake vault pre-loaded with `(path, text)` pairs.
        fn seeded(files: &[(&str, &str)]) -> Self {
            let map = files.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            FakeProvider { files: std::rc::Rc::new(std::cell::RefCell::new(map)) }
        }

        /// Writes as if some other app on the device changed the file
        /// through the same grant — bypassing every guard `VaultSession`
        /// itself provides, exactly what `std::fs::write` does directly
        /// against the real folder in the `FsVault`-backed version of this
        /// test.
        fn write_external(&self, rel: &str, text: &str) {
            self.files.borrow_mut().insert(rel.to_string(), text.to_string());
        }
    }

    impl provider::VaultProvider for FakeProvider {
        /// Always reachable — this fake has no "unreachable" state to model.
        fn available(&self) -> bool {
            true
        }
        /// Every key in the map, capped at `limit`.
        fn list_markdown(&self, limit: usize) -> Result<Vec<String>, VaultError> {
            let mut out: Vec<String> = self.files.borrow().keys().cloned().collect();
            out.truncate(limit);
            Ok(out)
        }
        /// The text at `rel`, or a not-found `VaultError`.
        fn read(&self, rel: &str) -> Result<String, VaultError> {
            self.files.borrow().get(rel).cloned().ok_or_else(|| {
                VaultError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, rel.to_string()))
            })
        }
        /// A synthetic `FileMeta`: always `modified: 0` (this fake carries no
        /// clock), and the real byte length so hash-guard tests still see a
        /// changed length where they expect one.
        fn meta(&self, rel: &str) -> Result<FileMeta, VaultError> {
            let text = self.read(rel)?;
            Ok(FileMeta { modified: 0, len: text.len() as u64 })
        }
        /// Whether `rel` is in the map.
        fn exists(&self, rel: &str) -> bool {
            self.files.borrow().contains_key(rel)
        }
        /// Inserts or overwrites `rel`'s text in the map.
        fn write(&self, rel: &str, text: &str) -> Result<(), VaultError> {
            self.files.borrow_mut().insert(rel.to_string(), text.to_string());
            Ok(())
        }
        /// A fixed, recognisable label so a failing assertion names this
        /// provider rather than a real path.
        fn describe(&self) -> String {
            "fake://vault".to_string()
        }
    }

    /// Protects: milestone 4's whole claim, proven rather than asserted: every
    /// property `FsVault`'s own tests establish — list, attach, edit,
    /// hash-guarded write, and the source-changed refusal that stops
    /// Cartalith clobbering a concurrent edit — holds through *any*
    /// [`VaultProvider`], not only the filesystem one. If this compiles and
    /// passes, `cartalith-godot`'s `SafVaultProvider` slotting in beside
    /// [`FsVault`] is a real claim about `VaultSession`, not just about the
    /// trait's shape.
    #[test]
    fn a_non_filesystem_provider_supports_the_full_attach_edit_write_cycle() {
        let mut s = VaultSession::new();
        let provider = FakeProvider::seeded(&[("Locations/Nareth.md", HAND)]);
        let external = provider.clone(); // same map: "another app" writing through the same grant
        let id = s.connect_provider(Box::new(provider), Some("Fake SAF Vault")).unwrap();
        assert!(id.starts_with("vault_"));
        assert!(s.is_bound());
        assert_eq!(s.list(100).unwrap(), ["Locations/Nareth.md"]);
        assert!(s.vault().unwrap().as_fs_vault().is_none(), "a non-filesystem provider has no PathBuf to give");

        let link = s
            .attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::Heading { value: "History".into() })
            .unwrap();
        assert_eq!(s.status(&link), LinkStatus::Connected);

        s.set_working_text(&link, "## History\n\nRewritten through the fake SAF path.\n").unwrap();
        let (_, hash) = s.preview_section_write(&link).unwrap();
        s.write_section(&link, &hash).unwrap();

        let after = s.read("Locations/Nareth.md").unwrap();
        assert!(after.contains("Rewritten through the fake SAF path."));
        assert!(!after.contains("Founded in the third age by the Ashfall clans."), "the History section was replaced");
        assert!(after.contains("Narrow streets, older than the walls."), "the sibling section survived untouched");

        // The same conflict guard `FsVault`'s own
        // `a_source_that_changed_since_the_preview_is_not_overwritten` proves,
        // now through the other implementation.
        s.set_working_text(&link, "## History\n\nSecond edit.\n").unwrap();
        let (_, stale_hash) = s.preview_section_write(&link).unwrap();
        external.write_external("Locations/Nareth.md", &after.replace("Grain downriver, salt up.", "Grain downriver, salt up, and wool."));
        assert_eq!(s.status(&link), LinkStatus::Stale);
        assert!(matches!(s.write_section(&link, &stale_hash), Err(Error::SourceChanged { .. })));

        let (_, fresh_hash) = s.preview_section_write(&link).unwrap();
        s.write_section(&link, &fresh_hash).unwrap();
        let after2 = s.read("Locations/Nareth.md").unwrap();
        assert!(after2.contains("Second edit."));
        assert!(after2.contains("and wool."), "the concurrent external edit survived");
    }

    /// A provider that always reports itself unreachable -- every other
    /// method is a stub that is never meant to be called, since
    /// `VaultSession::connect_provider` must refuse before reaching them.
    #[derive(Debug)]
    struct NeverAvailable;
    impl provider::VaultProvider for NeverAvailable {
        /// Always `false`: the one behaviour this fixture exists to have.
        fn available(&self) -> bool {
            false
        }
        /// Unreachable in practice; a stub so the trait is satisfied.
        fn list_markdown(&self, _limit: usize) -> Result<Vec<String>, VaultError> {
            Ok(Vec::new())
        }
        /// Unreachable in practice; a stub so the trait is satisfied.
        fn read(&self, _rel: &str) -> Result<String, VaultError> {
            Ok(String::new())
        }
        /// Unreachable in practice; a stub so the trait is satisfied.
        fn meta(&self, _rel: &str) -> Result<FileMeta, VaultError> {
            Ok(FileMeta { modified: 0, len: 0 })
        }
        /// Unreachable in practice; a stub so the trait is satisfied.
        fn exists(&self, _rel: &str) -> bool {
            false
        }
        /// Unreachable in practice; a stub so the trait is satisfied.
        fn write(&self, _rel: &str, _text: &str) -> Result<(), VaultError> {
            Ok(())
        }
        /// A fixed label for a failing assertion to name.
        fn describe(&self) -> String {
            "never://reachable".to_string()
        }
    }

    /// Protects: the same refusal `connect` gives a missing directory
    /// (`a_missing_root_is_reported_not_panicked` in `provider.rs`), proven
    /// for the generic entry point too: a provider that cannot be reached
    /// right now must never be registered as if it were.
    #[test]
    fn connect_provider_refuses_a_provider_that_reports_itself_unavailable() {
        let mut s = VaultSession::new();
        assert!(s.connect_provider(Box::new(NeverAvailable), None).is_err());
        assert!(!s.is_bound());
        assert!(s.store.vaults.is_empty(), "no vault registered for a binding that was never reachable");
    }

    // ---- the editor's helpers never panic ----

    /// Protects: the promise every pure helper behind the editor's `#[func]`s
    /// makes -- never panic on any text, since a panic would cross the gdext
    /// boundary and take the Godot process down. Each hostile text
    /// (unterminated fences and frontmatter, lone brackets and backticks, bad
    /// percent escapes, a BOM, CRLF, `İ` whose lowercase is two characters, a
    /// combining mark, long bracket and backtick runs) goes through every
    /// helper, at every caret, every line and every small range. The test
    /// passes by finishing.
    #[test]
    fn the_editor_helpers_never_panic_on_hostile_text() {
        use frontmatter::FrontmatterValue;
        let long_open = "[[".repeat(200);
        let long_ticks = "`".repeat(301);
        let mut texts: Vec<&str> = vec![
            "", "\u{feff}", "---", "---\n", "---\r\n---\r\n", "---\nk: v", "---\n- x\n---\n", "```", "```\n[[a]]",
            "~~~\n```\n", "`", "``", "\\", "\\`", "[[", "]]", "[[|]]", "[[#]]", "[[#^]]", "![[", "![[]]", "[](", "[a](",
            "[a](<", "[a](<b", "[a](b \"t", "[a](b (t", "%", "[a](%", "[a](%zz)", "[a](%e9)", "[a](%C3)", "é", "🜂",
            "a\u{301}", "İ", "ẞ", "#", "# ", "#1", "#é", "- [", "- [ ]", "- [x", "1. [ ]", "> - [ ] x",
            "1234567890. [ ] x", "\r", "\r\n", "\n\n\n", "[[İ|é]] #tag/x `c` [y](./a%20b.md#H) ![[m.png|3]] - [ ] t",
        ];
        texts.push(&long_open);
        texts.push(&long_ticks);
        for t in texts {
            let n = t.chars().count();
            let _ = (notelinks::link_spans(t), notelinks::outgoing_links(t));
            for off in 0..=n + 1 {
                let _ = notelinks::link_at(t, off);
            }
            let _ = (noteedit::headings(t), noteedit::tags(t), noteedit::word_count(t));
            for name in ["a", "İ", "é", "[["] {
                let _ = noteedit::mention_spans(t, name);
            }
            for line in 0..=t.lines().count() + 1 {
                let _ = noteedit::toggle_task(t, line);
            }
            let m = n.min(12) + 1;
            for s in 0..=m {
                for e in s..=m {
                    let _ = noteedit::link_mention(t, s, e, "Target");
                }
            }
            let _ = frontmatter::aliases(t);
            let _ = frontmatter::frontmatter_set(t, "k", &FrontmatterValue::Text(t.to_string()));
            let _ = frontmatter::frontmatter_set(t, "k", &FrontmatterValue::List(vec!["a".to_string()]));
            let _ = frontmatter::frontmatter_remove(t, "k");
            let c = vec![suggest::Candidate { name: t.to_string(), path: format!("{t}.md"), aliases: vec![t.to_string()], ..Default::default() }];
            let _ = suggest::suggest(t, &c, 5);
            let files = vec![("A.md".to_string(), t.to_string()), ("C.md".to_string(), t.to_string())];
            let _ = notelinks::rename_plan("A.md", "B/A.md", &files);
        }
    }

    // ---- VE-6: rename with link rewriting ----

    /// Protects: VE-6's bar end to end on a real folder -- the note moves to
    /// another folder with its text intact; the note that linked it by a path
    /// that would break is rewritten with its alias and heading kept, and the
    /// note that linked it by its unique name is not touched; the entity's
    /// `KnowledgeLink` follows and stays `Connected` (a note moved outside
    /// Cartalith reads `Missing`); the preview's counts match what happened;
    /// and the backlink index already knows the new path. Also that
    /// Protects: (VE-5): the Tags index counts notes, not mentions; groups spellings case-insensitively;
    /// reads frontmatter and inline tags and ignores code; orders by use then name; and reports a partial
    /// scan as partial (`scanned` < `total`) instead of as the whole.
    #[test]
    fn the_tag_index_counts_notes_groups_spellings_and_admits_a_partial_scan() {
        let root = scratch("tags");
        let put = |rel: &str, text: &str| std::fs::write(root.join(rel), text).unwrap();
        put("A.md", "---
tags: [Town, port]
---
#town again #town
```
#incode
```
");
        put("B.md", "A #town and a #River.
");
        put("C.md", "#river #Rapids
");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let ix = s.tag_index(100).unwrap();
        assert_eq!((ix.scanned, ix.total), (4, 4), "A, B, C and the fixture's Locations/Nareth.md");
        let got: Vec<(String, usize)> = ix.tags.iter().map(|t| (t.tag.clone(), t.notes.len())).collect();
        assert_eq!(
            got,
            vec![("River".into(), 2), ("Town".into(), 2), ("port".into(), 1), ("Rapids".into(), 1), ("worldbuilding".into(), 1)],
            "most-used first, ties by name (river before town); Town (A and B), River (B and C); #incode is code"
        );
        assert_eq!(ix.tags[1].notes, vec!["A.md".to_string(), "B.md".to_string()]);
        assert_eq!(ix.tags[0].notes, vec!["B.md".to_string(), "C.md".to_string()]);
        let part = s.tag_index(1).unwrap();
        assert_eq!((part.scanned, part.total), (1, 4), "a capped scan says it is partial");
    }

    /// Protects: (Ruling DY, the 2 000-note cap gone): a vault of more than 2 000 notes is fully
    /// listed, fully tag-scanned (`vault_bridge`'s non-positive `max_reads` is `LIST_CAP`) and
    /// searched for templates with `LIST_CAP`, including a template and a tag that sit past the
    /// 2 000th note. MUTATION: set the limit passed below back to 2000 and every assertion fails.
    #[test]
    fn a_vault_past_two_thousand_notes_is_fully_indexed() {
        let root = scratch("past2000");
        let n = 2_100usize;
        for i in 0..n {
            let text = if i == n - 1 { "#lasttag
".to_string() } else { "plain
".to_string() };
            std::fs::write(root.join(format!("n{i:05}.md")), text).unwrap();
        }
        std::fs::write(root.join("zz-template.md"), "# T
").unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let ix = s.tag_index(LIST_CAP).unwrap();
        assert!(ix.total > 2_000 && ix.scanned == ix.total, "all {} notes scanned, got {}/{}", n + 1, ix.scanned, ix.total);
        assert!(ix.tags.iter().any(|t| t.tag == "lasttag"), "the tag on a late note is indexed");
        let t = s.templates(LIST_CAP).unwrap();
        assert!(t.iter().any(|t| t.rel == "zz-template.md"), "a template past the 2 000th file is found: {t:?}");
    }

    /// Protects: `resolve_link` and `note_candidates` read the same vault, the latter
    /// offering an alias from the index.
    #[test]
    fn a_rename_moves_the_note_rewrites_its_links_and_the_entity_link_follows() {
        let root = scratch("rename");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put("Journal/Thaw.md", "To [[Locations/Nareth|the ford]] and [[Locations/Nareth#History]].\n");
        put("Journal/Spring.md", "Back at [[Nareth]].\n");
        put("People/Aldis.md", "---\naliases: [The Ferryman]\n---\nNo links.\n");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let link = s.attach(EntityKind::Settlement, 42, "Nareth", "Locations/Nareth.md", Selection::WholeDocument).unwrap();
        assert_eq!(
            s.resolve_link("Journal/Spring.md", "Nareth").unwrap(),
            notelinks::Resolution::Unique("Locations/Nareth.md".to_string())
        );

        let p = s.rename_preview("Locations/Nareth.md", "Places/Nareth.md").unwrap();
        assert_eq!((p.read, p.unreadable, p.knowledge_links, p.plan.link_count()), (2, 0, 1, 2));
        let o = s.rename("Locations/Nareth.md", "Places/Nareth.md", &p.hash).unwrap();
        assert_eq!(
            o,
            RenameOutcome {
                to: "Places/Nareth.md".to_string(),
                written: vec![("Journal/Thaw.md".to_string(), 2)],
                failed: Vec::new(),
                relinked: 1,
            }
        );
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        assert_eq!(read("Journal/Thaw.md"), "To [[Nareth|the ford]] and [[Nareth#History]].\n");
        assert_eq!(read("Journal/Spring.md"), "Back at [[Nareth]].\n");
        assert_eq!(read("Places/Nareth.md"), HAND);
        assert!(!root.join("Locations/Nareth.md").exists());
        assert_eq!(s.store.get(&link).unwrap().relative_path, "Places/Nareth.md");
        assert_eq!(s.status(&link), LinkStatus::Connected);
        let back: Vec<String> = s.file_backlinks("Places/Nareth.md").into_iter().map(|(p, _, _)| p).collect();
        assert_eq!(back, vec!["Journal/Spring.md", "Journal/Thaw.md"]);

        let cands = s.note_candidates().unwrap();
        let aldis = cands.iter().find(|c| c.path == "People/Aldis.md").unwrap();
        assert_eq!((aldis.name.as_str(), aldis.kind.as_str()), ("Aldis", "note"));
        assert_eq!(aldis.aliases, vec!["The Ferryman".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: VE-6's all-or-report contract: a note that links to the renamed one but is read-only is
    /// never written (its bytes and its time stay), the move and every other rewrite still happen, the
    /// refusal is LISTED in `failed` with its path after the rename, and renaming back (the window's
    /// undo) puts every file back byte for byte -- the stale note simply resolves again.
    #[test]
    fn a_read_only_note_is_reported_not_forced_and_the_rename_back_restores_every_file() {
        let root = scratch("rename-readonly");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        let (a, b, locked) = ("[[Brindle]] and [[Brindle#Trade|shown]]
", "see [md](Brindle.md)
", "ro [[Brindle]]
");
        put("Brindle.md", "# Brindle
## Trade
");
        put("A.md", a);
        put("B.md", b);
        put("Locked.md", locked);
        let mut perm = std::fs::metadata(root.join("Locked.md")).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(root.join("Locked.md"), perm).unwrap();
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();

        let p = s.rename_preview("Brindle.md", "Quillon.md").unwrap();
        assert_eq!(p.plan.link_count(), 4, "A has two, B one, Locked one");
        let o = s.rename("Brindle.md", "Quillon.md", &p.hash).unwrap();
        assert_eq!(o.to, "Quillon.md");
        assert_eq!(o.written, vec![("A.md".to_string(), 2), ("B.md".to_string(), 1)], "the writable notes were rewritten");
        assert_eq!(o.failed.len(), 1, "{:?}", o.failed);
        assert_eq!(o.failed[0].0, "Locked.md", "the refusal names the note");
        assert!(o.failed[0].1.to_lowercase().contains("read-only"), "and says why: {}", o.failed[0].1);
        assert_eq!(read("Locked.md"), locked, "a read-only note is never written");
        assert_eq!(read("A.md"), "[[Quillon]] and [[Quillon#Trade|shown]]
");
        assert_eq!(read("B.md"), "see [md](Quillon.md)
");
        assert!(root.join("Quillon.md").exists() && !root.join("Brindle.md").exists());

        // The undo is a rename back through the same guard.
        let back = s.rename_preview("Quillon.md", "Brindle.md").unwrap();
        let o2 = s.rename("Quillon.md", "Brindle.md", &back.hash).unwrap();
        assert!(o2.failed.is_empty(), "{:?}", o2.failed);
        assert_eq!(read("A.md"), a);
        assert_eq!(read("B.md"), b);
        assert_eq!(read("Locked.md"), locked);
        assert_eq!(read("Brindle.md"), "# Brindle
## Trade
");
        assert!(!root.join("Quillon.md").exists());
        let mut perm = std::fs::metadata(root.join("Locked.md")).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(root.join("Locked.md"), perm).unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: a folder rename end to end on a real vault -- every note
    /// inside moves (nested and an attachment too, since the folder is one
    /// rename), links into it from outside are rewritten, a link by unique name
    /// is not, entity links to notes inside it follow them and stay
    /// `Connected`, the refusals (into itself, a taken name) write nothing,
    /// a stale preview moves nothing, and the undo is the same call with the
    /// two paths swapped and restores every byte. MUTATION: drop the
    /// `relinked` loop's `moves` lookup in `apply_rename` and the binding
    /// assertions fail; call `move_file` for a folder and the move fails.
    #[test]
    fn a_folder_rename_moves_every_note_rewrites_links_and_the_bindings_follow() {
        let root = scratch("folder-rename");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put("Places/Kelvhold.md", "Seat.\n");
        put("Places/Deep/Ford.md", "[k](../Kelvhold.md) ![i](../img/x.png)\n");
        put("Places/img/x.png", "png");
        put("Journal/J.md", "[[Places/Kelvhold]] and [[Ford]].\n");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let link = s.attach(EntityKind::Settlement, 7, "Kelvhold", "Places/Kelvhold.md", Selection::WholeDocument).unwrap();
        let other = s.attach(EntityKind::Landmark, 9, "Ford", "Places/Deep/Ford.md", Selection::WholeDocument).unwrap();

        // Refusals first: nothing may be written by them.
        assert!(matches!(s.folder_rename_preview("Places", "Places/Sub"), Err(Error::Rename(notelinks::RenameError::IntoItself { .. }))));
        assert!(matches!(s.folder_rename_preview("Places", "Locations"), Err(Error::Rename(notelinks::RenameError::FolderExists(_)))));
        assert!(root.join("Places/Kelvhold.md").exists());

        let p = s.folder_rename_preview("Places", "Atlas/Realms").unwrap();
        assert_eq!((p.plan.moves.len(), p.knowledge_links), (2, 2));
        // A stale preview moves nothing.
        put("Late.md", "[[Places/Deep/Ford]]\n");
        assert!(matches!(s.folder_rename("Places", "Atlas/Realms", &p.hash), Err(Error::SourceChanged { .. })));
        assert!(root.join("Places/Kelvhold.md").exists(), "a stale folder rename moved nothing");
        let p = s.folder_rename_preview("Places", "Atlas/Realms").unwrap();
        let o = s.folder_rename("Places", "Atlas/Realms", &p.hash).unwrap();
        assert!(o.failed.is_empty(), "{:?}", o.failed);
        assert_eq!(o.relinked, 2);
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        assert_eq!(read("Atlas/Realms/Kelvhold.md"), "Seat.\n");
        assert_eq!(read("Atlas/Realms/Deep/Ford.md"), "[k](../Kelvhold.md) ![i](../img/x.png)\n", "internal links did not change");
        assert_eq!(read("Atlas/Realms/img/x.png"), "png", "the attachment moved with the folder");
        assert!(!root.join("Places").exists());
        assert_eq!(read("Journal/J.md"), "[[Kelvhold]] and [[Ford]].\n");
        assert_eq!(read("Late.md"), "[[Ford]]\n");
        assert_eq!(s.store.get(&link).unwrap().relative_path, "Atlas/Realms/Kelvhold.md");
        assert_eq!(s.store.get(&other).unwrap().relative_path, "Atlas/Realms/Deep/Ford.md");
        assert_eq!((s.status(&link), s.status(&other)), (LinkStatus::Connected, LinkStatus::Connected));

        // One undo step: the same call, paths swapped.
        let back = s.folder_rename_preview("Atlas/Realms", "Places").unwrap();
        let o2 = s.folder_rename("Atlas/Realms", "Places", &back.hash).unwrap();
        assert!(o2.failed.is_empty(), "{:?}", o2.failed);
        assert_eq!(read("Journal/J.md"), "[[Kelvhold]] and [[Ford]].
", "a path link written shortest comes back shortest");
        assert!(root.join("Places/img/x.png").exists() && !root.join("Atlas/Realms").exists());
        assert_eq!(s.store.get(&link).unwrap().relative_path, "Places/Kelvhold.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: the folder move end to end for attachments -- an outside
    /// note that only embeds a picture inside the folder (no note link, so
    /// only the index's attachment targets make it a candidate) is rewritten
    /// on disk, a markdown image path too, and the undo restores both.
    /// MUTATION: drop `r.attachments` from the `index` chain in
    /// `plan_rename_of` and the outside note is never opened.
    #[test]
    fn a_folder_move_rewrites_outside_picture_links() {
        let root = scratch("folder-pictures");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put("Places/K.md", "Seat.
");
        put("Places/img/x.png", "png");
        put("J.md", "![[Places/img/x.png]] ![m](Places/img/x.png)
");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let p = s.folder_rename_preview("Places", "Realms").unwrap();
        assert_eq!(p.plan.moves.len(), 1, "the plan's moves list notes only");
        let o = s.folder_rename("Places", "Realms", &p.hash).unwrap();
        assert!(o.failed.is_empty(), "{:?}", o.failed);
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        assert_eq!(read("J.md"), "![[x.png]] ![m](Realms/img/x.png)
");
        let back = s.folder_rename_preview("Realms", "Places").unwrap();
        s.folder_rename("Realms", "Places", &back.hash).unwrap();
        assert_eq!(read("J.md"), "![[x.png]] ![m](Places/img/x.png)
");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Protects: a stale rename is refused with nothing moved or written -- a
    /// note that starts linking the old path after the preview joins the
    /// plan, so the hash differs -- and the next preview sees that link.
    #[test]
    fn a_rename_whose_preview_is_stale_moves_nothing() {
        let root = scratch("rename-stale");
        let mut s = VaultSession::new();
        s.connect(root.to_str().unwrap(), None).unwrap();
        let p = s.rename_preview("Locations/Nareth.md", "Places/Nareth.md").unwrap();
        assert_eq!(p.plan.link_count(), 0);
        std::fs::write(root.join("Late.md"), "[[Locations/Nareth]]\n").unwrap();
        assert!(matches!(
            s.rename("Locations/Nareth.md", "Places/Nareth.md", &p.hash),
            Err(Error::SourceChanged { .. })
        ));
        assert!(root.join("Locations/Nareth.md").exists(), "nothing moved");
        assert_eq!(std::fs::read_to_string(root.join("Late.md")).unwrap(), "[[Locations/Nareth]]\n");
        assert_eq!(s.rename_preview("Locations/Nareth.md", "Places/Nareth.md").unwrap().plan.link_count(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A provider of `.0` empty notes (`N0.md`, `N1.md`, …) that says it can
    /// move files: the size rule at its boundary without twelve thousand
    /// real files.
    #[derive(Debug)]
    struct Listing(usize);

    impl provider::VaultProvider for Listing {
        /// Always reachable.
        fn available(&self) -> bool {
            true
        }
        /// `self.0` names, cut at `limit` like a real listing.
        fn list_markdown(&self, limit: usize) -> Result<Vec<String>, VaultError> {
            Ok((0..self.0.min(limit)).map(|i| format!("N{i}.md")).collect())
        }
        /// Every note is empty.
        fn read(&self, _: &str) -> Result<String, VaultError> {
            Ok(String::new())
        }
        /// A fixed, non-zero `(modified, len)`.
        fn meta(&self, _: &str) -> Result<FileMeta, VaultError> {
            Ok(FileMeta { modified: 1, len: 0 })
        }
        /// Every listed name exists.
        fn exists(&self, _: &str) -> bool {
            true
        }
        /// Accepts and discards a write; no test here writes.
        fn write(&self, _: &str, _: &str) -> Result<(), VaultError> {
            Ok(())
        }
        /// A recognisable label for a failing assertion.
        fn describe(&self) -> String {
            format!("listing://{}-notes", self.0)
        }
        /// Claims moves, so only the size rule can refuse.
        fn can_move(&self) -> bool {
            true
        }
    }

    /// Protects: the two refusals a rename makes before planning -- a
    /// provider that cannot move files (the trait's default, which the
    /// Storage-Access-Framework provider has) refuses with `Unsupported`; and
    /// the size rule at its boundary, independent of the cap's value: a vault
    /// of exactly the listing cap is planned, one note more is refused with
    /// `TooManyNotes` naming the largest size that was accepted, rather than
    /// planned from a listing that stopped early.
    #[test]
    fn a_rename_refuses_a_vault_that_cannot_move_or_is_too_large() {
        let mut s = VaultSession::new();
        s.connect_provider(Box::new(FakeProvider::seeded(&[("A.md", "a")])), None).unwrap();
        let err = s.rename_preview("A.md", "B.md").unwrap_err();
        assert!(matches!(&err, Error::Vault(VaultError::Io(e)) if e.kind() == std::io::ErrorKind::Unsupported), "{err}");

        // The relation under test is "the largest vault planned is the size
        // the refusal names"; the cap's own value is an owner judgement
        // (`LIST_CAP`'s doc) and is deliberately not what this pins.
        let largest = LIST_CAP;
        let mut at_cap = VaultSession::new();
        at_cap.connect_provider(Box::new(Listing(largest)), None).unwrap();
        let p = at_cap.rename_preview("N0.md", "M.md").unwrap();
        assert_eq!((p.read, p.plan.link_count()), (1, 0));

        let mut over = VaultSession::new();
        over.connect_provider(Box::new(Listing(largest + 1)), None).unwrap();
        match over.rename_preview("N0.md", "M.md") {
            Err(Error::TooManyNotes(n)) => assert_eq!(n, largest, "the refusal names the largest size planned"),
            other => panic!("expected TooManyNotes, got {other:?}"),
        }
    }
}
