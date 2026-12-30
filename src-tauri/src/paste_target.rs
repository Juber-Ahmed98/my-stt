//! Remembers the window a dictation started in, so its text can be pasted there
//! even if the user has moved to another window since. Windows only: elsewhere
//! there is never a target, and the text goes to the focused window.

/// A window to paste into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PasteTarget(#[cfg(target_os = "windows")] isize);

#[cfg(not(target_os = "windows"))]
impl PasteTarget {
    pub fn current() -> Option<Self> {
        None
    }

    pub fn paste<T>(self, paste: impl FnOnce() -> T) -> T {
        paste()
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::PasteTarget;
    use log::{debug, warn};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_MOUSE};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, IsIconic, IsWindow, SetForegroundWindow, ShowWindow,
        SW_RESTORE, SW_SHOWMINNOACTIVE,
    };

    /// How long the window gets to come to the front.
    const FOCUS_WAIT: Duration = Duration::from_millis(500);
    /// For the window to put the cursor back in its text field.
    const FOCUS_SETTLE: Duration = Duration::from_millis(80);
    /// For the window to handle the paste before it loses focus again.
    const PASTE_SETTLE: Duration = Duration::from_millis(150);

    /// The desktop and taskbar, which have nowhere to type.
    const SHELL_CLASSES: [&str; 4] = [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
    ];

    impl PasteTarget {
        /// The window the user is in now.
        pub fn current() -> Option<Self> {
            let window = foreground()?;
            let mut name = [0u16; 64];
            // SAFETY: the buffer outlives the call, which writes at most its length.
            let length = unsafe { GetClassNameW(window, &mut name) };
            let class = String::from_utf16_lossy(&name[..length.max(0) as usize]);
            (!SHELL_CLASSES.contains(&class.as_str())).then_some(Self(window.0 as isize))
        }

        /// Runs `paste` with this window in front, then puts back the window
        /// the user was in. If this window is gone or won't come forward,
        /// `paste` goes to the window in front, as without a target.
        pub fn paste<T>(self, paste: impl FnOnce() -> T) -> T {
            let target = handle(self);
            let previous = foreground();
            if previous == Some(target) {
                return paste();
            }
            // SAFETY: these accept any handle, including one of a closed window.
            let (exists, minimized) =
                unsafe { (IsWindow(Some(target)).as_bool(), IsIconic(target).as_bool()) };
            if !exists {
                debug!("The window the dictation started in is closed; pasting in the current one");
                return paste();
            }
            if minimized {
                // SAFETY: as above.
                let _ = unsafe { ShowWindow(target, SW_RESTORE) };
            }
            if !bring_to_front(target) {
                warn!("Couldn't return to the window the dictation started in");
                if let Some(previous) = previous {
                    bring_to_front(previous);
                }
                return paste();
            }
            std::thread::sleep(FOCUS_SETTLE);
            let result = paste();
            std::thread::sleep(PASTE_SETTLE);

            // Leave the user alone if they switched windows themselves.
            if foreground() == Some(target) {
                if let Some(previous) = previous {
                    bring_to_front(previous);
                }
                if minimized {
                    // SAFETY: as above.
                    let _ = unsafe { ShowWindow(target, SW_SHOWMINNOACTIVE) };
                }
            }
            result
        }
    }

    pub(super) fn handle(target: PasteTarget) -> HWND {
        HWND(target.0 as *mut _)
    }

    fn foreground() -> Option<HWND> {
        // SAFETY: no preconditions.
        let window = unsafe { GetForegroundWindow() };
        (!window.is_invalid()).then_some(window)
    }

    fn bring_to_front(window: HWND) -> bool {
        // Windows lets only the app that received the last input change the
        // window in front. An empty mouse event sent here counts as that input
        // and does nothing else.
        let input = INPUT {
            r#type: INPUT_MOUSE,
            ..Default::default()
        };
        // SAFETY: `input` is a valid, zeroed mouse event; the window handle may
        // be stale, which makes the call fail.
        unsafe {
            SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
            let _ = SetForegroundWindow(window);
        }
        let started = Instant::now();
        while foreground() != Some(window) {
            if started.elapsed() >= FOCUS_WAIT {
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        true
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::PasteTarget;
    use std::time::Duration;
    use windows::core::HSTRING;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowTextW};

    fn window_titled(title: &str) -> windows::Win32::Foundation::HWND {
        unsafe { FindWindowW(None, &HSTRING::from(title)) }.unwrap_or_else(|_| panic!("no {title}"))
    }

    fn type_text(text: &str) {
        for unit in text.encode_utf16() {
            for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                let input = INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: flags,
                            ..Default::default()
                        },
                    },
                };
                unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
            }
        }
    }

    /// Needs two windows titled `paste-start` and `paste-other`, the first with
    /// a focused text field that copies its text to the title.
    #[test]
    #[ignore = "needs a desktop with two prepared windows"]
    fn text_lands_in_the_starting_window_and_the_user_stays_where_they_were() {
        let start = PasteTarget(window_titled("paste-start").0 as isize);
        let other = PasteTarget(window_titled("paste-other").0 as isize);
        other.paste(|| {
            start.paste(|| {
                assert_eq!(PasteTarget::current(), Some(start));
                type_text("landed");
            });
            assert_eq!(PasteTarget::current(), Some(other));
        });
        std::thread::sleep(Duration::from_millis(300));
        let mut title = [0u16; 128];
        let length =
            unsafe { GetWindowTextW(super::windows_impl::handle(start), &mut title) } as usize;
        let title = String::from_utf16_lossy(&title[..length]);
        assert!(title.starts_with("landed"), "title is {title:?}");
    }
}
