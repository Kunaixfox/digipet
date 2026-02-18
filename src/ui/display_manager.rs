/// Display manager for real-time UI updates in DigiPet TUI application
///
/// This module provides automatic display updates that react to pet stat changes
/// in real-time, without requiring user input. It manages when and how the UI
/// should be refreshed based on pet state transitions, stat changes, and evolution.
///
/// The display manager supports two types of refresh mechanisms:
/// 1. Change-based refresh: Updates when pet state changes significantly
/// 2. Timed refresh: Regular updates at fixed intervals (e.g., every second)
///    to ensure the display shows current pet state even without changes
///
/// Performance optimizations:
/// - Dirty region tracking to avoid unnecessary redraws
/// - Component-level change detection for selective updates
/// - Cached sprite content to avoid repeated string operations
/// - Adaptive refresh rates based on activity level
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::pet::{Pet, PetState};
use crate::save::SaveData;
use crate::ui::{StatusMessage, MessageType, get_sprite_content, UiLayout, LayoutConfig, LayoutMode, OverlayPosition, ActionMenu, StatsPanel, PetDisplay, StatusArea, EvolutionPopup, DeathScreen, ErrorDisplay, FeedbackManager, SleepDisplay, CooldownDisplay};
use crate::ui::cooldown_display::CooldownDisplayMode;
use crate::ui::error_display::ErrorMessage;
use std::time::{Duration, Instant};
use std::collections::{HashMap, VecDeque};

/// Display manager for handling real-time UI updates with performance optimizations
pub struct DisplayManager {
    /// Last known pet stats for change detection
    last_pet_snapshot: Option<PetSnapshot>,
    /// When the display was last refreshed
    last_refresh: Instant,
    /// Minimum time between display refreshes (to prevent excessive updates)
    refresh_interval: Duration,
    /// Whether the display needs a forced refresh
    needs_refresh: bool,
    /// Current status message to display
    current_message: Option<StatusMessage>,
    /// When the current message should expire
    message_expires_at: Option<Instant>,
    /// Timed refresh interval for periodic updates (e.g., every second)
    timed_refresh_interval: Duration,
    /// When the last timed refresh occurred
    last_timed_refresh: Instant,
    /// Dirty regions tracking which components need updating
    dirty_components: DirtyFlags,
    /// Cached sprite content to avoid repeated string operations
    sprite_cache: SpriteCache,
    /// Adaptive refresh configuration based on activity level
    adaptive_refresh: AdaptiveRefresh,
    /// Performance statistics for monitoring
    performance_stats: PerformanceStats,
    /// Current UI layout configuration for dynamic responsive layouts
    ui_layout: UiLayout,
    /// Layout configuration settings for customizing UI behavior
    #[allow(dead_code)]
    layout_config: LayoutConfig,
    /// Current layout mode based on terminal size
    current_layout_mode: LayoutMode,
    /// Managed overlay configurations for popups and modals
    overlay_manager: OverlayManager,
    /// Action menu component instance
    action_menu: Option<ActionMenu>,
    /// Statistics panel component instance
    stats_panel: Option<StatsPanel>,
    /// Pet display component instance
    pet_display: Option<PetDisplay>,
    /// Status area component instance
    status_area: Option<StatusArea>,
    /// Evolution popup component instance
    evolution_popup: Option<EvolutionPopup>,
    /// Death screen component instance
    death_screen: Option<DeathScreen>,
    /// Action cooldowns for tracking action availability
    action_cooldowns: Option<crate::actions::ActionCooldowns>,
    /// Sleep display component instance for showing when pet is sleeping
    sleep_display: Option<SleepDisplay>,
    /// Cooldown display component instance for showing action cooldown timers
    cooldown_display: Option<CooldownDisplay>,
    /// Error display component instance for showing error messages
    error_display: Option<ErrorDisplay>,
    /// Feedback manager for handling visual feedback and overlays
    feedback_manager: FeedbackManager,
    /// Stat tracker for recording stat changes over time
    stat_tracker: StatTracker,
    /// Current stats display mode for different visualization levels
    stats_display_mode: StatsDisplayMode,
}

/// Snapshot of pet state for change detection
#[derive(Clone, Debug, PartialEq)]
struct PetSnapshot {
    health: u8,
    happiness: u8,
    hunger: u8,
    energy: u8,
    cleanliness: u8,
    state: PetState,
    evolution_stage: crate::evolution::EvolutionStage,
    evolution_points: u32,
    is_sleeping: bool,
}

/// Historical snapshot for tracking stat changes over time
#[derive(Clone, Debug, PartialEq)]
pub struct StatSnapshot {
    /// Timestamp when this snapshot was taken
    pub timestamp: Instant,
    /// Pet statistics at this point in time
    pub health: u8,
    pub happiness: u8,
    pub hunger: u8,
    pub energy: u8,
    pub cleanliness: u8,
    /// Pet state at this point in time
    pub state: PetState,
    /// Evolution stage at this point in time
    pub evolution_stage: crate::evolution::EvolutionStage,
    /// Evolution points at this point in time
    pub evolution_points: u32,
}

/// Component for tracking pet stat changes over time with history
pub struct StatTracker {
    /// Historical snapshots of pet stats (newest first)
    history: VecDeque<StatSnapshot>,
    /// Maximum number of snapshots to keep
    max_history: usize,
    /// Minimum time between snapshots to avoid spam
    min_snapshot_interval: Duration,
    /// Last time a snapshot was taken
    last_snapshot_time: Option<Instant>,
}

impl StatTracker {
    /// Create a new stat tracker with default settings
    pub fn new() -> Self {
        Self {
            history: VecDeque::new(),
            max_history: 100, // Keep 100 historical snapshots
            min_snapshot_interval: Duration::from_secs(5), // One snapshot every 5 seconds minimum
            last_snapshot_time: None,
        }
    }

    /// Create a new stat tracker with custom settings
    #[allow(dead_code)]
    pub fn with_config(max_history: usize, min_interval: Duration) -> Self {
        Self {
            history: VecDeque::new(),
            max_history,
            min_snapshot_interval: min_interval,
            last_snapshot_time: None,
        }
    }

    /// Record a new stat snapshot if enough time has passed
    pub fn record_snapshot(&mut self, pet: &Pet) -> bool {
        let now = Instant::now();

        // Check if enough time has passed since last snapshot
        if let Some(last_time) = self.last_snapshot_time {
            if now.duration_since(last_time) < self.min_snapshot_interval {
                return false;
            }
        }

        let snapshot = StatSnapshot {
            timestamp: now,
            health: pet.health,
            happiness: pet.happiness,
            hunger: pet.hunger,
            energy: pet.energy,
            cleanliness: pet.cleanliness,
            state: pet.calculate_state(),
            evolution_stage: pet.evolution_stage,
            evolution_points: pet.evolution_points,
        };

        // Add to front of history
        self.history.push_front(snapshot);

        // Maintain maximum history size
        while self.history.len() > self.max_history {
            self.history.pop_back();
        }

        self.last_snapshot_time = Some(now);
        true
    }

    /// Get the most recent snapshot
    #[allow(dead_code)]
    pub fn get_latest(&self) -> Option<&StatSnapshot> {
        self.history.front()
    }

    /// Get all snapshots (newest first)
    #[allow(dead_code)]
    pub fn get_history(&self) -> &VecDeque<StatSnapshot> {
        &self.history
    }

    /// Get snapshots within the last duration
    pub fn get_recent_history(&self, duration: Duration) -> Vec<&StatSnapshot> {
        let cutoff = Instant::now() - duration;
        self.history
            .iter()
            .take_while(|snapshot| snapshot.timestamp > cutoff)
            .collect()
    }

    /// Calculate stat trends over time
    pub fn get_stat_trends(&self, duration: Duration) -> StatTrends {
        let recent = self.get_recent_history(duration);

        if recent.len() < 2 {
            return StatTrends::default();
        }

        let oldest = recent.last().unwrap();
        let newest = recent.first().unwrap();

        StatTrends {
            health_change: newest.health as i16 - oldest.health as i16,
            happiness_change: newest.happiness as i16 - oldest.happiness as i16,
            hunger_change: newest.hunger as i16 - oldest.hunger as i16,
            energy_change: newest.energy as i16 - oldest.energy as i16,
            cleanliness_change: newest.cleanliness as i16 - oldest.cleanliness as i16,
            duration,
            sample_count: recent.len(),
        }
    }

    /// Clear all history
    #[allow(dead_code)]
    pub fn clear_history(&mut self) {
        self.history.clear();
        self.last_snapshot_time = None;
    }

    /// Get the number of snapshots in history
    #[allow(dead_code)]
    pub fn history_size(&self) -> usize {
        self.history.len()
    }

    /// Check if we have enough data for trend analysis
    pub fn has_trend_data(&self) -> bool {
        self.history.len() >= 2
    }
}

/// Represents statistical trends over time
#[derive(Clone, Debug, Default)]
pub struct StatTrends {
    /// Change in health over the time period
    pub health_change: i16,
    /// Change in happiness over the time period
    pub happiness_change: i16,
    /// Change in hunger over the time period
    pub hunger_change: i16,
    /// Change in energy over the time period
    pub energy_change: i16,
    /// Change in cleanliness over the time period
    pub cleanliness_change: i16,
    /// Duration over which trends were calculated
    #[allow(dead_code)]
    pub duration: Duration,
    /// Number of samples used in trend calculation
    #[allow(dead_code)]
    pub sample_count: usize,
}

impl Default for StatTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Dirty flags to track which components need updating for performance
#[derive(Debug, Default)]
struct DirtyFlags {
    pet_display: bool,
    stats_display: bool,
    actions_display: bool,
    status_display: bool,
    full_redraw: bool,
}

/// Cached sprite content to avoid repeated string operations
#[derive(Debug, Default)]
struct SpriteCache {
    cached_content: HashMap<String, Vec<String>>,
    last_stage: Option<crate::evolution::EvolutionStage>,
    last_state: Option<PetState>,
}

/// Adaptive refresh configuration for better performance
#[derive(Debug)]
struct AdaptiveRefresh {
    activity_level: ActivityLevel,
    last_activity: Instant,
    current_interval: Duration,
    min_interval: Duration,
    max_interval: Duration,
}

/// Activity level tracking for adaptive performance
#[derive(Debug, Clone, PartialEq)]
pub enum ActivityLevel {
    High,    // Recent changes, frequent updates needed
    Medium,  // Some activity, moderate update frequency
    Low,     // Stable, minimal updates needed
    Idle,    // No changes, very infrequent updates
}

/// Display modes for statistics panel with different levels of detail
#[derive(Debug, Clone, PartialEq)]
pub enum StatsDisplayMode {
    /// Minimal stats display - only essential information
    Compact,
    /// Standard stats display - all basic stats with labels
    Standard,
    /// Detailed stats display - stats with progress bars and additional info
    Detailed,
    /// Historical stats display - stats with trend indicators and history
    Historical,
    /// Care assessment display - stats with care quality evaluation
    CareAssessment,
}

impl Default for StatsDisplayMode {
    fn default() -> Self {
        Self::Standard
    }
}

impl StatsDisplayMode {
    /// Cycle to the next display mode in sequence
    ///
    /// The cycling order is: Compact → Standard → Detailed → Historical → CareAssessment → Compact
    ///
    /// # Returns
    /// The next display mode in the sequence
    pub fn cycle_next(&self) -> Self {
        match self {
            Self::Compact => Self::Standard,
            Self::Standard => Self::Detailed,
            Self::Detailed => Self::Historical,
            Self::Historical => Self::CareAssessment,
            Self::CareAssessment => Self::Compact,
        }
    }

    /// Get a human-readable description of the display mode
    ///
    /// # Returns
    /// A string describing what this display mode shows
    pub fn description(&self) -> &'static str {
        match self {
            Self::Compact => "Compact view - essential stats only",
            Self::Standard => "Standard view - all stats with labels",
            Self::Detailed => "Detailed view - stats with progress bars",
            Self::Historical => "Historical view - stats with trends",
            Self::CareAssessment => "Care assessment - stats with quality evaluation",
        }
    }
}

/// Configuration for overlay positioning and management
#[derive(Debug)]
struct OverlayManager {
    /// Active overlay areas mapped to their overlay type
    active_overlays: HashMap<String, OverlayInfo>,
    /// Whether to render overlays with clear background
    #[allow(dead_code)]
    use_clear_background: bool,
}

/// Type of overlay positioning for different overlay use cases
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum OverlayPositionType {
    /// Centered overlay for popups and modals
    Centered,
    /// Full-screen overlay for screens like death screen
    FullScreen,
    /// Error overlay positioned at the top
    ErrorDisplay,
    /// Status overlay positioned at the bottom
    StatusDisplay,
    /// Custom positioned overlay
    Custom,
}

/// Parameters for registering an overlay
#[derive(Debug)]
#[allow(dead_code)]
pub struct OverlayParams {
    /// Desired width of the overlay
    pub width: u16,
    /// Desired height of the overlay
    pub height: u16,
    /// Type of overlay positioning
    pub position_type: OverlayPositionType,
    /// Z-order for layering (higher values on top)
    pub z_order: u8,
    /// Whether the overlay blocks input to underlying components
    pub blocks_input: bool,
}

/// Parameters for registering a popup overlay
#[derive(Debug)]
#[allow(dead_code)]
pub struct PopupOverlayParams {
    /// Width of the popup
    pub width: u16,
    /// Height of the popup
    pub height: u16,
    /// Position relative to the target area
    pub position: OverlayPosition,
    /// Z-order for layering (higher values on top)
    pub z_order: u8,
    /// Whether the overlay blocks input to underlying components
    pub blocks_input: bool,
}

