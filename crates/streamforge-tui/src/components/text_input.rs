use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::theme::Theme;

/// Simple text input field.
pub struct TextInput;

impl TextInput {
    pub fn render<'a>(
        _area: Rect, // Fixed: Unused
        title: &'a str,
        value: &'a str,
        _cursor_pos: usize,
        theme: &Theme,
    ) -> Paragraph<'a> {
        // Construct input line
        let spans = vec![
            Span::styled(value, theme.fg),
            Span::styled(" ", theme.dim), // EOL spacer
        ];

        Paragraph::new(Line::from(spans)).block(
            Block::default()
                .title(Span::styled(title, theme.dim)) // Fixed: field access
                .borders(Borders::ALL)
                .border_style(theme.border),
        )
    }
}
