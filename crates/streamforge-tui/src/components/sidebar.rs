use ratatui::{
    layout::Rect,
    text::Line, // Removed Span
    widgets::{Block, Borders, List, ListItem},
};

use crate::state::view_state::ActiveTab;
use crate::theme::Theme;

/// Navigation sidebar.
pub struct Sidebar;

impl Sidebar {
    pub fn render<'a>(_area: Rect, active: ActiveTab, theme: &Theme) -> List<'a> {
        let items = vec![
            ("Dashboard", "1"),
            ("Backends", "2"),
            ("Traffic", "3"),
            ("Health", "4"),
            ("Logs", "5"),
        ];

        let list_items: Vec<ListItem<'a>> = items
            .into_iter()
            .map(|(text, key)| {
                let is_active = match (text, active) {
                    ("Dashboard", ActiveTab::Dashboard) => true,
                    ("Backends", ActiveTab::Backends) => true,
                    ("Traffic", ActiveTab::Traffic) => true,
                    ("Health", ActiveTab::Health) => true,
                    ("Logs", ActiveTab::Logs) => true,
                    _ => false,
                };

                let style = if is_active {
                    theme.highlight()
                } else {
                    Default::default()
                };

                let content = format!(" [{}] {} ", key, text);
                ListItem::new(Line::styled(content, style))
            })
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .highlight_symbol(">");

        list
    }
}
