//! atomic file replacement: the one writer every save of a user's file goes through.
//!
//! **Why it exists.** `std::fs::write` truncates the target and then writes, so a crash, a power cut or a full disk in the middle
//! leaves a half-written file where a good save used to be. The program outline found that `project_save*` and `save_project`
//! did exactly that (`OUTSTANDING_WORK.md`, 2026-12-20), while their doc said "existing file untouched". Here the bytes go to a
//! sibling temporary in the **same directory** (a rename across volumes is a copy, and a copy is not atomic), are flushed to
//! the disk, and only then renamed over the target. `std::fs::rename` replaces an existing file on Windows (`MoveFileExW` with
//! `MOVEFILE_REPLACE_EXISTING`) and on POSIX, and on Android app storage it is the same call inside one directory.
//!
//! **Must never:** leave the temporary behind after a failure (every error path removes it), touch the target before the new
//! bytes are complete on the disk, or write anywhere but beside the target. Not offered: a fsync of the parent directory (a power
//! cut right after the rename may still lose the rename itself, never produce a half file; labelled judgement, the simplest thing
//! that removes the corruption).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Makes [`temp_sibling`]'s names differ between two writes in one process (the other half of the name is the process id).
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// A temporary's path beside `path`: `<path>.<pid>.<n>.tmp`, unique across processes (the pid) and across writes inside one
/// (a counter), so two writers of one target never share, truncate or delete each other's temporary. Ends in `.tmp` so the asset
/// library's open-time sweep of stale `*.tmp` still finds a crashed writer's leftover. (The shell's GDScript writer,
/// `DccSettings.write_text_atomic`, keeps the fixed `<path>.tmp`: it is single-threaded in one process and its load-side
/// fallback looks for exactly that name.) Also the temporary of the streamed 16K/32K exports (`export_stream`).
pub fn temp_sibling(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.{}.tmp", std::process::id(), TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)));
    PathBuf::from(tmp)
}

/// Replaces `path` with `bytes` so that a crash leaves either the old file or the whole new one. See the module's text.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_with(path, |f| f.write_all(bytes))
}

/// [`write_atomic`] with the writer left to the caller: `fill` writes the new contents into the temporary file. An `Err` from
/// `fill` (or from the flush or the rename) removes the temporary and leaves `path` exactly as it was. The tests use this to
/// fail half way through the bytes.
pub fn write_atomic_with(path: &Path, fill: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let tmp = temp_sibling(path);
    let result = (|| {
        let mut f = File::create(&tmp)?;
        fill(&mut f)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cartalith_atomic_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    /// Protects the normal path: a new file and a replaced file both read back exactly, and no temporary stays.
    #[test]
    fn round_trips_and_leaves_no_temporary() {
        let d = scratch("rt");
        let f = d.join("world.zip");
        write_atomic(&f, b"one").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"one");
        write_atomic(&f, b"two-longer").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"two-longer");
        assert_eq!(names(&d), ["world.zip"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// Protects the point of the module: a writer that dies half way (here: after half the new bytes) leaves the old file
    /// byte-identical and no temporary. A plain `fs::write` over the target would leave the half file, so this reds on it.
    #[test]
    fn failing_writer_leaves_the_original_and_no_temporary() {
        let d = scratch("fail");
        let f = d.join("world.zip");
        let old: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        fs::write(&f, &old).unwrap();
        let new = vec![7u8; 8192];
        let err = write_atomic_with(&f, |w| {
            w.write_all(&new[..new.len() / 2])?;
            Err(io::Error::other("disk full (injected)"))
        })
        .unwrap_err();
        assert_eq!(err.to_string(), "disk full (injected)");
        assert_eq!(fs::read(&f).unwrap(), old, "the original must be byte-identical");
        assert_eq!(names(&d), ["world.zip"], "no temporary may be left");
        let _ = fs::remove_dir_all(&d);
    }

    /// Protects the cross-process safety of the temporary's name: two writes of one target get different temporaries, each
    /// carrying this process's id and ending in `.tmp`. The old fixed `<path>.tmp` reds on the inequality.
    #[test]
    fn temporaries_are_unique_per_write() {
        let p = Path::new("w.zip");
        let (a, b) = (temp_sibling(p), temp_sibling(p));
        assert_ne!(a, b);
        for t in [&a, &b] {
            let n = t.to_string_lossy().into_owned();
            assert!(n.starts_with("w.zip.") && n.ends_with(".tmp") && n.contains(&std::process::id().to_string()), "{n}");
        }
    }

    /// Protects the rename-failure path: a target that cannot be replaced (a directory stands there) errors, the target is
    /// untouched and the temporary is removed.
    #[test]
    fn unreplaceable_target_errors_and_cleans_up() {
        let d = scratch("dir");
        let t = d.join("world.zip");
        fs::create_dir(&t).unwrap();
        assert!(write_atomic(&t, b"x").is_err());
        assert!(t.is_dir());
        assert_eq!(names(&d), ["world.zip"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// A missing parent folder is an error, not a created tree (the caller owns the folder), and nothing is left.
    #[test]
    fn missing_parent_errors() {
        let d = scratch("nop");
        assert!(write_atomic(&d.join("nope").join("w.zip"), b"x").is_err());
        assert!(names(&d).is_empty());
        let _ = fs::remove_dir_all(&d);
    }
}
