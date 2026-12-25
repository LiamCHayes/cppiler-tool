//! Draws the interactive list.
//!
//! The list is laid out as one long column of lines, and [`View`] is the part
//! of it that is on screen.

use std::ops::Range;

use ratatui::Frame;
use ratatui::layout::{Rect, Size};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::diagnostic::{Diagnostic, Location, Severity};
use crate::list::{position, totals};
use crate::model::{Filter, Group, Project};

const INDENT: &str = "    ";
const KEYS: &str = "j/k move  space expand  f filter  q quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    Down,
    Up,
}

/// Which part of the list is on screen.
#[derive(Debug, Clone, Default)]
pub struct View {
    /// The number of lines above the screen.
    top: usize,
}

impl View {
    /// Scrolls as little as possible to show the selected entry. If it is
    /// taller than the screen, its start is shown.
    pub fn reveal(&mut self, app: &App, project: &Project, screen: Size) {
        let layout = Layout::new(app, project, screen.width);
        let height = list_height(screen);
        if let Some(entry) = app.selected().and_then(|index| layout.entry(index)) {
            self.top = self.top.max(entry.end.saturating_sub(height));
            self.top = self.top.min(entry.start);
        }
        self.top = self.top.min(layout.last_top(height));
    }

    /// Scrolls half a screen. If that hides the selected entry, the nearest one
    /// on screen is selected instead.
    pub fn scroll(&mut self, app: &mut App, project: &Project, screen: Size, scroll: Scroll) {
        let layout = Layout::new(app, project, screen.width);
        let height = list_height(screen);
        let distance = (height / 2).max(1);
        self.top = match scroll {
            Scroll::Down => self.top.saturating_add(distance),
            Scroll::Up => self.top.saturating_sub(distance),
        }
        .min(layout.last_top(height));

        let on_screen = self.top..self.top + height;
        let mut visible = layout
            .entries
            .iter()
            .filter(|(_, lines)| lines.start < on_screen.end && lines.end > on_screen.start)
            .map(|&(index, _)| index);
        if let Some(selected) = app.selected()
            && !visible.clone().any(|index| index == selected)
        {
            let nearest = match scroll {
                Scroll::Down => visible.next(),
                Scroll::Up => visible.next_back(),
            };
            if let Some(nearest) = nearest {
                app.select(nearest);
            }
        }
    }
}

/// Draws the list with a status line below it.
pub fn draw(frame: &mut Frame, app: &App, view: &View, project: &Project) {
    let area = frame.area();
    let height = list_height(area.as_size());
    let layout = Layout::new(app, project, area.width);
    // The terminal can have been resized since the view last changed.
    let top = view.top.min(layout.last_top(height));
    let lines: Vec<_> = if layout.lines.is_empty() {
        vec![Line::from("Nothing matches this filter.")]
    } else {
        layout.lines.into_iter().skip(top).take(height).collect()
    };
    let list = Rect {
        height: area.height.saturating_sub(1),
        ..area
    };
    let status = Rect {
        y: area.y + list.height,
        height: area.height - list.height,
        ..area
    };
    frame.render_widget(Paragraph::new(lines), list);
    frame.render_widget(status_line(app, area.width.into()), status);
}

/// The number of lines left for the list above the status line.
fn list_height(screen: Size) -> usize {
    screen.height.saturating_sub(1).into()
}

fn status_line(app: &App, width: usize) -> Line<'static> {
    let filter = match app.filter() {
        Filter::All => "all",
        Filter::Only(Severity::Error) => "errors",
        Filter::Only(Severity::Warning) => "warnings",
    };
    let text = format!("{} | showing {filter} | {KEYS}", totals(app.groups()));
    Line::styled(cut_end(&text, width), Modifier::DIM)
}

/// Every line of the list, on screen or not.
struct Layout {
    lines: Vec<Line<'static>>,
    /// The index of each shown group and the lines it takes up.
    entries: Vec<(usize, Range<usize>)>,
}

