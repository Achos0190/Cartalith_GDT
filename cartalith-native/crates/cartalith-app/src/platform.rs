//! What the app asks the operating system: free space on a volume, and the memory this program holds.
//!
//! Why here: `std` answers neither, and no Godot type is needed. Each question has one body per system behind a `cfg`; the
//! callers are `WorldGen::disk_free_bytes` and `WorldGen::process_resident_bytes` in `cartalith-godot`.
//!
//! Must never: answer with a made-up figure. A system that cannot say gives `None` or `-1`, and the caller shows that.

/// Free bytes available to this user on the volume containing `dir`, which
/// must exist. `None` where the platform has no dependency-free way to ask —
/// see [`WorldGen::disk_free_bytes`] for why that is a real answer here and
/// not a stub.
#[cfg(windows)]
pub fn volume_free_bytes(dir: &std::path::Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    // `kernel32` is already linked by `std`, so declaring the one function
    // needed is cheaper than a dependency and adds nothing to the tree.
    // Signature: `BOOL GetDiskFreeSpaceExW(LPCWSTR, PULARGE_INTEGER x3)`.
    unsafe extern "system" {
        /// Win32 `GetDiskFreeSpaceExW` from `kernel32`: the bytes available to the calling user on
        /// the volume holding `directory` (a NUL-terminated UTF-16 path) are written to
        /// `free_to_caller`; the other two out-pointers may be null. Returns nonzero on success.
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
    }

    let mut wide: Vec<u16> = dir.as_os_str().encode_wide().collect();
    wide.push(0);
    let mut available: u64 = 0;
    // SAFETY: `wide` is NUL-terminated and outlives the call; the two output
    // pointers this does not want are null, which the API documents as
    // permitted; `available` is a live `u64` and `ULARGE_INTEGER` is a 64-bit
    // unsigned integer.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(available)
}

/// See the `#[cfg(windows)]` twin above, and
/// [`WorldGen::disk_free_bytes`] for why this reports "unknown" rather than
/// guessing.
#[cfg(not(windows))]
pub fn volume_free_bytes(_dir: &std::path::Path) -> Option<u64> {
    None
}

/// `WorldGen::process_resident_bytes` for Linux and Android: `VmRSS` from
/// `/proc/self/status`, in kB. `-1` if the file or the line is missing.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn process_resident_bytes_impl() -> i64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .as_deref()
        .and_then(parse_vm_rss_kb)
        .map_or(-1, |kb| kb.saturating_mul(1024))
}

/// `WorldGen::process_resident_bytes` for Windows: the working set from
/// `K32GetProcessMemoryInfo`. `-1` if the call fails.
#[cfg(windows)]
pub fn process_resident_bytes_impl() -> i64 {
    /// `PROCESS_MEMORY_COUNTERS` (psapi.h), field for field.
    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        /// `GetCurrentProcess` (processthreadsapi.h): the calling process's pseudo-handle, which needs no closing.
        fn GetCurrentProcess() -> isize;
        /// `K32GetProcessMemoryInfo` (psapi.h): fills `counters` (`cb` bytes) for `process`; non-zero on success.
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut ProcessMemoryCounters, cb: u32) -> i32;
    }
    let cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
    // SAFETY: all-zero is a valid `ProcessMemoryCounters` (plain integers).
    let mut c: ProcessMemoryCounters = unsafe { std::mem::zeroed() };
    c.cb = cb;
    // SAFETY: the pseudo-handle from `GetCurrentProcess` needs no closing, and
    // `c` is a live, correctly sized `PROCESS_MEMORY_COUNTERS` for the call.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, cb) };
    if ok == 0 { -1 } else { c.working_set_size as i64 }
}

/// Any other target: no source is wired, so the honest answer is `-1`.
#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
pub fn process_resident_bytes_impl() -> i64 {
    -1
}

/// The kB figure on `/proc/self/status`'s `VmRSS:` line, `None` when the line
/// is absent or unparsable. Pure, so it is tested on every host.
#[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
fn parse_vm_rss_kb(status: &str) -> Option<i64> {
    status
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse::<i64>().ok())
}

/// Tests of the Android resident-set parser (`parse_vm_rss_kb`). Test code only: the live readouts need an OS source and are
/// not asserted here.
#[cfg(test)]
mod process_resident_tests {
    use super::*;

    /// Protects: the Android readout: the kB figure is taken from `VmRSS`, not
    /// from the `VmHWM` peak line beside it, and a missing line is `None`
    /// (which the caller turns into `-1`, never `0`).
    #[test]
    fn parse_vm_rss_reads_the_resident_line_only() {
        let s = "Name:	godot
VmHWM:	  900000 kB
VmRSS:	  524288 kB
Threads:	43
";
        assert_eq!(parse_vm_rss_kb(s), Some(524_288));
        assert_eq!(parse_vm_rss_kb("Name:	godot
"), None);
        assert_eq!(parse_vm_rss_kb("VmRSS:	  garbage kB
"), None);
    }

    /// Protects: the desktop readout: on the test host the process is running,
    /// so a real resident figure exists and is more than 1 MiB.
    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn process_resident_bytes_is_real_on_this_host() {
        assert!(process_resident_bytes_impl() > 1 << 20);
    }
}
