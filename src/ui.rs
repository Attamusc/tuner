use std::path::PathBuf;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use std::collections::HashSet;
use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Padding, Paragraph},
};

use nucleo::pattern::{CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32Str};

use crate::entries::Entry;

// -- Colors ------------------------------------------------------------------

const BORDER: Color = Color::Indexed(240); // gray
const INPUT_FG: Color = Color::White;
const PROMPT_FG: Color = Color::Indexed(75); // blue
const COUNT_FG: Color = Color::Indexed(243); // dim gray
const POINTER_FG: Color = Color::Indexed(75); // blue
const MATCH_FG: Color = Color::Indexed(215); // orange
const SELECTED_FG: Color = Color::White;
const WORKSPACE_FG: Color = Color::White;
const WORKSPACE_CURRENT_FG: Color = Color::Indexed(114); // green
const PROJECT_FG: Color = Color::Indexed(245); // dim

const POINTER: &str = "▌";
const POINTER_EMPTY: &str = " ";

// -- Public types ------------------------------------------------------------

pub enum Action {
    SwitchWorkspace { id: String },
    CreateWorkspace { path: PathBuf, name: String },
}

// -- Internal state ----------------------------------------------------------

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
        self.scroll_offset = 0;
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

// -- Rendering ---------------------------------------------------------------

fn render(f: &mut Frame, app: &mut App) {
    let area = f.area();

    // Input bar (3 lines: border + content + border) at the bottom,
    // results list fills the rest above it.
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(area);

    render_results(f, chunks[0], app);
    render_input(f, chunks[1], app);
}

fn render_input(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .padding(Padding::horizontal(1));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    // Split inner into: prompt | query | count
    let result_count = format!(
        " {}/{}",
        if app.filtered.is_empty() {
            0
        } else {
            app.selected + 1
        },
        app.filtered.len()
    );
    let count_width = result_count.len() as u16;

    let input_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(2), // prompt icon + space
            Constraint::Min(1),    // query text
            Constraint::Length(count_width),
        ])
        .split(inner);

    // Prompt icon
    let prompt = Paragraph::new(Span::styled(
        "❯ ",
        Style::default().fg(PROMPT_FG).add_modifier(Modifier::BOLD),
    ));
    f.render_widget(prompt, input_chunks[0]);

    // Query text
    let query = Paragraph::new(Span::styled(
        &app.query,
        Style::default().fg(INPUT_FG).add_modifier(Modifier::BOLD),
    ));
    f.render_widget(query, input_chunks[1]);

    // Cursor
    let cursor_x = input_chunks[1].x + app.query.len() as u16;
    let cursor_y = input_chunks[1].y;
    if cursor_x < input_chunks[1].x + input_chunks[1].width {
        f.set_cursor_position((cursor_x, cursor_y));
    }

    // Result count
    let count = Paragraph::new(Span::styled(result_count, Style::default().fg(COUNT_FG)))
        .alignment(Alignment::Right);
    f.render_widget(count, input_chunks[2]);
}

fn render_results(f: &mut Frame, area: Rect, app: &mut App) {
    let block = Block::default()
        .title(
            Line::from(" Results ")
                .style(Style::default().fg(BORDER))
                .centered(),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .padding(Padding::horizontal(1));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let list_height = inner.height as usize;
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

            // Pointer
            let pointer_style = if is_selected {
                Style::default().fg(POINTER_FG)
            } else {
                Style::default()
            };
            let pointer = if is_selected { POINTER } else { POINTER_EMPTY };

            // Entry type indicator + base color
            let (type_indicator, base_fg) = match entry {
                Entry::Workspace(ws) if ws.is_current => ("● ", WORKSPACE_CURRENT_FG),
                Entry::Workspace(_) => ("  ", WORKSPACE_FG),
                Entry::Project(_) => ("  ", PROJECT_FG),
            };

            let entry_fg = if is_selected { SELECTED_FG } else { base_fg };
            let entry_style = if is_selected {
                Style::default().fg(entry_fg).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(entry_fg)
            };
            let match_style = Style::default().fg(MATCH_FG).add_modifier(Modifier::BOLD);

            let type_style = match entry {
                Entry::Workspace(ws) if ws.is_current => Style::default()
                    .fg(WORKSPACE_CURRENT_FG)
                    .add_modifier(Modifier::BOLD),
                _ => entry_style,
            };

            let text = entry.display_text();

            // Build spans: pointer + type indicator + text with highlights
            let mut spans: Vec<Span> = vec![
                Span::styled(pointer, pointer_style),
                Span::styled(type_indicator, type_style),
            ];

            let mut current_run = String::new();
            let mut current_is_match = false;

            for (ci, ch) in text.chars().enumerate() {
                let is_match = filtered.match_positions.contains(&ci);
                if is_match != current_is_match && !current_run.is_empty() {
                    let style = if current_is_match {
                        match_style
                    } else {
                        entry_style
                    };
                    spans.push(Span::styled(std::mem::take(&mut current_run), style));
                }
                current_is_match = is_match;
                current_run.push(ch);
            }
            if !current_run.is_empty() {
                let style = if current_is_match {
                    match_style
                } else {
                    entry_style
                };
                spans.push(Span::styled(current_run, style));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, inner);
}

// -- Terminal lifecycle ------------------------------------------------------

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
