/// UI module for DigiPet TUI application
///
/// This module contains all user interface components and layout management
/// for the terminal-based user interface.
#[allow(dead_code)]
pub mod action_menu;
#[allow(dead_code)]
pub mod cooldown_display;
#[allow(dead_code)]
pub mod death_screen;
pub mod display_manager;
#[allow(dead_code)]
pub mod error_display;
#[allow(dead_code)]
pub mod error_handler;
#[allow(dead_code)]
pub mod evolution_popup;
#[allow(dead_code)]
pub mod feedback;
#[allow(dead_code)]
pub mod layout;
#[allow(dead_code)]
pub mod pet_display;
#[allow(dead_code)]
pub mod sleep_display;
pub mod sprite_renderer;
#[allow(dead_code)]
pub mod startup_screen;
pub mod stat_bars;
#[allow(dead_code)]
pub mod stats_panel;
pub mod status_area;

// Only export what's currently being used to avoid unused import warnings
pub use display_manager::DisplayManager;
pub use sprite_renderer::get_sprite_content;
pub use stat_bars::StatBars;
pub use status_area::{StatusMessage, MessageType};
#[allow(unused_imports)]
pub use status_area::StatusArea;

// Exports needed by tests (may have unused warnings but needed for test compilation)
#[allow(unused_imports)]
pub use action_menu::ActionMenu;
#[allow(unused_imports)]
pub use cooldown_display::{CooldownDisplay, CooldownDisplayMode, CooldownInfo};
#[allow(unused_imports)]
pub use death_screen::{DeathScreen, RestartOption, PetStats};
#[allow(unused_imports)]
pub use error_display::{ErrorDisplay, ErrorMessage, ErrorType, ErrorSeverity};
#[allow(unused_imports)]
pub use error_handler::{ErrorHandler, ErrorHandlerStats, RecoverableError, RecoveryResult};
#[allow(unused_imports)]
pub use evolution_popup::EvolutionPopup;
#[allow(unused_imports)]
pub use feedback::{FeedbackManager, FeedbackType, FeedbackStats};
#[allow(unused_imports)]
pub use layout::{UiLayout, LayoutConfig};
#[allow(unused_imports)]
pub use pet_display::PetDisplay;
#[allow(unused_imports)]
pub use sleep_display::{SleepDisplay, SleepStatus, format_sleep_duration, should_pet_wake_naturally};
#[allow(unused_imports)]
pub use sprite_renderer::{SpriteRenderer, render_pet_sprite, get_sprite_content_with_effects, get_sprite_info};
#[allow(unused_imports)]
pub use startup_screen::{StartupScreen, StartupOption, LoadingState};
#[allow(unused_imports)]
pub use stats_panel::StatsPanel;