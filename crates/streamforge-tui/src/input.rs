use crossterm::event::{
    self, Event as CrosstermEvent, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind,
};
use std::time::Duration; // Added missing import
use thiserror::Error;

#[derive(Error, Debug)]
pub enum InputError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Represents user actions mapped from terminal events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Character keys.
    Char(char),
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Enter key.
    Enter,
    /// Backspace.
    Backspace,
    /// Tab.
    Tab,
    /// Escape.
    Esc,
    /// Ctrl + key.
    Ctrl(char),
    /// Alt + key.
    Alt(char),
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Home.
    Home,
    /// End.
    End,
    /// Mouse click.
    Mouse(u16, u16),
}

/// Handles terminal input polling.
pub struct TerminalInput {
    tick_rate: Duration,
}

impl TerminalInput {
    pub fn new(tick_rate: Duration) -> Self {
        Self { tick_rate }
    }

    /// Blocks for tick rate or until an event is received.
    pub async fn next(&self) -> Result<Option<Key>, InputError> {
        tokio::select! {
            _ = tokio::time::sleep(self.tick_rate) => Ok(None),
            result = tokio::task::spawn_blocking(|| Self::read_crossterm_event()) => {
                match result {
                    Ok(Ok(evt)) => Ok(evt),
                    Ok(Err(e)) => Err(e),
                    Err(_) => Err(InputError::Io(std::io::Error::new(std::io::ErrorKind::Other, "Task join failed"))),
                }
            }
        }
    }

    fn read_crossterm_event() -> Result<Option<Key>, InputError> {
        // Only poll for events, don't block forever to allow thread shutdown
        if !event::poll(std::time::Duration::from_millis(10))? {
            return Ok(None);
        }

        if let CrosstermEvent::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                return Ok(Some(Self::map_key(key)));
            }
        }

        if let CrosstermEvent::Mouse(mouse) = event::read()? {
            return Ok(Some(Self::map_mouse(mouse)));
        }

        Ok(None)
    }

    fn map_key(key: KeyEvent) -> Key {
        match key.code {
            event::KeyCode::Char(c) => {
                if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                    Key::Ctrl(c)
                } else if key.modifiers.contains(event::KeyModifiers::ALT) {
                    Key::Alt(c)
                } else {
                    Key::Char(c)
                }
            }
            event::KeyCode::Up => Key::Up,
            event::KeyCode::Down => Key::Down,
            event::KeyCode::Left => Key::Left,
            event::KeyCode::Right => Key::Right,
            event::KeyCode::Enter => Key::Enter,
            event::KeyCode::Backspace => Key::Backspace,
            event::KeyCode::Tab => Key::Tab,
            event::KeyCode::Esc => Key::Esc,
            event::KeyCode::PageUp => Key::PageUp,
            event::KeyCode::PageDown => Key::PageDown,
            event::KeyCode::Home => Key::Home,
            event::KeyCode::End => Key::End,
            _ => Key::Char('?'), // Fallback
        }
    }

    fn map_mouse(mouse: MouseEvent) -> Key {
        // Simplified mouse handling: just track clicks
        match mouse.kind {
            MouseEventKind::Down(_) => Key::Mouse(mouse.column, mouse.row),
            _ => Key::Char('?'), // Ignore drags/moves for now
        }
    }
}
