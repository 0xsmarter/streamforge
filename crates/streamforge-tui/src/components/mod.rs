pub mod chart;
pub mod footer;
pub mod gauge;
pub mod header;
pub mod list;
pub mod popup;
pub mod sidebar;
pub mod table;
pub mod tabs;
pub mod text_input;

// Re-exporting wrapper structs
pub use chart::LineChart;
pub use footer::Footer;
pub use gauge::GaugeBar;
pub use header::Header;
pub use list::ListView;
pub use popup::Popup;
pub use sidebar::Sidebar;
pub use table::{Table, TableRow}; // Re-export our alias
pub use tabs::TabsComponent;
pub use text_input::TextInput;
