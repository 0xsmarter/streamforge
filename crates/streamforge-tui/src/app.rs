use crate::input::{Key, TerminalInput};
use crate::theme::Theme;
use crate::ui::UI;
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;
use streamforge_events::Event;

/// The Main Application Controller.
/// Manages state, event loops, and rendering.
pub struct App {
    pub theme: Theme,
    pub running: bool,
    pub last_draw: std::time::Instant,
    pub active_view: View,
    pub event_rx: tokio::sync::broadcast::Receiver<Event>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Dashboard,
    Backends,
    Traffic,
    Health,
    Logs,
}

impl App {
    pub fn new(event_rx: tokio::sync::broadcast::Receiver<Event>) -> Self {
        Self {
            theme: Theme::default(),
            running: true,
            last_draw: std::time::Instant::now(),
            active_view: View::Dashboard,
            event_rx,
        }
    }

    /// Run the TUI main loop
    pub async fn run(&mut self) -> color_eyre::Result<()> {
        // Terminal setup
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Input setup (≈60 FPS)
        let input = TerminalInput::new(Duration::from_millis(16));

        while self.running {
            // 1. Handle Input
            if let Some(key) = input.next().await? {
                self.handle_key(key);
            }

            // 2. Handle Backend Events (non-blocking)
            if let Ok(event) = self.event_rx.try_recv() {
                self.handle_backend_event(event);
            }

            // 3. Draw
            if self.should_draw() {
                self.draw(&mut terminal)?;
            }
        }

        // Restore terminal
        disable_raw_mode()?;
        execute!(io::stdout(), LeaveAlternateScreen)?;
        Ok(())
    }

    fn should_draw(&self) -> bool {
        // Always redraw for now
        true
    }

    fn draw(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
        terminal.draw(|f| {
            // ✅ use area() instead of deprecated size()
            let layout = crate::layout::compute_layout(f.area());
            UI::render(f, self, &layout);
        })?;

        // ✅ discard CompletedFrame
        Ok(())
    }

    fn handle_key(&mut self, key: Key) {
        match key {
            Key::Char('q') | Key::Char('Q') | Key::Esc => self.running = false,
            Key::Char('1') => self.active_view = View::Dashboard,
            Key::Char('2') => self.active_view = View::Backends,
            Key::Char('3') => self.active_view = View::Traffic,
            Key::Char('4') => self.active_view = View::Health,
            Key::Char('5') => self.active_view = View::Logs,
            Key::Ctrl('c') => self.running = false,
            _ => {}
        }
    }

    fn handle_backend_event(&mut self, event: Event) {
        match event {
            Event::Metric(_m) => {
                // Store metrics for rendering
            }
            Event::Health(_h) => {
                // Update health status
            }
            _ => {}
        }
    }
}