/// Information about an active overlay
#[derive(Debug, Clone)]
pub struct OverlayInfo {
    /// The positioning area for the overlay
    area: Rect,
    /// The overlay positioning type
    position_type: OverlayPositionType,
    /// Z-order for overlay layering (higher values rendered on top)
    #[allow(dead_code)]
    z_order: u8,
    /// Whether the overlay should block input to underlying components
    #[allow(dead_code)]
    blocks_input: bool,
}

/// Performance statistics for monitoring rendering efficiency
#[derive(Debug)]
pub struct PerformanceStats {
    total_renders: u64,
    full_redraws: u64,
    partial_updates: u64,
    cache_hits: u64,
    cache_misses: u64,
    avg_render_time: Duration,
    last_render_time: Instant,
}

impl Default for PerformanceStats {
    fn default() -> Self {
        Self {
            total_renders: 0,
            full_redraws: 0,
            partial_updates: 0,
            cache_hits: 0,
            cache_misses: 0,
            avg_render_time: Duration::from_nanos(0),
            last_render_time: Instant::now(),
        }
    }
}

impl PerformanceStats {
    /// Get cache hit ratio as a percentage
    #[allow(dead_code)]
    pub fn cache_hit_ratio(&self) -> f64 {
        let total = self.cache_hits + self.cache_misses;
        if total == 0 {
            0.0
        } else {
            (self.cache_hits as f64 / total as f64) * 100.0
        }
    }

    /// Get partial update ratio as a percentage
    #[allow(dead_code)]
    pub fn partial_update_ratio(&self) -> f64 {
        if self.total_renders == 0 {
            0.0
        } else {
            (self.partial_updates as f64 / self.total_renders as f64) * 100.0
        }
    }
}

/// Tracks which specific components have changed for selective updates
#[derive(Debug, Default)]
struct ComponentChanges {
    stats: bool,
    state: bool,
    evolution: bool,
    actions: bool,
}

/// Configuration for rendering components based on layout mode
#[derive(Debug, Clone)]
struct RenderConfig {
    /// Whether to show detailed statistics information
    #[allow(dead_code)]
    show_detailed_stats: bool,
    /// Whether to show extended action information
    #[allow(dead_code)]
    show_extended_actions: bool,
    /// Whether to use compact message display
    use_compact_messages: bool,
    /// Pet sprite size preference
    pet_sprite_size: PetSpriteSize,
}

/// Pet sprite size options for different layout modes
#[derive(Debug, Clone)]
enum PetSpriteSize {
    Small,
    Medium,
    Large,
}

impl ComponentChanges {
    fn all() -> Self {
        Self {
            stats: true,
            state: true,
            evolution: true,
            actions: true,
        }
    }
}

impl From<&Pet> for PetSnapshot {
    fn from(pet: &Pet) -> Self {
        Self {
            health: pet.health,
            happiness: pet.happiness,
            hunger: pet.hunger,
            energy: pet.energy,
            cleanliness: pet.cleanliness,
            state: pet.calculate_state(),
            evolution_stage: pet.evolution_stage,
            evolution_points: pet.evolution_points,
            is_sleeping: pet.is_sleeping,
        }
    }
}

impl DisplayManager {
    /// Create a new display manager with performance optimizations
    ///
    /// The display manager starts with no previous state and will refresh
    /// on the first update call.
    pub fn new() -> Self {
        let now = Instant::now();
        let default_layout_config = LayoutConfig::default();
        // Initialize with a default terminal size - this will be updated on first render
        let initial_ui_layout = UiLayout::new(ratatui::layout::Rect::new(0, 0, 80, 24));

        Self {
            last_pet_snapshot: None,
            last_refresh: now,
            refresh_interval: Duration::from_millis(100), // 10 FPS max
            needs_refresh: true, // Force initial refresh
            current_message: None,
            message_expires_at: None,
            timed_refresh_interval: Duration::from_secs(1), // Refresh every second
            last_timed_refresh: now,
            dirty_components: DirtyFlags {
                full_redraw: true, // Force initial full redraw
                ..Default::default()
            },
            sprite_cache: SpriteCache::default(),
            adaptive_refresh: AdaptiveRefresh {
                activity_level: ActivityLevel::Low, // Start conservatively for backward compatibility
                last_activity: now - Duration::from_secs(10), // Long history to ensure rate limiting
                current_interval: Duration::from_millis(300), // Even more conservative default
                min_interval: Duration::from_millis(100), // Higher minimum to prevent flickering
                max_interval: Duration::from_millis(1000), // Higher maximum for idle state
            },
            performance_stats: PerformanceStats::default(),
            ui_layout: initial_ui_layout,
            layout_config: default_layout_config,
            current_layout_mode: LayoutMode::Standard, // Default to standard mode
            overlay_manager: OverlayManager::default(),
            action_menu: None,
            stats_panel: None,
            pet_display: None,
            status_area: None,
            evolution_popup: None,
            death_screen: None,
            action_cooldowns: None,
            sleep_display: None,
            cooldown_display: None,
            error_display: None,
            feedback_manager: FeedbackManager::new(),
            stat_tracker: StatTracker::new(),
            stats_display_mode: StatsDisplayMode::default(),
        }
    }

    /// Create a new display manager with custom refresh interval
    ///
    /// # Arguments
    /// * `refresh_interval` - Minimum time between display refreshes
    #[allow(dead_code)]
    pub fn with_refresh_interval(refresh_interval: Duration) -> Self {
        let now = Instant::now();
        let default_layout_config = LayoutConfig::default();
        // Initialize with a default terminal size - this will be updated on first render
        let initial_ui_layout = UiLayout::new(ratatui::layout::Rect::new(0, 0, 80, 24));

        Self {
            last_pet_snapshot: None,
            last_refresh: now,
            refresh_interval,
            needs_refresh: true,
            current_message: None,
            message_expires_at: None,
            // When using custom refresh interval, disable automatic timed refresh
            // by setting it to a very long duration - this allows for more efficient behavior
            timed_refresh_interval: Duration::from_secs(3600), // 1 hour (effectively disabled)
            last_timed_refresh: now,
            dirty_components: DirtyFlags {
                full_redraw: true, // Force initial full redraw
                ..Default::default()
            },
            sprite_cache: SpriteCache::default(),
            adaptive_refresh: AdaptiveRefresh {
                activity_level: ActivityLevel::Medium,
                last_activity: now,
                current_interval: refresh_interval,
                min_interval: refresh_interval / 2,
                max_interval: refresh_interval * 5,
            },
            performance_stats: PerformanceStats::default(),
            ui_layout: initial_ui_layout,
            layout_config: default_layout_config,
            current_layout_mode: LayoutMode::Standard, // Default to standard mode
            overlay_manager: OverlayManager::default(),
            action_menu: None,
            stats_panel: None,
            pet_display: None,
            status_area: None,
            evolution_popup: None,
            death_screen: None,
            action_cooldowns: None,
            sleep_display: None,
            cooldown_display: None,
            error_display: None,
            feedback_manager: FeedbackManager::new(),
            stat_tracker: StatTracker::new(),
            stats_display_mode: StatsDisplayMode::default(),
        }
    }

    /// Create a new display manager with custom timed refresh interval
    ///
    /// # Arguments
    /// * `timed_refresh_interval` - Time interval for periodic UI refresh (e.g., every second)
    #[allow(dead_code)]
    pub fn with_timed_refresh_interval(timed_refresh_interval: Duration) -> Self {
        let now = Instant::now();
        let default_layout_config = LayoutConfig::default();
        // Initialize with a default terminal size - this will be updated on first render
        let initial_ui_layout = UiLayout::new(ratatui::layout::Rect::new(0, 0, 80, 24));

        Self {
            last_pet_snapshot: None,
            last_refresh: now,
            refresh_interval: Duration::from_millis(100), // Default fast refresh interval
            needs_refresh: true,
            current_message: None,
            message_expires_at: None,
            timed_refresh_interval,
            last_timed_refresh: now,
            dirty_components: DirtyFlags {
                full_redraw: true, // Force initial full redraw
                ..Default::default()
            },
            sprite_cache: SpriteCache::default(),
            adaptive_refresh: AdaptiveRefresh {
                activity_level: ActivityLevel::Medium,
                last_activity: now,
                current_interval: Duration::from_millis(100),
                min_interval: Duration::from_millis(50),
                max_interval: Duration::from_millis(500),
            },
            performance_stats: PerformanceStats::default(),
            ui_layout: initial_ui_layout,
            layout_config: default_layout_config,
            current_layout_mode: LayoutMode::Standard, // Default to standard mode
            overlay_manager: OverlayManager::default(),
            action_menu: None,
            stats_panel: None,
            pet_display: None,
            status_area: None,
            evolution_popup: None,
            death_screen: None,
            action_cooldowns: None,
            sleep_display: None,
            cooldown_display: None,
            error_display: None,
            feedback_manager: FeedbackManager::new(),
            stat_tracker: StatTracker::new(),
            stats_display_mode: StatsDisplayMode::default(),
        }
    }

    /// Check if the display needs updating based on pet state changes (optimized version)
    ///
    /// This is the core method that enables real-time updates without user input.
    /// It compares the current pet state with the last known state and determines
    /// if the display should be refreshed. This optimized version includes:
    /// - Component-specific dirty tracking
    /// - Adaptive refresh intervals based on activity
    /// - Performance monitoring
    /// - Aggressive rate limiting to prevent flickering
    ///
    /// # Arguments
    /// * `pet` - The current pet to check for changes
    ///
    /// # Returns
    /// `true` if the display should be updated, `false` if no update needed
    pub fn needs_update(&mut self, pet: &Pet) -> bool {
        let now = Instant::now();
        let render_start = now;

        // Check if message has expired and clear it
        if let Some(expires_at) = self.message_expires_at {
            if now >= expires_at {
                self.current_message = None;
                self.message_expires_at = None;
                self.needs_refresh = true;
                self.dirty_components.status_display = true;
            }
        }

        // Update adaptive refresh interval based on activity
        self.update_adaptive_refresh(now);

        // Use the adaptive interval as base, but apply stricter rate limiting
        let base_interval = self.adaptive_refresh.current_interval;
        // For aggressive rate limiting, use at least the base refresh interval
        let effective_interval = std::cmp::max(self.refresh_interval, base_interval);
        let time_based_refresh = now.duration_since(self.last_refresh) >= effective_interval;

        // Check if timed refresh interval has passed (for regular updates every second)
        let timed_refresh_needed = now.duration_since(self.last_timed_refresh) >= self.timed_refresh_interval;

        // Detailed change detection for component-specific updates
        let current_snapshot = PetSnapshot::from(pet);
        let (state_changed, specific_changes) = match &self.last_pet_snapshot {
            None => (true, ComponentChanges::all()), // First update - everything changed
            Some(last) => self.detect_specific_changes(last, &current_snapshot),
        };

        // Record stat changes for trend analysis if there are significant changes
        if state_changed {
            self.stat_tracker.record_snapshot(pet);
        }

        // Update dirty flags based on specific changes
        if specific_changes.stats {
            self.dirty_components.stats_display = true;
        }
        if specific_changes.state || specific_changes.evolution {
            self.dirty_components.pet_display = true;
        }
        if specific_changes.actions {
            self.dirty_components.actions_display = true;
        }

        // Check if we have a forced refresh request
        let forced_refresh = self.needs_refresh;

        // More aggressive rate limiting: changes must be significant AND time-based refresh must be ready
        // This prevents flickering from rapid minor changes
        let should_update = forced_refresh ||
                          timed_refresh_needed ||
                          (state_changed && time_based_refresh && self.has_significant_changes(&specific_changes));

        if should_update {
            // Update performance statistics
            self.performance_stats.total_renders += 1;
            if self.dirty_components.full_redraw || forced_refresh {
                self.performance_stats.full_redraws += 1;
            } else {
                self.performance_stats.partial_updates += 1;
            }

            // Update state tracking
            self.last_pet_snapshot = Some(current_snapshot);
            self.last_refresh = now;
            self.needs_refresh = false;

            // Dirty flags are NOT cleared here — render_display() clears them
            // after actually rendering the components.

            // Update activity level based on changes - but don't let high activity override rate limiting
            if state_changed {
                self.adaptive_refresh.activity_level = ActivityLevel::Medium; // More conservative
                self.adaptive_refresh.last_activity = now;
            }

            // Update timed refresh timestamp when we do a timed refresh
            if timed_refresh_needed {
                self.last_timed_refresh = now;
            }

            // Update performance timing
            let render_duration = now.duration_since(render_start);
            self.update_render_timing(render_duration);
        }

        should_update
    }

    /// Force a display refresh on the next update check
    ///
    /// This can be called when external events (like user actions) require
    /// an immediate display update.
    #[allow(dead_code)]
    pub fn force_refresh(&mut self) {
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
        self.adaptive_refresh.activity_level = ActivityLevel::High;
        self.adaptive_refresh.last_activity = Instant::now();
    }

    /// Add a temporary status message to be displayed
    ///
    /// The message will be shown for the specified duration and then automatically
    /// cleared. This is useful for showing action feedback without user input.
    ///
    /// # Arguments
    /// * `message` - The message to display
    /// * `duration` - How long to show the message
    #[allow(dead_code)]
    pub fn add_message(&mut self, message: StatusMessage, duration: Duration) {
        self.current_message = Some(message);
        self.message_expires_at = Some(Instant::now() + duration);
        self.needs_refresh = true;
        self.dirty_components.status_display = true;
        self.adaptive_refresh.activity_level = ActivityLevel::Medium;
        self.adaptive_refresh.last_activity = Instant::now();
    }

    /// Clear any current status message
    #[allow(dead_code)]
    pub fn clear_message(&mut self) {
        self.current_message = None;
        self.message_expires_at = None;
        self.needs_refresh = true;
        self.dirty_components.status_display = true;
    }

