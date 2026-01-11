use ratatui::{
    layout::Rect,
    text::Line,
    widgets::{Block, Borders, List as RList, ListItem},
};

use crate::state::selection::ListState;
use crate::theme::Theme;

/// Scrollable list wrapper.
/// Renamed to `ListView` to avoid name collision with `ratatui::widgets::List`.
pub struct ListView;

impl ListView {
    pub fn render<'a>(
        _area: Rect, // Fixed: Prefixed with _
        items: Vec<Line<'a>>,
        _state: &ListState, // Fixed: Prefixed with _
        theme: &Theme,
    ) -> RList<'a> {
        let list_items: Vec<ListItem<'a>> = items.into_iter().map(ListItem::new).collect();

        let list = RList::new(list_items) // Fixed: Removed mut
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .highlight_style(theme.highlight())
            .highlight_symbol("> ");

        list
    }
}
