//! The eww windows the bar owns.
//!
//! **Declaration order is stacking order.** The derived `Ord` decides how these
//! sort in the set the runtime reconciles against, which decides the order they
//! are passed to `eww open-many`, which decides which surface ends up on top —
//! eww stacks a later overlay above an earlier one.
//!
//! So every backdrop is declared *before* the panel it sits behind. Get that
//! backwards and the full-screen click-catcher covers the panel: every click
//! lands on the backdrop, the panel dismisses itself, and none of its buttons
//! can ever be pressed.
//!
//! Every window names its monitor, by the compositor's id, because eww cannot
//! leave the choice to the compositor: without one it asks GTK for a primary
//! monitor, Wayland has none, and the open fails. The bar and the dock are on
//! every monitor, one window each; everything else opens on the focused one.

use crate::menu::MenuId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Window {
    Bar(i32),
    Dock(i32),
    /// The same dock, dropped below the bottom of the screen until only its top
    /// edge shows. Two windows rather than one that moves, because eww resolves
    /// a window's geometry when it is defined and never again.
    DockLow(i32),
    /// Full-screen click-catcher shared by every bar dropdown.
    MenuBackdrop(i32),
    Menu(MenuId, i32),
    /// The screenshot preview's own click-catcher, deliberately separate so a
    /// click outside the preview leaves an open bar menu alone.
    ShotBackdrop(i32),
    Shot(i32),
    /// The launcher's own click-catcher, separate for the same reason the
    /// screenshot preview's is.
    SearchBackdrop(i32),
    Search(i32),
}

impl Window {
    /// The `defwindow` in eww's config this is an instance of.
    fn definition(self) -> String {
        match self {
            Window::Bar(_) => "bar".into(),
            Window::Dock(_) => "dock".into(),
            Window::DockLow(_) => "dock-low".into(),
            Window::Menu(m, _) => m.window(),
            Window::MenuBackdrop(_) => "menu-backdrop".into(),
            Window::Shot(_) => "shot-menu".into(),
            Window::ShotBackdrop(_) => "shot-backdrop".into(),
            Window::Search(_) => "search".into(),
            Window::SearchBackdrop(_) => "search-backdrop".into(),
        }
    }

    fn screen(self) -> i32 {
        match self {
            Window::Bar(s)
            | Window::Dock(s)
            | Window::DockLow(s)
            | Window::Menu(_, s)
            | Window::MenuBackdrop(s)
            | Window::Shot(s)
            | Window::ShotBackdrop(s)
            | Window::Search(s)
            | Window::SearchBackdrop(s) => s,
        }
    }

    /// The id eww knows the open window by, unique among open windows. A window
    /// that is on every monitor at once needs the monitor in it; one that is
    /// only ever open once keeps its definition's name, so moving it to another
    /// monitor is a close and an open of the same id.
    pub fn name(self) -> String {
        match self {
            Window::Bar(s) | Window::Dock(s) | Window::DockLow(s) => {
                format!("{}-{s}", self.definition())
            }
            _ => self.definition(),
        }
    }

    /// What `eww open-many` is given: `definition:id`, and the `--arg` that
    /// tells the definition which monitor.
    pub fn open_spec(self) -> (String, String) {
        let id = self.name();
        (
            format!("{}:{id}", self.definition()),
            format!("{id}:screen={}", self.screen()),
        )
    }
}
