//! Shows the interactive list in the real terminal.

use std::fs;
use std::io::{self, stdout};

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{EnterAlternateScreen, enable_raw_mode};
use ratatui::{DefaultTerminal, Terminal};

use crate::actions;
use crate::app::{Action, App};
use crate::model::Project;
use crate::report::clipboard_text;
use crate::ui::{self, Scroll, View};

/// What a key press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Act(Action),
    Scroll(Scroll),
    /// Copy the selected entry and open it in nvim.
    Open,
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
        if matches!(event, Event::Key(_)) {
            app.set_message(None);
        }
        match event {
            Event::Key(key) => match command(key) {
                Some(Command::Act(action)) => {
                    app.update(action);
                    view.reveal(app, project, screen);
                }
                Some(Command::Scroll(scroll)) => view.scroll(app, project, screen, scroll),
                Some(Command::Open) => {
                    let message = open(terminal, app, project)?;
                    app.set_message(message);
                    // The terminal can have been resized in the meantime.
                    view.reveal(app, project, terminal.size()?);
                }
                Some(Command::Quit) => return Ok(()),
                None => {}
            },
            Event::Resize(..) => view.reveal(app, project, screen),
            _ => {}
        }
    }
}

/// Copies the selected entry, then opens it in nvim and waits until nvim closes.
/// Returns what to tell the user. Only a problem with the terminal is an error.
fn open(
    terminal: &mut DefaultTerminal,
    app: &App,
    project: &Project,
) -> io::Result<Option<String>> {
    let Some(group) = app.selected_group() else {
        return Ok(None);
    };
    let file = group
        .line_to_open
        .as_ref()
        .map(|target| (target, fs::read(&target.path)));
    let source = match &file {
        Some((_, Ok(bytes))) => Some(String::from_utf8_lossy(bytes)),
        _ => None,
    };
    let copied = actions::copy(&clipboard_text(group, project, source.as_deref()));

    let problem = match (&file, &source) {
        (Some((target, _)), Some(source)) => {
            ratatui::try_restore()?;
            let edited = actions::edit(target, source);
            enable_raw_mode()?;
            execute!(stdout(), EnterAlternateScreen)?;
            // Start from an empty screen. `Terminal::clear` would wait for the
            // terminal to report its cursor position, which can fail.
            *terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
            edited
                .err()
                .map(|error| format!("Can't run nvim: {error}."))
        }
        (Some((target, Err(error))), _) => {
            Some(format!("Can't open {}: {error}.", target.path.display()))
        }
        _ => Some("There is no file to open.".to_string()),
    };
    let copied = match copied {
        Ok(()) => "Copied to the clipboard.".to_string(),
        Err(error) => format!("Not copied: {error}."),
    };
    Ok(Some(match problem {
        Some(problem) => format!("{problem} {copied}"),
        None => copied,
    }))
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
        KeyCode::Enter => return Some(Command::Open),
        KeyCode::Char('q') => return Some(Command::Quit),
        _ => return None,
    };
    Some(Command::Act(action))
}
