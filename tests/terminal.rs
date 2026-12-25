use cppiler::app::Action;
use cppiler::terminal::{Command, command};
use cppiler::ui::Scroll;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

fn pressed(code: KeyCode, modifiers: KeyModifiers) -> Option<Command> {
    command(KeyEvent::new(code, modifiers))
}

#[test]
fn keys_do_what_the_plan_says() {
    let expected = [
        (KeyCode::Char('j'), Command::Act(Action::Next)),
        (KeyCode::Down, Command::Act(Action::Next)),
        (KeyCode::Char('k'), Command::Act(Action::Previous)),
        (KeyCode::Up, Command::Act(Action::Previous)),
        (KeyCode::Char('g'), Command::Act(Action::First)),
        (KeyCode::Char(' '), Command::Act(Action::Toggle)),
        (KeyCode::Char('f'), Command::Act(Action::NextFilter)),
        (KeyCode::Enter, Command::Open),
        (KeyCode::Char('q'), Command::Quit),
    ];
    for (code, command) in expected {
        assert_eq!(pressed(code, KeyModifiers::NONE), Some(command), "{code}");
    }
    assert_eq!(
        pressed(KeyCode::Char('G'), KeyModifiers::SHIFT),
        Some(Command::Act(Action::Last))
    );
}

#[test]
fn control_changes_what_a_key_does() {
    let control = |c| pressed(KeyCode::Char(c), KeyModifiers::CONTROL);
    assert_eq!(control('d'), Some(Command::Scroll(Scroll::Down)));
    assert_eq!(control('u'), Some(Command::Scroll(Scroll::Up)));
    assert_eq!(control('c'), Some(Command::Quit));
    assert_eq!(control('j'), None);
    assert_eq!(pressed(KeyCode::Char('d'), KeyModifiers::NONE), None);
    assert_eq!(pressed(KeyCode::Char('c'), KeyModifiers::NONE), None);
}

#[test]
fn other_keys_and_releases_do_nothing() {
    assert_eq!(pressed(KeyCode::Esc, KeyModifiers::NONE), None);
    assert_eq!(pressed(KeyCode::Char('x'), KeyModifiers::NONE), None);
    let mut release = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    release.kind = KeyEventKind::Release;
    assert_eq!(command(release), None);
}
