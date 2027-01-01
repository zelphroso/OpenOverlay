//! The overlay's state, as a QObject that QML binds to.
//!
//! Rust owns one fact: whether the overlay is open. QML shows the surface when
//! `open` is true and unmaps it when false. Every way in (shortcut, command
//! socket, key press inside the overlay) ends in `apply` on the Qt thread.

use crate::command::Command;
use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use std::pin::Pin;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, open)]
        type Overlay = super::OverlayState;

        /// Open the overlay, or close it if it is open.
        #[qinvokable]
        fn toggle(self: Pin<&mut Overlay>);

        /// Close the overlay.
        #[qinvokable]
        fn close(self: Pin<&mut Overlay>);

        /// Hide everything and release all input.
        #[qinvokable]
        fn panic(self: Pin<&mut Overlay>);

        /// Emitted on panic, after `open` is false. Anything that could still
        /// be on screen or hold input must go away when it hears this.
        #[qsignal]
        fn panicked(self: Pin<&mut Overlay>);

        /// Emitted when the overlay should exit.
        #[qsignal]
        #[cxx_name = "quitRequested"]
        fn quit_requested(self: Pin<&mut Overlay>);
    }

    impl cxx_qt::Threading for Overlay {}
    impl cxx_qt::Initialize for Overlay {}
}

use qobject::Overlay;

#[derive(Default)]
pub struct OverlayState {
    open: bool,
}

/// Handle for reaching the one Overlay object from other threads.
static THREAD: Mutex<Option<CxxQtThread<Overlay>>> = Mutex::new(None);

/// How long a command may wait for the Qt thread before we call it stuck.
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
/// Panic gets less patience: if the Qt thread cannot hide the overlay in this
/// time, the process exits, which makes the compositor drop our surfaces.
const PANIC_TIMEOUT: Duration = Duration::from_millis(750);

impl cxx_qt::Initialize for Overlay {
    fn initialize(self: Pin<&mut Self>) {
        *THREAD
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(self.qt_thread());
    }
}

/// True once QML has created the Overlay object.
pub fn is_ready() -> bool {
    THREAD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .is_some()
}

impl Overlay {
    fn toggle(self: Pin<&mut Self>) {
        self.apply(Command::Toggle);
    }

    fn close(self: Pin<&mut Self>) {
        self.apply(Command::Hide);
    }

    fn panic(self: Pin<&mut Self>) {
        self.apply(Command::Panic);
    }

    /// Carry out a command on the Qt thread and describe the result.
    fn apply(mut self: Pin<&mut Self>, command: Command) -> String {
        match command {
            Command::Toggle => {
                let open = !self.rust().open;
                self.as_mut().set_open(open);
            }
            Command::Show => self.as_mut().set_open(true),
            Command::Hide => self.as_mut().set_open(false),
            Command::Panic => {
                self.as_mut().set_open(false);
                self.as_mut().panicked();
                return "panic: everything hidden".into();
            }
            Command::Shortcuts => return crate::portal::configure(),
            Command::Status => {}
            Command::Quit => {
                self.as_mut().set_open(false);
                self.as_mut().quit_requested();
                return "quitting".into();
            }
        }
        if self.rust().open {
            "open".into()
        } else {
            "closed".into()
        }
    }
}

/// Queue a command onto the Qt thread without waiting. For callers that are
/// already on the Qt thread, such as shortcut signals.
pub fn post(command: Command) {
    let guard = THREAD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(thread) = guard.as_ref() {
        let _ = thread.queue(move |overlay| {
            overlay.apply(command);
        });
    }
}

/// Run a command from another thread and wait for its one-line result.
///
/// Panic never returns failure: if the Qt thread does not hide the overlay in
/// time, the process exits so the compositor takes the surface and input back.
pub fn run(command: Command) -> String {
    let (sender, receiver) = mpsc::channel();
    let queued = {
        let guard = THREAD
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match guard.as_ref() {
            Some(thread) => thread
                .queue(move |overlay| {
                    let _ = sender.send(overlay.apply(command));
                })
                .is_ok(),
            None => false,
        }
    };
    let timeout = if command == Command::Panic {
        PANIC_TIMEOUT
    } else {
        REPLY_TIMEOUT
    };
    let reply = if queued {
        receiver.recv_timeout(timeout).ok()
    } else {
        None
    };
    match reply {
        Some(reply) => reply,
        None if command == Command::Panic => {
            eprintln!(
                "openoverlay: panic: the interface did not respond, exiting to release input"
            );
            crate::ipc::cleanup();
            std::process::exit(70);
        }
        None => "error: the overlay did not respond".into(),
    }
}
