//! The commands the overlay understands, whether they come from the command
//! line, the command socket or a global shortcut.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Toggle,
    Show,
    Hide,
    Panic,
    Shortcuts,
    Status,
    Quit,
}

impl Command {
    const ALL: [(Command, &'static str); 7] = [
        (Command::Toggle, "toggle"),
        (Command::Show, "show"),
        (Command::Hide, "hide"),
        (Command::Panic, "panic"),
        (Command::Shortcuts, "shortcuts"),
        (Command::Status, "status"),
        (Command::Quit, "quit"),
    ];

    pub fn parse(word: &str) -> Option<Command> {
        Self::ALL
            .iter()
            .find(|(_, name)| *name == word)
            .map(|(command, _)| *command)
    }

    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(command, _)| *command == self)
            .map(|(_, name)| *name)
            .unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for (command, name) in Command::ALL {
            assert_eq!(Command::parse(name), Some(command));
            assert_eq!(command.name(), name);
        }
        assert_eq!(Command::parse("Toggle"), None);
        assert_eq!(Command::parse(""), None);
    }
}
