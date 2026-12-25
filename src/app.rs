//! The state of the interactive list, and how it changes. Nothing here knows
//! about the terminal.

use std::collections::HashSet;

use crate::diagnostic::Severity;
use crate::model::{Filter, Group, filter};

/// Something the user asked the list to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Next,
    Previous,
    First,
    Last,
    /// Expand or collapse the selected entry.
    Toggle,
    NextFilter,
}

#[derive(Debug, Clone)]
pub struct App {
    groups: Vec<Group>,
    /// An index into `groups`. The filter can hide it, but only when it hides
    /// everything.
    selected: usize,
    /// Indexes into `groups`.
    expanded: HashSet<usize>,
    filter: Filter,
    message: Option<String>,
}

impl App {
    /// Starts with the first group selected and everything collapsed.
    pub fn new(groups: Vec<Group>) -> Self {
        App {
            groups,
            selected: 0,
            expanded: HashSet::new(),
            filter: Filter::All,
            message: None,
        }
    }

    pub fn update(&mut self, action: Action) {
        match action {
            Action::Next => self.move_to(|shown, position| shown.get(position + 1)),
            Action::Previous => self.move_to(|shown, position| shown.get(position.checked_sub(1)?)),
            Action::First => self.move_to(|shown, _| shown.first()),
            Action::Last => self.move_to(|shown, _| shown.last()),
            Action::Toggle => self.toggle(),
            Action::NextFilter => self.next_filter(),
        }
    }

    /// Selects a group by its index in [`App::groups`], if it is shown.
    pub fn select(&mut self, index: usize) {
        if self.shown_indexes().contains(&index) {
            self.selected = index;
        }
    }

    /// Every group, including the ones that the filter hides.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The groups to show, each with its index in [`App::groups`].
    pub fn shown(&self) -> Vec<(usize, &Group)> {
        filter(&self.groups, self.filter)
    }

    /// The index of the selected group. `None` when nothing is shown.
    pub fn selected(&self) -> Option<usize> {
        self.shown_indexes()
            .contains(&self.selected)
            .then_some(self.selected)
    }

    /// The selected group. `None` when nothing is shown.
    pub fn selected_group(&self) -> Option<&Group> {
        self.groups.get(self.selected()?)
    }

    /// Something to tell the user, until the next key press.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn set_message(&mut self, message: Option<String>) {
        self.message = message;
    }

    pub fn is_expanded(&self, index: usize) -> bool {
        self.expanded.contains(&index)
    }

    pub fn filter(&self) -> Filter {
        self.filter
    }

    fn shown_indexes(&self) -> Vec<usize> {
        self.shown().into_iter().map(|(index, _)| index).collect()
    }

    /// Selects the group that `choose` picks from the shown indexes and the
    /// position of the selected one. The selection stays if it picks nothing.
    fn move_to(&mut self, choose: impl Fn(&[usize], usize) -> Option<&usize>) {
        let shown = self.shown_indexes();
        if let Some(position) = shown.iter().position(|&index| index == self.selected)
            && let Some(&index) = choose(&shown, position)
        {
            self.selected = index;
        }
    }

    fn toggle(&mut self) {
        if let Some(index) = self.selected()
            && !self.expanded.remove(&index)
        {
            self.expanded.insert(index);
        }
    }

    fn next_filter(&mut self) {
        self.filter = match self.filter {
            Filter::All => Filter::Only(Severity::Error),
            Filter::Only(Severity::Error) => Filter::Only(Severity::Warning),
            Filter::Only(Severity::Warning) => Filter::All,
        };
        // When nothing is shown, the selection is kept for the next filter.
        if let Some(nearest) = self
            .shown_indexes()
            .into_iter()
            .min_by_key(|index| index.abs_diff(self.selected))
        {
            self.selected = nearest;
        }
    }
}
