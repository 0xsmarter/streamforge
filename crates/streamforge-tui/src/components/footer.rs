use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::theme::Theme;

/// Bottom help bar.
pub struct Footer;

impl Footer {
    pub fn render(_area: Rect, theme: &Theme, hints: &[&str]) {
        let hint_text: Vec<Span> = hints
            .iter()
            .flat_map(|s| vec![Span::styled(*s, theme.primary), Span::raw(" | ")])
            .collect();

        // Remove trailing separator
        let mut line = Line::from(hint_text);
        if !line.spans.is_empty() {
            line.spans.truncate(line.spans.len() - 1);
        }

        let _footer = Paragraph::new(line)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true });
    }
}
