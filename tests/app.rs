use cppiler::app::{Action, App};
use cppiler::diagnostic::Severity;
use cppiler::model::{Filter, Project, group, sort};
use cppiler::parser::parse;

const MIXED: &str = "a.cpp:1:1: error: e0\n\
                     a.cpp:2:1: error: e1\n\
                     a.cpp:3:1: warning: w2\n\
                     a.cpp:4:1: warning: w3\n";
const ERRORS: &str = "a.cpp:1:1: error: e0\na.cpp:2:1: error: e1\n";
const WARNINGS: &str = "a.cpp:1:1: warning: w0\na.cpp:2:1: warning: w1\n";

fn app(text: &str) -> App {
    let project = Project {
        root: "/home/user/app".into(),
        current_dir: "/home/user/app".into(),
        build_dirs: Vec::new(),
    };
    let mut groups = group(parse(text), &project);
    sort(&mut groups);
    App::new(groups)
}

/// The app after each of `actions`.
fn after(text: &str, actions: &[Action]) -> App {
    let mut app = app(text);
    for &action in actions {
        app.update(action);
    }
    app
}

fn shown(app: &App) -> Vec<&str> {
    app.shown()
        .into_iter()
        .map(|(_, group)| group.diagnostic.message.as_str())
        .collect()
}

#[test]
fn starts_at_the_first_entry_with_everything_collapsed() {
    let app = app(MIXED);
    assert_eq!(app.selected(), Some(0));
    assert_eq!(app.filter(), Filter::All);
    assert_eq!(shown(&app), ["e0", "e1", "w2", "w3"]);
    assert!((0..4).all(|index| !app.is_expanded(index)));
}

#[test]
fn next_and_previous_move_by_one_and_stop_at_the_ends() {
    use Action::{Next, Previous};
    assert_eq!(after(MIXED, &[Next]).selected(), Some(1));
    assert_eq!(after(MIXED, &[Next, Next, Previous]).selected(), Some(1));
    assert_eq!(after(MIXED, &[Previous]).selected(), Some(0));
    assert_eq!(after(MIXED, &[Next; 10]).selected(), Some(3));
}

#[test]
fn first_and_last_jump_to_the_ends() {
    use Action::{First, Last, Next};
    assert_eq!(after(MIXED, &[Last]).selected(), Some(3));
    assert_eq!(after(MIXED, &[Next, Next, First]).selected(), Some(0));
}

#[test]
fn toggle_only_affects_the_selected_entry() {
    use Action::{Next, Previous, Toggle};
    let app = after(MIXED, &[Next, Toggle]);
    let expanded: Vec<_> = (0..4).filter(|&index| app.is_expanded(index)).collect();
    assert_eq!(expanded, [1]);

    assert!(!after(MIXED, &[Next, Toggle, Toggle]).is_expanded(1));
    // It stays expanded when the selection moves.
    assert!(after(MIXED, &[Next, Toggle, Previous]).is_expanded(1));
}

#[test]
fn filter_cycles_through_all_errors_and_warnings() {
    use Action::NextFilter;
    let app = after(MIXED, &[NextFilter]);
    assert_eq!(app.filter(), Filter::Only(Severity::Error));
    assert_eq!(shown(&app), ["e0", "e1"]);

    let app = after(MIXED, &[NextFilter; 2]);
    assert_eq!(app.filter(), Filter::Only(Severity::Warning));
    assert_eq!(shown(&app), ["w2", "w3"]);

    assert_eq!(after(MIXED, &[NextFilter; 3]).filter(), Filter::All);
}

#[test]
fn moving_stays_within_the_filter() {
    use Action::{First, Last, Next, NextFilter, Previous};
    let errors = [NextFilter, Last, Next];
    assert_eq!(after(MIXED, &errors).selected(), Some(1));
    let warnings = [NextFilter, NextFilter, First, Previous];
    assert_eq!(after(MIXED, &warnings).selected(), Some(2));
}

#[test]
fn selection_survives_a_filter_that_shows_it() {
    use Action::{Next, NextFilter};
    assert_eq!(after(MIXED, &[Next, NextFilter]).selected(), Some(1));
}

#[test]
fn selection_moves_to_the_nearest_entry_when_hidden() {
    use Action::{Last, NextFilter};
    // From the last warning to the last error.
    assert_eq!(after(MIXED, &[Last, NextFilter]).selected(), Some(1));
    // Then to the first warning.
    let actions = [Last, NextFilter, NextFilter];
    assert_eq!(after(MIXED, &actions).selected(), Some(2));
}

#[test]
fn a_filter_that_hides_everything_has_no_selection() {
    use Action::{First, Last, Next, NextFilter, Previous, Toggle};
    // Every action is ignored while nothing is shown.
    let hide_warnings = [Next, NextFilter, Next, Previous, First, Last, Toggle];
    let mut app = after(WARNINGS, &hide_warnings);
    assert_eq!(app.selected(), None);
    assert!(app.shown().is_empty());
    assert_eq!(app.groups().len(), 2);

    // The selection comes back when the entries do.
    app.update(NextFilter);
    assert_eq!(app.selected(), Some(1));
    assert!(!app.is_expanded(1));

    let hide_errors = [Next, NextFilter, NextFilter];
    let mut app = after(ERRORS, &hide_errors);
    assert_eq!(app.selected(), None);
    app.update(NextFilter);
    assert_eq!(app.selected(), Some(1));
}

#[test]
fn an_empty_list_ignores_every_action() {
    use Action::{First, Last, Next, NextFilter, Previous, Toggle};
    let app = after("", &[Next, Previous, First, Last, Toggle, NextFilter]);
    assert_eq!(app.selected(), None);
    assert!(app.shown().is_empty());
}

#[test]
fn only_shown_entries_can_be_selected() {
    let mut app = after(MIXED, &[Action::NextFilter]);
    app.select(1);
    assert_eq!(app.selected(), Some(1));
    app.select(2);
    assert_eq!(app.selected(), Some(1));
}

#[test]
fn selected_group_follows_the_selection_and_filter() {
    let message = |app: &App| {
        app.selected_group()
            .map(|group| group.diagnostic.message.clone())
    };
    assert_eq!(message(&after(MIXED, &[Action::Next])), Some("e1".into()));
    assert_eq!(message(&after(WARNINGS, &[Action::NextFilter])), None);
}
