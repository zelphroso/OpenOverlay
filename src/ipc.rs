//! The command socket: how `openoverlay toggle` reaches the running overlay.
//!
//! A Unix socket in `$XDG_RUNTIME_DIR`, which is private to the user. One line
//! in (a command name), one line out (the result). It doubles as the
//! single-instance lock: if something answers on the socket, we are running.

use crate::command::Command;
use crate::overlay;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

/// How long the client waits for an answer. Longer than the overlay's own
/// limits, so the overlay's verdict is what the user sees.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the overlay waits for a connected client to send its command.
const READ_TIMEOUT: Duration = Duration::from_secs(1);

pub enum SendError {
    NotRunning,
    Io(io::Error),
}

pub enum BindError {
    AlreadyRunning,
    Io(io::Error),
}

fn socket_path() -> io::Result<PathBuf> {
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|value| !value.is_empty()) {
        Some(dir) => Ok(PathBuf::from(dir).join("openoverlay.sock")),
        None => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "XDG_RUNTIME_DIR is not set",
        )),
    }
}

/// Client side: send one command, return the overlay's one-line answer.
pub fn send(command: Command) -> Result<String, SendError> {
    let path = socket_path().map_err(SendError::Io)?;
    let mut stream = UnixStream::connect(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => SendError::NotRunning,
        _ => SendError::Io(error),
    })?;
    let exchange = |stream: &mut UnixStream| -> io::Result<String> {
        stream.set_read_timeout(Some(CLIENT_TIMEOUT))?;
        stream.set_write_timeout(Some(CLIENT_TIMEOUT))?;
        writeln!(stream, "{}", command.name())?;
        let mut reply = String::new();
        BufReader::new(stream).read_line(&mut reply)?;
        Ok(reply.trim().to_string())
    };
    match exchange(&mut stream) {
        // The overlay closes the connection without a word only when it exits,
        // which is the expected end of `quit` and of a panic that had to kill it.
        Ok(reply) if reply.is_empty() => Ok("no answer: the overlay has exited".into()),
        Ok(reply) => Ok(reply),
        Err(error) => Err(SendError::Io(error)),
    }
}

/// Overlay side: claim the socket, or report that another overlay holds it.
pub fn bind() -> Result<UnixListener, BindError> {
    let path = socket_path().map_err(BindError::Io)?;
    if UnixStream::connect(&path).is_ok() {
        return Err(BindError::AlreadyRunning);
    }
    // Nothing answered, so any file there is left over from a crash.
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path).map_err(BindError::Io)
}

/// Overlay side: answer commands on a background thread. The thread only
/// reads and writes the socket; the work happens on the Qt thread.
pub fn serve(listener: UnixListener) {
    let spawned = std::thread::Builder::new()
        .name("openoverlay-ipc".into())
        .spawn(move || {
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => handle(stream),
                    Err(error) => eprintln!("openoverlay: command socket error: {error}"),
                }
            }
        });
    if let Err(error) = spawned {
        eprintln!("openoverlay: could not start the command socket thread: {error}");
    }
}

fn handle(mut stream: UnixStream) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut line = String::new();
    let read = match stream.try_clone() {
        Ok(clone) => BufReader::new(clone).read_line(&mut line),
        Err(error) => Err(error),
    };
    let reply = match read {
        // A connection that sends nothing is another instance checking whether
        // we are running. It needs no answer.
        Ok(0) => return,
        Ok(_) => match Command::parse(line.trim()) {
            Some(command) => overlay::run(command),
            None => format!("error: unknown command '{}'", line.trim()),
        },
        Err(error) => format!("error: could not read the command: {error}"),
    };
    let _ = writeln!(stream, "{reply}");
}

/// Remove the socket file on a clean exit. A crash leaves it behind, and the
/// next start clears it in `bind`.
pub fn cleanup() {
    if let Ok(path) = socket_path() {
        let _ = std::fs::remove_file(path);
    }
}
