//! OpenOverlay: an overlay for the desktop and anything fullscreen on Linux.
//!
//! One binary, two roles. With no argument it is the overlay itself. With a
//! command (`toggle`, `panic`, ...) it is a tiny client that passes the command
//! to the running overlay over a Unix socket and exits, without starting Qt.

mod command;
mod config;
mod ipc;
mod overlay;
mod portal;

use command::Command;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::process::ExitCode;

/// Reverse-DNS application ID. It names the .desktop file and is what the
/// portal and KDE's shortcut settings know the app as.
pub const APP_ID: &str = "io.github.zelphroso.OpenOverlay";

const HELP: &str = "\
OpenOverlay: an overlay for the desktop and anything fullscreen

Usage: openoverlay [COMMAND]

With no command, start the overlay (hidden until toggled).

Commands, sent to the running overlay:
  toggle      Open the overlay, or close it if it is open
  show        Open the overlay
  hide        Close the overlay
  panic       Hide everything and release all input
  shortcuts   Open the desktop's shortcut settings for OpenOverlay
  status      Print whether the overlay is open
  quit        Stop the overlay

Options:
  -h, --help     Show this help
  -V, --version  Show the version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => run_overlay(),
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("openoverlay {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(word) => match Command::parse(word) {
            Some(command) if args.len() == 1 => send(command),
            _ => {
                eprintln!(
                    "openoverlay: unknown command '{}'\n\n{HELP}",
                    args.join(" ")
                );
                ExitCode::from(2)
            }
        },
    }
}

/// Client role: hand one command to the running overlay.
fn send(command: Command) -> ExitCode {
    match ipc::send(command) {
        Ok(reply) => {
            println!("{reply}");
            if reply.starts_with("error") {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(ipc::SendError::NotRunning) => {
            eprintln!("openoverlay: the overlay is not running. Start it with `openoverlay`.");
            ExitCode::FAILURE
        }
        Err(ipc::SendError::Io(error)) => {
            eprintln!("openoverlay: could not reach the running overlay: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Overlay role: own the surface, the shortcuts and the command socket.
fn run_overlay() -> ExitCode {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        eprintln!("openoverlay: no Wayland session found (WAYLAND_DISPLAY is not set). X11 is not supported.");
        return ExitCode::FAILURE;
    }
    // Layer-shell only exists on Wayland, so never fall back to XWayland.
    if std::env::var_os("QT_QPA_PLATFORM").is_none() {
        std::env::set_var("QT_QPA_PLATFORM", "wayland");
    }

    let listener = match ipc::bind() {
        Ok(listener) => listener,
        Err(ipc::BindError::AlreadyRunning) => {
            eprintln!("openoverlay: already running. Use `openoverlay toggle` to open it.");
            return ExitCode::FAILURE;
        }
        Err(ipc::BindError::Io(error)) => {
            eprintln!("openoverlay: could not create the command socket: {error}");
            return ExitCode::FAILURE;
        }
    };

    let config = config::Config::load();

    // Before the application object exists: Qt registers this ID with the
    // desktop portal while starting up, and the portal refuses global
    // shortcuts to apps it cannot name.
    QGuiApplication::set_desktop_file_name(&QString::from(APP_ID));
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/openoverlay/qml/Main.qml"));
    }
    // Main.qml creates the Overlay object. If it is missing, the QML failed to
    // load (Qt has already printed why), most likely a missing QML module.
    if !overlay::is_ready() {
        eprintln!(
            "openoverlay: the interface failed to load. Check that Qt 6 Quick and LayerShellQt \
             (QML module org.kde.layershell) are installed."
        );
        ipc::cleanup();
        return ExitCode::FAILURE;
    }

    ipc::serve(listener);
    portal::bind(&config);

    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    ipc::cleanup();
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
