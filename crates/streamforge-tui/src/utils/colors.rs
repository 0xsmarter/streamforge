use ratatui::style::Color;

/// Interpolates between two colors based on a factor (0.0 to 1.0).
/// Useful for heatmaps or progress bars.
pub fn lerp_color(c1: Color, c2: Color, factor: f64) -> Color {
    let (r1, g1, b1) = color_to_rgb(c1);
    let (r2, g2, b2) = color_to_rgb(c2);

    let r = (r1 as f64 + (r2 as f64 - r1 as f64) * factor).round() as u8;
    let g = (g1 as f64 + (g2 as f64 - g1 as f64) * factor).round() as u8;
    let b = (b1 as f64 + (b2 as f64 - b1 as f64) * factor).round() as u8;

    Color::Rgb(r, g, b)
}

fn color_to_rgb(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),

        Color::Black => (0, 0, 0),
        Color::White => (255, 255, 255),

        Color::Red => (204, 0, 0),
        Color::Green => (0, 204, 0),
        Color::Yellow => (204, 204, 0),
        Color::Blue => (0, 0, 238),
        Color::Magenta => (204, 0, 204),
        Color::Cyan => (0, 204, 204),

        Color::LightRed => (255, 0, 0),
        Color::LightGreen => (0, 255, 0),
        Color::LightYellow => (255, 255, 0),
        Color::LightBlue => (92, 92, 255),
        Color::LightMagenta => (255, 0, 255),
        Color::LightCyan => (0, 255, 255),

        Color::Gray => (128, 128, 128),
        Color::DarkGray => (96, 96, 96),

        // Terminal-dependent or non-RGB colors
        Color::Indexed(_) | Color::Reset => (100, 100, 100),
    }
}
