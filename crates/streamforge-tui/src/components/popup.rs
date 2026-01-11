use ratatui::{
    layout::{Constraint, Direction, Layout, Rect}, // Removed Alignment
                                                   // Removed unused imports: Line, Span, Block, Borders, Paragraph, Wrap
};

use crate::theme::Theme;

/// Modal popup dialog.
pub struct Popup;

impl Popup {
    /// Calculates area for popup centered in screen.
    pub fn render<'a>(area: Rect, _title: &'a str, content: &'a str, _theme: &Theme) {
        let _popup_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Percentage(50),                             // Top padding
                    Constraint::Length(content.lines().count() as u16 + 4), // Height based on content
                    Constraint::Percentage(50),                             // Bottom padding
                ]
                .as_ref(),
            )
            .split(area)[1];

        let _popup_area = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(
                [
                    Constraint::Percentage(20), // Left padding
                    Constraint::Percentage(60), // Width
                    Constraint::Percentage(20), // Right padding
                ]
                .as_ref(),
            )
            .split(_popup_area)[1];

        // Note: In a real draw function, you'd use Clear to draw behind it
        // let block = Block::default().borders(Borders::ALL).title(title);
    }
}
