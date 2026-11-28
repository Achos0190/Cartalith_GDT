//! The Android half of `MARKDOWN_VAULT_SCOPE.md` milestone 4 — the Storage
//! Access Framework provider `cartalith-vault/src/provider.rs`'s module doc
//! names and does not itself implement, because that crate must not depend
//! on Godot (`cartalith-vault/src/lib.rs`'s own contract: "no engine crate,
//! no `gdext`"). This crate already does, so this is where it lives.
//!
//! ## Why this is a delegate, not an implementation
//!
//! **Rust has no ready way to call Android's Java APIs.** This provider has no
//! JNI binding of its own. (The workspace does hold one JNI user,
//! `llm_keystore_android.rs`, which reaches a dozen Keystore calls through raw
//! `jni-sys`; the Storage Access Framework surface below is much wider, and this
//! provider was not written that way.) Reaching a `content://` tree URI
//! — opening it, listing its children, streaming bytes in and out of it —
//! is a Java-framework surface (`DocumentFile`/`DocumentsContract`,
//! `ContentResolver`) with no `std::fs` equivalent. `gdext` gives this crate
//! one bridge across that gap that does not require writing or vendoring any
//! Java: the Godot object system itself. A GDScript object already runs
//! inside the same process and — on the real device this milestone cannot
//! be verified from — has whatever access Godot's own Android platform
//! layer or a custom Android plugin gives it.
//!
//! So [`SafVaultProvider`] is honestly what the lane brief asked for it to
//! be if that turned out to be the honest answer: **a trait implementation
//! that delegates every operation to a GDScript-side handler**, supplied as
//! a single dispatcher [`Callable`]. It carries no Android-specific code of
//! its own — it cannot, from this crate — only the marshaling between
//! [`VaultProvider`]'s Rust shape and the `{op, args} -> {ok, ...}` shape the
//! handler speaks.
//!
//! ## The dispatcher contract
//!
//! `vault_connect_saf` takes a `Callable` of one GDScript signature:
//!
//! ```gdscript
//! func _saf_dispatch(op: String, args: Array) -> Dictionary
//! ```
//!
//! reused rather than invented: it is exactly the `{"ok": bool, "error":
//! String, ...}` shape every method in `vault_bridge.rs` already returns to
//! GDScript, now crossing the boundary in the other direction. `op` and
//! `args`, per [`VaultProvider`] method:
//!
//! | `op` | `args` | success carries |
//! |---|---|---|
//! | `"available"` | `[]` | `value: bool` |
//! | `"list"` | `[limit: int]` | `value: PackedStringArray` of vault-relative paths |
//! | `"list_attachments"` | `[limit: int]` | `value: PackedStringArray` of vault-relative paths of the non-Markdown attachment files (the extensions of `cartalith_vault::notelinks::ATTACHMENT_EXTENSIONS`), dot-names skipped; VE-7 reads it to find `![[pic.png]]` by bare name. A handler that does not know the op leaves pictures found by path only |
//! | `"read_bytes"` | `[rel: String, max_len: int]` | `value: PackedByteArray`, the file's bytes; must refuse (`ok: false`) a file longer than `max_len` rather than read it (VE-7's Android picture read) |
//! | `"read"` | `[rel: String]` | `value: String` |
//! | `"meta"` | `[rel: String]` | `modified: int` (Unix seconds, `0` if unknown), `len: int` |
//! | `"exists"` | `[rel: String]` | `value: bool` |
//! | `"write"` | `[rel: String, text: String]` | (no payload needed) |
//! | `"can_move"` | `[]` | `value: bool`: whether `"move"` can succeed on this grant at all (VE-6, asked before a rename is planned) |
//! | `"move_dir"` | `[from: String, to: String]` | `method: String`, as `"move"` but for a folder and everything in it. Must refuse, changing nothing, when `to` exists; a copy that could not delete every original answers `ok: false` naming what remains in both places |
//! | `"move"` | `[from: String, to: String]` | `method: String` (`"move"`, `"rename"` or `"copy_delete"`: which the provider really used). Must refuse, changing nothing, when `to` exists; a copy that could not delete its original answers `ok: false` naming both paths |
//!
//! A call that cannot succeed returns `{"ok": false, "error": "..."}` (plus `"missing": true` when the cause is
//! that the path is not there, which becomes a `NotFound` and so the deleted-note banner) and
//! nothing here ever panics on it — an unreachable grant, a revoked
//! permission or a missing file all become a normal [`VaultError`] the same
//! way a missing directory does for [`FsVault`](cartalith_vault::FsVault).
//! `rel` is validated with [`is_safe_relative_path`] on the Rust side before
//! it ever reaches the dispatcher — the same containment [`FsVault::resolve`]
//! (cartalith_vault::FsVault::resolve) enforces for a real path, applied
//! here because nothing guarantees the handler re-derives it for a document
//! tree walked by name segments instead.
//!
//! ## What this pass built, and what it did not
//!
//! Two layers of runnable proof, neither of which touches a real device:
//!
//! 1. **`cargo test --workspace`** — in `cartalith-vault`'s own suite, a
//!    proof that [`cartalith_vault::VaultSession`] performs the full
//!    attach/edit/write/conflict-refusal cycle through *any*
//!    [`VaultProvider`], not only [`FsVault`](cartalith_vault::FsVault).
//!    That is the strongest claim verifiable with no Godot process at all.
//! 2. **`godot-project/_vaultsaf_probe.gd`** — headless, run as
//!    `Godot_v4.7.1-stable_win64_console.exe --headless --path godot-project
//!    --script _vaultsaf_probe.gd`, the same convention every other
//!    `_*_probe.gd` in this project uses. It builds a fake dispatcher in
//!    GDScript (an in-memory map, no `content://` under it either) and drives
//!    `vault_connect_saf` through `EngineBridge`, proving the marshaling
//!    above actually round-trips through a live `Callable` — list, read, the
//!    full attach/edit/preview/write cycle, and the source-changed refusal —
//!    which `cargo test` alone cannot, since constructing a `Callable` or a
//!    `GString` needs a live Godot runtime (this file's own `#[cfg(test)]`
//!    module says the same about `guard`). Passed at the time this was
//!    written; re-run it after touching this file, `vault_bridge.rs`'s
//!    `err`/`ok`, or `cartalith-vault`'s `VaultProvider` trait shape.
//!
//! **Not built, and not this pass's to build**: the GDScript
//! `_saf_dispatch` implementation itself, and with it every real Android
//! behaviour milestone 4 was supposed to deliver. Concretely, unverified
//! from this environment and each a real question a device pass has to
//! answer, not assume:
//!
//! - **How the picker and the grant actually work on this Godot version.**
//!   Whether Godot 4.7's Android export can hand GDScript a persisted
//!   `content://` tree URI (via `DisplayServer.file_dialog_show` or
//!   otherwise) without a custom Android plugin, or whether one has to be
//!   written — a `.aar` registered in `export_presets.cfg`, which this pass
//!   does not touch (`CLAUDE.md`'s constraint list). Either answer is
//!   plausible; neither is checked here.
//! - **Whether `takePersistableUriPermission` survives** an app restart, a
//!   device reboot, and an Android version upgrade — SAF's own documented
//!   edge cases, not this port's.
//! - **Revocation.** A user can revoke folder access from Android's system
//!   settings at any time; `"available"` is where that has to surface, and
//!   only a real device can exercise the revoked path.
//! - **§35 criterion 2** (cross-device vault identity) has its *identity*
//!   half already done and unrelated to this file: [`VaultRef::new`]
//!   (cartalith_vault::links::VaultRef::new) derives `vault_id` from a hash
//!   of the trimmed display name, not from the binding, so the same logical
//!   vault connected on Windows and Android was already going to land on the
//!   same id before this pass existed. What this pass adds is the *binding*
//!   half the criterion also needs — a provider that can actually be
//!   reached on Android — and confirming the two halves agree on a real
//!   second device is still open.
//! - Filenames with characters SAF and NTFS disagree on, very large notes,
//!   and concurrent writes from another SAF-aware app landing mid-operation.

