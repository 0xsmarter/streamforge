use crate::app::{App, View};
use crate::layout::LayoutParts;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

/// The Renderer. Knows how to paint the state onto the frame.
pub struct UI;

impl UI {
    pub fn render(f: &mut Frame, app: &App, layout: &LayoutParts) {
        // 1. Header
        Self::render_header(f, layout.header, app);

        // 2. Sidebar
        Self::render_sidebar(f, layout.sidebar, app);

        // 3. Main Content
        Self::render_main(f, layout.main, app);

        // 4. Footer
        Self::render_footer(f, layout.footer, app);
    }

    fn render_header(f: &mut Frame, area: Rect, app: &App) {
        let title = Span::styled(" StreamForge v0.1.0 ", app.theme.block_title());
        let header = Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(app.theme.border);

        f.render_widget(header, area);
    }

    fn render_sidebar(f: &mut Frame, area: Rect, app: &App) {
        let items = vec![
            Span::raw("[1] Dashboard"),
            Span::raw("[2] Backends"),
            Span::raw("[3] Traffic"),
            Span::raw("[4] Health"),
            Span::raw("[5] Logs"),
        ];

        // ✅ Convert Vec<Span> → Vec<Line> → Text
        let lines: Vec<Line> = items.into_iter().map(Line::from).collect();
        let list_text = Text::from(lines);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(app.theme.border);

        let paragraph = Paragraph::new(list_text).block(block);
        f.render_widget(paragraph, area);
    }

    fn render_main(f: &mut Frame, area: Rect, app: &App) {
        let title = match app.active_view {
            View::Dashboard => "Dashboard",
            View::Backends => "Backends",
            View::Traffic => "Live Traffic",
            View::Health => "Health Status",
            View::Logs => "Logs",
        };

        let content = Text::from("Implementation of specific views pending.");
        let block = Block::default()
            .title(Span::styled(title, app.theme.block_title()))
            .borders(Borders::ALL)
            .border_style(app.theme.border);

        let paragraph = Paragraph::new(content).block(block);
        f.render_widget(paragraph, area);
    }

    fn render_footer(f: &mut Frame, area: Rect, app: &App) {
        let help = Span::from(" Press 'q' to quit | '1-5' to switch views | 'Tab' to focus ");
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(app.theme.border);

        let paragraph = Paragraph::new(help).block(block);
        f.render_widget(paragraph, area);
    }
}
