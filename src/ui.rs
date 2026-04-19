use std::path::PathBuf;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use std::time::Duration;
use std::collections::HashSet;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use crate::entries::Entry;

pub enum Action {
    SwitchWorkspace { id: String },
    CreateWorkspace { path: PathBuf, name: String },
}

struct FilteredEntry {
    index: usize,
    match_positions: HashSet<usize>,
}

struct App {
    entries: Vec<Entry>,
    query: String,
    selected: usize,
    scroll_offset: usize,
    filtered: Vec<FilteredEntry>,
}

impl App {
    fn new(entries: Vec<Entry>) -> Self {
        let filtered = (0..entries.len())
            .map(|i| FilteredEntry {
                index: i,
                match_positions: HashSet::new(),
            })
            .collect();
        App {
            entries,
            query: String::new(),
            selected: 0,
            scroll_offset: 0,
            filtered,
        }
    }

    fn update_filter(&mut self) {
        if self.query.is_empty() {
            self.filtered = (0..self.entries.len())
                .map(|i| FilteredEntry {
                    index: i,
                    match_positions: HashSet::new(),
                })
                .collect();
        } else {
            let mut matcher = Matcher::new(Config::DEFAULT);
            let pattern = Pattern::parse(&self.query, CaseMatching::Smart, Normalization::Smart);
            let mut buf = Vec::new();

            let mut scored: Vec<(usize, u32, HashSet<usize>)> = self
                .entries
                .iter()
                .enumerate()
                .filter_map(|(i, entry)| {
                    let haystack = Utf32Str::new(entry.display_text(), &mut buf);
                    let mut indices = Vec::new();
                    let score = pattern.indices(haystack, &mut matcher, &mut indices)?;
                    indices.sort_unstable();
                    indices.dedup();
                    let positions: HashSet<usize> =
                        indices.into_iter().map(|i| i as usize).collect();
                    Some((i, score, positions))
                })
                .collect();

            scored.sort_by(|a, b| b.1.cmp(&a.1));
            self.filtered = scored
                .into_iter()
                .map(|(index, _, match_positions)| FilteredEntry {
                    index,
                    match_positions,
                })
                .collect();
        }
        self.selected = 0;
    }

    fn move_selection(&mut self, delta: i32) {
        let len = self.filtered.len();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(len as i32) as usize;
    }

    fn ensure_visible(&mut self, list_height: usize) {
        if list_height == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + list_height {
            self.scroll_offset = self.selected - list_height + 1;
        }
    }

    fn selected_action(&self) -> Option<Action> {
        let entry = self.filtered.get(self.selected)?;
        match &self.entries[entry.index] {
            Entry::Workspace(ws) => Some(Action::SwitchWorkspace { id: ws.id.clone() }),
            Entry::Project(proj) => Some(Action::CreateWorkspace {
                path: proj.path.clone(),
                name: proj.name.clone(),
            }),
        }
    }
}

fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(f.area());

    let input =
        Paragraph::new(format!("> {}", app.query)).block(Block::default().borders(Borders::BOTTOM));
    f.render_widget(input, chunks[0]);

    let list_height = chunks[1].height as usize;
    app.ensure_visible(list_height);

    let items: Vec<ListItem> = app
        .filtered
        .iter()
        .enumerate()
        .skip(app.scroll_offset)
        .take(list_height)
        .map(|(i, filtered)| {
            let entry = &app.entries[filtered.index];
            let is_selected = i == app.selected;

            let (prefix, base_style) = match entry {
                Entry::Workspace(ws) if ws.is_current => (
                    "● ",
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Entry::Workspace(_) => ("  ", Style::default().fg(Color::White)),
                Entry::Project(_) => ("  ", Style::default().fg(Color::DarkGray)),
            };

            let row_style = if is_selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                base_style
            };

            let highlight_style = if is_selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            };

            let text = entry.display_text();

            // Build spans: prefix + text with highlighted match positions
            let mut spans: Vec<Span> = vec![Span::styled(prefix, row_style)];
            let mut current_run = String::new();
            let mut current_is_match = false;

            for (ci, ch) in text.chars().enumerate() {
                let is_match = filtered.match_positions.contains(&ci);
                if is_match != current_is_match && !current_run.is_empty() {
                    let style = if current_is_match {
                        highlight_style
                    } else {
                        row_style
                    };
                    spans.push(Span::styled(std::mem::take(&mut current_run), style));
                }
                current_is_match = is_match;
                current_run.push(ch);
            }
            if !current_run.is_empty() {
                let style = if current_is_match {
                    highlight_style
                } else {
                    row_style
                };
                spans.push(Span::styled(current_run, style));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, chunks[1]);
}

fn restore_terminal() {
    let _ = crossterm::terminal::disable_raw_mode();
    let _ = crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen);
}

/// Drain any stale input events sitting in the terminal buffer.
///
/// When launched from a ZLE widget, ZSH's line editor can leave escape
/// bytes (\x1b) in the input buffer. Crossterm interprets a lone \x1b
/// as an Esc keypress, which would immediately exit the event loop.
/// Polling with a zero timeout consumes these leftovers before we start.
fn drain_pending_events() {
    while event::poll(Duration::ZERO).unwrap_or(false) {
        let _ = event::read();
    }
}

pub fn run(entries: Vec<Entry>) -> anyhow::Result<Option<Action>> {
    // Install panic hook to restore terminal on panic
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        original_hook(info);
    }));

    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;

    drain_pending_events();

    let mut app = App::new(entries);

    let result = (|| -> anyhow::Result<Option<Action>> {
        loop {
            terminal.draw(|f| render(f, &mut app))?;

            if let Event::Key(key) = event::read()? {
                match (key.code, key.modifiers) {
                    (KeyCode::Esc, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                        return Ok(None);
                    }
                    (KeyCode::Enter, _) => {
                        return Ok(app.selected_action());
                    }
                    (KeyCode::Up, _) | (KeyCode::Char('p'), KeyModifiers::CONTROL) => {
                        app.move_selection(-1);
                    }
                    (KeyCode::Down, _) | (KeyCode::Char('n'), KeyModifiers::CONTROL) => {
                        app.move_selection(1);
                    }
                    (KeyCode::Char(c), _) => {
                        app.query.push(c);
                        app.update_filter();
                    }
                    (KeyCode::Backspace, _) => {
                        app.query.pop();
                        app.update_filter();
                    }
                    _ => {}
                }
            }
        }
    })();

    restore_terminal();

    result
}