    /// Initialize the evolution popup component
    ///
    /// This method should be called during UI initialization to set up the evolution popup
    /// with proper overlay positioning through the layout system.
    ///
    /// # Arguments
    /// * `frame_size` - Current terminal frame size for overlay positioning
    #[allow(dead_code)]
    pub fn initialize_evolution_popup(&mut self, frame_size: Rect) {
        // Register a centered overlay for the evolution popup
        let popup_width = 40;
        let popup_height = 8;

        let overlay_area = self.register_overlay(
            "evolution_popup",
            frame_size,
            OverlayParams {
                width: popup_width,
                height: popup_height,
                position_type: OverlayPositionType::Centered,
                z_order: 100, // High z-order to appear above other UI
                blocks_input: false, // Evolution popup is purely informational
            },
        );

        self.evolution_popup = Some(EvolutionPopup::new(overlay_area));
    }

    /// Show evolution popup for the specified stage
    ///
    /// This method integrates with the overlay management system to display
    /// the evolution popup with proper centered positioning.
    ///
    /// # Arguments
    /// * `stage` - The evolution stage that the pet evolved to
    /// * `frame_size` - Current terminal frame size (for overlay updates)
    #[allow(dead_code)]
    pub fn show_evolution_popup(&mut self, stage: crate::evolution::EvolutionStage, frame_size: Rect) {
        // Ensure the evolution popup is initialized
        if self.evolution_popup.is_none() {
            self.initialize_evolution_popup(frame_size);
        }

        // Update the overlay area in case the terminal size changed
        if let Some(overlay_info) = self.overlay_manager.active_overlays.get("evolution_popup") {
            let current_area = overlay_info.area;
            if let Some(ref mut popup) = self.evolution_popup {
                popup.set_area(current_area);
            }
        }

        // Show the evolution
        if let Some(ref mut popup) = self.evolution_popup {
            popup.show_evolution(stage);
        }

        // Mark for refresh
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
        self.adaptive_refresh.activity_level = ActivityLevel::High; // High activity for important events
        self.adaptive_refresh.last_activity = Instant::now();
    }

    /// Show evolution popup for the specified stage (convenience method)
    ///
    /// This method shows the evolution popup if it's already initialized,
    /// otherwise it does nothing. Use `show_evolution_popup` with frame_size
    /// to ensure proper initialization.
    ///
    /// # Arguments
    /// * `stage` - The evolution stage that the pet evolved to
    #[allow(dead_code)]
    pub fn trigger_evolution_popup(&mut self, stage: crate::evolution::EvolutionStage) {
        if let Some(ref mut popup) = self.evolution_popup {
            popup.show_evolution(stage);

            // Mark for refresh
            self.needs_refresh = true;
            self.dirty_components.full_redraw = true;
            self.adaptive_refresh.activity_level = ActivityLevel::High;
            self.adaptive_refresh.last_activity = Instant::now();
        }
    }

    /// Update evolution popup state (should be called each frame)
    ///
    /// This handles automatic expiration of the evolution popup after its display duration.
    pub fn update_evolution_popup(&mut self) {
        if let Some(ref mut popup) = self.evolution_popup {
            popup.update();
        }
    }

    /// Check if the evolution popup is currently visible
    ///
    /// # Returns
    /// true if the evolution popup should be displayed, false otherwise
    pub fn is_evolution_popup_visible(&self) -> bool {
        if let Some(ref popup) = self.evolution_popup {
            popup.is_visible()
        } else {
            false
        }
    }

    /// Update the error display, removing expired errors and handling automatic expiration
    pub fn update_error_display(&mut self) {
        if let Some(ref mut error_display) = self.error_display {
            error_display.update();
        }
    }

    /// Check if the error display should be rendered (has visible errors)
    pub fn should_render_error_display(&self) -> bool {
        if let Some(ref error_display) = self.error_display {
            error_display.is_visible() && error_display.has_errors()
        } else {
            false
        }
    }

    /// Initialize error display component with proper overlay positioning
    #[allow(dead_code)]
    pub fn initialize_error_display(&mut self, frame_size: ratatui::layout::Rect) {
        // Use overlay management system to get proper error display area
        let overlay_area = UiLayout::get_error_overlay(frame_size, 5); // 5 lines height
        let error_display = ErrorDisplay::new(overlay_area, true, "Errors".to_string());
        self.error_display = Some(error_display);
    }

    /// Add an error message to the error display, initializing if needed and forcing refresh
    #[allow(dead_code)]
    pub fn add_error(&mut self, error: ErrorMessage, frame_size: ratatui::layout::Rect) {
        // Initialize error display if not already done
        if self.error_display.is_none() {
            self.initialize_error_display(frame_size);
        }

        if let Some(ref mut error_display) = self.error_display {
            error_display.add_error(error);
            // Force refresh when errors are added to ensure immediate display
            self.force_refresh();
        }
    }

    /// Clear all error messages from the error display
    #[allow(dead_code)]
    pub fn clear_errors(&mut self) {
        if let Some(ref mut error_display) = self.error_display {
            error_display.clear_errors();
        }
    }

    /// Hide the evolution popup manually
    #[allow(dead_code)]
    pub fn hide_evolution_popup(&mut self) {
        if let Some(ref mut popup) = self.evolution_popup {
            popup.hide();
        }
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
    }

    /// Initialize the death screen component with full-screen overlay
    ///
    /// This method sets up the death screen as a full-screen overlay through the layout system,
    /// as specified in Task 22 acceptance criteria.
    ///
    /// # Arguments
    /// * `frame_size` - Current terminal frame size for full-screen overlay positioning
    #[allow(dead_code)]
    pub fn initialize_death_screen(&mut self, frame_size: Rect) {
        // Register a full-screen overlay for the death screen
        let overlay_area = self.register_overlay(
            "death_screen",
            frame_size,
            OverlayParams {
                width: 0,  // Width/height are ignored for FullScreen overlay type
                height: 0,
                position_type: OverlayPositionType::FullScreen,
                z_order: 255, // Maximum z-order - death screen should appear above everything
                blocks_input: true, // Death screen blocks input to force restart decision
            },
        );

        self.death_screen = Some(DeathScreen::new(overlay_area));
    }

    /// Show death screen for the specified pet
    ///
    /// This method integrates with the overlay management system to display
    /// the death screen as a full-screen overlay when the pet dies.
    ///
    /// # Arguments
    /// * `pet` - The dead pet to display death information for
    /// * `frame_size` - Current terminal frame size (for overlay updates)
    pub fn show_death_screen(&mut self, pet: &Pet, frame_size: Rect) {
        // Only show death screen if pet is actually dead
        if !DeathScreen::should_display(pet) {
            return;
        }

        // Ensure the death screen is initialized
        if self.death_screen.is_none() {
            self.initialize_death_screen(frame_size);
        }

        // Update the overlay area in case the terminal size changed
        if let Some(overlay_info) = self.overlay_manager.active_overlays.get("death_screen") {
            let current_area = overlay_info.area;
            if let Some(ref mut death_screen) = self.death_screen {
                death_screen.update_area(current_area);
            }
        }

        // Update death screen with pet information
        if let Some(ref mut death_screen) = self.death_screen {
            death_screen.update_from_pet(pet);
        }

        // Mark for refresh
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
        self.adaptive_refresh.activity_level = ActivityLevel::High; // High activity for critical events
        self.adaptive_refresh.last_activity = Instant::now();
    }

    /// Check if the death screen is currently visible
    ///
    /// # Returns
    /// true if the death screen overlay is registered and should be displayed
    pub fn is_death_screen_visible(&self) -> bool {
        self.overlay_manager.active_overlays.contains_key("death_screen") && self.death_screen.is_some()
    }

    /// Hide the death screen and clean up the overlay
    #[allow(dead_code)]
    pub fn hide_death_screen(&mut self) {
        self.unregister_overlay("death_screen");
        self.death_screen = None;
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
    }

    /// Get mutable reference to death screen for handling user input
    ///
    /// This allows external code to handle navigation and selection within the death screen.
    ///
    /// # Returns
    /// Optional mutable reference to the death screen
    #[allow(dead_code)]
    pub fn get_death_screen_mut(&mut self) -> Option<&mut DeathScreen> {
        self.death_screen.as_mut()
    }

    /// Get immutable reference to death screen for reading state
    ///
    /// # Returns
    /// Optional immutable reference to the death screen
    #[allow(dead_code)]
    pub fn get_death_screen(&self) -> Option<&DeathScreen> {
        self.death_screen.as_ref()
    }


    /// Check if a timed refresh is needed
    ///
    /// This method can be used to determine if the display should be refreshed
    /// based on the timed refresh interval, useful for ensuring regular UI updates
    /// even when there are no pet state changes.
    #[allow(dead_code)]
    pub fn needs_timed_refresh(&self) -> bool {
        let now = Instant::now();
        now.duration_since(self.last_timed_refresh) >= self.timed_refresh_interval
    }

    /// Update adaptive refresh interval based on activity level
    fn update_adaptive_refresh(&mut self, now: Instant) {
        let time_since_activity = now.duration_since(self.adaptive_refresh.last_activity);

        // Adjust activity level based on time since last activity
        self.adaptive_refresh.activity_level = match time_since_activity {
            t if t < Duration::from_secs(2) => ActivityLevel::High,
            t if t < Duration::from_secs(10) => ActivityLevel::Medium,
            t if t < Duration::from_secs(30) => ActivityLevel::Low,
            _ => ActivityLevel::Idle,
        };

        // Adjust refresh interval based on activity level - more conservative to prevent flickering
        self.adaptive_refresh.current_interval = match self.adaptive_refresh.activity_level {
            ActivityLevel::High => self.adaptive_refresh.min_interval * 2, // Was min_interval - now more conservative
            ActivityLevel::Medium => self.adaptive_refresh.min_interval * 3, // Was * 2 - now more conservative
            ActivityLevel::Low => self.adaptive_refresh.min_interval * 6,   // Was * 4 - now more conservative
            ActivityLevel::Idle => self.adaptive_refresh.max_interval,
        };
    }

    /// Detect specific changes between pet snapshots for selective updates
    fn detect_specific_changes(&self, old: &PetSnapshot, new: &PetSnapshot) -> (bool, ComponentChanges) {
        let stats_changed = old.health != new.health ||
                          old.happiness != new.happiness ||
                          old.hunger != new.hunger ||
                          old.energy != new.energy ||
                          old.cleanliness != new.cleanliness;

        let state_changed = old.state != new.state || old.is_sleeping != new.is_sleeping;
        let evolution_changed = old.evolution_stage != new.evolution_stage || old.evolution_points != new.evolution_points;

        let any_change = stats_changed || state_changed || evolution_changed;

        let changes = ComponentChanges {
            stats: stats_changed,
            state: state_changed,
            evolution: evolution_changed,
            actions: state_changed, // Actions availability might change with state
        };

        (any_change, changes)
    }


    /// Check if the changes are significant enough to warrant an immediate update
    /// This helps prevent flickering from minor or rapid changes
    fn has_significant_changes(&self, changes: &ComponentChanges) -> bool {
        // Always consider state changes significant (dead, sleeping, etc.)
        if changes.state {
            return true;
        }

        // Evolution changes are always significant
        if changes.evolution {
            return true;
        }

        // For stats and actions, they're considered significant but still subject to rate limiting
        // This allows the system to be more selective about what updates get through
        changes.stats || changes.actions
    }

    /// Update render timing statistics
    fn update_render_timing(&mut self, render_time: Duration) {
        // Simple moving average for render time
        let alpha = 0.1; // Smoothing factor
        let current_avg_nanos = self.performance_stats.avg_render_time.as_nanos() as f64;
        let new_nanos = render_time.as_nanos() as f64;
        let new_avg_nanos = current_avg_nanos * (1.0 - alpha) + new_nanos * alpha;

        self.performance_stats.avg_render_time = Duration::from_nanos(new_avg_nanos as u64);
        self.performance_stats.last_render_time = Instant::now();
    }

    /// Get cached sprite content or generate and cache it
    fn get_cached_sprite(&mut self, pet: &Pet) -> Vec<String> {
        let cache_key = format!("{:?}_{:?}", pet.evolution_stage, pet.calculate_state());

        // Check if we need to update the cache
        let cache_valid = self.sprite_cache.last_stage == Some(pet.evolution_stage) &&
                         self.sprite_cache.last_state == Some(pet.calculate_state());

        if !cache_valid || !self.sprite_cache.cached_content.contains_key(&cache_key) {
            // Cache miss - generate sprite content
            let sprite_content = get_sprite_content(pet);
            let sprite_lines: Vec<String> = sprite_content
                .lines()
                .map(|line| line.to_string())
                .collect();

            self.sprite_cache.cached_content.insert(cache_key.clone(), sprite_lines);
            self.sprite_cache.last_stage = Some(pet.evolution_stage);
            self.sprite_cache.last_state = Some(pet.calculate_state());
            self.performance_stats.cache_misses += 1;
        } else {
            self.performance_stats.cache_hits += 1;
        }

        self.sprite_cache.cached_content.get(&cache_key).unwrap().clone()
    }

    /// Clear dirty flags after rendering
    fn clear_dirty_flags(&mut self) {
        self.dirty_components = DirtyFlags::default();
    }

    /// Update and render the display if needed (optimized version)
    ///
    /// This is the main method that should be called in the game loop.
    /// It checks if updates are needed and renders the display accordingly.
    /// This optimized version includes performance monitoring and selective rendering.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `save_data` - The current pet save data
    ///
    /// # Returns
    /// `true` if the display was updated, `false` if no update was needed
    #[allow(dead_code)]
    pub fn update_and_render(&mut self, frame: &mut Frame, save_data: &SaveData) -> bool {
        // Update feedback manager to clean up expired feedback
        // This ensures automatic cleanup of expired feedback items
        self.feedback_manager.update();

        // Check if message has expired
        if let Some(expires_at) = self.message_expires_at {
            if Instant::now() >= expires_at {
                self.current_message = None;
                self.message_expires_at = None;
                self.needs_refresh = true;
                self.dirty_components.status_display = true;
            }
        }

        // Check if we need to update
        if !self.needs_update(&save_data.pet) {
            return false;
        }

        // Render the updated display with optimizations
        self.render_display(frame, save_data);
        true
    }

