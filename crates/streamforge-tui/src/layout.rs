use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Container for calculated regions
pub struct LayoutParts {
    pub header: Rect,
    pub sidebar: Rect,
    pub main: Rect,
    pub footer: Rect,
}

/// Layouts define the structure of the TUI screen
/// This function splits the terminal into regions
pub fn compute_layout(area: Rect) -> LayoutParts {
    // Main Layout: Header (Top), Body (Middle), Footer (Bottom)

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Body (flexible)
            Constraint::Length(3), // Footer
        ])
        .split(area);

    // Body Layout: Sidebar (Left), Main Content (Right)
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(20), Constraint::Min(0)])
        .split(chunks[1]);

    LayoutParts {
        header: chunks[0],
        footer: chunks[2],
        sidebar: body_chunks[0],
        main: body_chunks[1],
    }
}
