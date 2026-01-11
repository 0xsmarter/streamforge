use crate::events::Action;
use crate::input::Key;
use crate::state::selection::Selection;
use crate::state::view_state::ActiveTab;

// Maps terminal raw events to high-level Actions.

pub struct Keyboard;

impl Keyboard {
    pub fn map(key: Key) -> Option<Action> {
        match key {
            // Global Shortcuts
            Key::Char('q') | Key::Char('Q') => Some(Action::Quit),
            Key::Ctrl('c') => Some(Action::Quit),

            Key::Char('1') => Some(Action::SwitchTab(ActiveTab::Dashboard)),
            Key::Char('2') => Some(Action::SwitchTab(ActiveTab::Backends)),
            Key::Char('3') => Some(Action::SwitchTab(ActiveTab::Traffic)),
            Key::Char('4') => Some(Action::SwitchTab(ActiveTab::Health)),
            Key::Char('5') => Some(Action::SwitchTab(ActiveTab::Logs)),

            Key::Tab => Some(Action::NextTab),

            // List Navigation
            Key::Up | Key::Char('k') => Some(Action::ListSelection(Selection::Previous)),
            Key::Down | Key::Char('j') => Some(Action::ListSelection(Selection::Next)),
            Key::PageUp => Some(Action::ListSelection(Selection::PageUp)),
            Key::PageDown => Some(Action::ListSelection(Selection::PageDown)),
            Key::Home => Some(Action::ListSelection(Selection::Top)),
            Key::End => Some(Action::ListSelection(Selection::Bottom)),

            // General Input
            Key::Char(c) if c.is_ascii() && !c.is_control() => Some(Action::Input(c)),
            Key::Backspace => Some(Action::Backspace),
            Key::Enter => Some(Action::Enter),
            Key::Esc => Some(Action::None), // Clear focus

            // View Specific SHortcuts (Pass-through logic)
            Key::Char('s') => Some(Action::ToggleAutoScroll),
            Key::Char('z') => Some(Action::ToggleGraphScale),

            _ => None,
        }
    }
}