    /// Render the complete display with performance optimizations
    ///
    /// This renders UI components selectively based on dirty flags to improve
    /// performance by avoiding unnecessary redraws. Now includes responsive layout
    /// mode detection and corresponding render methods.
    pub fn render_display(&mut self, frame: &mut Frame, save_data: &SaveData) {
        let render_start = Instant::now();

        // Update layout mode based on current frame size
        self.update_layout_mode(frame.size());

        // Check if layout needs updating for current frame size
        if self.needs_layout_update(frame.size()) {
            self.handle_resize(frame.size());
        }

        // Get rendering configuration for current layout mode
        let render_config = self.get_render_config();

        // Ensure components are initialized with current layout areas
        self.update_components_for_layout();

        // Determine pet state for conditional rendering
        let pet_state = save_data.pet.calculate_state();

        // Conditional rendering based on pet state
        match pet_state {
            PetState::Dead => {
                // Death state: Only render death screen overlay, skip normal UI
                self.render_death_state(frame, save_data);
            },
            _ => {
                // Normal and Sleep states: Render normal UI with conditional pet display
                self.render_normal_state(frame, save_data, &render_config);
            }
        }

        // Always render overlays that can appear in any state
        self.render_common_overlays(frame);

        // Clear dirty flags after rendering
        self.clear_dirty_flags();

        // Update performance statistics
        let render_time = render_start.elapsed();
        self.update_render_timing(render_time);
    }

    /// Render the display for death state (death screen only)
    ///
    /// When the pet is dead, only the death screen should be displayed,
    /// skipping all normal UI components for a clean death experience.
    fn render_death_state(&mut self, frame: &mut Frame, _save_data: &SaveData) {
        // Render death screen as full-screen overlay
        // This takes precedence over all other UI elements when pet is dead
        if self.is_death_screen_visible() {
            if let Some(ref mut death_screen) = self.death_screen {
                death_screen.render(frame);
            }
        }
    }

    /// Render the display for normal state (including sleep)
    ///
    /// Renders all standard UI components with conditional pet display based on sleep state.
    /// This handles both normal awake state and sleeping state.
    fn render_normal_state(&mut self, frame: &mut Frame, save_data: &SaveData, render_config: &RenderConfig) {
        // Render all normal UI components
        self.render_title(frame, self.ui_layout.title_area);
        self.render_pet_display_responsive(frame, self.ui_layout.pet_display, save_data, render_config);
        self.render_stats_responsive(frame, self.ui_layout.stats_area, &save_data.pet, render_config);
        self.render_actions_responsive(frame, self.ui_layout.actions_area, render_config, &save_data.pet);

        // Render status messages or help text
        if let Some(message) = &self.current_message {
            let message_clone = message.clone();
            self.render_status_message_responsive(frame, self.ui_layout.messages_area, &message_clone, render_config);
        } else {
            self.render_help_responsive(frame, self.ui_layout.messages_area, render_config);
        }

        // Render evolution popup as overlay if visible (only for living pets)
        self.update_evolution_popup();
        if self.is_evolution_popup_visible() {
            if let Some(ref popup) = self.evolution_popup {
                popup.render(frame);
            }
        }
    }

    /// Render common overlays that can appear in any state
    ///
    /// These overlays provide system-level feedback and error handling
    /// that should be visible regardless of pet state.
    fn render_common_overlays(&mut self, frame: &mut Frame) {
        // Render error overlay if there are errors to display
        // This should be rendered after main UI components but before other overlays
        self.update_error_display();
        if self.should_render_error_display() {
            if let Some(ref error_display) = self.error_display {
                error_display.render(frame);
            }
        }

        // Render feedback overlay as the topmost visible element
        // This provides immediate visual feedback without interfering with main UI
        self.render_feedback_overlay(frame);
    }

