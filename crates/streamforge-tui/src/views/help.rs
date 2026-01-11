use crate::state::AppState;
use crate::theme::Theme;
use ratatui::{
    layout::{Alignment, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

// Help and documentation view.

pub struct HelpView;

impl HelpView {
    pub fn render(_area: Rect, _app: &AppState, theme: &Theme) {
        let text = vec![
            Line::styled("General", theme.block_title()),
            Line::from(" q/ Esc            Quit application"),
            Line::from(" Tab / Backtab     Switch views"),
            Line::default(),
            Line::styled("Navigation", theme.block_title()),
            Line::from(" j / Down          Move down in list"),
            Line::from(" k / Up            Move up in list"),
            Line::from(" g                 Go to top"),
            Line::from("G                  Go to bottom"),
            Line::default(),
            Line::styled("Commands", theme.block_title()),
            Line::from(" :config reload    Reload configuration"),
            Line::from(" :backend <id> e Enable backend"),
            Line::from(" :backend <id> d Disable backend"),
            Line::default(),
            Line::styled("Views", theme.block_title()),
            Line::from("1 Dashboard"),
            Line::from("2 Backends"),
            Line::from("3 Traffic"),
            Line::from("4 Health"),
            Line::from("5 Logs"),
        ];

        let _paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .title(Span::styled("Help", theme.block_title()))
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Left);

        // frame.render_widget(paragraph, area);
    }
}
