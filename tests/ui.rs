use cppiler::app::{Action, App};
use cppiler::model::{Project, group, sort};
use cppiler::parser::parse;
use cppiler::ui::{Scroll, View, draw};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Size;

const STD_SORT: &str = include_str!("fixtures/std_sort.txt");

/// The interactive list on a screen that exists only in memory.
struct Screen {
    app: App,
    view: View,
    project: Project,
    size: Size,
}

impl Screen {
    fn new(text: &str, width: u16, height: u16) -> Self {
        let project = Project {
            root: "/home/user/app".into(),
            current_dir: "/home/user/app".into(),
            build_dirs: Vec::new(),
        };
        let mut groups = group(parse(text), &project);
        sort(&mut groups);
        Screen {
            app: App::new(groups),
            view: View::default(),
            project,
            size: Size { width, height },
        }
    }

    fn act(&mut self, action: Action) {
        self.app.update(action);
        self.view.reveal(&self.app, &self.project, self.size);
    }

    fn scroll(&mut self, scroll: Scroll) {
        self.view
            .scroll(&mut self.app, &self.project, self.size, scroll);
    }

    /// What is on screen, without the spaces at the end of each line.
    fn lines(&self) -> Vec<String> {
        let backend = TestBackend::new(self.size.width, self.size.height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| draw(frame, &self.app, &self.view, &self.project))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..self.size.height)
            .map(|y| {
                let line: String = (0..self.size.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect();
                line.trim_end().to_string()
            })
            .collect()
    }

    /// The lines above the status line.
    fn list(&self) -> Vec<String> {
        let mut lines = self.lines();
        lines.pop();
        lines
    }
}

/// `count` errors that take up two lines each.
fn errors(count: usize) -> String {
    (0..count)
        .map(|n| format!("a.cpp:{}:1: error: e{n}\n", n + 1))
        .collect()
}

#[test]
fn collapsed_entries_show_the_message_and_line_to_open() {
    let text = "a.cpp:1:2: warning: careful\nb.cpp:3:4: error: broken\nb.cpp:3:4: error: broken\n";
    assert_eq!(
        Screen::new(text, 90, 6).lines(),
        [
            "> error: broken (2 times)",
            "    b.cpp:3:4",
            "  warning: careful",
            "    a.cpp:1:2",
            "",
            "1 error, 1 warning | enter open  space expand  f filter: all  q quit",
        ]
    );
}

#[test]
fn std_sort_is_readable_without_its_notes() {
    assert_eq!(
        Screen::new(STD_SORT, 60, 4).list(),
        [
            "> error: no match for ‘operator-’ (operand types are ‘std::…",
            "    std_sort.cpp:6:14",
            "",
        ]
    );
}

#[test]
fn expanding_shows_the_chains_and_notes() {
    let mut screen = Screen::new(STD_SORT, 400, 20);
    screen.act(Action::Toggle);
    let list = screen.list();
    let header = "/usr/include/c++/15/bits/stl_algo.h";
    assert_eq!(
        list[..5],
        [
            "> error: no match for ‘operator-’ (operand types are ‘std::_List_iterator<int>’ and \
             ‘std::_List_iterator<int>’)"
                .to_string(),
            "    std_sort.cpp:6:14".to_string(),
            format!("    reported in {header}:1907:50"),
            "    included from /usr/include/c++/15/algorithm:63".to_string(),
            "    included from std_sort.cpp:1".to_string(),
        ]
    );
    assert!(
        list[5].ends_with(&format!("({header}:4841:18)")),
        "{}",
        list[5]
    );
    assert_eq!(list[6], "    required from here (std_sort.cpp:6:14)");
    assert_eq!(
        list[7],
        format!("    note: there are 2 candidates ({header}:1907:50)")
    );
    let notes = list.iter().filter(|line| line.contains("note: ")).count();
    assert_eq!(notes, 7);

    screen.act(Action::Toggle);
    assert_eq!(screen.list()[2], "");
}

#[test]
fn nested_notes_are_indented() {
    let mut screen = Screen::new(include_str!("fixtures/nested.txt"), 400, 20);
    screen.act(Action::Toggle);
    let indents: Vec<_> = screen
        .list()
        .iter()
        .filter_map(|line| line.find("note: "))
        .collect();
    assert_eq!(indents, [4, 6, 8, 10, 6, 8, 10]);
}

#[test]
fn narrow_terminal_keeps_the_count_and_line_number() {
    let line = "/usr/include/long/path/header.h:12:34: error: a long message\n";
    let screen = Screen::new(&line.repeat(3), 30, 3);
    assert_eq!(
        screen.list(),
        [
            "> error: a long mes… (3 times)",
            "    …/long/path/header.h:12:34"
        ]
    );
}

#[test]
fn expanded_text_wraps_between_words() {
    let mut screen = Screen::new("a.cpp:1:1: error: one two three four five\n", 20, 6);
    screen.act(Action::Toggle);
    assert_eq!(
        screen.list(),
        [
            "> error: one two",
            "    three four five",
            "    a.cpp:1:1",
            "",
            "",
        ]
    );
}