impl Layout {
    fn new(app: &App, project: &Project, width: u16) -> Self {
        let mut layout = Layout {
            lines: Vec::new(),
            entries: Vec::new(),
        };
        let selected_index = app.selected();
        for (index, group) in app.shown() {
            let start = layout.lines.len();
            let selected = selected_index == Some(index);
            let entry = Entry {
                group,
                project,
                width: width.into(),
            };
            layout.lines.extend(if app.is_expanded(index) {
                entry.expanded(selected)
            } else {
                entry.collapsed(selected)
            });
            layout.entries.push((index, start..layout.lines.len()));
        }
        layout
    }

    fn entry(&self, index: usize) -> Option<Range<usize>> {
        self.entries
            .iter()
            .find(|(other, _)| *other == index)
            .map(|(_, lines)| lines.clone())
    }

    /// How far down the list can scroll without leaving empty space.
    fn last_top(&self, height: usize) -> usize {
        self.lines.len().saturating_sub(height)
    }
}

struct Entry<'a> {
    group: &'a Group,
    project: &'a Project,
    width: usize,
}

impl Entry<'_> {
    /// The message and the line to open, cut to one line each.
    fn collapsed(&self, selected: bool) -> Vec<Line<'static>> {
        let label = self.label(selected);
        let count = self.count();
        let room = self
            .width
            .saturating_sub(text_width(&label) + text_width(&count));
        let message = clean(&self.group.diagnostic.message);
        let mut lines = vec![self.heading(
            label,
            format!("{}{count}", cut_end(&message, room)),
            selected,
        )];
        let target = self
            .group
            .line_to_open
            .as_ref()
            .or(self.group.location.as_ref());
        if let Some(target) = target {
            let position = clean(&position(target, &self.project.current_dir));
            let room = self.width.saturating_sub(INDENT.len());
            // The end has the file name and line number.
            lines.push(Line::from(format!(
                "{INDENT}{}",
                cut_start(&position, room)
            )));
        }
        lines
    }

    /// Everything about the diagnostic, wrapped instead of cut.
    fn expanded(&self, selected: bool) -> Vec<Line<'static>> {
        let diagnostic = &self.group.diagnostic;
        let label = self.label(selected);
        let message = format!("{}{}", diagnostic.message, self.count());
        let mut wrapped = wrap(
            &message,
            self.width.saturating_sub(text_width(&label)),
            self.width.saturating_sub(INDENT.len()),
        )
        .into_iter();
        let mut lines = vec![self.heading(label, wrapped.next().unwrap_or_default(), selected)];
        lines.extend(wrapped.map(|text| Line::from(format!("{INDENT}{text}"))));

        let current_dir = &self.project.current_dir;
        if let Some(target) = &self.group.line_to_open {
            self.detail(&mut lines, 0, &position(target, current_dir));
        }
        if let Some(location) = &self.group.location
            && self.group.line_to_open.as_ref() != Some(location)
        {
            let text = format!("reported in {}", position(location, current_dir));
            self.detail(&mut lines, 0, &text);
        }
        for location in &diagnostic.include_chain {
            let text = format!("included from {}", self.place(location, diagnostic));
            self.detail(&mut lines, 0, &text);
        }
        for frame in &diagnostic.origin_chain {
            let text = self.with_place(&frame.message, frame.location.as_ref(), diagnostic);
            self.detail(&mut lines, 0, &text);
        }
        for note in &diagnostic.notes {
            let text = self.with_place(&note.message, note.location.as_ref(), diagnostic);
            let depth = note.depth.saturating_sub(1);
            self.detail(&mut lines, depth, &format!("note: {text}"));
        }
        lines
    }

    fn label(&self, selected: bool) -> String {
        let marker = if selected { ">" } else { " " };
        let severity = match self.group.diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        format!("{marker} {severity}: ")
    }

    fn count(&self) -> String {
        match self.group.count {
            1 => String::new(),
            count => format!(" ({count} times)"),
        }
    }

    fn heading(&self, label: String, text: String, selected: bool) -> Line<'static> {
        let color = match self.group.diagnostic.severity {
            Severity::Error => Color::Red,
            Severity::Warning => Color::Yellow,
        };
        let style = if selected {
            Style::new().add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        Line::from(vec![Span::styled(label, color), Span::raw(text)]).style(style)
    }

    /// Adds dimmed, wrapped text. Deeper text is indented further, up to half
    /// of the screen.
    fn detail(&self, lines: &mut Vec<Line<'static>>, depth: usize, text: &str) {
        let indent = INDENT.len() + (depth * 2).min(self.width / 2);
        let first = self.width.saturating_sub(indent);
        let rest = first.saturating_sub(2);
        for (index, text) in wrap(text, first, rest).into_iter().enumerate() {
            let indent = if index == 0 { indent } else { indent + 2 };
            let text = format!("{}{text}", " ".repeat(indent));
            lines.push(Line::styled(text, Modifier::DIM));
        }
    }

    fn place(&self, location: &Location, diagnostic: &Diagnostic) -> String {
        let target = self.project.resolve(location, diagnostic);
        position(&target, &self.project.current_dir)
    }

    fn with_place(
        &self,
        message: &str,
        location: Option<&Location>,
        diagnostic: &Diagnostic,
    ) -> String {
        match location {
            Some(location) => format!("{message} ({})", self.place(location, diagnostic)),
            None => message.to_string(),
        }
    }
}

