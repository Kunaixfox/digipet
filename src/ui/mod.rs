/// UI module for DigiPet TUI application
///
/// This module contains all user interface components and layout management
/// for the terminal-based user interface.
pub mod action_menu;
pub mod cooldown_display;
pub mod death_screen;
pub mod display_manager;
pub mod error_display;
pub mod evolution_popup;
pub mod feedback;
pub mod layout;
pub mod pet_display;
pub mod sleep_display;
pub mod sprite_renderer;
pub mod startup_screen;
pub mod stat_bars;
pub mod stats_panel;
pub mod status_area;

pub use action_menu::ActionMenu;
pub use cooldown_display::{CooldownDisplay, CooldownDisplayMode, CooldownInfo};
pub use death_screen::{DeathScreen, RestartOption, PetStats};
pub use display_manager::{DisplayManager, DisplayStats};
pub use error_display::{ErrorDisplay, ErrorMessage, ErrorType, ErrorSeverity};
pub use evolution_popup::EvolutionPopup;
pub use feedback::{FeedbackManager, FeedbackType, FeedbackStats};
pub use layout::{UiLayout, LayoutConfig};
pub use pet_display::PetDisplay;
pub use sleep_display::{SleepDisplay, SleepStatus, format_sleep_duration, should_pet_wake_naturally};
pub use sprite_renderer::{SpriteRenderer, render_pet_sprite, get_sprite_content, get_sprite_info};
pub use startup_screen::{StartupScreen, StartupOption};
pub use stat_bars::StatBars;
pub use stats_panel::StatsPanel;
pub use status_area::{StatusArea, StatusMessage, MessageType};