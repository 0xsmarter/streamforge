use ratatui::{
    layout::Rect,
    text::Span,
    widgets::{Block, Borders, Cell, Row as RTableRow, Table as RTable},
};

use crate::theme::Theme;

/// Generic table component wrapper.
pub struct Table;

impl Table {
    pub fn render<'a>(
        area: Rect,
        title: &'a str,
        headers: Vec<&'a str>,
        rows: Vec<RTableRow<'a>>,
        theme: &'a Theme,
    ) -> RTable<'a> {
        // Fixed: Added explicit lifetime to return type
        // Calculate equal widths
        let column_count = headers.len();
        let width = if column_count > 0 {
            (area.width as usize / column_count) as u16
        } else {
            0
        };
        let widths = vec![ratatui::layout::Constraint::Length(width); column_count];

        let header_cells = headers
            .iter()
            .map(|h| Cell::from(*h).style(theme.block_title()));

        let header = RTableRow::new(header_cells).height(1).bottom_margin(1);

        RTable::<'a>::new(rows, widths) // Fixed: Use turbofish syntax with lifetime
            .header(header)
            .block(
                Block::default()
                    .title(Span::styled(title, theme.block_title()))
                    .borders(Borders::ALL)
                    .border_style(theme.border),
            )
            .column_spacing(1)
    }
}

/// Renamed local Row type to TableRow to avoid conflict with ratatui::Row.
pub use ratatui::widgets::Row as TableRow;
