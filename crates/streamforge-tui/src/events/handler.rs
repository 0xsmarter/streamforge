use crate::events::{Action, ActiveTab};
use crate::state::view_state::ViewState;
use crate::state::AppState;

/// The central event handler.
/// Mutates application state based on Actions.
pub struct Handler;

impl Handler {
    /// Executes action against current state.
    pub fn handle(state: &mut AppState, action: Action) {
        match action {
            Action::Quit => state.running = false,
            Action::SwitchTab(tab) => {
                state.active_view = tab;
                state.view_state = ViewState::default(); // Reset view state on switch
            }
            Action::NextTab => {
                let current = state.view_state.get_active_tab();
                let next = match current {
                    ActiveTab::Dashboard => ActiveTab::Backends,
                    ActiveTab::Backends => ActiveTab::Traffic,
                    ActiveTab::Traffic => ActiveTab::Health,
                    ActiveTab::Health => ActiveTab::Logs,
                    ActiveTab::Logs => ActiveTab::Dashboard,
                };
                Self::handle(state, Action::SwitchTab(next));
            }
            Action::ListSelection(selection) => {
                state.view_state.handle_input(selection);
            }
            Action::ToggleGraphScale => {
                if let ViewState::Traffic(s) = &mut state.view_state {
                    s.toggle_scale();
                }
            }
            Action::ToggleAutoScroll => {
                if let ViewState::Logs(_s) = &mut state.view_state {
                    // Fixed unused var
                    _s.auto_scroll = !_s.auto_scroll;
                }
            }
            Action::Input(_c) => {
                // Fixed unused var
                // Context-aware input handling
                if let ViewState::Logs(_s) = &mut state.view_state {
                    // Example: Search logic
                }
            }
            Action::Backspace => {
                // Handle backspace in inputs
            }
            Action::Enter => {
                // Handle confirmations
            }
            _ => {}
        }
    }
}
