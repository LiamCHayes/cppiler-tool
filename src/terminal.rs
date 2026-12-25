//! Shows the interactive list in the real terminal.

use std::io;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{Action, App};
use crate::model::Project;
use crate::ui::{self, Scroll, View};

/// What a key press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Act(Action),
    Scroll(Scroll),
    Quit,
}

/// Shows the list until the user quits, then restores the terminal. Keys are
/// read from `/dev/tty` when stdin is a pipe.
pub fn run(app: &mut App, project: &Project) -> io::Result<()> {
    // This also restores the terminal if the program panics.
    let result = ratatui::try_init().and_then(|mut terminal| show(&mut terminal, app, project));
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn show(terminal: &mut DefaultTerminal, app: &mut App, project: &Project) -> io::Result<()> {
    let mut view = View::default();
    loop {
        terminal.draw(|frame| ui::draw(frame, app, &view, project))?;
        let event = event::read()?;
        let screen = terminal.size()?;
        match event {
            Event::Key(key) => match command(key) {
                Some(Command::Act(action)) => {
                    app.update(action);
                    view.reveal(app, project, screen);
                }
                Some(Command::Scroll(scroll)) => view.scroll(app, project, screen, scroll),
                Some(Command::Quit) => return Ok(()),
                None => {}
            },
            Event::Resize(..) => view.reveal(app, project, screen),
            _ => {}
        }
    }
}

/// The command for a key, or `None` if the key does nothing.
pub fn command(key: KeyEvent) -> Option<Command> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Char('d') => Some(Command::Scroll(Scroll::Down)),
            KeyCode::Char('u') => Some(Command::Scroll(Scroll::Up)),
            KeyCode::Char('c') => Some(Command::Quit),
            _ => None,
        };
    }
    let action = match key.code {
        KeyCode::Char('j') | KeyCode::Down => Action::Next,
        KeyCode::Char('k') | KeyCode::Up => Action::Previous,
        KeyCode::Char('g') => Action::First,
        KeyCode::Char('G') => Action::Last,
        KeyCode::Char(' ') => Action::Toggle,
        KeyCode::Char('f') => Action::NextFilter,
        KeyCode::Char('q') => return Some(Command::Quit),
        _ => return None,
    };
    Some(Command::Act(action))
}
