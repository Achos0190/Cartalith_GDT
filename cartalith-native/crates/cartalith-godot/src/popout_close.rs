//! The close button of a pop-out while a question is open over it (Ruling LC item 43, 2026-12-23).
//!
//! **Why this is not in the shell.** Godot drops the operating system's close request for a window that has an exclusive child
//! (`Window::_event_callback`, `WINDOW_EVENT_CLOSE_REQUEST`) and tells no script. Letting the request through instead is no way
//! out: `AcceptDialog` answers it by queueing its own hide, which nothing can take back, so the window would close with its
//! question unanswered. The owner's rule is that the x counts as the question's Cancel and the window stays. So the request is
//! taken from the window before Godot sees it, only while a question is open, and the shell (`shell/popout_close.gd`) presses Cancel.
//!
//! The main window needs none of this: `shell/modal_gate.gd` lets its close through, and the shell itself decides what to do.

use godot::classes::{IRefCounted, RefCounted};
use godot::prelude::*;

/// Namespace class for the one static function; it carries no state.
#[derive(GodotClass)]
#[class(base=RefCounted)]
struct PopoutClose {
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for PopoutClose {
    /// Constructs the empty namespace class.
    fn init(base: Base<RefCounted>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl PopoutClose {
    /// Holds back the close of the native window `hwnd` (`DisplayServer.window_get_native_handle`) while `on`, and lets it go when
    /// not. Returns true once for each time a held close was asked for since the last call for that window. The window's own procedure
    /// is replaced and put back (`SetWindowLongPtrW`); the old one is kept in a property of the window, so nothing is left behind when
    /// the window goes. Every other message passes on unchanged. Call it from the main thread only, which owns the windows.
    ///
    /// Must never hold a window without an open question, whose x would then be dead. Elsewhere than on Windows it does nothing and
    /// returns false: there a pop-out's x stays dropped while its question is open, as Godot has it.
    #[func]
    fn hold(hwnd: i64, on: bool) -> bool {
        #[cfg(windows)]
        {
            use std::sync::atomic::{AtomicI64, Ordering::SeqCst};
            use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CallWindowProcW, GWLP_WNDPROC, GetPropW, GetWindowLongPtrW, IsWindow, RemovePropW, SetPropW, SetWindowLongPtrW, WM_CLOSE, WM_NCDESTROY, WNDPROC,
            };
            /// The window whose held close was asked for and not yet reported; 0 (never a window) for none.
            static ASKED: AtomicI64 = AtomicI64::new(0);
            /// The window property that keeps the procedure ours stands in for.
            const OLD: *const u16 = windows_sys::core::w!("CartalithHeldClose");
            /// Stands in for a held window's procedure: keeps the close, passes everything else on.
            unsafe extern "system" fn held(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
                if msg == WM_CLOSE {
                    ASKED.store(h as i64, SeqCst);
                    return 0;
                }
                // SAFETY: `hold` sets the property to the window's previous procedure before it installs this one, and nobody else
                // uses that name. The window is alive: it is being sent a message.
                unsafe {
                    let old = std::mem::transmute::<*mut std::ffi::c_void, WNDPROC>(GetPropW(h, OLD));
                    if msg == WM_NCDESTROY {
                        RemovePropW(h, OLD);
                    }
                    CallWindowProcW(old, h, msg, w, l)
                }
            }
            let h = hwnd as HWND;
            let ours = held as *const () as isize;
            // SAFETY: plain window calls on a handle `IsWindow` has just confirmed, on the thread that owns it. The property goes in before
            // the procedure and out after it, so `held` always finds the procedure it stands in for.
            unsafe {
                if IsWindow(h) == 0 {
                    return false;
                }
                let kept = GetPropW(h, OLD);
                if on && kept.is_null() {
                    if SetPropW(h, OLD, GetWindowLongPtrW(h, GWLP_WNDPROC) as *mut _) != 0 {
                        SetWindowLongPtrW(h, GWLP_WNDPROC, ours);
                    }
                } else if !on && !kept.is_null() && GetWindowLongPtrW(h, GWLP_WNDPROC) == ours {
                    SetWindowLongPtrW(h, GWLP_WNDPROC, kept as isize);
                    RemovePropW(h, OLD);
                }
            }
            ASKED.compare_exchange(hwnd, 0, SeqCst, SeqCst).is_ok()
        }
        #[cfg(not(windows))]
        {
            let _ = (hwnd, on);
            false
        }
    }
}
