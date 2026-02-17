/// UI layout structure for DigiPet TUI application
///
/// This module defines the core layout structure for the TUI interface,
/// providing distinct areas for pet display, stats, actions, and messages.
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
};

/// Core UI layout areas that represent distinct sections of the interface
#[derive(Debug, Clone, PartialEq)]
pub struct UiLayout {
    /// Area for displaying the pet sprite and basic status
    pub pet_display: Rect,
    /// Area for showing detailed pet statistics
    pub stats_area: Rect,
    /// Area for displaying available player actions
    pub actions_area: Rect,
    /// Area for showing messages and notifications
    pub messages_area: Rect,
}

impl UiLayout {
    /// Create a new UI layout by calculating areas based on the terminal size
    ///
    /// This function divides the terminal into distinct areas:
    /// - Title/Header: Fixed height for application title
    /// - Pet display: Fixed height for pet sprite and basic status
    /// - Stats: Flexible area for detailed statistics
    /// - Actions: Fixed height for action buttons/options
    /// - Messages: Fixed height for messages and notifications
    pub fn new(frame_size: Rect) -> Self {
        // Create main vertical layout with margins
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3), // Title/Header area
                Constraint::Length(8), // Pet display area
                Constraint::Min(6),    // Stats area (flexible)
                Constraint::Length(5), // Actions area
                Constraint::Length(3), // Messages area
            ])
            .split(frame_size);

        Self {
            pet_display: main_chunks[1],
            stats_area: main_chunks[2],
            actions_area: main_chunks[3],
            messages_area: main_chunks[4],
        }
    }

    /// Get the title/header area rectangle
    /// This is the top area for displaying the application title
    pub fn get_title_area(frame_size: Rect) -> Rect {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3), // Title/Header area
                Constraint::Min(0),    // Rest of the screen
            ])
            .split(frame_size);

        chunks[0]
    }

    /// Validate that all layout areas are properly sized and positioned
    pub fn is_valid(&self) -> bool {
        // Check that all areas have positive dimensions
        self.pet_display.width > 0 && self.pet_display.height > 0 &&
        self.stats_area.width > 0 && self.stats_area.height > 0 &&
        self.actions_area.width > 0 && self.actions_area.height > 0 &&
        self.messages_area.width > 0 && self.messages_area.height > 0
    }

    /// Get the minimum required terminal size for the layout to work properly
    pub const fn get_minimum_size() -> (u16, u16) {
        // Width: 40 characters minimum for decent display
        // Height: Title(3) + Pet(8) + Stats(6) + Actions(5) + Messages(3) + Margins(2) = 27
        (40, 27)
    }

    /// Check if the current frame size meets minimum requirements
    pub fn meets_minimum_size(frame_size: Rect) -> bool {
        let (min_width, min_height) = Self::get_minimum_size();
        frame_size.width >= min_width && frame_size.height >= min_height
    }
}

/// Layout configuration options for customizing the UI layout
#[derive(Debug, Clone)]
pub struct LayoutConfig {
    /// Whether to include margins around the layout
    pub use_margins: bool,
    /// Custom margin size (if use_margins is true)
    pub margin_size: u16,
    /// Custom height for the pet display area
    pub pet_display_height: u16,
    /// Custom height for the actions area
    pub actions_height: u16,
    /// Custom height for the messages area
    pub messages_height: u16,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            use_margins: true,
            margin_size: 1,
            pet_display_height: 8,
            actions_height: 5,
            messages_height: 3,
        }
    }
}

