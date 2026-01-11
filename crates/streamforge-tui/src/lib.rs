// --- Core Application Logic ---
pub mod app;
pub mod ui;
pub mod input;
pub mod layout;
pub mod theme;

// --- State Management ---
// Contains AppState, RingBuffer, ListState, etc.
pub mod state;

// --- Event System ---
// Handles input mapping, metric updates, and command dispatching.
pub mod events;

// --- UI Components (Basic Building Blocks) ---
// Reusable widgets like Header, Footer, Tables.
pub mod components;

// --- Advanced Widgets (Composed) ---
// Complex visualizations like BackendMatrix, RequestGraph.
pub mod widgets;

// --- Views ---
// Screen-specific logic (Dashboard, Backends, Logs, etc.).
pub mod views;

// --- Commands ---
// CLI command parsing and execution logic.
pub mod commands;

// --- Utilities ---
// Helper functions for formatting, colors, etc.
pub mod utils;

// --- Public API ---
// Re-exports the main entry point for the binary to use.
pub use app::{App, View};
