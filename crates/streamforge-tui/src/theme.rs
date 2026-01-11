use ratatui::style::{Color, Modifier, Style};

// Centralized theme definition.
// Colors are chosen for high contrast in terminal environment (Solarized/Dark inspired).
pub struct Theme {
    pub bg: Color,
    pub fg: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warn: Color,
    pub success: Color,
    pub dim: Color,
    pub border: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg: Color::Reset,
            fg: Color::Rgb(220, 223, 228),        // Solarized Base0
            primary: Color::Rgb(38, 139, 210),    // Solarized Blue
            secondary: Color::Rgb(108, 113, 196), // Solarized Violet
            accent: Color::Rgb(133, 153, 0),      // Solarized Olive
            error: Color::Rgb(220, 50, 47),       // Solarized Red
            warn: Color::Rgb(181, 137, 0),        // Solaried Yellow
            success: Color::Rgb(133, 153, 0),     // Solarized Green
            dim: Color::Rgb(88, 110, 117),        // Solarized Base01
            border: Color::Rgb(7, 54, 66),        // Solarized Base03
        }
    }

    pub fn block_title(&self) -> Style {
        Style::default()
            .fg(self.primary)
            .add_modifier(Modifier::BOLD)
    }

    pub fn highlight(&self) -> Style {
        Style::default().bg(self.secondary).fg(Color::Black)
    }
}
