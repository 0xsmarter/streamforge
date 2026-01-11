use ratatui::{
    layout::Rect,
    text::Span,
    widgets::{Block, Borders, Tabs},
};

use crate::theme::Theme;

pub struct TabsComponent;

impl TabsComponent {
    pub fn render<'a>(
        _area: Rect, // Fixed: Prefixed with _
        titles: &[&'a str],
        index: usize,
        theme: &'a Theme,
    ) -> Tabs<'a> {
        let tabs: Vec<_> = titles.iter().map(|t| *t).collect(); // Fixed: Type annotation

        Tabs::new(tabs)
            .select(index)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .style(theme.fg)
            .highlight_style(theme.highlight())
            .divider(Span::raw(" | "))
    }
}
