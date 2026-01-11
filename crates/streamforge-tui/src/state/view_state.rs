use crate::state::selection::{ListState, Selection};

/// Represents top-level tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Dashboard,
    Backends,
    Traffic,
    Health,
    Logs,
}

/// State specific to the currently active view
#[derive(Clone)]
pub enum ViewState {
    Dashboard(DashboardState),
    Backends(BackendsState),
    Traffic(TrafficState),
    Health(HealthState),
    Logs(LogsState),
}

impl ViewState {
    pub fn get_active_tab(&self) -> ActiveTab {
        match self {
            Self::Dashboard(_) => ActiveTab::Dashboard,
            Self::Backends(_) => ActiveTab::Backends,
            Self::Traffic(_) => ActiveTab::Traffic,
            Self::Health(_) => ActiveTab::Health,
            Self::Logs(_) => ActiveTab::Logs,
        }
    }

    /// Propagates input events to the specific view state.
    pub fn handle_input(&mut self, selection: Selection) {
        match self {
            Self::Backends(state) => {
                state.list.update(selection, 0);
            }
            Self::Health(state) => {
                state.list.update(selection, 0);
            }
            Self::Logs(state) => {
                state.list.update(selection, 0);
            }
            // Traffic is graph-based, not list-based
            Self::Traffic(_) => {}
            Self::Dashboard(_) => {}
        }
    }
}

impl Default for ViewState {
    fn default() -> Self {
        Self::Dashboard(DashboardState::new())
    }
}

/// Dashboard view state.
#[derive(Clone)]
pub struct DashboardState;

impl DashboardState {
    pub fn new() -> Self {
        Self
    }
}

/// Backend list view state.
#[derive(Clone)]
pub struct BackendsState {
    pub list: ListState,
    pub filter: String,
}

impl BackendsState {
    pub fn new() -> Self {
        Self {
            list: ListState::default(),
            filter: String::new(),
        }
    }
}

/// Traffic view state (graphs only).
#[derive(Clone)]
pub struct TrafficState {
    pub graph_scale: GraphScale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphScale {
    Minute,
    Hour,
}

impl TrafficState {
    pub fn new() -> Self {
        Self {
            graph_scale: GraphScale::Minute,
        }
    }

    pub fn toggle_scale(&mut self) {
        self.graph_scale = match self.graph_scale {
            GraphScale::Minute => GraphScale::Hour,
            GraphScale::Hour => GraphScale::Minute,
        };
    }
}

/// Health check view state.
#[derive(Clone)]
pub struct HealthState {
    pub list: ListState,
}

impl HealthState {
    pub fn new() -> Self {
        Self {
            list: ListState::default(),
        }
    }
}

/// Log viewer state.
#[derive(Clone)]
pub struct LogsState {
    pub list: ListState,
    pub auto_scroll: bool,
}

impl LogsState {
    pub fn new() -> Self {
        Self {
            list: ListState::default(),
            auto_scroll: true,
        }
    }
}