/// The number of terminal columns that `text` takes up.
fn text_width(text: &str) -> usize {
    Span::raw(text).width()
}

fn char_width(c: char) -> usize {
    text_width(c.encode_utf8(&mut [0; 4]))
}

/// Replaces tabs and other control characters, which have no width of their own.
fn clean(text: &str) -> String {
    text.replace(char::is_control, " ")
}

/// The longest start of `text` that fits in `width`, in bytes.
fn fitting(text: &str, width: usize) -> usize {
    let mut used = 0;
    text.char_indices()
        .find(|&(_, c)| {
            used += char_width(c);
            used > width
        })
        .map_or(text.len(), |(index, _)| index)
}

fn cut_end(text: &str, width: usize) -> String {
    if text_width(text) <= width {
        return text.to_string();
    }
    match width {
        0 => String::new(),
        _ => format!("{}…", &text[..fitting(text, width - 1)]),
    }
}

fn cut_start(text: &str, width: usize) -> String {
    if text_width(text) <= width {
        return text.to_string();
    }
    let mut room = width.saturating_sub(1);
    let start = text
        .char_indices()
        .rev()
        .take_while(|&(_, c)| {
            let fits = char_width(c) <= room;
            room = if fits { room - char_width(c) } else { 0 };
            fits
        })
        .last()
        .map_or(text.len(), |(index, _)| index);
    match width {
        0 => String::new(),
        _ => format!("…{}", &text[start..]),
    }
}

/// Breaks `text` between words, or inside a word that is too long for a line.
/// The first line can have a different width from the rest.
fn wrap(text: &str, first: usize, rest: usize) -> Vec<String> {
    let text = clean(text);
    let mut left = text.trim();
    let mut lines = Vec::new();
    let mut width = first;
    while !left.is_empty() {
        let fits = fitting(left, width);
        let end = if fits == left.len() || left[fits..].starts_with(' ') {
            fits
        } else {
            left[..fits].rfind(' ').unwrap_or(fits)
        };
        // Always take something, so that this ends on a very narrow screen.
        let end = match end {
            0 => left.chars().next().map_or(0, char::len_utf8),
            _ => end,
        };
        lines.push(left[..end].trim_end().to_string());
        left = left[end..].trim_start();
        width = rest;
    }
    lines
}
