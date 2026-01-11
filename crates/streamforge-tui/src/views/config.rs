use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

// Configuration display (Read-only for now).

pub struct ConfigView;

impl ConfigView {
    pub fn render(_area: Rect, _app: &AppState, theme: &Theme) {
        let content = vec![
            Line::from("Current Configuration Source: /etc/streamforge/streamforge.yaml"),
            Line::from("Last Modified: 2023-10-27 10:00:00 UTC"),
            Line::default(),
            Line::from("Load Balancer Strategy: RoundRobin"),
            Line::from("Active Backends: 3"),
            Line::default(),
            Line::styled("[Press 'r' to reload]", theme.dim),
        ];

        let _paragraph = Paragraph::new(content)
            .block(
                Block::default()
                    .title(Span::styled("Configurationg", theme.block_title()))
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true });

        // frame.render_widget(paragraph, area);
    }
}
