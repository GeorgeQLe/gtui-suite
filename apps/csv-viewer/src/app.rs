use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};
use std::path::PathBuf;

use crate::data::CsvData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Table,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Search(String),
    Filter(String),
    Sort,
}

pub struct App {
    pub data: CsvData,
    pub view: View,
    pub mode: Mode,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_row: usize,
    pub scroll_col: usize,
    pub sort_column: Option<usize>,
    pub sort_ascending: bool,
    pub filtered_rows: Option<Vec<usize>>,
    /// Column and text behind `filtered_rows`, to filter again after a sort.
    filter: Option<(usize, String)>,
    /// Matches in the rows on display, as (row, column) in ascending order.
    pub search_results: Vec<(usize, usize)>,
    search_query: Option<String>,
    pub search_index: usize,
    pub message: Option<String>,
    pub error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            data: CsvData::new(),
            view: View::Table,
            mode: Mode::Normal,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            sort_column: None,
            sort_ascending: true,
            filtered_rows: None,
            filter: None,
            search_results: Vec::new(),
            search_query: None,
            search_index: 0,
            message: None,
            error: None,
        }
    }

    pub fn load(&mut self, path: PathBuf) -> Result<()> {
        self.data = CsvData::load(path)?;
        self.cursor_row = 0;
        self.cursor_col = 0;
        self.scroll_row = 0;
        self.scroll_col = 0;
        self.clear_filter_and_search();
        Ok(())
    }

    fn clear_filter_and_search(&mut self) {
        self.filter = None;
        self.search_query = None;
        self.refresh_filter_and_search();
    }

    /// Recomputes the filter and the matches. Both hold row numbers, so they are out of
    /// date as soon as the rows are reordered.
    fn refresh_filter_and_search(&mut self) {
        self.filtered_rows = self
            .filter
            .as_ref()
            .map(|(column, query)| self.data.filter(*column, query));
        self.search_results = match &self.search_query {
            Some(query) => self.data.search(query),
            None => Vec::new(),
        };
        if let Some(rows) = &self.filtered_rows {
            self.search_results.retain(|(row, _)| rows.binary_search(row).is_ok());
        }
        self.search_index = 0;
    }

    pub fn is_match(&self, row: usize, col: usize) -> bool {
        self.search_results.binary_search(&(row, col)).is_ok()
    }

    /// Moves the cursor to the current match.
    fn go_to_match(&mut self, visible_height: usize) {
        if let Some(&(row, col)) = self.search_results.get(self.search_index) {
            self.cursor_row = match &self.filtered_rows {
                Some(rows) => rows.binary_search(&row).unwrap_or(0),
                None => row,
            };
            self.cursor_col = col;
            self.ensure_visible(visible_height);
        }
    }

    pub fn visible_rows(&self) -> usize {
        match &self.filtered_rows {
            Some(indices) => indices.len(),
            None => self.data.row_count(),
        }
    }

    pub fn get_display_row(&self, index: usize) -> Option<usize> {
        match &self.filtered_rows {
            Some(indices) => indices.get(index).copied(),
            None => Some(index),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, visible_height: usize) -> bool {
        self.message = None;
        self.error = None;

        match &self.mode {
            Mode::Normal => self.handle_normal_key(key, visible_height),
            Mode::Search(_) => self.handle_search_key(key, visible_height),
            Mode::Filter(_) => self.handle_filter_key(key),
            Mode::Sort => self.handle_sort_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent, visible_height: usize) -> bool {
        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('?') => self.view = View::Help,
            KeyCode::Esc => {
                if self.view == View::Help {
                    self.view = View::Table;
                } else {
                    self.clear_filter_and_search();
                }
            }

            // Navigation
            KeyCode::Right | KeyCode::Char('l') => {
                if self.cursor_col < self.data.col_count().saturating_sub(1) {
                    self.cursor_col += 1;
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.cursor_row < self.visible_rows().saturating_sub(1) {
                    self.cursor_row += 1;
                    self.ensure_visible(visible_height);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.ensure_visible(visible_height);
                }
            }
            KeyCode::PageDown => {
                self.cursor_row = (self.cursor_row + visible_height).min(self.visible_rows().saturating_sub(1));
                self.ensure_visible(visible_height);
            }
            KeyCode::PageUp => {
                self.cursor_row = self.cursor_row.saturating_sub(visible_height);
                self.ensure_visible(visible_height);
            }
            KeyCode::Home => {
                self.cursor_row = 0;
                self.scroll_row = 0;
            }
            KeyCode::End => {
                self.cursor_row = self.visible_rows().saturating_sub(1);
                self.ensure_visible(visible_height);
            }

            // Search
            KeyCode::Char('/') => {
                self.mode = Mode::Search(String::new());
            }

            // Filter
            KeyCode::Char('f') => {
                self.mode = Mode::Filter(String::new());
            }

            // Sort
            KeyCode::Char('s') => {
                self.mode = Mode::Sort;
                self.message = Some(format!("Sort by column {} (1-{}, Enter to confirm, a/d for asc/desc)",
                    self.cursor_col + 1, self.data.col_count()));
            }

            // Next/prev search result
            KeyCode::Char('n') => {
                if !self.search_results.is_empty() {
                    self.search_index = (self.search_index + 1) % self.search_results.len();
                    self.go_to_match(visible_height);
                }
            }
            KeyCode::Char('N') => {
                if !self.search_results.is_empty() {
                    self.search_index = if self.search_index == 0 {
                        self.search_results.len() - 1
                    } else {
                        self.search_index - 1
                    };
                    self.go_to_match(visible_height);
                }
            }

            _ => {}
        }

        false
    }

    fn handle_search_key(&mut self, key: KeyEvent, visible_height: usize) -> bool {
        if let Mode::Search(ref mut query) = self.mode {
            match key.code {
                KeyCode::Enter => {
                    self.search_query = Some(query.clone());
                    self.refresh_filter_and_search();
                    if self.search_results.is_empty() {
                        self.error = Some("No matches found".to_string());
                    } else {
                        self.message = Some(format!("Found {} matches", self.search_results.len()));
                        self.go_to_match(visible_height);
                    }
                    self.mode = Mode::Normal;
                }
                KeyCode::Esc => self.mode = Mode::Normal,
                KeyCode::Backspace => { query.pop(); }
                KeyCode::Char(c) => query.push(c),
                _ => {}
            }
        }
        false
    }

    fn handle_filter_key(&mut self, key: KeyEvent) -> bool {
        if let Mode::Filter(ref mut query) = self.mode {
            match key.code {
                KeyCode::Enter => {
                    self.filter = Some((self.cursor_col, query.clone()));
                    self.refresh_filter_and_search();
                    self.cursor_row = 0;
                    self.scroll_row = 0;
                    self.message = Some(format!("Filtered: {} rows", self.visible_rows()));
                    self.mode = Mode::Normal;
                }
                KeyCode::Esc => self.mode = Mode::Normal,
                KeyCode::Backspace => { query.pop(); }
                KeyCode::Char(c) => query.push(c),
                _ => {}
            }
        }
        false
    }

    fn handle_sort_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Enter => {
                self.data.sort_by_column(self.cursor_col, self.sort_ascending);
                self.sort_column = Some(self.cursor_col);
                self.refresh_filter_and_search();
                self.message = Some(format!("Sorted by column {}", self.cursor_col + 1));
                self.mode = Mode::Normal;
            }
            KeyCode::Char('a') => {
                self.sort_ascending = true;
                self.message = Some("Ascending sort".to_string());
            }
            KeyCode::Char('d') => {
                self.sort_ascending = false;
                self.message = Some("Descending sort".to_string());
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let col = c.to_digit(10).unwrap() as usize;
                if col > 0 && col <= self.data.col_count() {
                    self.cursor_col = col - 1;
                }
            }
            KeyCode::Esc => self.mode = Mode::Normal,
            _ => {}
        }
        false
    }

    fn ensure_visible(&mut self, visible_height: usize) {
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        } else if self.cursor_row >= self.scroll_row + visible_height {
            self.scroll_row = self.cursor_row - visible_height + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.data.headers = vec!["name".to_string(), "city".to_string()];
        app.data.rows = [("dan", "Rome"), ("amy", "Oslo"), ("cat", "Rome"), ("bob", "Oslo")]
            .iter()
            .map(|(name, city)| vec![name.to_string(), city.to_string()])
            .collect();
        app
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            let code = if c == '\n' { KeyCode::Enter } else { KeyCode::Char(c) };
            app.handle_key(KeyEvent::from(code), 2);
        }
    }

    fn displayed_names(app: &App) -> Vec<&str> {
        (0..app.visible_rows())
            .filter_map(|i| app.data.get_cell(app.get_display_row(i)?, 0))
            .collect()
    }

    fn name_at_cursor(app: &App) -> &str {
        app.data.get_cell(app.get_display_row(app.cursor_row).unwrap(), 0).unwrap()
    }

    #[test]
    fn sorting_keeps_the_filter_on_the_same_records() {
        let mut app = app();
        app.cursor_col = 1;
        press(&mut app, "frome\n");
        assert_eq!(displayed_names(&app), ["dan", "cat"]);

        app.cursor_col = 0;
        press(&mut app, "s\n");
        assert_eq!(displayed_names(&app), ["cat", "dan"]);
    }

    #[test]
    fn sorting_keeps_matches_on_the_same_records() {
        let mut app = app();
        press(&mut app, "/amy\n");
        assert!(app.is_match(1, 0));

        press(&mut app, "s\n");
        assert!(app.is_match(0, 0));
        assert!(!app.is_match(1, 0));
    }

    #[test]
    fn matches_are_found_within_the_filtered_rows() {
        let mut app = app();
        app.cursor_col = 1;
        press(&mut app, "foslo\n/b\n");
        assert_eq!(app.search_results.len(), 1);
        assert_eq!(name_at_cursor(&app), "bob");
        press(&mut app, "n");
        assert_eq!(name_at_cursor(&app), "bob");
    }

    #[test]
    fn search_scrolls_to_the_first_match() {
        let mut app = app();
        press(&mut app, "/bob\n");
        assert_eq!(app.cursor_row, 3);
        assert_eq!(app.scroll_row, 2);
    }
}