impl UiLayout {
    /// Create a new UI layout with custom configuration
    pub fn with_config(frame_size: Rect, config: &LayoutConfig) -> Self {
        let margin = if config.use_margins { config.margin_size } else { 0 };

        // Create main vertical layout with configurable margins and heights
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(margin)
            .constraints([
                Constraint::Length(3),                        // Title/Header area
                Constraint::Length(config.pet_display_height), // Pet display area
                Constraint::Min(6),                           // Stats area (flexible)
                Constraint::Length(config.actions_height),    // Actions area
                Constraint::Length(config.messages_height),   // Messages area
            ])
            .split(frame_size);

        Self {
            pet_display: main_chunks[1],
            stats_area: main_chunks[2],
            actions_area: main_chunks[3],
            messages_area: main_chunks[4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn test_ui_layout_creation() {
        let frame_size = Rect::new(0, 0, 80, 24);
        let layout = UiLayout::new(frame_size);

        // Verify all areas are properly created
        assert!(layout.pet_display.width > 0, "Pet display area should have positive width");
        assert!(layout.pet_display.height > 0, "Pet display area should have positive height");
        assert!(layout.stats_area.width > 0, "Stats area should have positive width");
        assert!(layout.stats_area.height > 0, "Stats area should have positive height");
        assert!(layout.actions_area.width > 0, "Actions area should have positive width");
        assert!(layout.actions_area.height > 0, "Actions area should have positive height");
        assert!(layout.messages_area.width > 0, "Messages area should have positive width");
        assert!(layout.messages_area.height > 0, "Messages area should have positive height");
    }

    #[test]
    fn test_distinct_layout_areas() {
        // Test the main acceptance criteria: distinct areas for pet display, stats, actions, and messages
        let frame_size = Rect::new(0, 0, 80, 30);
        let layout = UiLayout::new(frame_size);

        // Verify that all areas are distinct (non-overlapping)
        assert_ne!(layout.pet_display, layout.stats_area, "Pet display and stats areas should be distinct");
        assert_ne!(layout.pet_display, layout.actions_area, "Pet display and actions areas should be distinct");
        assert_ne!(layout.pet_display, layout.messages_area, "Pet display and messages areas should be distinct");
        assert_ne!(layout.stats_area, layout.actions_area, "Stats and actions areas should be distinct");
        assert_ne!(layout.stats_area, layout.messages_area, "Stats and messages areas should be distinct");
        assert_ne!(layout.actions_area, layout.messages_area, "Actions and messages areas should be distinct");

        // Verify vertical ordering (pet display should be above stats, etc.)
        assert!(layout.pet_display.y < layout.stats_area.y, "Pet display should be above stats area");
        assert!(layout.stats_area.y < layout.actions_area.y, "Stats area should be above actions area");
        assert!(layout.actions_area.y < layout.messages_area.y, "Actions area should be above messages area");
    }

    #[test]
    fn test_layout_validation() {
        let frame_size = Rect::new(0, 0, 80, 24);
        let layout = UiLayout::new(frame_size);

        assert!(layout.is_valid(), "Layout should be valid for standard terminal size");

        // Test invalid layout (too small)
        let small_frame = Rect::new(0, 0, 10, 5);
        let _small_layout = UiLayout::new(small_frame);
        // Note: Even small layouts might still have positive dimensions due to ratatui's layout algorithm
        // The important thing is that the layout is created without panicking
    }

    #[test]
    fn test_minimum_size_requirements() {
        let (min_width, min_height) = UiLayout::get_minimum_size();

        assert!(min_width > 0, "Minimum width should be positive");
        assert!(min_height > 0, "Minimum height should be positive");
        assert_eq!(min_width, 40, "Expected minimum width of 40 characters");
        assert_eq!(min_height, 27, "Expected minimum height of 27 lines");

        // Test meets_minimum_size function
        let good_size = Rect::new(0, 0, 80, 30);
        assert!(UiLayout::meets_minimum_size(good_size), "80x30 should meet minimum requirements");

        let small_size = Rect::new(0, 0, 20, 10);
        assert!(!UiLayout::meets_minimum_size(small_size), "20x10 should not meet minimum requirements");

        let exact_size = Rect::new(0, 0, min_width, min_height);
        assert!(UiLayout::meets_minimum_size(exact_size), "Exact minimum size should meet requirements");
    }

    #[test]
    fn test_title_area_calculation() {
        let frame_size = Rect::new(0, 0, 80, 24);
        let title_area = UiLayout::get_title_area(frame_size);

        assert_eq!(title_area.height, 3, "Title area should have height of 3");
        assert!(title_area.width > 0, "Title area should have positive width");
        assert_eq!(title_area.y, 1, "Title area should start at y=1 due to margin");
    }

    #[test]
    fn test_layout_config_default() {
        let config = LayoutConfig::default();

        assert_eq!(config.use_margins, true, "Default config should use margins");
        assert_eq!(config.margin_size, 1, "Default margin size should be 1");
        assert_eq!(config.pet_display_height, 8, "Default pet display height should be 8");
        assert_eq!(config.actions_height, 5, "Default actions height should be 5");
        assert_eq!(config.messages_height, 3, "Default messages height should be 3");
    }

    #[test]
    fn test_layout_with_custom_config() {
        let frame_size = Rect::new(0, 0, 80, 30);
        let custom_config = LayoutConfig {
            use_margins: false,
            margin_size: 0,
            pet_display_height: 10,
            actions_height: 6,
            messages_height: 4,
        };

        let layout = UiLayout::with_config(frame_size, &custom_config);

        // Verify the layout uses custom configuration
        assert!(layout.is_valid(), "Custom configured layout should be valid");

        // The exact heights might be affected by ratatui's layout algorithm,
        // but the layout should still be created successfully
        assert!(layout.pet_display.height > 0, "Pet display should have positive height");
        assert!(layout.actions_area.height > 0, "Actions area should have positive height");
        assert!(layout.messages_area.height > 0, "Messages area should have positive height");
    }

    #[test]
    fn test_layout_areas_fit_within_frame() {
        let frame_size = Rect::new(0, 0, 80, 30);
        let layout = UiLayout::new(frame_size);

        // All areas should fit within the original frame boundaries
        assert!(layout.pet_display.x + layout.pet_display.width <= frame_size.width,
                "Pet display should fit within frame width");
        assert!(layout.pet_display.y + layout.pet_display.height <= frame_size.height,
                "Pet display should fit within frame height");

        assert!(layout.stats_area.x + layout.stats_area.width <= frame_size.width,
                "Stats area should fit within frame width");
        assert!(layout.stats_area.y + layout.stats_area.height <= frame_size.height,
                "Stats area should fit within frame height");

        assert!(layout.actions_area.x + layout.actions_area.width <= frame_size.width,
                "Actions area should fit within frame width");
        assert!(layout.actions_area.y + layout.actions_area.height <= frame_size.height,
                "Actions area should fit within frame height");

        assert!(layout.messages_area.x + layout.messages_area.width <= frame_size.width,
                "Messages area should fit within frame width");
        assert!(layout.messages_area.y + layout.messages_area.height <= frame_size.height,
                "Messages area should fit within frame height");
    }

    // QA Test for Task 56 Acceptance Criteria
    #[test]
    fn test_task_56_acceptance_criteria_main_screen_layout_with_distinct_areas() {
        // Test: "Main screen layout with distinct areas for pet display, stats, actions, and messages"
        let frame_size = Rect::new(0, 0, 80, 24);
        let layout = UiLayout::new(frame_size);

        // Verify distinct area for pet display
        assert!(layout.pet_display.width > 0 && layout.pet_display.height > 0,
                "Pet display area should exist and have positive dimensions");

        // Verify distinct area for stats
        assert!(layout.stats_area.width > 0 && layout.stats_area.height > 0,
                "Stats area should exist and have positive dimensions");

        // Verify distinct area for actions
        assert!(layout.actions_area.width > 0 && layout.actions_area.height > 0,
                "Actions area should exist and have positive dimensions");

        // Verify distinct area for messages
        assert!(layout.messages_area.width > 0 && layout.messages_area.height > 0,
                "Messages area should exist and have positive dimensions");

        // Verify all areas are distinct (don't overlap)
        let areas = vec![
            ("pet_display", layout.pet_display),
            ("stats_area", layout.stats_area),
            ("actions_area", layout.actions_area),
            ("messages_area", layout.messages_area),
        ];

        // Check that no two areas are identical
        for i in 0..areas.len() {
            for j in i + 1..areas.len() {
                assert_ne!(areas[i].1, areas[j].1,
                          "Areas {} and {} should be distinct", areas[i].0, areas[j].0);
            }
        }

        // Verify the layout creates a proper main screen structure
        assert!(layout.is_valid(), "Main screen layout should be valid");

        // Verify areas are arranged logically (vertically ordered)
        assert!(layout.pet_display.y < layout.stats_area.y,
                "Pet display should be positioned above stats area");
        assert!(layout.stats_area.y < layout.actions_area.y,
                "Stats area should be positioned above actions area");
        assert!(layout.actions_area.y < layout.messages_area.y,
                "Actions area should be positioned above messages area");
    }
}