#[test]
fn wide_characters_are_measured_by_their_width() {
    let text = "a.cpp:1:1: error: 漢字漢字漢字\n";
    let screen = Screen::new(text, 14, 3);
    // Each one is two columns, and the second of them is blank in the buffer.
    assert_eq!(screen.list()[0], "> error: 漢 字 …");
}

#[test]
fn list_scrolls_only_when_the_selection_leaves_the_screen() {
    let mut screen = Screen::new(&errors(5), 40, 5);
    screen.act(Action::Next);
    assert_eq!(screen.list()[0], "  error: e0");
    screen.act(Action::Next);
    assert_eq!(screen.list()[0], "  error: e1");
    assert_eq!(screen.list()[2], "> error: e2");
    screen.act(Action::Last);
    assert_eq!(screen.list()[2], "> error: e4");
    screen.act(Action::Previous);
    assert_eq!(screen.list()[0], "> error: e3");
    screen.act(Action::First);
    assert_eq!(screen.list()[0], "> error: e0");
}

#[test]
fn entry_taller_than_the_screen_can_be_read_by_scrolling() {
    let mut screen = Screen::new(&format!("{STD_SORT}z.cpp:1:1: error: last\n"), 60, 9);
    screen.act(Action::Toggle);
    let mut seen = screen.list();
    assert!(seen[0].starts_with("> error: no match"));

    // Each screen continues the one before it, so nothing is skipped. The last
    // step is shorter than half a screen.
    let unmarked = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .map(|line| line.replacen("> ", "  ", 1))
            .collect()
    };
    for _ in 0..20 {
        let before = screen.list();
        screen.scroll(Scroll::Down);
        let after = screen.list();
        let continues =
            (0..=4).any(|step| unmarked(&before[step..]) == unmarked(&after[..after.len() - step]));
        assert!(continues, "{before:#?}\n{after:#?}");
        seen.extend(after);
    }
    assert!(seen.iter().any(|line| line.contains("note: there are 2")));
    assert!(screen.list()[7].ends_with("z.cpp:1:1"));

    for _ in 0..20 {
        screen.scroll(Scroll::Up);
    }
    assert!(screen.list()[0].contains("error: no match"));
}

#[test]
fn scrolling_past_the_selection_selects_an_entry_on_screen() {
    let mut screen = Screen::new(&errors(10), 40, 5);
    screen.scroll(Scroll::Down);
    assert_eq!(screen.list()[0], "> error: e1");
    for _ in 0..20 {
        screen.scroll(Scroll::Down);
    }
    assert_eq!(screen.list()[0], "> error: e8");
    screen.scroll(Scroll::Up);
    assert_eq!(screen.list()[2], "> error: e8");
    screen.scroll(Scroll::Up);
    assert_eq!(screen.list()[2], "> error: e7");
}

#[test]
fn filter_that_matches_nothing_says_so() {
    let mut screen = Screen::new("a.cpp:1:1: warning: x\n", 80, 3);
    screen.act(Action::NextFilter);
    assert_eq!(
        screen.lines(),
        [
            "Nothing matches this filter.",
            "",
            "0 errors, 1 warning | enter open  space expand  f filter: errors  q quit",
        ]
    );
    screen.act(Action::NextFilter);
    assert_eq!(screen.list()[0], "> warning: x");
}

#[test]
fn view_stays_inside_a_list_that_got_shorter() {
    let text = format!("{}b.cpp:1:1: warning: w\n", errors(10));
    let mut screen = Screen::new(&text, 40, 5);
    screen.act(Action::Last);
    screen.act(Action::NextFilter);
    screen.act(Action::NextFilter);
    assert_eq!(screen.list()[0], "> warning: w");

    // A taller terminal shows more of the list instead of empty space.
    let mut screen = Screen::new(&errors(5), 40, 5);
    screen.act(Action::Last);
    screen.size.height = 11;
    assert_eq!(screen.list()[0], "  error: e0");
}

#[test]
fn any_terminal_size_works() {
    let text = format!("{STD_SORT}{}", include_str!("fixtures/nested.txt"));
    for width in 1..30 {
        for height in 1..6 {
            let mut screen = Screen::new(&text, width, height);
            screen.lines();
            screen.act(Action::Toggle);
            screen.lines();
            screen.scroll(Scroll::Down);
            screen.act(Action::Last);
            screen.scroll(Scroll::Up);
            screen.lines();
        }
    }
}

#[test]
fn status_line_fits_in_80_columns() {
    let warnings: String = (0..120)
        .map(|n| format!("b.cpp:{}:1: warning: w\n", n + 1))
        .collect();
    let mut screen = Screen::new(&format!("{}{warnings}", errors(12)), 80, 3);
    screen.act(Action::NextFilter);
    screen.act(Action::NextFilter);
    assert_eq!(
        screen.lines()[2],
        "12 errors, 120 warnings | enter open  space expand  f filter: warnings  q quit"
    );
}

#[test]
fn message_replaces_the_status_line() {
    let mut screen = Screen::new("a.cpp:1:1: error: x\n", 20, 3);
    screen
        .app
        .set_message(Some("Copied to the clipboard.".to_string()));
    assert_eq!(screen.lines()[2], "Copied to the clipb…");
    screen.app.set_message(None);
    assert_eq!(screen.lines()[2], "1 error, 0 warnings…");
}