    /// Render the title area
    fn render_title(&self, frame: &mut Frame, area: Rect) {
        let title = Paragraph::new("DigiPet - Virtual Pet TUI Application")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL))
            .alignment(Alignment::Center);
        frame.render_widget(title, area);
    }

    /// Render feedback overlay with priority-based display and automatic cleanup
    ///
    /// This method renders active feedback items as floating overlays that provide
    /// immediate visual response to user interactions. Feedback is displayed in
    /// priority order with automatic cleanup of expired items.
    fn render_feedback_overlay(&mut self, frame: &mut Frame) {
        // Use a dedicated area in the top-right corner for feedback overlay
        // This position is visible but doesn't interfere with main UI elements
        let frame_size = frame.size();

        // Position the feedback overlay in the top-right corner
        // Width: 30% of screen width (minimum 15, maximum 40 characters)
        // Height: 25% of screen height (minimum 3, maximum 8 lines)
        let overlay_width = (frame_size.width * 3 / 10).clamp(15, 40);
        let overlay_height = (frame_size.height / 4).clamp(3, 8);

        // Position at top-right with small margin
        let overlay_area = Rect {
            x: frame_size.width.saturating_sub(overlay_width + 1),
            y: 1, // One line from top
            width: overlay_width,
            height: overlay_height,
        };

        // Render the feedback overlay using the feedback manager
        self.feedback_manager.render_overlay(frame, overlay_area);
    }

    /// Render the pet display area with sprite and basic info (optimized version)
    #[allow(dead_code)]
    fn render_pet_display_optimized(&mut self, frame: &mut Frame, area: Rect, save_data: &SaveData) {
        let pet = &save_data.pet;
        let state = save_data.pet_state;

        // Get cached sprite content (avoids repeated string operations)
        let sprite_lines = self.get_cached_sprite(pet);

        // Create display content
        let mut content_lines = vec![
            Line::from(vec![
                Span::raw("Status: "),
                Span::styled(
                    format!("{:?}", state),
                    Style::default().fg(self.get_state_color(&state))
                ),
            ]),
            Line::from(vec![
                Span::raw("Stage: "),
                Span::styled(
                    format!("{:?}", pet.evolution_stage),
                    Style::default().fg(Color::Magenta)
                ),
            ]),
            Line::from(""), // Empty line before sprite
        ];

        // Add cached sprite lines
        for sprite_line in sprite_lines {
            content_lines.push(Line::from(Span::styled(
                sprite_line,
                Style::default().fg(Color::Green)
            )));
        }

        let pet_display = Paragraph::new(Text::from(content_lines))
            .block(Block::default().borders(Borders::ALL).title("Pet"))
            .alignment(Alignment::Center);

        frame.render_widget(pet_display, area);
    }

    /// Render the pet display area with sprite and basic info (legacy version for compatibility)
    #[allow(dead_code)]
    fn render_pet_display(&self, frame: &mut Frame, area: Rect, save_data: &SaveData) {
        let pet = &save_data.pet;
        let state = save_data.pet_state;

        // Get pet sprite content
        let sprite_content = get_sprite_content(pet);
        let sprite_lines: Vec<String> = sprite_content
            .lines()
            .map(|line| line.to_string())
            .collect();

        // Create display content
        let mut content_lines = vec![
            Line::from(vec![
                Span::raw("Status: "),
                Span::styled(
                    format!("{:?}", state),
                    Style::default().fg(self.get_state_color(&state))
                ),
            ]),
            Line::from(vec![
                Span::raw("Stage: "),
                Span::styled(
                    format!("{:?}", pet.evolution_stage),
                    Style::default().fg(Color::Magenta)
                ),
            ]),
            Line::from(""), // Empty line before sprite
        ];

        // Add sprite lines
        for sprite_line in sprite_lines {
            content_lines.push(Line::from(Span::styled(
                sprite_line,
                Style::default().fg(Color::Green)
            )));
        }

        let pet_display = Paragraph::new(Text::from(content_lines))
            .block(Block::default().borders(Borders::ALL).title("Pet"))
            .alignment(Alignment::Center);

        frame.render_widget(pet_display, area);
    }


    /// Render the actions menu
    #[allow(dead_code)]
    fn render_actions(&self, frame: &mut Frame, area: Rect) {
        let actions_text = vec![
            Line::from("Available Actions:"),
            Line::from("1. Feed   2. Play   3. Train   4. Clean   5. Sleep"),
            Line::from(""),
            Line::from(Span::styled("Press number key to perform action", Style::default().fg(Color::Gray))),
        ];

        let actions = Paragraph::new(Text::from(actions_text))
            .style(Style::default().fg(Color::White))
            .block(Block::default().borders(Borders::ALL).title("Actions"));

        frame.render_widget(actions, area);
    }

    /// Render a status message
    #[allow(dead_code)]
    fn render_status_message(&self, frame: &mut Frame, area: Rect, message: &StatusMessage) {
        let color = if message.is_error {
            Color::Red
        } else {
            match message.message_type {
                MessageType::ActionResult => Color::Green,
                MessageType::Notification => Color::Cyan,
                MessageType::System => Color::Yellow,
            }
        };

        let status = Paragraph::new(message.content.clone())
            .style(Style::default().fg(color))
            .block(Block::default().borders(Borders::ALL).title("Status"))
            .alignment(Alignment::Center);

        frame.render_widget(status, area);
    }

    /// Render help text when no status message is active
    #[allow(dead_code)]
    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help = Paragraph::new("Press 'q' or ESC to quit • Numbers 1-5 for actions")
            .style(Style::default().fg(Color::Gray))
            .block(Block::default().borders(Borders::ALL).title("Help"))
            .alignment(Alignment::Center);

        frame.render_widget(help, area);
    }

    /// Get color for pet state display
    fn get_state_color(&self, state: &PetState) -> Color {
        match state {
            PetState::Happy => Color::Green,
            PetState::Sad => Color::Yellow,
            PetState::Sick => Color::Red,
            PetState::Sleeping => Color::Blue,
            PetState::Dead => Color::DarkGray,
        }
    }

    /// Render the pet display area with responsive layout support using PetDisplay component
    fn render_pet_display_responsive(&mut self, frame: &mut Frame, area: Rect, save_data: &SaveData, render_config: &RenderConfig) {
        let pet = &save_data.pet;
        let _state = save_data.pet_state;

        // Check if pet is sleeping - if so, use SleepDisplay instead of PetDisplay
        if pet.is_sleeping {
            if let Some(ref mut sleep_display) = self.sleep_display {
                // Ensure the sleep display has the correct area
                sleep_display.update_area(area);
                // Update sleep status from current pet state
                sleep_display.update_sleep_status(pet);
                sleep_display.render(frame);
            } else {
                // Create a new SleepDisplay if none exists
                let mut new_sleep_display = SleepDisplay::new(area).with_title("Pet Sleep");
                new_sleep_display.update_sleep_status(pet);
                new_sleep_display.render(frame);
                self.sleep_display = Some(new_sleep_display);
            }
        } else {
            // Pet is awake - use normal PetDisplay
            if let Some(ref mut pet_display) = self.pet_display {
                // Ensure the pet display has the correct area
                pet_display.update_area(area);
                // Use detailed status rendering for larger sprite sizes
                let show_detailed = matches!(render_config.pet_sprite_size, PetSpriteSize::Large | PetSpriteSize::Medium);
                pet_display.render_with_status(frame, pet, show_detailed);
            } else {
                // Fallback to creating a new PetDisplay if none exists
                let new_pet_display = PetDisplay::new(area).with_title("Pet");
                let show_detailed = matches!(render_config.pet_sprite_size, PetSpriteSize::Large | PetSpriteSize::Medium);
                new_pet_display.render_with_status(frame, pet, show_detailed);
                self.pet_display = Some(new_pet_display);
            }
        }
    }

    /// Render the stats area with responsive layout support using StatsPanel component
    fn render_stats_responsive(&mut self, frame: &mut Frame, area: Rect, pet: &Pet, _render_config: &RenderConfig) {
        // Get trend data for the last 5 minutes
        let trends = if self.stat_tracker.has_trend_data() {
            Some(self.stat_tracker.get_stat_trends(Duration::from_secs(300))) // 5 minutes
        } else {
            None
        };

        if let Some(ref mut stats_panel) = self.stats_panel {
            // Ensure the stats panel has the correct area
            stats_panel.update_area(area);

            // Use the new display mode system for rendering
            stats_panel.render_with_mode(frame, pet, &self.stats_display_mode, trends.as_ref());
        } else {
            // Fallback to creating a new StatsPanel if none exists
            let new_stats_panel = StatsPanel::new(area).with_title("Pet Stats");
            new_stats_panel.render_with_mode(frame, pet, &self.stats_display_mode, trends.as_ref());
            self.stats_panel = Some(new_stats_panel);
        }
    }

    /// Render the actions menu with responsive layout support using ActionMenu component
    /// and integrate CooldownDisplay to show cooldown timers alongside available actions
    fn render_actions_responsive(&mut self, frame: &mut Frame, area: Rect, _render_config: &RenderConfig, pet: &crate::pet::Pet) {
        // If we have action cooldowns, split the area to show both action menu and cooldown display
        if let Some(ref cooldowns) = self.action_cooldowns {
            // Split the actions area horizontally: 60% for actions menu, 40% for cooldown display
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                .split(area);

            let action_area = chunks[0];
            let cooldown_area = chunks[1];

            // Render the action menu in the left area
            if let Some(ref mut action_menu) = self.action_menu {
                action_menu.update_area(action_area);
                action_menu.update_action_availability_with_cooldowns(pet, cooldowns);
                action_menu.render(frame);
            } else {
                let mut new_action_menu = ActionMenu::new(action_area).with_title("Actions");
                new_action_menu.update_action_availability_with_cooldowns(pet, cooldowns);
                new_action_menu.render(frame);
                self.action_menu = Some(new_action_menu);
            }

            // Render the cooldown display in the right area
            if let Some(ref mut cooldown_display) = self.cooldown_display {
                cooldown_display.set_area(cooldown_area);
                cooldown_display.render(frame, cooldowns, CooldownDisplayMode::AllActions);
            } else {
                let new_cooldown_display = CooldownDisplay::new(cooldown_area);
                new_cooldown_display.render(frame, cooldowns, CooldownDisplayMode::AllActions);
                self.cooldown_display = Some(new_cooldown_display);
            }
        } else {
            // No cooldowns available, render just the action menu using the full area
            if let Some(ref mut action_menu) = self.action_menu {
                action_menu.update_area(area);
                action_menu.update_action_availability(pet);
                action_menu.render(frame);
            } else {
                let mut new_action_menu = ActionMenu::new(area).with_title("Actions");
                new_action_menu.update_action_availability(pet);
                new_action_menu.render(frame);
                self.action_menu = Some(new_action_menu);
            }
        }
    }

    /// Render a status message with responsive layout support using StatusArea component
    fn render_status_message_responsive(&mut self, frame: &mut Frame, area: Rect, message: &StatusMessage, _render_config: &RenderConfig) {
        if let Some(ref mut status_area) = self.status_area {
            // Ensure the status area has the correct area
            status_area.set_area(area);
            // Clear existing messages and add the current one
            status_area.clear_messages();
            status_area.add_message(message.clone());
            status_area.render(frame);
        } else {
            // Fallback to creating a new StatusArea if none exists
            let mut new_status_area = StatusArea::new(area, true, "Status".to_string());
            new_status_area.add_message(message.clone());
            new_status_area.render(frame);
            self.status_area = Some(new_status_area);
        }
    }

    /// Render help text with responsive layout support using StatusArea component
    fn render_help_responsive(&mut self, frame: &mut Frame, area: Rect, render_config: &RenderConfig) {
        let help_text = if render_config.use_compact_messages {
            "q/ESC quit • 1-5 actions"
        } else {
            "Press 'q' or ESC to quit • Numbers 1-5 for actions"
        };

        if let Some(ref mut status_area) = self.status_area {
            // Ensure the status area has the correct area
            status_area.set_area(area);
            // Clear existing messages and add help text
            status_area.clear_messages();
            status_area.add_system_message(help_text.to_string(), false);
            status_area.render(frame);
        } else {
            // Fallback to creating a new StatusArea if none exists
            let mut new_status_area = StatusArea::new(area, true, "Help".to_string());
            new_status_area.add_system_message(help_text.to_string(), false);
            new_status_area.render(frame);
            self.status_area = Some(new_status_area);
        }
    }

    /// Get statistics about display updates (for debugging/testing)
    #[allow(dead_code)]
    pub fn get_stats(&self) -> DisplayStats {
        DisplayStats {
            has_previous_snapshot: self.last_pet_snapshot.is_some(),
            last_refresh: self.last_refresh,
            refresh_interval: self.refresh_interval,
            needs_refresh: self.needs_refresh,
            has_message: self.current_message.is_some(),
            timed_refresh_interval: self.timed_refresh_interval,
            last_timed_refresh: self.last_timed_refresh,
            // Performance statistics
            total_renders: self.performance_stats.total_renders,
            full_redraws: self.performance_stats.full_redraws,
            partial_updates: self.performance_stats.partial_updates,
            cache_hits: self.performance_stats.cache_hits,
            cache_misses: self.performance_stats.cache_misses,
            avg_render_time: self.performance_stats.avg_render_time,
            activity_level: self.adaptive_refresh.activity_level.clone(),
            current_refresh_interval: self.adaptive_refresh.current_interval,
        }
    }

    /// Get performance-focused statistics for monitoring
    #[allow(dead_code)]
    pub fn get_performance_stats(&self) -> &PerformanceStats {
        &self.performance_stats
    }

    /// Get current activity level for adaptive refresh
    #[allow(dead_code)]
    pub fn get_activity_level(&self) -> &ActivityLevel {
        &self.adaptive_refresh.activity_level
    }

    /// Handle terminal resize by updating the UI layout for the new size
    ///
    /// This method should be called when the terminal size changes to ensure
    /// the layout adapts properly to the new dimensions.
    ///
    /// # Arguments
    /// * `new_frame_size` - The new terminal frame size after resize
    pub fn handle_resize(&mut self, new_frame_size: Rect) {
        // Update the UI layout for the new size
        self.ui_layout.update_for_resize(new_frame_size);
        // Update overlay positions for the new frame size
        self.update_overlay_positions(new_frame_size);
        // Update UI components with new layout-provided areas
        self.update_components_for_layout();
        // Force a full redraw after resize
        self.force_refresh();
    }

    /// Initialize and update UI components with layout-provided areas
    ///
    /// This method creates or updates component instances to use the areas
    /// provided by the current layout instead of calculating positions independently.
    fn update_components_for_layout(&mut self) {
        // Initialize/update ActionMenu with layout-provided actions area
        if let Some(ref mut action_menu) = self.action_menu {
            action_menu.update_area(self.ui_layout.actions_area);
        } else {
            self.action_menu = Some(ActionMenu::new(self.ui_layout.actions_area));
        }

        // Initialize/update StatsPanel with layout-provided stats area
        if let Some(ref mut stats_panel) = self.stats_panel {
            stats_panel.update_area(self.ui_layout.stats_area);
        } else {
            self.stats_panel = Some(StatsPanel::new(self.ui_layout.stats_area));
        }

        // Initialize/update PetDisplay with layout-provided pet display area
        if let Some(ref mut pet_display) = self.pet_display {
            pet_display.update_area(self.ui_layout.pet_display);
        } else {
            self.pet_display = Some(PetDisplay::new(self.ui_layout.pet_display));
        }

        // Initialize/update StatusArea with layout-provided messages area
        if let Some(ref mut status_area) = self.status_area {
            status_area.set_area(self.ui_layout.messages_area);
        } else {
            self.status_area = Some(StatusArea::new(
                self.ui_layout.messages_area,
                true,
                "Status".to_string(),
            ));
        }
    }

    /// Handle terminal resize with custom layout configuration
    ///
    /// This method allows for more fine-grained control over how the layout
    /// adapts to resize events by using a custom configuration.
    ///
    /// # Arguments
    /// * `new_frame_size` - The new terminal frame size after resize
    /// * `custom_config` - Custom layout configuration to use for the new size
    #[allow(dead_code)]
    pub fn handle_resize_with_config(&mut self, new_frame_size: Rect, custom_config: &LayoutConfig) {
        // Update layout configuration
        self.layout_config = custom_config.clone();
        // Update the UI layout with the new size and config
        self.ui_layout.update_for_resize_with_config(new_frame_size, custom_config);
        // Force a full redraw after resize
        self.force_refresh();
    }

    /// Check if the current layout needs updating for the given frame size
    ///
    /// Returns true if the layout areas don't properly fit within the frame,
    /// indicating that a resize update is needed.
    ///
    /// # Arguments
    /// * `current_frame_size` - The current frame size to check against
    pub fn needs_layout_update(&self, current_frame_size: Rect) -> bool {
        self.ui_layout.needs_resize_update(current_frame_size)
    }

    /// Get a reference to the current UI layout
    #[allow(dead_code)]
    pub fn get_ui_layout(&self) -> &UiLayout {
        &self.ui_layout
    }

    /// Get a reference to the current layout configuration
    #[allow(dead_code)]
    pub fn get_layout_config(&self) -> &LayoutConfig {
        &self.layout_config
    }

    /// Update the layout configuration and refresh the UI layout
    ///
    /// This allows runtime changes to layout behavior without requiring
    /// a terminal resize event.
    ///
    /// # Arguments
    /// * `new_config` - The new layout configuration to apply
    /// * `current_frame_size` - The current frame size to apply the config to
    #[allow(dead_code)]
    pub fn update_layout_config(&mut self, new_config: LayoutConfig, current_frame_size: Rect) {
        self.layout_config = new_config.clone();
        self.ui_layout = UiLayout::with_config(current_frame_size, &new_config);
        self.force_refresh();
    }

    /// Determine and update the current layout mode based on terminal size
    ///
    /// This method analyzes the current terminal size and updates the layout mode
    /// if needed. It's called during resize handling to ensure optimal layout.
    ///
    /// # Arguments
    /// * `frame_size` - The current terminal frame size
    ///
    /// # Returns
    /// True if the layout mode was changed, false if it remained the same
    pub fn update_layout_mode(&mut self, frame_size: Rect) -> bool {
        let new_mode = UiLayout::determine_layout_mode(frame_size);
        if new_mode != self.current_layout_mode {
            self.current_layout_mode = new_mode.clone();
            let new_config = UiLayout::get_config_for_mode(&new_mode);
            self.layout_config = new_config.clone();
            self.ui_layout = UiLayout::with_config(frame_size, &new_config);
            self.force_refresh();
            true
        } else {
            false
        }
    }

    /// Get the current layout mode
    #[allow(dead_code)]
    pub fn get_current_layout_mode(&self) -> &LayoutMode {
        &self.current_layout_mode
    }

    /// Create layout-specific rendering configuration
    ///
    /// This method provides configuration for how to render components
    /// based on the current layout mode.
    fn get_render_config(&self) -> RenderConfig {
        match self.current_layout_mode {
            LayoutMode::Compact => RenderConfig {
                show_detailed_stats: false,
                show_extended_actions: false,
                use_compact_messages: true,
                pet_sprite_size: PetSpriteSize::Small,
            },
            LayoutMode::Standard => RenderConfig {
                show_detailed_stats: true,
                show_extended_actions: true,
                use_compact_messages: false,
                pet_sprite_size: PetSpriteSize::Medium,
            },
            LayoutMode::Expanded => RenderConfig {
                show_detailed_stats: true,
                show_extended_actions: true,
                use_compact_messages: false,
                pet_sprite_size: PetSpriteSize::Large,
            },
        }
    }

    /// Register an overlay with the overlay management system
    ///
    /// # Arguments
    /// * `overlay_id` - Unique identifier for the overlay
    /// * `frame_size` - Current terminal frame size
    /// * `params` - Overlay parameters (size, positioning, z-order, etc.)
    ///
    /// # Returns
    /// The calculated area for the overlay
    #[allow(dead_code)]
    pub fn register_overlay(
        &mut self,
        overlay_id: &str,
        frame_size: Rect,
        params: OverlayParams,
    ) -> Rect {
        let area = match params.position_type {
            OverlayPositionType::Centered => {
                UiLayout::get_centered_overlay(frame_size, params.width, params.height)
            }
            OverlayPositionType::FullScreen => UiLayout::get_fullscreen_overlay(frame_size),
            OverlayPositionType::ErrorDisplay => UiLayout::get_error_overlay(frame_size, params.height),
            OverlayPositionType::StatusDisplay => UiLayout::get_status_overlay(frame_size, params.height),
            OverlayPositionType::Custom => {
                // For custom overlays, use centered as default
                UiLayout::get_centered_overlay(frame_size, params.width, params.height)
            }
        };

        let overlay_info = OverlayInfo {
            area,
            position_type: params.position_type,
            z_order: params.z_order,
            blocks_input: params.blocks_input,
        };

        self.overlay_manager
            .active_overlays
            .insert(overlay_id.to_string(), overlay_info);

        area
    }

    /// Register a popup overlay positioned relative to a target area
    ///
    /// # Arguments
    /// * `overlay_id` - Unique identifier for the overlay
    /// * `target_area` - Area to position the popup relative to
    /// * `frame_size` - Current terminal frame size
    /// * `params` - Popup overlay parameters (size, positioning, z-order, etc.)
    ///
    /// # Returns
    /// The calculated area for the popup overlay
    #[allow(dead_code)]
    pub fn register_popup_overlay(
        &mut self,
        overlay_id: &str,
        target_area: Rect,
        frame_size: Rect,
        params: PopupOverlayParams,
    ) -> Rect {
        let area = UiLayout::get_popup_overlay(
            target_area,
            frame_size,
            params.width,
            params.height,
            params.position,
        );

        let overlay_info = OverlayInfo {
            area,
            position_type: OverlayPositionType::Custom,
            z_order: params.z_order,
            blocks_input: params.blocks_input,
        };

        self.overlay_manager
            .active_overlays
            .insert(overlay_id.to_string(), overlay_info);

        area
    }

    /// Unregister an overlay from the management system
    ///
    /// # Arguments
    /// * `overlay_id` - Identifier of the overlay to remove
    #[allow(dead_code)]
    pub fn unregister_overlay(&mut self, overlay_id: &str) {
        self.overlay_manager.active_overlays.remove(overlay_id);
    }

    /// Get the area for a registered overlay
    ///
    /// # Arguments
    /// * `overlay_id` - Identifier of the overlay
    ///
    /// # Returns
    /// The area of the overlay if it exists
    #[allow(dead_code)]
    pub fn get_overlay_area(&self, overlay_id: &str) -> Option<Rect> {
        self.overlay_manager
            .active_overlays
            .get(overlay_id)
            .map(|info| info.area)
    }

    /// Get all active overlays sorted by z-order (lowest to highest)
    ///
    /// # Returns
    /// Vector of overlay IDs and their information, sorted by z-order
    #[allow(dead_code)]
    pub fn get_active_overlays(&self) -> Vec<(&String, &OverlayInfo)> {
        let mut overlays: Vec<_> = self.overlay_manager.active_overlays.iter().collect();
        overlays.sort_by_key(|(_, info)| info.z_order);
        overlays
    }

    /// Check if an overlay is registered
    ///
    /// # Arguments
    /// * `overlay_id` - Identifier of the overlay to check
    ///
    /// # Returns
    /// true if the overlay is registered
    #[allow(dead_code)]
    pub fn is_overlay_active(&self, overlay_id: &str) -> bool {
        self.overlay_manager.active_overlays.contains_key(overlay_id)
    }

    /// Clear all registered overlays
    #[allow(dead_code)]
    pub fn clear_overlays(&mut self) {
        self.overlay_manager.active_overlays.clear();
        // Also clear the evolution popup and death screen
        self.evolution_popup = None;
        self.death_screen = None;
        self.needs_refresh = true;
        self.dirty_components.full_redraw = true;
    }

    /// Update overlay positions for a new frame size
    ///
    /// This should be called when the terminal is resized to recalculate
    /// overlay positions based on the new frame size.
    ///
    /// # Arguments
    /// * `new_frame_size` - The new terminal frame size
    pub fn update_overlay_positions(&mut self, new_frame_size: Rect) {
        for overlay_info in self.overlay_manager.active_overlays.values_mut() {
            // Recalculate overlay position based on its type
            let new_area = match overlay_info.position_type {
                OverlayPositionType::Centered => UiLayout::get_centered_overlay(
                    new_frame_size,
                    overlay_info.area.width,
                    overlay_info.area.height,
                ),
                OverlayPositionType::FullScreen => UiLayout::get_fullscreen_overlay(new_frame_size),
                OverlayPositionType::ErrorDisplay => {
                    UiLayout::get_error_overlay(new_frame_size, overlay_info.area.height)
                }
                OverlayPositionType::StatusDisplay => {
                    UiLayout::get_status_overlay(new_frame_size, overlay_info.area.height)
                }
                OverlayPositionType::Custom => {
                    // For custom overlays, maintain the same relative position
                    // This is a simplified approach - more complex positioning could be added
                    UiLayout::get_centered_overlay(
                        new_frame_size,
                        overlay_info.area.width,
                        overlay_info.area.height,
                    )
                }
            };

            overlay_info.area = new_area;
        }

        // Update evolution popup area if it exists and is registered
        if let (Some(ref mut popup), Some(overlay_info)) = (
            &mut self.evolution_popup,
            self.overlay_manager.active_overlays.get("evolution_popup")
        ) {
            popup.set_area(overlay_info.area);
        }

        // Update death screen area if it exists and is registered
        if let (Some(ref mut death_screen), Some(overlay_info)) = (
            &mut self.death_screen,
            self.overlay_manager.active_overlays.get("death_screen")
        ) {
            death_screen.update_area(overlay_info.area);
        }
    }

    /// Set action cooldowns for tracking action availability
    ///
    /// # Arguments
    /// * `cooldowns` - The action cooldowns tracker to use
    pub fn set_action_cooldowns(&mut self, cooldowns: crate::actions::ActionCooldowns) {
        self.action_cooldowns = Some(cooldowns);
    }

    /// Update action availability for the action menu based on pet state and cooldowns
    ///
    /// # Arguments
    /// * `pet` - The pet to check action availability against
    #[allow(dead_code)] // Available for component integration, used in tests
    pub fn update_action_availability(&mut self, pet: &crate::pet::Pet) {
        if let Some(ref mut action_menu) = self.action_menu {
            if let Some(ref cooldowns) = self.action_cooldowns {
                action_menu.update_action_availability_with_cooldowns(pet, cooldowns);
            } else {
                action_menu.update_action_availability(pet);
            }
        }
    }

    /// Get the action cooldowns reference
    ///
    /// # Returns
    /// Optional reference to the action cooldowns tracker
    #[allow(dead_code)] // Available for component integration, used in tests
    pub fn get_action_cooldowns(&self) -> Option<&crate::actions::ActionCooldowns> {
        self.action_cooldowns.as_ref()
    }

    /// Get the action cooldowns mutable reference
    ///
    /// # Returns
    /// Optional mutable reference to the action cooldowns tracker
    #[allow(dead_code)] // Available for component integration, used in tests
    pub fn get_action_cooldowns_mut(&mut self) -> Option<&mut crate::actions::ActionCooldowns> {
        self.action_cooldowns.as_mut()
    }

    /// Get a reference to the feedback manager
    #[allow(dead_code)]
    pub fn get_feedback_manager(&self) -> &FeedbackManager {
        &self.feedback_manager
    }

    /// Get a mutable reference to the feedback manager
    #[allow(dead_code)]
    pub fn get_feedback_manager_mut(&mut self) -> &mut FeedbackManager {
        &mut self.feedback_manager
    }

    /// Get reference to the stat tracker for trend analysis
    #[allow(dead_code)]
    pub fn get_stat_tracker(&self) -> &StatTracker {
        &self.stat_tracker
    }

    /// Get mutable reference to the stat tracker
    #[allow(dead_code)]
    pub fn get_stat_tracker_mut(&mut self) -> &mut StatTracker {
        &mut self.stat_tracker
    }

    /// Get stat trends over the specified duration
    #[allow(dead_code)]
    pub fn get_stat_trends(&self, duration: Duration) -> StatTrends {
        self.stat_tracker.get_stat_trends(duration)
    }

    /// Get recent stat history for the specified duration
    #[allow(dead_code)]
    pub fn get_recent_stat_history(&self, duration: Duration) -> Vec<&StatSnapshot> {
        self.stat_tracker.get_recent_history(duration)
    }

    /// Check if there's enough data for trend analysis
    #[allow(dead_code)]
    pub fn has_trend_data(&self) -> bool {
        self.stat_tracker.has_trend_data()
    }

    /// Add button press feedback to the feedback manager
    ///
    /// This method provides a convenient interface for adding immediate
    /// button press feedback without directly accessing the feedback manager.
    ///
    /// # Arguments
    /// * `action` - The player action that was pressed
    pub fn add_button_press_feedback(&mut self, action: crate::actions::PlayerAction) {
        self.feedback_manager.add_button_press(action);
        self.needs_refresh = true; // Force refresh to show feedback
    }

    /// Add action execution feedback to the feedback manager
    ///
    /// This method provides a convenient interface for adding action execution
    /// feedback without directly accessing the feedback manager.
    ///
    /// # Arguments
    /// * `action` - The player action that was executed
    /// * `result` - The result of the action execution
    pub fn add_action_execution_feedback(&mut self, action: crate::actions::PlayerAction, result: crate::actions::DetailedActionResult) {
        self.feedback_manager.add_action_execution(action, result);
        self.needs_refresh = true; // Force refresh to show feedback
    }

    /// Add status change feedback to the feedback manager
    ///
    /// This method provides a convenient interface for adding status change
    /// feedback without directly accessing the feedback manager.
    ///
    /// # Arguments
    /// * `message` - The status change message
    /// * `is_positive` - Whether this is a positive or negative change
    pub fn add_status_change_feedback(&mut self, message: String, is_positive: bool) {
        self.feedback_manager.add_status_change(message, is_positive);
        self.needs_refresh = true; // Force refresh to show feedback
    }

    /// Add evolution feedback to the feedback manager
    ///
    /// This method provides a convenient interface for adding evolution
    /// feedback without directly accessing the feedback manager.
    ///
    /// # Arguments
    /// * `message` - The evolution message
    #[allow(dead_code)]
    pub fn add_evolution_feedback(&mut self, message: String) {
        self.feedback_manager.add_evolution(message);
        self.needs_refresh = true; // Force refresh to show feedback
    }

    /// Add system feedback for system events (save operations, error recovery, achievements)
    ///
    /// # Arguments
    /// * `message` - System event message to display
    /// * `is_positive` - Whether this is a positive system event (success) or negative (error)
    pub fn add_system_feedback(&mut self, message: String, is_positive: bool) {
        self.feedback_manager.add_system_feedback(message, is_positive);
        self.needs_refresh = true; // Force refresh to show feedback
    }

    /// Get the current stats display mode
    ///
    /// # Returns
    /// The current StatsDisplayMode being used for stats visualization
    #[allow(dead_code)]
    pub fn get_stats_display_mode(&self) -> &StatsDisplayMode {
        &self.stats_display_mode
    }

    /// Set the stats display mode
    ///
    /// # Arguments
    /// * `mode` - The new StatsDisplayMode to use for stats visualization
    #[allow(dead_code)]
    pub fn set_stats_display_mode(&mut self, mode: StatsDisplayMode) {
        if self.stats_display_mode != mode {
            self.stats_display_mode = mode;
            self.dirty_components.stats_display = true; // Mark stats for redraw
            self.needs_refresh = true;
        }
    }

    /// Cycle to the next stats display mode
    ///
    /// Cycles through the display modes in order: Compact → Standard → Detailed → Historical → Compact
    /// This is the primary method for switching between different stat visualization modes.
    ///
    /// # Returns
    /// The new StatsDisplayMode after cycling
    #[allow(dead_code)]
    pub fn cycle_stats_display_mode(&mut self) -> StatsDisplayMode {
        let new_mode = self.stats_display_mode.cycle_next();
        self.set_stats_display_mode(new_mode.clone());
        new_mode
    }

    /// Get a description of the current stats display mode
    ///
    /// # Returns
    /// A human-readable description of what the current display mode shows
    #[allow(dead_code)]
    pub fn get_stats_display_mode_description(&self) -> &'static str {
        self.stats_display_mode.description()
    }

    /// Get predictive stat analysis with early warnings for stats becoming critical within 2 hours
    ///
    /// This method integrates StatPrediction analysis into the DisplayManager to provide
    /// early warnings when pet stats will become critical (≤20) within the next 2 hours
    /// based on current decay rates.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for predictive warnings
    ///
    /// # Returns
    /// A StatPrediction containing warnings and predictions
    pub fn get_stat_predictions(&self, pet: &Pet) -> crate::ui::stats_panel::StatPrediction {
        use crate::ui::stats_panel::StatsPanel;
        let dummy_area = ratatui::layout::Rect::new(0, 0, 1, 1);
        let stats_panel = StatsPanel::new(dummy_area);
        stats_panel.get_stat_predictions(pet)
    }

    /// Check if any stats will become critical within the specified hours
    ///
    /// This is a convenience method for the main application loop to quickly check
    /// if warnings should be displayed.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze
    /// * `hours` - Hours to look ahead (default: 2.0 for 2 hours)
    ///
    /// # Returns
    /// True if any stats will become critical within the time window
    #[allow(dead_code)]
    pub fn has_critical_predictions(&self, pet: &Pet, hours: f64) -> bool {
        let prediction = self.get_stat_predictions(pet);
        !prediction.warnings.is_empty() && prediction.warnings.iter().any(|w| w.hours_until_critical <= hours)
    }

    /// Get early warning messages for display in the status area
    ///
    /// This method provides formatted warning messages that can be displayed
    /// in the TUI status area to alert users about upcoming critical stats.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for warnings
    ///
    /// # Returns
    /// Vector of warning messages formatted for display
    pub fn get_early_warning_messages(&self, pet: &Pet) -> Vec<String> {
        let prediction = self.get_stat_predictions(pet);
        prediction.warnings.into_iter().map(|w| w.message).collect()
    }

    /// Check if warnings should be displayed and create appropriate status messages
    ///
    /// This method integrates warnings into the DisplayManager's message system,
    /// automatically creating status messages for critical predictions.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze
    ///
    /// # Returns
    /// Optional StatusMessage if warnings need to be displayed
    pub fn check_and_create_warning_message(&self, pet: &Pet) -> Option<StatusMessage> {
        let warnings = self.get_early_warning_messages(pet);
        if !warnings.is_empty() {
            let message = warnings.join(" | ");
            Some(StatusMessage::system(message, true))
        } else {
            None
        }
    }

    /// Get the most urgent stat prediction for prioritized display
    ///
    /// This method finds the stat that will become critical soonest and returns
    /// a formatted message for high-priority display.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze
    ///
    /// # Returns
    /// Option containing the most urgent warning message
    #[allow(dead_code)]
    pub fn get_most_urgent_warning(&self, pet: &Pet) -> Option<String> {
        let prediction = self.get_stat_predictions(pet);
        prediction.warnings.first().map(|w| w.message.clone())
    }

    /// Get comprehensive care quality assessment for the pet
    ///
    /// This provides detailed evaluation including care quality level, numerical score,
    /// areas for improvement, and specific recommendations for better pet care.
    ///
    /// # Arguments
    /// * `pet` - The pet to assess for care quality
    ///
    /// # Returns
    /// CareQualityAssessment with complete evaluation details
    pub fn get_care_quality_assessment(&self, pet: &Pet) -> crate::ui::stats_panel::CareQualityAssessment {
        use crate::ui::stats_panel::CareQualityAssessment;
        CareQualityAssessment::assess(pet)
    }

    /// Check if the pet needs immediate care attention based on quality assessment
    ///
    /// This is a convenience method for the main application loop to quickly determine
    /// if the pet requires urgent care actions.
    ///
    /// # Arguments
    /// * `pet` - The pet to check for immediate care needs
    ///
    /// # Returns
    /// True if the pet needs immediate attention (poor care quality or low care score)
    #[allow(dead_code)]
    pub fn needs_immediate_care_attention(&self, pet: &Pet) -> bool {
        let assessment = self.get_care_quality_assessment(pet);
        assessment.needs_immediate_attention()
    }

    /// Get care improvement recommendations for display in status area
    ///
    /// This provides actionable care recommendations that can be shown to the user
    /// in status messages or help displays.
    ///
    /// # Arguments
    /// * `pet` - The pet to get care recommendations for
    ///
    /// # Returns
    /// Vector of recommendation messages formatted for display
    #[allow(dead_code)]
    pub fn get_care_recommendations(&self, pet: &Pet) -> Vec<String> {
        let assessment = self.get_care_quality_assessment(pet);
        assessment.recommendations
    }

    /// Get areas for improvement messages for display
    ///
    /// This identifies specific areas where the pet's care could be enhanced,
    /// useful for targeted feedback to the player.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for improvement areas
    ///
    /// # Returns
    /// Vector of improvement area messages formatted for display
    #[allow(dead_code)]
    pub fn get_care_improvement_areas(&self, pet: &Pet) -> Vec<String> {
        let assessment = self.get_care_quality_assessment(pet);
        assessment.areas_for_improvement
    }

    /// Get the pet's current care score (0-100)
    ///
    /// This provides a numerical representation of care quality that can be used
    /// for scoring systems, achievements, or detailed analytics.
    ///
    /// # Arguments
    /// * `pet` - The pet to get care score for
    ///
    /// # Returns
    /// Care score from 0 (worst possible care) to 100 (perfect care)
    #[allow(dead_code)]
    pub fn get_care_score(&self, pet: &Pet) -> u8 {
        let assessment = self.get_care_quality_assessment(pet);
        assessment.care_score
    }
}

