//! Global shortcuts through the XDG GlobalShortcuts portal.
//!
//! The D-Bus conversation lives in a small C++ shim (`shim/portal.cpp`) that
//! uses QtDBus, which Qt already ships, so no D-Bus crate is needed. The shim
//! reports back through one callback; the decisions stay here.

use crate::command::Command;
use crate::config::Config;
use crate::overlay;

/// Shortcut IDs registered with the portal. The desktop stores the user's key
/// choices under these names, so they must not change between versions.
const TOGGLE_ID: &str = "toggle";
const PANIC_ID: &str = "panic";

#[cxx::bridge(namespace = "openoverlay")]
mod ffi {
    unsafe extern "C++" {
        include!("openoverlay/src/shim/portal.h");

        /// Register the app ID, then ask the portal for both shortcuts. Returns at once; results arrive
        /// through `on_event` on the Qt thread.
        fn portal_bind(
            app_id: &str,
            toggle_id: &str,
            toggle_trigger: &str,
            panic_id: &str,
            panic_trigger: &str,
            on_event: fn(kind: &str, detail: &str),
        );

        /// Open the desktop's shortcut settings for this app. False if there is
        /// no portal session, or the portal is too old to offer it.
        fn portal_configure() -> bool;
    }
}

pub fn bind(config: &Config) {
    ffi::portal_bind(
        crate::APP_ID,
        TOGGLE_ID,
        &config.toggle_shortcut,
        PANIC_ID,
        &config.panic_shortcut,
        on_event,
    );
}

pub fn configure() -> String {
    if ffi::portal_configure() {
        "asked the desktop to open its shortcut settings".into()
    } else {
        "error: shortcut settings are not available (no shortcut portal session, or the portal is too old)".into()
    }
}

/// Called by the shim on the Qt thread.
fn on_event(kind: &str, detail: &str) {
    match kind {
        "activated" => match detail {
            TOGGLE_ID => overlay::post(Command::Toggle),
            PANIC_ID => overlay::post(Command::Panic),
            other => eprintln!("openoverlay: unknown shortcut '{other}' from the portal"),
        },
        "bound" => eprintln!("openoverlay: global shortcuts ready: {detail}"),
        _ => eprintln!(
            "openoverlay: global shortcuts unavailable: {detail}. \
             Bind `openoverlay toggle` and `openoverlay panic` to keys by hand instead."
        ),
    }
}