use cartalith_vault::provider::{FileMeta, VaultError, VaultProvider, is_safe_relative_path};
use godot::prelude::*;

use crate::WorldGen;
use crate::vault_bridge::{err, ok};

/// Delegates every [`VaultProvider`] operation to a GDScript-supplied
/// [`Callable`] — see this module's own doc for the dispatcher contract and,
/// just as importantly, for what using it still leaves unverified.
#[derive(Debug)]
pub struct SafVaultProvider {
    tree_uri: String,
    dispatch: Callable,
}

impl SafVaultProvider {
    /// Binds a granted document-tree URI to its GDScript dispatcher. Does not request, persist or validate the grant: it stores both and nothing more, so it never fails and never calls the dispatcher.
    pub fn new(tree_uri: String, dispatch: Callable) -> Self {
        SafVaultProvider { tree_uri, dispatch }
    }

    /// Invokes the dispatcher with `(op, args)` — the two positional
    /// arguments this module's own doc specifies, `args` nested as its own
    /// `Array` rather than spliced flat, so the GDScript side really does
    /// see the `func _saf_dispatch(op: String, args: Array)` signature
    /// documented above and not a variadic call with `op` as the first
    /// element — and unwraps the `{ok, error, ...}` result.
    ///
    /// Godot's own contract for an invalid `Callable` is to print nothing
    /// and hand back `NIL` (`Callable::callv`'s doc comment) — silence that
    /// would otherwise read as "the file does not exist" rather than "the
    /// handler is gone". Checked explicitly rather than trusted, along with
    /// a malformed reply (wrong type, no `ok` key), so every failure this
    /// method can hit becomes a real [`VaultError`] and never a panic
    /// crossing the `gdext` boundary (`cartalith-rust-conventions`).
    fn call(&self, op: &str, args: VarArray) -> Result<VarDictionary, VaultError> {
        if !self.dispatch.is_valid() {
            return Err(unavailable("the Android storage handler is not connected"));
        }
        let result = self.dispatch.callv(&varray![op, &args]);
        let Ok(dict) = result.try_to::<VarDictionary>() else {
            return Err(unavailable("the Android storage handler returned something other than a result"));
        };
        if dict.get("ok").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false) {
            Ok(dict)
        } else {
            let msg = dict.get("error").map(|v| v.to_string()).unwrap_or_else(|| "the operation failed".to_string());
            // A handler that says the path is not there (`missing: true`, set where it walked the path) is a
            // `NotFound`, which `Error::write_kind` reads as `"missing"`: a note deleted outside the app raises the
            // deleted-note banner, as it does for a folder vault, instead of the generic "io" one.
            if dict.get("missing").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false) {
                return Err(VaultError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, msg)));
            }
            Err(unavailable(msg))
        }
    }
}

