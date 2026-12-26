//! An optional Windows shortcut raises Alam Talk, without reading or sending chats.
use crate::backend::Waker;
use std::sync::mpsc;

pub enum Event {
    Ready(Result<(), String>),
    Show,
}

pub struct GlobalHotkey {
    events: mpsc::Receiver<Event>,
    #[cfg(windows)]
    thread: std::sync::Arc<std::sync::atomic::AtomicU32>,
    #[cfg(windows)]
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl GlobalHotkey {
    pub fn new(text: &str, waker: Waker) -> Result<Self, String> {
        let chord =
            crate::shortcuts::parse(text).ok_or("Use a shortcut such as Ctrl+Shift+Space")?;
        if !chord.modifiers.ctrl && !chord.modifiers.alt && !chord.modifiers.mac_cmd {
            return Err("A global shortcut needs Ctrl, Alt or Windows".into());
        }
        let (send, events) = mpsc::channel::<Event>();
        #[cfg(windows)]
        {
            use std::sync::{
                Arc,
                atomic::{AtomicBool, AtomicU32, Ordering},
            };
            use windows::Win32::System::Threading::GetCurrentThreadId;
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                HOT_KEY_MODIFIERS, RegisterHotKey, UnregisterHotKey,
            };
            use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
            let thread = Arc::new(AtomicU32::new(0));
            let cancelled = Arc::new(AtomicBool::new(false));
            let id = Arc::clone(&thread);
            let stop = Arc::clone(&cancelled);
            std::thread::Builder::new()
                .name("alamtalk-global-hotkey".into())
                .spawn(move || {
                    let modifiers = (if chord.modifiers.alt { 1 } else { 0 })
                        | (if chord.modifiers.ctrl { 2 } else { 0 })
                        | (if chord.modifiers.shift { 4 } else { 0 })
                        | (if chord.modifiers.mac_cmd { 8 } else { 0 })
                        | 0x4000;
                    // SAFETY: registration and message dispatch belong to this thread.
                    // No window or external process handle is borrowed.
                    unsafe {
                        id.store(GetCurrentThreadId(), Ordering::Release);
                        let registered = RegisterHotKey(
                            None,
                            1,
                            HOT_KEY_MODIFIERS(modifiers),
                            chord.virtual_key,
                        )
                        .is_ok();
                        let _ = send.send(Event::Ready(if registered {
                            Ok(())
                        } else {
                            Err("This shortcut is unavailable. Choose another combination.".into())
                        }));
                        waker.wake();
                        if !registered {
                            id.store(0, Ordering::Release);
                            return;
                        }
                        let mut message = MSG::default();
                        while !stop.load(Ordering::Acquire)
                            && GetMessageW(&mut message, None, 0, 0).0 > 0
                        {
                            if message.message == WM_HOTKEY {
                                let _ = send.send(Event::Show);
                                waker.wake();
                            }
                        }
                        let _ = UnregisterHotKey(None, 1);
                        id.store(0, Ordering::Release);
                    }
                })
                .map_err(|_| "Could not start the Windows shortcut listener")?;
            Ok(Self {
                events,
                thread,
                cancelled,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = (send, events, waker);
            Err("Global shortcuts are available on Windows".into())
        }
    }
    pub fn poll(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}

#[cfg(windows)]
impl Drop for GlobalHotkey {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering;
        self.cancelled.store(true, Ordering::Release);
        let id = self.thread.load(Ordering::Acquire);
        if id != 0 {
            // SAFETY: a quit notification to the listener thread created above.
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                    id,
                    windows::Win32::UI::WindowsAndMessaging::WM_QUIT,
                    Default::default(),
                    Default::default(),
                );
            }
        }
    }
}
