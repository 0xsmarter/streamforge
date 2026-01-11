pub mod handler;
pub mod keyboard;
pub mod metrics_update;
pub mod system_event;

use crate::state::selection::Selection;
use crate::state::view_state::ActiveTab;

/// Actions represent the result of user input (Keyboard/Mouse).
/// These are consumed by the `Handler` to mutate application state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Tick,
    Render,

    // Navigation
    SwitchTab(ActiveTab),
    NextTab,
    PrevTab,
    ListSelection(Selection),

    // View Specific
    ToggleGraphScale,
    ToggleAutoScroll,

    // Input
    Input(char),
    Backspace,
    Enter,

    // Commands
    Command(String),

    // Ignore
    None,
}
