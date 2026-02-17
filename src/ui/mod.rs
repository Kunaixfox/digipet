/// UI module for DigiPet TUI application
///
/// This module contains all user interface components and layout management
/// for the terminal-based user interface.
pub mod action_menu;
pub mod layout;
pub mod pet_display;
pub mod stats_panel;

pub use action_menu::ActionMenu;
pub use layout::{UiLayout, LayoutConfig};
pub use pet_display::PetDisplay;
pub use stats_panel::StatsPanel;