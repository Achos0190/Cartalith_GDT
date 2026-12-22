//! exit-crash catcher: a tiny GDExtension (no Godot API used) loaded beside `cartalith_godot.dll` in a SCRATCH project copy only.
//! What: writes to the file named by `EXITC_LOG` (1) every DLL load and unload with its address range, (2) at the unload of
//! `cartalith_godot.dll` every other thread of the process that still has that library's code on its stack, (3) at an access
//! violation the faulting address, the unwound stack and the raw code addresses on the stack.
//! Why: the crash is rare and vanished under a debugger; this adds nothing to the run until the library unloads. It pins itself,
//! so it is still there after Godot frees the extensions. It never handles an exception: the exit code stays what it was.
//! Built and placed by `exit_check.py`; never part of the app. By hand: rustc -O --edition 2021 --crate-type cdylib exit_catcher.rs
#![allow(non_snake_case)]
use std::ffi::c_void;
use std::fmt::Write;
use std::sync::atomic::{AtomicIsize, AtomicU32, AtomicUsize, Ordering::SeqCst};
type P = *mut c_void;
#[repr(C)] struct US { len: u16, max: u16, buf: *const u16 }
#[repr(C)] struct Ldr { flags: u32, full: *const US, base_name: *const US, base: usize, size: u32 }
#[repr(C)] struct Rec { code: u32, flags: u32, next: P, addr: usize, n: u32, info: [usize; 15] }
#[repr(C)] struct Ptrs { rec: *const Rec, ctx: *const u8 }
#[repr(C)] #[derive(Default)] struct Te { size: u32, usage: u32, tid: u32, pid: u32, bp: i32, dp: i32, flags: u32 }
/// CONTEXT for x64: 1232 bytes, 16-aligned. Rip at 0xF8, Rsp at 0x98.
#[repr(C, align(16))] #[derive(Clone, Copy)] struct Ctx([u8; 1232]);
#[link(name = "kernel32")] extern "system" {
    fn AddVectoredExceptionHandler(first: u32, f: extern "system" fn(*const Ptrs) -> i32) -> P;
    fn CreateFileW(n: *const u16, a: u32, s: u32, sec: P, d: u32, f: u32, t: P) -> isize;
    fn WriteFile(h: isize, b: *const u8, n: u32, w: *mut u32, o: P) -> i32;
    fn GetModuleHandleExW(f: u32, n: *const c_void, h: *mut usize) -> i32;
    fn GetModuleHandleW(n: *const u16) -> usize;
    fn GetProcAddress(h: usize, n: *const u8) -> P;
    fn GetCurrentThreadId() -> u32; fn GetCurrentProcessId() -> u32; fn GetCurrentProcess() -> isize; fn GetTickCount64() -> u64;
    fn CreateToolhelp32Snapshot(f: u32, p: u32) -> isize; fn Thread32First(h: isize, t: *mut Te) -> i32; fn Thread32Next(h: isize, t: *mut Te) -> i32;
    fn OpenThread(a: u32, i: i32, t: u32) -> isize; fn SuspendThread(h: isize) -> u32; fn ResumeThread(h: isize) -> u32;
    fn GetThreadContext(h: isize, c: *mut Ctx) -> i32; fn CloseHandle(h: isize) -> i32;
    fn ReadProcessMemory(p: isize, a: usize, b: *mut u8, n: usize, g: *mut usize) -> i32;
    fn GetThreadDescription(h: isize, d: *mut *const u16) -> i32;
    fn K32EnumProcessModules(p: isize, m: *mut usize, n: u32, need: *mut u32) -> i32;
    fn K32GetModuleFileNameExW(p: isize, m: usize, b: *mut u16, n: u32) -> u32;
    fn K32GetModuleInformation(p: isize, m: usize, i: *mut [usize; 3], n: u32) -> i32;
    fn RtlLookupFunctionEntry(pc: usize, base: *mut usize, h: P) -> P;
    fn RtlVirtualUnwind(t: u32, base: usize, pc: usize, f: P, c: *mut Ctx, hd: *mut P, est: *mut usize, kn: P) -> P;
}
#[link(name = "ntdll")] extern "system" { fn NtQueryInformationThread(h: isize, c: u32, b: *mut usize, n: u32, r: P) -> i32; }
static OUT: AtomicIsize = AtomicIsize::new(-1);
static SEEN: AtomicU32 = AtomicU32::new(0);
/// Fixed line buffer: nothing here allocates while a thread is suspended or the heap may be broken.
struct B { b: [u8; 4096], n: usize }
impl Write for B { fn write_str(&mut self, s: &str) -> std::fmt::Result { for &c in s.as_bytes() { if self.n < 4095 { self.b[self.n] = c; self.n += 1; } } Ok(()) } }
macro_rules! say { ($($a:tt)*) => {{ let mut b = B { b: [0; 4096], n: 0 }; let _ = write!(b, "{} t{} ", unsafe { GetTickCount64() }, unsafe { GetCurrentThreadId() }); let _ = write!(b, $($a)*); b.b[b.n] = b'\n'; let mut w = 0; unsafe { WriteFile(OUT.load(SeqCst), b.b.as_ptr(), b.n as u32 + 1, &mut w, std::ptr::null_mut()); } }}; }
/// Module table (base, end), filled at load and by the notifications; an unloaded module stays in it (marked by its log line).
static MB: [AtomicUsize; 1024] = [const { AtomicUsize::new(0) }; 1024]; static ME: [AtomicUsize; 1024] = [const { AtomicUsize::new(0) }; 1024]; static MN: AtomicUsize = AtomicUsize::new(0);
/// Adds a loaded module to the table.
fn add(base: usize, size: usize) { let i = MN.fetch_add(1, SeqCst); if i < 1024 { MB[i].store(base, SeqCst); ME[i].store(base + size, SeqCst); } }
/// True when `a` lies in the code of any module ever loaded.
fn inmod(a: usize) -> bool { (0..MN.load(SeqCst).min(1024)).any(|i| a >= MB[i].load(SeqCst) + 0x1000 && a < ME[i].load(SeqCst)) }
/// UTF-16 to printable ASCII in a caller's buffer, without allocating.
fn u16s(p: *const u16, n: usize, o: &mut [u8; 300]) -> &str { let mut k = 0; for i in 0..n.min(290) { let c = unsafe { *p.add(i) }; o[k] = if (32..127).contains(&c) { c as u8 } else { b'?' }; k += 1; } std::str::from_utf8(&o[..k]).unwrap() }
/// A suspended thread's stack is copied here; only `threads` uses it, under the loader lock, so never twice at once.
static mut STK: [u8; 65536] = [0; 65536];
/// Reads one little-endian 64-bit word.
fn rd(b: &[u8], o: usize) -> usize { usize::from_le_bytes(b[o..o + 8].try_into().unwrap()) }
/// Lists every other thread with code of [lo, hi) as its start, its instruction pointer or on its stack; prints a count of the rest.
fn threads(lo: usize, hi: usize) { unsafe {
    let snap = CreateToolhelp32Snapshot(4, 0); let mut te = Te { size: 28, ..Default::default() }; let (me, pid) = (GetCurrentThreadId(), GetCurrentProcessId());
    let (mut n, mut hit) = (0, 0); let mut ok = Thread32First(snap, &mut te);
    while ok != 0 {
        if te.pid == pid && te.tid != me {
            n += 1; let h = OpenThread(0x1FFFFF, 0, te.tid);
            if h != 0 {
                let mut st = 0usize; NtQueryInformationThread(h, 9, &mut st, 8, std::ptr::null_mut());
                let mut d: *const u16 = std::ptr::null(); GetThreadDescription(h, &mut d); let mut o = [0u8; 300]; let mut l = 0; if !d.is_null() { while *d.add(l) != 0 { l += 1; } }
                let nm = if d.is_null() { "" } else { u16s(d, l, &mut o) };
                let mut c = Ctx([0; 1232]); c.0[0x30..0x34].copy_from_slice(&0x10000Bu32.to_le_bytes()); let mut got = 0;
                #[allow(static_mut_refs)] let s: &mut [u8; 65536] = &mut STK;
                SuspendThread(h); GetThreadContext(h, &mut c); let sp = rd(&c.0, 0x98);
                for z in [65536, 32768, 16384, 8192, 4096, 1024, 256] { if ReadProcessMemory(GetCurrentProcess(), sp, s.as_mut_ptr(), z, &mut got) != 0 { break; } }
                ResumeThread(h); let ip = rd(&c.0, 0xF8); let on = |a: usize| a >= lo + 0x1000 && a < hi;
                let k = (0..got / 8).filter(|i| on(rd(&s[..], i * 8))).count();
                if on(st) || on(ip) || k > 0 {
                    hit += 1; let mut b = B { b: [0; 4096], n: 0 }; let mut last = 0;
                    for i in 0..got / 8 { let a = rd(&s[..], i * 8); if on(a) && a != last { let _ = write!(b, " {:x}", a); last = a; if b.n > 3000 { break; } } }
                    say!("LIVE thread {} '{}' start={:x} ip={:x} addrs:{}", te.tid, nm, st, ip, std::str::from_utf8(&b.b[..b.n]).unwrap());
                } else { say!("other thread {} '{}' start={:x} ip={:x}", te.tid, nm, st, ip); }
                CloseHandle(h);
            }
        }
        ok = Thread32Next(snap, &mut te);
    }
    CloseHandle(snap); say!("THREADS other={} with_library_code={}", n, hit);
} }
/// Loader notification (1 = loaded, 2 = unloaded): logs it and, when one of the project's own extensions goes, lists the threads.
extern "system" fn dll(reason: u32, d: *const Ldr, _c: P) { unsafe {
    let d = &*d; let mut o = [0u8; 300]; let f = &*d.full; let nm = u16s(f.buf, f.len as usize / 2, &mut o);
    say!("{} {:x} {:x} {}", if reason == 1 { "LOAD" } else { "UNLOAD" }, d.base, d.base + d.size as usize, nm);
    if reason == 1 { add(d.base, d.size as usize); }
    else if nm.contains("cartalith_godot") || nm.contains("fennara") { threads(d.base, d.base + d.size as usize); }
} }
/// Vectored handler: writes the fault and its stack, at most five times, and passes every exception on (returns 0).
extern "system" fn veh(p: *const Ptrs) -> i32 { unsafe {
    let r = &*(*p).rec; if !matches!(r.code, 0xC0000005 | 0xC0000374 | 0xC000001D | 0xC0000096 | 0xC00000FD | 0xC0000006) || SEEN.fetch_add(1, SeqCst) > 4 { return 0; }
    let mut c = Ctx([0; 1232]); std::ptr::copy_nonoverlapping((*p).ctx, c.0.as_mut_ptr(), 1232); let sp0 = rd(&c.0, 0x98);
    let mut st = 0usize; let h = OpenThread(0x1FFFFF, 0, GetCurrentThreadId()); NtQueryInformationThread(h, 9, &mut st, 8, std::ptr::null_mut()); let mut d: *const u16 = std::ptr::null(); GetThreadDescription(h, &mut d); let mut l = 0; if !d.is_null() { while *d.add(l) != 0 { l += 1; } } let mut o = [0u8; 300];
    say!("CRASH code={:x} at={:x} kind={} of={:x} thread_start={:x} name='{}'", r.code, r.addr, r.info[0], r.info[1], st, if d.is_null() { "" } else { u16s(d, l, &mut o) });
    let mut rg = B { b: [0; 4096], n: 0 }; for i in 0..17 { let _ = write!(rg, " {:x}", rd(&c.0, 0x78 + i * 8)); } say!("REGS rax rcx rdx rbx rsp rbp rsi rdi r8-r15 rip:{}", std::str::from_utf8(&rg.b[..rg.n]).unwrap());
    for i in 0..48 {
        let ip = rd(&c.0, 0xF8); if ip == 0 { break; } say!("FRAME {} {:x}", i, ip); let mut base = 0; let f = RtlLookupFunctionEntry(ip, &mut base, std::ptr::null_mut());
        if f.is_null() { let sp = rd(&c.0, 0x98); let mut q = [0u8; 8]; if ReadProcessMemory(GetCurrentProcess(), sp, q.as_mut_ptr(), 8, std::ptr::null_mut()) == 0 { break; } c.0[0xF8..0x100].copy_from_slice(&q); c.0[0x98..0xA0].copy_from_slice(&(sp + 8).to_le_bytes()); }
        else { let mut hd = std::ptr::null_mut(); let mut e = 0; RtlVirtualUnwind(0, base, ip, f, &mut c, &mut hd, &mut e, std::ptr::null_mut()); }
    }
    let mut s = [0u8; 8192]; let mut got = 0; for z in [8192, 4096, 1024, 256] { if ReadProcessMemory(GetCurrentProcess(), sp0, s.as_mut_ptr(), z, &mut got) != 0 { break; } }
    let mut b = B { b: [0; 4096], n: 0 }; for i in 0..got / 8 { let a = rd(&s, i * 8); if inmod(a) && b.n < 3900 { let _ = write!(b, " {:x}", a); } } say!("RAWSTACK{}", std::str::from_utf8(&b.b[..b.n]).unwrap());
    0
} }
/// `GDExtensionInitialization` from Godot's `gdextension_interface.h`.
#[repr(C)] pub struct Init { level: i32, ud: P, init: extern "C" fn(P, i32), deinit: extern "C" fn(P, i32) }
/// Logs each initialisation level.
extern "C" fn lin(_u: P, l: i32) { say!("INIT level {}", l); }
/// Logs each deinitialisation level.
extern "C" fn lde(_u: P, l: i32) { say!("DEINIT level {}", l); }
/// The GDExtension entry point: installs the two listeners once and pins this library.
#[no_mangle] pub unsafe extern "C" fn exitc_entry(_g: P, _l: P, i: *mut Init) -> u8 {
    std::ptr::write(i, Init { level: 0, ud: std::ptr::null_mut(), init: lin, deinit: lde });
    if OUT.load(SeqCst) != -1 { return 1; }
    let path: Vec<u16> = std::env::var("EXITC_LOG").unwrap_or("exitc.log".into()).encode_utf16().chain([0]).collect();
    OUT.store(CreateFileW(path.as_ptr(), 0x40000000, 3, std::ptr::null_mut(), 2, 0x80, std::ptr::null_mut()), SeqCst);
    let mut h = 0; GetModuleHandleExW(1 | 4, exitc_entry as *const c_void, &mut h);
    let mut m = [0usize; 512]; let mut need = 0; K32EnumProcessModules(-1, m.as_mut_ptr(), 4096, &mut need);
    for &x in &m[..(need as usize / 8).min(512)] { let mut w = [0u16; 300]; let n = K32GetModuleFileNameExW(-1, x, w.as_mut_ptr(), 299); let mut mi = [0usize; 3]; K32GetModuleInformation(-1, x, &mut mi, 24); let sz = mi[1] & 0xffff_ffff; let mut o = [0u8; 300]; add(x, sz); say!("LOAD {:x} {:x} {}", x, x + sz, u16s(w.as_ptr(), n as usize, &mut o)); }
    let nt: Vec<u16> = "ntdll.dll\0".encode_utf16().collect(); let f = GetProcAddress(GetModuleHandleW(nt.as_ptr()), b"LdrRegisterDllNotification\0".as_ptr());
    let f: extern "system" fn(u32, extern "system" fn(u32, *const Ldr, P), P, *mut P) -> i32 = std::mem::transmute(f); let mut ck = std::ptr::null_mut(); f(0, dll, std::ptr::null_mut(), &mut ck);
    AddVectoredExceptionHandler(1, veh); 1
}
/// Logs the end of the process (the library is pinned, so a detach is only ever that).
#[no_mangle] pub extern "system" fn DllMain(_h: P, r: u32, _x: P) -> i32 { if r == 0 && OUT.load(SeqCst) != -1 { say!("PROCESS EXIT"); } 1 }