/// Wraps a message as a [`VaultError::Io`], the one error shape every dispatcher failure collapses into so callers see an ordinary unavailable-vault error. Never panics.
fn unavailable(msg: impl std::fmt::Display) -> VaultError {
    VaultError::Io(std::io::Error::other(msg.to_string()))
}

/// Every method that carries a `rel` checks it before it ever reaches the
/// dispatcher — see this module's own doc for why that is not redundant
/// with whatever the handler does on its side.
fn guard(rel: &str) -> Result<(), VaultError> {
    if is_safe_relative_path(rel) { Ok(()) } else { Err(VaultError::Escapes(rel.to_string())) }
}

impl VaultProvider for SafVaultProvider {
    /// Asks the dispatcher whether the grant is reachable now. Any failure (invalid callable, malformed reply, `ok: false`, non-bool value) reads as `false`, never an error, because "unavailable" is exactly what such a failure means.
    fn available(&self) -> bool {
        self.call("available", varray![]).ok().and_then(|d| d.get("value")).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false)
    }

    /// Lists vault-relative Markdown paths through the `"list"` op, at most `limit`. Errors if the reply carries no `value` or it is not a `PackedStringArray`; it must not guess at a partial list.
    fn list_markdown(&self, limit: usize) -> Result<Vec<String>, VaultError> {
        let dict = self.call("list", varray![limit as i64])?;
        let value = dict.get("value").ok_or_else(|| unavailable("\"list\" carried no value"))?;
        let arr = value.try_to::<PackedStringArray>().map_err(|_| unavailable("\"list\" did not return a string array"))?;
        Ok(arr.to_vec().into_iter().map(|s| s.to_string()).collect())
    }

    /// Lists attachment paths through `"list_attachments"`. A handler that does not know the op (an older build), or any failure, reads as an **empty list**, not an error: the only consumers are rename planning and bare-name picture lookup, and both degrade to what they did before the op existed (a link to such a file is left alone; a picture is found by path only). A reply whose `value` is not a string array is likewise empty, never a guess.
    fn list_attachments(&self, limit: usize) -> Result<Vec<String>, VaultError> {
        let Ok(dict) = self.call("list_attachments", varray![limit as i64]) else { return Ok(Vec::new()) };
        let Some(arr) = dict.get("value").and_then(|v| v.try_to::<PackedStringArray>().ok()) else { return Ok(Vec::new()) };
        Ok(arr.to_vec().into_iter().map(|s| s.to_string()).collect())
    }

    /// Reads a picture's bytes through `"read_bytes"`, passing `max_len` so the handler can refuse before reading. `rel` is checked by [`guard`] first. A reply without a `PackedByteArray` value is an error, never an empty picture, and a reply longer than `max_len` is refused here too, since a handler's own check is not a thing to trust with a memory bound.
    fn read_bytes(&self, rel: &str, max_len: u64) -> Result<Vec<u8>, VaultError> {
        guard(rel)?;
        let dict = self.call("read_bytes", varray![rel, max_len as i64])?;
        let value = dict.get("value").ok_or_else(|| unavailable("\"read_bytes\" carried no value"))?;
        let bytes = value.try_to::<PackedByteArray>().map_err(|_| unavailable("\"read_bytes\" did not return bytes"))?;
        if bytes.len() as u64 > max_len {
            return Err(unavailable("the file is longer than the limit"));
        }
        Ok(bytes.to_vec())
    }

    /// Reads one note's text through `"read"`. `rel` is checked by [`guard`] first so a traversal path never reaches the handler; a non-string `value` is an error, never empty text.
    fn read(&self, rel: &str) -> Result<String, VaultError> {
        guard(rel)?;
        let dict = self.call("read", varray![rel])?;
        let value = dict.get("value").ok_or_else(|| unavailable("\"read\" carried no value"))?;
        value.try_to::<GString>().map(|s| s.to_string()).map_err(|_| unavailable("\"read\" did not return text"))
    }

    /// Returns modified time (Unix seconds) and byte length via `"meta"`. A missing or negative field clamps to `0` (the dispatcher contract says `0` means unknown), so a handler that omits a field degrades to "unknown" rather than failing.
    fn meta(&self, rel: &str) -> Result<FileMeta, VaultError> {
        guard(rel)?;
        let dict = self.call("meta", varray![rel])?;
        let modified = dict.get("modified").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0).max(0) as u64;
        let len = dict.get("len").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0).max(0) as u64;
        Ok(FileMeta { modified, len })
    }

    /// Reports whether `rel` exists via `"exists"`. An unsafe path or any dispatcher failure answers `false`; it never reaches the handler with an escaping path.
    fn exists(&self, rel: &str) -> bool {
        if guard(rel).is_err() {
            return false;
        }
        self.call("exists", varray![rel]).ok().and_then(|d| d.get("value")).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false)
    }

    /// Writes `text` to `rel` via `"write"`; only the handler's `ok` is consumed. Guarded like every `rel` method, and must not report success when the handler said `ok: false`.
    fn write(&self, rel: &str, text: &str) -> Result<(), VaultError> {
        guard(rel)?;
        self.call("write", varray![rel, text])?;
        Ok(())
    }

    /// Whether the handler can move a note on this grant (`"can_move"`). Any failure, an old handler that does not know the op, a malformed or non-bool reply, reads as `false`: rename must keep refusing rather than be offered and then fail half way. `false` is the honest default, never `true`.
    fn can_move(&self) -> bool {
        self.call("can_move", varray![]).ok().and_then(|d| d.get("value")).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false)
    }

    /// Moves `from` to `to` through the `"move"` op (VE-6's Android half; `VAULT_EDITOR_PROPOSAL.md` s.6). Both paths are checked by [`guard`] first. A refusal from the handler (`to` exists, no provider support and no fallback, a copy whose original could not be deleted) arrives as its `error` text and is never reported as success; the reply's `method` is ignored here because [`VaultProvider::move_file`] has no place for it, and the handler already puts the fallback into its error text when it leaves two copies.
    fn move_file(&self, from: &str, to: &str) -> Result<(), VaultError> {
        guard(from)?;
        guard(to)?;
        self.call("move", varray![from, to])?;
        Ok(())
    }

    /// Moves the folder `from` and everything in it to `to` through the `"move_dir"` op (the folder form of `"move"`; same ladder on the handler's side: the provider's rename, its move, then copy plus delete). Both paths are checked by [`guard`]. A handler that does not know the op answers `ok: false` ("unknown op"), which arrives here as an error: a folder rename is refused, never guessed. A copy whose originals could not all be deleted arrives as the handler's error naming what is left in both places.
    fn move_dir(&self, from: &str, to: &str) -> Result<(), VaultError> {
        guard(from)?;
        guard(to)?;
        self.call("move_dir", varray![from, to])?;
        Ok(())
    }

    /// Returns the tree URI as the vault's human-readable binding description.
    fn describe(&self) -> String {
        self.tree_uri.clone()
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// Connects a Storage-Access-Framework vault: `tree_uri` is the
    /// document tree URI Android granted (already persisted on the
    /// GDScript/Java side — this call does not request or persist a
    /// permission, only binds one that already exists), and `dispatch` is
    /// the handler this module's own doc specifies. Same `{ok, error,
    /// vault_id}` shape as [`Self::vault_connect`], and every other vault
    /// call (`vault_info`, `vault_list_files`, `vault_read_file`, `vault_attach`,
    /// …) works on the result exactly as it does for a filesystem vault —
    /// [`cartalith_vault::VaultSession`] does not know which one it is
    /// holding.
    ///
    /// Refuses immediately, connecting nothing, when `dispatch` is not a
    /// callable at all or when the handler itself reports the grant
    /// unreachable right now (mirrors [`Self::vault_connect`]'s refusal of a
    /// missing directory).
    #[func]
    fn vault_connect_saf(&mut self, tree_uri: GString, display_name: GString, dispatch: Callable) -> VarDictionary {
        if !dispatch.is_valid() {
            return err("no Android storage handler was given to connect through");
        }
        let uri = tree_uri.to_string();
        if uri.trim().is_empty() {
            return err("no folder was granted");
        }
        let provider = SafVaultProvider::new(uri, dispatch);
        let name = display_name.to_string();
        let name = if name.trim().is_empty() { None } else { Some(name) };
        match self.vault.connect_provider(Box::new(provider), name.as_deref()) {
            Ok(id) => {
                let mut d = ok();
                d.set("vault_id", id);
                d
            }
            Err(e) => err(e),
        }
    }
}

/// Unit tests for the Godot-free part of this module; the dispatcher round trip is covered by `_vaultsaf_probe.gd`, which needs a live runtime.
#[cfg(test)]
mod tests {
    use super::*;

    /// `SafVaultProvider` cannot be exercised here — building a `Callable`
    /// or a `GString` needs a live Godot runtime, the same reason
    /// `vault_bridge.rs`'s own tests give for not constructing one either.
    /// What plain Rust *can* prove is `guard`'s delegation, since
    /// `is_safe_relative_path` itself is already covered in
    /// `cartalith-vault`.
    /// Protects: `guard` refuses every path `is_safe_relative_path` refuses (parent escapes, absolute paths, empty) and accepts an ordinary vault-relative note, so the SAF provider cannot be used to escape the granted tree.
    #[test]
    fn guard_rejects_exactly_what_is_safe_relative_path_rejects() {
        assert!(guard("Locations/Nareth.md").is_ok());
        for bad in ["..", "../x.md", "/etc/passwd", ""] {
            assert!(guard(bad).is_err(), "{bad} must be refused");
        }
    }
}
