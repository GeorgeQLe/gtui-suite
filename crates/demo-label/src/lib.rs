//! A label for apps that show built-in example data instead of the real system.
//!
//! Draw it after everything else. Remove it from an app once the app reads real data.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Span,
    Frame,
};

const LABEL: &str = " DEMO DATA ";

/// Draws the label in the top right corner of the screen.
pub fn render(frame: &mut Frame) {
    let screen = frame.area();
    let width = (LABEL.len() as u16).min(screen.width);
    let area = Rect::new(screen.right() - width, screen.y, width, 1).intersection(screen);
    let style = Style::new()
        .fg(Color::Black)
        .bg(Color::Yellow)
        .remove_modifier(Modifier::all());
    frame.render_widget(Span::styled(LABEL, style), area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, widgets::Block, Terminal};

    fn draw(width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_widget(Block::bordered().title("App"), frame.area());
                render(frame);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..width).map(|x| buffer[(x, 0)].symbol()).collect()
    }

    #[test]
    fn covers_the_top_right_corner() {
        assert_eq!(draw(20, 3), "┌App───── DEMO DATA ");
    }

    #[test]
    fn fits_small_screens() {
        assert_eq!(draw(5, 1), " DEMO");
        assert_eq!(draw(1, 1), " ");
    }
}