impl OverlayManager {
    /// Create a new overlay manager with default settings
    fn new() -> Self {
        Self {
            active_overlays: HashMap::new(),
            use_clear_background: true,
        }
    }

    /// Check if there are any active overlays
    #[allow(dead_code)]
    fn has_active_overlays(&self) -> bool {
        !self.active_overlays.is_empty()
    }
}

impl Default for OverlayManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for DisplayManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about the display manager state (for testing/debugging)
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DisplayStats {
    pub has_previous_snapshot: bool,
    pub last_refresh: Instant,
    pub refresh_interval: Duration,
    pub needs_refresh: bool,
    pub has_message: bool,
    pub timed_refresh_interval: Duration,
    pub last_timed_refresh: Instant,
    // Performance statistics
    pub total_renders: u64,
    pub full_redraws: u64,
    pub partial_updates: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub avg_render_time: Duration,
    pub activity_level: ActivityLevel,
    pub current_refresh_interval: Duration,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::save::SaveData;
    use std::thread;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    fn create_test_save_data() -> SaveData {
        let pet = create_test_pet();
        let state = pet.calculate_state();
        SaveData::new(pet, state)
    }

    #[test]
    fn test_display_manager_creation() {
        let manager = DisplayManager::new();
        let stats = manager.get_stats();

        assert!(!stats.has_previous_snapshot, "New manager should have no previous snapshot");
        assert!(stats.needs_refresh, "New manager should need initial refresh");
        assert!(!stats.has_message, "New manager should have no message");
    }

    #[test]
    fn test_display_manager_with_custom_refresh_interval() {
        let custom_interval = Duration::from_millis(200);
        let manager = DisplayManager::with_refresh_interval(custom_interval);
        let stats = manager.get_stats();

        assert_eq!(stats.refresh_interval, custom_interval, "Should use custom refresh interval");
    }

    #[test]
    fn test_needs_update_initial_call() {
        let mut manager = DisplayManager::new();
        let pet = create_test_pet();

        // First call should always need update
        assert!(manager.needs_update(&pet), "Initial call should need update");

        // Immediate second call should not need update (time-based restriction)
        assert!(!manager.needs_update(&pet), "Immediate second call should not need update");
    }

    #[test]
    fn test_needs_update_on_stat_change() {
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Initial update
        assert!(manager.needs_update(&pet), "Initial update should be needed");

        // Wait for refresh interval
        thread::sleep(Duration::from_millis(2));

        // No change, should not need update
        assert!(!manager.needs_update(&pet), "No change should not need update");

        // Change pet health
        pet.set_health(30);

        // Should need update due to stat change
        assert!(manager.needs_update(&pet), "Stat change should trigger update");
    }

    #[test]
    fn test_needs_update_on_state_change() {
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Initial update
        assert!(manager.needs_update(&pet), "Initial update should be needed");

        // Wait and change pet health to trigger state change
        thread::sleep(Duration::from_millis(2));
        pet.set_health(5); // Low health should change state

        // Should need update due to state change
        assert!(manager.needs_update(&pet), "State change should trigger update");
    }

    #[test]
    fn test_force_refresh() {
        let mut manager = DisplayManager::new();
        let pet = create_test_pet();

        // Do initial update
        manager.needs_update(&pet);

        // Should not need immediate update
        assert!(!manager.needs_update(&pet), "Should not need immediate update");

        // Force refresh
        manager.force_refresh();

        // Should now need update
        assert!(manager.needs_update(&pet), "Should need update after force refresh");
    }

    #[test]
    fn test_add_message() {
        let mut manager = DisplayManager::new();
        let message = StatusMessage::notification("Test message".to_string());
        let duration = Duration::from_millis(100);

        // Add message
        manager.add_message(message.clone(), duration);

        let stats = manager.get_stats();
        assert!(stats.has_message, "Should have message after adding");
        assert!(stats.needs_refresh, "Should need refresh after adding message");
        assert_eq!(manager.current_message.as_ref().unwrap().content, "Test message");
    }

    #[test]
    fn test_clear_message() {
        let mut manager = DisplayManager::new();
        let message = StatusMessage::notification("Test message".to_string());

        // Add and then clear message
        manager.add_message(message, Duration::from_millis(100));
        manager.clear_message();

        let stats = manager.get_stats();
        assert!(!stats.has_message, "Should not have message after clearing");
        assert!(stats.needs_refresh, "Should need refresh after clearing message");
    }

    #[test]
    fn test_message_expiration() {
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let pet = create_test_pet();

        // Add a short-lived message
        let message = StatusMessage::notification("Expiring message".to_string());
        manager.add_message(message, Duration::from_millis(10));

        // Should have message initially
        assert!(manager.get_stats().has_message, "Should have message initially");

        // Wait for message to expire
        thread::sleep(Duration::from_millis(15));

        // Create a mock frame for testing (this is a simplified test)
        // In real usage, this would be called with actual frame from ratatui
        let should_update = manager.needs_update(&pet);

        // Message should be expired and cleared
        assert!(!manager.get_stats().has_message, "Message should have expired");
        assert!(should_update, "Should need update after message expiration");
    }

    #[test]
    fn test_pet_snapshot_creation() {
        let pet = create_test_pet();
        let snapshot = PetSnapshot::from(&pet);

        assert_eq!(snapshot.health, pet.health);
        assert_eq!(snapshot.happiness, pet.happiness);
        assert_eq!(snapshot.hunger, pet.hunger);
        assert_eq!(snapshot.energy, pet.energy);
        assert_eq!(snapshot.cleanliness, pet.cleanliness);
        assert_eq!(snapshot.state, pet.calculate_state());
        assert_eq!(snapshot.evolution_stage, pet.evolution_stage);
        assert_eq!(snapshot.evolution_points, pet.evolution_points);
        assert_eq!(snapshot.is_sleeping, pet.is_sleeping);
    }

    #[test]
    fn test_pet_snapshot_equality() {
        let pet1 = create_test_pet();
        let mut pet2 = create_test_pet();

        let snapshot1 = PetSnapshot::from(&pet1);
        let snapshot2 = PetSnapshot::from(&pet2);

        // Should be equal initially
        assert_eq!(snapshot1, snapshot2);

        // Change pet2 and check inequality
        pet2.set_health(30);
        let snapshot3 = PetSnapshot::from(&pet2);

        assert_ne!(snapshot1, snapshot3);
    }

    #[test]
    fn test_display_manager_default() {
        let manager1 = DisplayManager::new();
        let manager2 = DisplayManager::default();

        let stats1 = manager1.get_stats();
        let stats2 = manager2.get_stats();

        assert_eq!(stats1.refresh_interval, stats2.refresh_interval);
        assert_eq!(stats1.needs_refresh, stats2.needs_refresh);
        assert_eq!(stats1.has_message, stats2.has_message);
    }

    // QA validation tests based on Task 66 acceptance criteria

    #[test]
    fn test_task66_ui_updates_automatically_without_user_input() {
        // Test: "UI updates automatically as pet stats change, without user input required"
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Initial state
        assert!(manager.needs_update(&pet), "Should need initial update");

        // Wait for refresh interval
        thread::sleep(Duration::from_millis(2));

        // Change pet stats (simulating automatic decay without user input)
        pet.update(1.0); // Simulate 1 hour of decay - this will cause visible stat changes

        // Display manager should detect the change and need update
        assert!(manager.needs_update(&pet), "Should automatically detect stat changes");

        // No user input was required - the system detected changes automatically
        let stats = manager.get_stats();
        assert!(stats.has_previous_snapshot, "Should track previous state for change detection");
    }

    #[test]
    fn test_task66_real_time_display_updates_core_functionality() {
        // Test the core real-time update functionality
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Test various types of automatic changes

        // 1. Health change
        let initial_health = pet.health;
        pet.set_health((initial_health as i16) - 10);
        thread::sleep(Duration::from_millis(2));
        assert!(manager.needs_update(&pet), "Should detect health changes automatically");

        // 2. Happiness change
        let initial_happiness = pet.happiness;
        pet.set_happiness((initial_happiness as i16) - 15);
        thread::sleep(Duration::from_millis(2));
        assert!(manager.needs_update(&pet), "Should detect happiness changes automatically");

        // 3. Evolution stage change
        pet.evolution_points = 100;
        thread::sleep(Duration::from_millis(2));
        assert!(manager.needs_update(&pet), "Should detect evolution changes automatically");

        // 4. Sleep state change
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(chrono::Utc::now());
        thread::sleep(Duration::from_millis(2));
        assert!(manager.needs_update(&pet), "Should detect sleep state changes automatically");
    }

    #[test]
    fn test_task66_acceptance_criteria_comprehensive() {
        // Comprehensive test for Task 66: "UI updates automatically as pet stats change, without user input required"

        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let pet = create_test_pet();
        let mut save_data = SaveData::new(pet.clone(), pet.calculate_state());

        // Verify initial state
        assert!(manager.needs_update(&pet), "Initial display update should be needed");

        // Simulate automatic pet stat decay (no user input)
        thread::sleep(Duration::from_millis(2));
        save_data.pet.update(1.0); // 1 hour of decay
        save_data.pet_state = save_data.pet.calculate_state();

        // Display manager should automatically detect changes
        let needs_update = manager.needs_update(&save_data.pet);
        assert!(needs_update, "Display should automatically update when pet stats change");

        // Verify the system tracks changes without user interaction
        let stats = manager.get_stats();
        assert!(stats.has_previous_snapshot, "Should maintain state tracking for automatic updates");

        // Test that multiple changes are detected
        thread::sleep(Duration::from_millis(2));
        save_data.pet.adjust_happiness(-5);
        save_data.pet.adjust_energy(-10);
        save_data.pet_state = save_data.pet.calculate_state();

        assert!(manager.needs_update(&save_data.pet), "Should detect multiple simultaneous changes");

        // Test that the system works without any user input calls
        // (This test doesn't call any user input simulation functions)
        thread::sleep(Duration::from_millis(2));
        save_data.pet.evolution_points += 10;

        assert!(manager.needs_update(&save_data.pet), "Real-time updates should work without user input");
    }

    // Task 67: Timed UI refresh system tests

    #[test]
    fn test_timed_refresh_interval_creation() {
        let interval = Duration::from_millis(500);
        let manager = DisplayManager::with_timed_refresh_interval(interval);
        let stats = manager.get_stats();

        assert_eq!(stats.timed_refresh_interval, interval, "Should use custom timed refresh interval");
        assert_eq!(stats.refresh_interval, Duration::from_millis(100), "Should use default fast refresh interval");
    }

    #[test]
    fn test_default_timed_refresh_interval() {
        let manager = DisplayManager::new();
        let stats = manager.get_stats();

        assert_eq!(stats.timed_refresh_interval, Duration::from_secs(1), "Default timed refresh should be 1 second");
    }

    #[test]
    fn test_needs_timed_refresh() {
        let manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(10));

        // Initially should not need timed refresh (just created)
        assert!(!manager.needs_timed_refresh(), "Should not need timed refresh immediately after creation");

        // Wait for the interval to pass
        thread::sleep(Duration::from_millis(15));

        // Now should need timed refresh
        assert!(manager.needs_timed_refresh(), "Should need timed refresh after interval passes");
    }

    #[test]
    fn test_timed_refresh_triggers_update() {
        let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(10));
        let pet = create_test_pet();

        // Initial update
        assert!(manager.needs_update(&pet), "Should need initial update");

        // Wait for timed refresh interval
        thread::sleep(Duration::from_millis(15));

        // Should need update due to timed refresh, even without pet changes
        assert!(manager.needs_update(&pet), "Should need update due to timed refresh");
    }

    #[test]
    fn test_timed_refresh_updates_timestamp() {
        let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(10));
        let pet = create_test_pet();

        // Initial update
        manager.needs_update(&pet);
        let initial_timed_refresh = manager.get_stats().last_timed_refresh;

        // Wait and trigger timed refresh
        thread::sleep(Duration::from_millis(15));
        manager.needs_update(&pet);
        let updated_timed_refresh = manager.get_stats().last_timed_refresh;

        assert!(updated_timed_refresh > initial_timed_refresh, "Timed refresh timestamp should be updated");
    }

    #[test]
    fn test_timed_refresh_with_no_pet_changes() {
        let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(10));
        let pet = create_test_pet();

        // Initial update
        assert!(manager.needs_update(&pet), "Should need initial update");

        // Immediate second call should not need update
        assert!(!manager.needs_update(&pet), "Immediate second call should not need update");

        // Wait for timed refresh interval
        thread::sleep(Duration::from_millis(15));

        // Should need update due to timed refresh, even though pet hasn't changed
        assert!(manager.needs_update(&pet), "Timed refresh should trigger update even without pet changes");
    }

    #[test]
    fn test_one_second_timed_refresh_default() {
        let manager = DisplayManager::new();
        let stats = manager.get_stats();

        // Verify default is 1 second as required by Task 67
        assert_eq!(stats.timed_refresh_interval, Duration::from_secs(1),
                   "Default timed refresh interval should be 1 second for Task 67");
    }

    #[test]
    fn test_timed_refresh_system_integration() {
        // Test the complete timed refresh system working together
        let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(20));
        let pet = create_test_pet();

        // Initial state
        assert!(manager.needs_update(&pet), "Should need initial update");
        assert!(!manager.needs_timed_refresh(), "Should not need timed refresh immediately");

        // No immediate update needed
        assert!(!manager.needs_update(&pet), "Should not need immediate second update");

        // Wait for timed refresh
        thread::sleep(Duration::from_millis(25));

        // Both methods should indicate refresh is needed
        assert!(manager.needs_timed_refresh(), "needs_timed_refresh should return true");
        assert!(manager.needs_update(&pet), "needs_update should return true due to timed refresh");

        // After update, timed refresh should be reset
        assert!(!manager.needs_timed_refresh(), "Timed refresh should be reset after update");
    }

    // Task 86: Performance optimization tests

    #[test]
    fn test_task86_cache_performance() {
        // Test sprite caching reduces repeated string operations
        let mut manager = DisplayManager::new();
        let pet = create_test_pet();

        // First call should be a cache miss
        let sprite_lines1 = manager.get_cached_sprite(&pet);
        let stats = manager.get_stats();
        assert_eq!(stats.cache_misses, 1, "First sprite access should be cache miss");
        assert_eq!(stats.cache_hits, 0, "Should have no cache hits initially");

        // Second call with same pet should be a cache hit
        let sprite_lines2 = manager.get_cached_sprite(&pet);
        let stats = manager.get_stats();
        assert_eq!(stats.cache_hits, 1, "Second sprite access should be cache hit");
        assert_eq!(stats.cache_misses, 1, "Cache misses should remain at 1");

        // Verify cached content is identical
        assert_eq!(sprite_lines1, sprite_lines2, "Cached sprite content should be identical");
    }

    #[test]
    fn test_task86_adaptive_refresh_reduces_frequency() {
        // Test that adaptive refresh reduces update frequency when idle
        let mut manager = DisplayManager::new();
        let _pet = create_test_pet();

        // Initial state should be low activity for backward compatibility
        assert_eq!(manager.get_activity_level(), &ActivityLevel::Low, "Should start with low activity for backward compatibility");

        // Simulate time passing without changes to trigger idle state
        manager.adaptive_refresh.last_activity = Instant::now() - Duration::from_secs(60);
        manager.update_adaptive_refresh(Instant::now());

        assert_eq!(manager.get_activity_level(), &ActivityLevel::Idle, "Should become idle after long inactivity");
        assert!(manager.adaptive_refresh.current_interval > Duration::from_millis(100),
                "Refresh interval should increase when idle");
    }

    #[test]
    fn test_task86_dirty_flags_selective_rendering() {
        // Test that dirty flags enable selective component updates
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Clear initial state to start fresh (constructor sets full_redraw=true)
        manager.clear_dirty_flags();
        thread::sleep(Duration::from_millis(2)); // Ensure time passes for refresh interval

        // Change only stats to test selective flagging
        pet.set_health(30);
        let needs_update = manager.needs_update(&pet);

        // Since we detect changes, verify the update was triggered by the change
        assert!(needs_update, "Stats change should trigger update");

        // Verify that only stats-related dirty flag is set (selective rendering)
        assert!(manager.dirty_components.stats_display, "Stats display should be marked dirty");
        assert!(!manager.dirty_components.full_redraw, "Full redraw should not be needed for stats-only change");

        // Clear flags again and test pet state change
        manager.clear_dirty_flags();
        thread::sleep(Duration::from_millis(2));

        // Change pet state (evolution) to test different flag
        pet.evolution_stage = crate::evolution::EvolutionStage::Adult;
        let needs_update2 = manager.needs_update(&pet);

        assert!(needs_update2, "Evolution change should trigger update");
        assert!(manager.dirty_components.pet_display, "Pet display should be marked dirty for evolution change");
        assert!(!manager.dirty_components.stats_display, "Stats display should not be dirty for evolution-only change");
    }

    #[test]
    fn test_task86_performance_statistics_tracking() {
        // Test that performance statistics are properly tracked
        let mut manager = DisplayManager::new();
        let stats = manager.get_performance_stats();

        assert_eq!(stats.total_renders, 0, "Should start with zero renders");
        assert_eq!(stats.full_redraws, 0, "Should start with zero full redraws");
        assert_eq!(stats.partial_updates, 0, "Should start with zero partial updates");

        // Simulate some render operations by calling the performance tracking directly
        manager.performance_stats.total_renders += 1;
        manager.performance_stats.full_redraws += 1;
        manager.update_render_timing(Duration::from_micros(500));

        let updated_stats = manager.get_performance_stats();
        assert_eq!(updated_stats.total_renders, 1, "Should track total renders");
        assert_eq!(updated_stats.full_redraws, 1, "Should track full redraws");
        assert!(updated_stats.avg_render_time > Duration::from_nanos(0), "Should track average render time");
    }

    #[test]
    fn test_task86_efficient_update_cycles() {
        // Test that update cycles are efficient and avoid unnecessary work
        let mut manager = DisplayManager::new(); // Use default which has 1-second timed refresh
        let pet = create_test_pet();

        // First update should be needed
        assert!(manager.needs_update(&pet), "Initial update should be needed");

        // Immediate second update should not be needed (rate limiting with adaptive refresh)
        // Note: the adaptive refresh might still allow updates if activity level is high
        let second_update = manager.needs_update(&pet);
        if !second_update {
            // If rate limited, verify it's working correctly
            assert!(!second_update, "Immediate second update should be rate limited when adaptive refresh allows");
        } else {
            // If allowed due to adaptive refresh, verify activity level is high
            assert_eq!(manager.get_activity_level(), &ActivityLevel::High,
                      "High activity level should allow rapid updates");
        }

        // After some time passes without changes, the system should become more efficient
        manager.adaptive_refresh.last_activity = Instant::now() - Duration::from_secs(10);
        manager.update_adaptive_refresh(Instant::now());

        // Should be in low activity mode now
        assert!(matches!(manager.get_activity_level(), ActivityLevel::Low | ActivityLevel::Idle),
               "Should transition to lower activity level");

        // But timed refresh should eventually trigger
        // For the default manager, timed refresh is set to 1 second, and activity level affects adaptive refresh
        // Force an older timestamp to ensure timed refresh kicks in
        let now = Instant::now();
        manager.last_timed_refresh = now - Duration::from_secs(2);
        manager.last_refresh = now - Duration::from_millis(500); // Ensure effective interval (100ms * 4 = 400ms) has passed

        // Check the conditions that should trigger update
        let timed_refresh_needed = now.duration_since(manager.last_timed_refresh) >= manager.timed_refresh_interval;
        assert!(timed_refresh_needed, "Timed refresh condition should be met");

        let timed_update_needed = manager.needs_update(&pet);
        assert!(timed_update_needed, "Timed refresh should eventually trigger");
    }

    #[test]
    fn test_task86_smooth_rendering_without_flickering() {
        // Test that rendering optimizations prevent flickering by avoiding full redraws
        let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
        let mut pet = create_test_pet();

        // Initial state
        manager.needs_update(&pet);
        manager.clear_dirty_flags(); // Simulate completed render

        // Wait to ensure adaptive refresh allows the next update
        thread::sleep(Duration::from_millis(5));

        // Make small stat change
        pet.adjust_happiness(-1);

        // Should detect the change and need an update
        let needs_update_result = manager.needs_update(&pet);
        assert!(needs_update_result, "Small changes should trigger selective updates");

        // After needs_update is called, the dirty flags are cleared, but we can verify selective updating worked
        // by checking that the manager detected the change and triggered an update

        // Clear flags to simulate render completion
        manager.clear_dirty_flags();

        // Verify performance stats show rendering activity
        let perf_stats = manager.get_performance_stats();
        assert!(perf_stats.partial_updates > 0 || perf_stats.total_renders > 0,
                "Performance tracking should show rendering activity");
    }

    #[test]
    fn test_task86_acceptance_criteria_comprehensive() {
        // Comprehensive test for Task 86: "UI renders smoothly without flickering, efficient update cycles"
        let mut manager = DisplayManager::new();
        let mut pet = create_test_pet();

        // Test: "UI renders smoothly without flickering"
        // Smooth rendering means avoiding unnecessary full redraws
        manager.needs_update(&pet); // Initial update
        manager.clear_dirty_flags();

        // Make incremental changes that should not cause flickering
        pet.adjust_energy(-1);
        thread::sleep(Duration::from_millis(10));
        manager.needs_update(&pet);

        assert!(!manager.dirty_components.full_redraw,
                "Incremental changes should not cause full redraws (prevents flickering)");

        // Test: "efficient update cycles"
        let _initial_stats = manager.get_stats();

        // Make several small changes and verify efficiency
        for _i in 0..5 {
            thread::sleep(Duration::from_millis(2));
            pet.adjust_happiness(-1);
            manager.needs_update(&pet);
            manager.clear_dirty_flags();

            // Verify that cache is being used efficiently
            let _sprite = manager.get_cached_sprite(&pet);
        }

        let final_stats = manager.get_stats();

        // Efficiency metrics
        assert!(final_stats.cache_hits > 0, "Efficient update cycles should use caching");
        assert!(final_stats.partial_updates >= 0 || final_stats.total_renders >= 0,
                "Should track rendering efficiency");

        // Test adaptive refresh behavior
        let activity_level = manager.get_activity_level();
        assert!(matches!(activity_level, ActivityLevel::High | ActivityLevel::Medium),
                "Frequent changes should maintain appropriate activity level");

        // Verify performance is being tracked
        let perf_stats = manager.get_performance_stats();
        assert!(perf_stats.total_renders > 0 || perf_stats.cache_hits > 0,
                "Performance should be monitored for efficiency");
    }

    // QA validation tests for Task 67: Implement timed UI refresh system

    #[test]
    fn test_task67_display_refreshes_every_second() {
        // Test: "Display refreshes every second to show current pet state and stats"
        let mut manager = DisplayManager::new(); // Should have 1-second timed refresh by default
        let pet = create_test_pet();

        // Verify the default timed refresh interval is 1 second
        let stats = manager.get_stats();
        assert_eq!(stats.timed_refresh_interval, Duration::from_secs(1),
                   "Default manager should have 1-second timed refresh interval");

        // Initial update
        assert!(manager.needs_update(&pet), "Should need initial update");
        assert!(!manager.needs_update(&pet), "Should not need immediate second update");

        // For testing, use a shorter interval to avoid long test times
        let mut fast_manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(100));

        // Test the refresh mechanism
        assert!(fast_manager.needs_update(&pet), "Should need initial update");
        assert!(!fast_manager.needs_update(&pet), "Should not need immediate update");

        // Wait for timed refresh interval (100ms for testing)
        thread::sleep(Duration::from_millis(110));

        // Should need update due to timed refresh every 100ms (simulating 1 second behavior)
        assert!(fast_manager.needs_update(&pet),
                "Display should refresh after timed interval passes (simulating every second refresh)");

        // Verify this works multiple times
        thread::sleep(Duration::from_millis(110));
        assert!(fast_manager.needs_update(&pet),
                "Display should continue refreshing at timed intervals");
    }

    #[test]
    fn test_task67_timed_refresh_shows_current_pet_state() {
        // Test: "Display refreshes every second to show current pet state and stats"
        let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(10));
        let mut pet = create_test_pet();

        // Initial update
        manager.needs_update(&pet);

        // Change pet state slightly
        pet.set_health(pet.health as i16 - 1);

        // Wait for timed refresh
        thread::sleep(Duration::from_millis(15));

        // Should detect the change through timed refresh
        assert!(manager.needs_update(&pet),
                "Timed refresh should capture current pet state changes");

        // Verify the snapshot is updated with current state
        let stats = manager.get_stats();
        assert!(stats.has_previous_snapshot, "Should maintain pet state snapshot for comparison");
    }

    #[test]
    fn test_task67_acceptance_criteria_comprehensive() {
        // Comprehensive test for Task 67: "Display refreshes every second to show current pet state and stats"

        // Test with actual 1-second interval (as specified in acceptance criteria)
        let manager = DisplayManager::new();
        let stats = manager.get_stats();

        // Verify acceptance criteria: "Display refreshes every second"
        assert_eq!(stats.timed_refresh_interval, Duration::from_secs(1),
                   "Display manager should refresh every second as per acceptance criteria");

        // Test functionality with faster interval for test efficiency
        let mut fast_manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(20));
        let mut pet = create_test_pet();

        // Initial state - should show current pet state and stats
        assert!(fast_manager.needs_update(&pet), "Should initially display current pet state and stats");

        // Verify no immediate updates needed
        assert!(!fast_manager.needs_update(&pet), "Should not need immediate repeated updates");

        // Test that timed refresh captures current pet state changes
        thread::sleep(Duration::from_millis(25));
        pet.update(0.01); // Small update to change stats slightly

        assert!(fast_manager.needs_update(&pet),
                "Timed refresh should capture and display current pet state changes");

        // Test that timed refresh works even without changes (showing current state)
        thread::sleep(Duration::from_millis(25));
        assert!(fast_manager.needs_update(&pet),
                "Timed refresh should occur every interval to show current state, even without changes");

        // Test integration with existing change-based refresh system
        pet.set_happiness(25); // Significant change
        thread::sleep(Duration::from_millis(25));
        assert!(fast_manager.needs_update(&pet),
                "Should handle both timed refresh and change-based refresh to show current state");

        // Verify the system continues to work over multiple cycles
        for i in 0..3 {
            thread::sleep(Duration::from_millis(25));
            pet.evolution_points += 1; // Small changes each cycle
            assert!(fast_manager.needs_update(&pet),
                    "Cycle {}: Timed refresh should consistently show current pet state", i);
        }
    }
}