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
use std::time::Duration;

/// Makes [`temp_sibling`]'s names differ between two writes in one process (the other half of the name is the process id).
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// A temporary's path beside `path`: `<path>.<pid>.<n>.tmp`, unique across processes (the pid) and across writes inside one
/// (a counter), so two writers of one target never share, truncate or delete each other's temporary. Ends in `.tmp` so the asset
/// library's open-time sweep of stale `*.tmp` still finds a crashed writer's leftover. (The shell's GDScript writer,
/// `DccSettings.write_text_atomic`, keeps the fixed `<path>.tmp`: it is single-threaded in one process and its load-side
/// fallback looks for exactly that name.) Also the temporary of the streamed 16K/32K exports (`export_stream`). Sweeps the
/// target's abandoned temporaries older than [`STALE_TEMPORARY_AGE`] first ([`sweep_stale_temporaries`]).
pub fn temp_sibling(path: &Path) -> PathBuf {
    sweep_stale_temporaries(path, STALE_TEMPORARY_AGE);
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.{}.tmp", std::process::id(), TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)));
    PathBuf::from(tmp)
}

/// How old a leftover `<path>.<pid>.<n>.tmp` must be before [`sweep_stale_temporaries`] deletes it. One hour: a save or a 32K
/// streamed export that is still running is far younger than that at every write of its temporary, and a crashed writer's
/// file is dead weight (up to the size of the image). Labelled judgement, not a measurement.
pub const STALE_TEMPORARY_AGE: Duration = Duration::from_secs(3600);

/// Whether `name` is exactly `<target_name>.<digits>.<digits>.tmp`, the shape [`temp_sibling`] makes and nothing else: not the
/// shell's fixed `<target_name>.tmp`, not another target's temporary, not a user's file that happens to end in `.tmp`.
fn is_temporary_of(name: &str, target_name: &str) -> bool {
    let Some(rest) = name.strip_prefix(target_name).and_then(|r| r.strip_prefix('.')).and_then(|r| r.strip_suffix(".tmp")) else {
        return false;
    };
    let mut parts = rest.split('.');
    let digits = |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    digits(parts.next()) && digits(parts.next()) && parts.next().is_none()
}

/// Deletes the abandoned temporaries of `path` (see [`is_temporary_of`]) that are regular files last modified more than `age`
/// ago, and returns how many. A crashed `.zip` save or streamed export leaves one behind (the error paths remove their own,
/// a crash cannot). **Must never** delete anything else: no other name, no directory, no file younger than `age` (it may be a
/// live writer's), and no error here may fail the write that called it (every I/O error is ignored; an unreadable folder
/// sweeps nothing). Runs in [`temp_sibling`], so every atomic writer and both streamed exports sweep their own target's
/// leftovers just before they make a new temporary. A file dated in the future is kept (its age cannot be read). A user's own
/// file that happens to be named exactly `<target>.<digits>.<digits>.tmp` (say `map.zip.2024.12.tmp`) and is older than `age`
/// is indistinguishable from a temporary and is deleted: that shape is reserved (verifier 2026-12-20 on `5c354be6`).
pub fn sweep_stale_temporaries(path: &Path, age: Duration) -> usize {
    let (Some(target_name), Some(dir)) = (path.file_name().and_then(|n| n.to_str()), path.parent()) else {
        return 0;
    };
    let dir = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    let mut swept = 0;
    for e in entries.flatten() {
        let name = e.file_name();
        let stale = name.to_str().is_some_and(|n| is_temporary_of(n, target_name))
            && e.metadata().is_ok_and(|m| m.is_file() && m.modified().is_ok_and(|t| t.elapsed().is_ok_and(|d| d > age)));
        if stale && fs::remove_file(e.path()).is_ok() {
            swept += 1;
        }
    }
    swept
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

    /// Protects the sweep (verifier of `5068848d`, item b): an old `<target>.<pid>.<n>.tmp` is deleted, and nothing else is: a
    /// fresh temporary, another target's, the shell's fixed `<target>.tmp`, a non-numeric middle, a `.bak` and a directory
    /// named like a temporary all stay. A writer through `write_atomic` sweeps too. Reds if the pattern widens to `*.tmp`
    /// (the unrelated files go) or the age test is dropped (the fresh one goes) or the sweep is not called (the stale one stays).
    #[test]
    fn sweeps_only_old_temporaries_of_this_target() {
        let d = scratch("sweep");
        let f = d.join("world.zip");
        let old_name = ["world.zip.4242.0.tmp", "world.zip.1.17.tmp"];
        let kept = ["world.zip.4243.1.tmp", "other.zip.4242.0.tmp", "world.zip.tmp", "world.zip.abc.0.tmp", "world.zip.4242.tmp", "world.zip.4242.0.5.tmp", "world.zip.4242.0.bak", "notes.tmp"];
        let long_ago = std::time::SystemTime::now() - Duration::from_secs(3 * 3600);
        let age = |name: &str| File::options().write(true).open(d.join(name)).unwrap().set_modified(long_ago).unwrap();
        for n in old_name.iter().chain(kept.iter()) {
            fs::write(d.join(n), b"x").unwrap();
        }
        for n in old_name.iter().chain(&kept[1..]) {
            age(n); // "world.zip.4243.1.tmp" alone stays fresh: a live writer's
        }
        fs::create_dir(d.join("world.zip.9.9.tmp")).unwrap();
        // A temporary dated in the future (clock skew, a copied file) must stay: an unreadable age fails closed (verifier 2026-12-20 on `5c354be6`: a `map_or(true, ..)` mutant deleted it and no test saw).
        fs::write(d.join("world.zip.8.8.tmp"), b"x").unwrap();
        File::options().write(true).open(d.join("world.zip.8.8.tmp")).unwrap().set_modified(std::time::SystemTime::now() + Duration::from_secs(3 * 3600)).unwrap();
        write_atomic(&f, b"new").unwrap();
        let mut left = names(&d);
        let mut want: Vec<String> = kept.iter().map(|s| s.to_string()).chain(["world.zip".into(), "world.zip.9.9.tmp".into(), "world.zip.8.8.tmp".into()]).collect();
        left.sort();
        want.sort();
        assert_eq!(left, want);
        // A zero age makes the fresh temporary old enough too, and the directory with a temporary's name must still stay.
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(sweep_stale_temporaries(&f, Duration::ZERO), 1, "only the fresh temporary of this target");
        assert!(d.join("world.zip.9.9.tmp").is_dir() && d.join("world.zip.8.8.tmp").exists() && !d.join("world.zip.4243.1.tmp").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
