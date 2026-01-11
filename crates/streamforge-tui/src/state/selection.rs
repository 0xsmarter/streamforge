/// Manages list selection and scrolling state.
/// Abstracts away the math of offsets and selected indices.
#[derive(Default, Clone)]
pub struct ListState {
    offset: usize,
    selected: usize,
}

impl ListState {
    pub fn with_selected(selected: usize) -> Self {
        Self {
            selected,
            offset: 0,
        }
    }

    pub fn selected(&self) -> Option<usize> {
        if self.selected == usize::MAX {
            None
        } else {
            Some(self.selected)
        }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Update selection based on `Selection` event and current list length.
    /// Returns true if view needs to scroll.
    pub fn update(&mut self, selection: Selection, len: usize) {
        match selection {
            Selection::Next => {
                if len > 0 {
                    if self.selected >= len - 1 {
                        self.selected = 0;
                        self.offset = 0;
                    } else {
                        self.selected += 1;
                        self.scroll_down(len);
                    }
                }
            }
            Selection::Previous => {
                if len > 0 {
                    if self.selected == 0 {
                        self.selected = len - 1;
                        self.offset = len.saturating_sub(1);
                    } else {
                        self.selected -= 1;
                        self.scroll_up();
                    }
                }
            }
            Selection::Top => {
                self.selected = 0;
                self.offset = 0;
            }
            Selection::Bottom => {
                if len > 0 {
                    self.selected = len - 1;
                    self.offset = len.saturating_sub(1);
                }
            }
            Selection::PageUp => {
                let amount = 10; // Page size
                if self.selected < amount {
                    self.selected = 0;
                    self.offset = 0;
                } else {
                    self.selected -= amount;
                    if self.selected < self.offset {
                        self.offset = self.selected;
                    }
                }
            }
            Selection::PageDown => {
                let amount = 10;
                if self.selected + amount >= len {
                    self.selected = len - 1;
                    self.offset = len.saturating_sub(1);
                } else {
                    self.selected += amount;
                    self.scroll_down(len);
                }
            }
            Selection::None => {}
        }
    }

    fn scroll_down(&mut self, _len: usize) {
        let height = 15; // Typical view height
        if self.selected >= self.offset + height {
            self.offset = self.selected.saturating_sub(height) + 1;
        }
    }

    fn scroll_up(&mut self) {
        if self.selected < self.offset {
            self.offset = self.selected;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    Next,
    Previous,
    Top,
    Bottom,
    PageUp,
    PageDown,
    None,
}
