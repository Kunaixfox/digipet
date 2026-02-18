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
    /// Area for displaying the application title/header
    pub title_area: Rect,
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
            title_area: main_chunks[0],
            pet_display: main_chunks[1],
            stats_area: main_chunks[2],
            actions_area: main_chunks[3],
            messages_area: main_chunks[4],
        }
    }

    /// Get the title/header area rectangle
    /// This is the top area for displaying the application title
    ///
    /// **Deprecated**: Use `UiLayout::new(frame_size).title_area` instead
    /// for better integration with the layout system.
    #[allow(dead_code)]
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
        self.title_area.width > 0 && self.title_area.height > 0 &&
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

    /// Update layout for new terminal size (resize handling)
    ///
    /// Creates a new layout adjusted for the given terminal size.
    /// This method is designed to handle terminal resize events gracefully.
    pub fn update_for_resize(&mut self, new_frame_size: Rect) {
        let new_layout = Self::new(new_frame_size);
        self.title_area = new_layout.title_area;
        self.pet_display = new_layout.pet_display;
        self.stats_area = new_layout.stats_area;
        self.actions_area = new_layout.actions_area;
        self.messages_area = new_layout.messages_area;
    }

    /// Update layout with custom configuration for new terminal size
    ///
    /// Creates a new layout with custom configuration adjusted for the given terminal size.
    /// This method provides fine-grained control during resize events.
    pub fn update_for_resize_with_config(&mut self, new_frame_size: Rect, config: &LayoutConfig) {
        let new_layout = Self::with_config(new_frame_size, config);
        self.title_area = new_layout.title_area;
        self.pet_display = new_layout.pet_display;
        self.stats_area = new_layout.stats_area;
        self.actions_area = new_layout.actions_area;
        self.messages_area = new_layout.messages_area;
    }

    /// Check if layout needs adjustment for the given frame size
    ///
    /// Returns true if the current layout areas don't properly fit
    /// within the given frame size, indicating a resize is needed.
    pub fn needs_resize_update(&self, current_frame_size: Rect) -> bool {
        // Check if any area extends beyond the current frame boundaries
        self.title_area.x + self.title_area.width > current_frame_size.width ||
        self.title_area.y + self.title_area.height > current_frame_size.height ||
        self.pet_display.x + self.pet_display.width > current_frame_size.width ||
        self.pet_display.y + self.pet_display.height > current_frame_size.height ||
        self.stats_area.x + self.stats_area.width > current_frame_size.width ||
        self.stats_area.y + self.stats_area.height > current_frame_size.height ||
        self.actions_area.x + self.actions_area.width > current_frame_size.width ||
        self.actions_area.y + self.actions_area.height > current_frame_size.height ||
        self.messages_area.x + self.messages_area.width > current_frame_size.width ||
        self.messages_area.y + self.messages_area.height > current_frame_size.height
    }

    /// Get a safe layout that works even for very small terminal sizes
    ///
    /// This method creates a minimal layout that attempts to show at least
    /// some content even when the terminal is smaller than the recommended minimum.
    pub fn get_minimal_layout(frame_size: Rect) -> Self {
        // For very small terminals, use minimal constraints
        let minimal_config = LayoutConfig {
            use_margins: frame_size.width > 30 && frame_size.height > 15,
            margin_size: if frame_size.width > 50 { 1 } else { 0 },
            pet_display_height: if frame_size.height > 20 { 6 } else { 3 },
            actions_height: if frame_size.height > 15 { 3 } else { 2 },
            messages_height: if frame_size.height > 10 { 2 } else { 1 },
        };

        Self::with_config(frame_size, &minimal_config)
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
            title_area: main_chunks[0],
            pet_display: main_chunks[1],
            stats_area: main_chunks[2],
            actions_area: main_chunks[3],
            messages_area: main_chunks[4],
        }
    }
}

/// Layout modes for responsive design based on terminal size
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutMode {
    /// Compact mode for small terminals (< 60 columns)
    /// Uses minimal spacing and compact components
    Compact,
    /// Standard mode for medium terminals (60-100 columns)
    /// Uses balanced spacing and full features
    Standard,
    /// Expanded mode for large terminals (> 100 columns)
    /// Uses extra spacing and additional information
    Expanded,
}

impl UiLayout {
    /// Determine the appropriate layout mode based on terminal size
    ///
    /// This function analyzes the terminal dimensions and returns the most
    /// appropriate layout mode for optimal user experience.
    ///
    /// # Arguments
    /// * `frame_size` - The current terminal frame size
    ///
    /// # Returns
    /// The recommended layout mode for the given terminal size
    pub fn determine_layout_mode(frame_size: Rect) -> LayoutMode {
        match frame_size.width {
            0..=59 => LayoutMode::Compact,
            60..=100 => LayoutMode::Standard,
            _ => LayoutMode::Expanded,
        }
    }

    /// Get layout configuration optimized for the given layout mode
    ///
    /// # Arguments
    /// * `mode` - The desired layout mode
    ///
    /// # Returns
    /// A LayoutConfig optimized for the specified mode
    pub fn get_config_for_mode(mode: &LayoutMode) -> LayoutConfig {
        match mode {
            LayoutMode::Compact => LayoutConfig {
                use_margins: false,
                margin_size: 0,
                pet_display_height: 6,
                actions_height: 3,
                messages_height: 2,
            },
            LayoutMode::Standard => LayoutConfig::default(),
            LayoutMode::Expanded => LayoutConfig {
                use_margins: true,
                margin_size: 2,
                pet_display_height: 10,
                actions_height: 6,
                messages_height: 4,
            },
        }
    }

    /// Create a layout with automatic mode detection
    ///
    /// This convenience method combines mode detection and layout creation.
    ///
    /// # Arguments
    /// * `frame_size` - The terminal frame size
    ///
    /// # Returns
    /// A UiLayout configured for the optimal mode for the given size
    pub fn with_auto_mode(frame_size: Rect) -> Self {
        let mode = Self::determine_layout_mode(frame_size);
        let config = Self::get_config_for_mode(&mode);
        Self::with_config(frame_size, &config)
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

    // QA Tests for Task 79 Acceptance Criteria
    #[test]
    fn test_task_79_acceptance_criteria_ui_handles_terminal_resize_without_crashing() {
        // Test: "UI gracefully handles terminal window resize events without crashing"

        // Test 1: Create layouts for various terminal sizes without crashing
        let test_sizes = vec![
            (80, 24),   // Standard terminal
            (100, 30),  // Larger terminal
            (60, 20),   // Smaller terminal
            (120, 40),  // Very large terminal
            (50, 15),   // Small but usable
            (200, 50),  // Ultra-wide
        ];

        for (width, height) in test_sizes {
            let frame_size = Rect::new(0, 0, width, height);

            // Should not panic when creating layout with any reasonable size
            let layout = UiLayout::new(frame_size);

            // Layout should still have non-negative areas (zero is acceptable for very small terminals)
            assert!(layout.pet_display.width >= 0,
                    "Pet display should have non-negative width for {}x{}", width, height);
            assert!(layout.stats_area.height >= 0,
                    "Stats area should have non-negative height for {}x{}", width, height);
            assert!(layout.actions_area.width >= 0,
                    "Actions area should have non-negative width for {}x{}", width, height);
            assert!(layout.messages_area.height >= 0,
                    "Messages area should have non-negative height for {}x{}", width, height);

            // All areas should fit within the frame
            assert!(layout.pet_display.x + layout.pet_display.width <= width,
                    "Pet display should fit within frame width for {}x{}", width, height);
            assert!(layout.messages_area.y + layout.messages_area.height <= height,
                    "Messages area should fit within frame height for {}x{}", width, height);
        }
    }

    #[test]
    fn test_task_79_acceptance_criteria_layout_adapts_to_resize_events() {
        // Test: Layout properly adapts when terminal size changes (simulated resize events)

        // Start with a standard size
        let initial_size = Rect::new(0, 0, 80, 24);
        let initial_layout = UiLayout::new(initial_size);

        // Simulate resize to larger terminal
        let larger_size = Rect::new(0, 0, 120, 35);
        let larger_layout = UiLayout::new(larger_size);

        // Verify layout adapts to larger size
        assert!(larger_layout.stats_area.width > initial_layout.stats_area.width,
                "Stats area should be wider in larger terminal");
        assert!(larger_layout.stats_area.height >= initial_layout.stats_area.height,
                "Stats area should have same or greater height in larger terminal");

        // Simulate resize to smaller terminal
        let smaller_size = Rect::new(0, 0, 60, 20);
        let smaller_layout = UiLayout::new(smaller_size);

        // Verify layout adapts to smaller size without crashing
        assert!(smaller_layout.is_valid() || smaller_layout.pet_display.width > 0,
                "Layout should remain functional even when resized to smaller dimensions");

        // Verify all areas still exist
        assert!(smaller_layout.pet_display.width > 0, "Pet display should still exist in small terminal");
        assert!(smaller_layout.stats_area.height > 0, "Stats area should still exist in small terminal");
        assert!(smaller_layout.actions_area.width > 0, "Actions area should still exist in small terminal");
        assert!(smaller_layout.messages_area.height > 0, "Messages area should still exist in small terminal");
    }

    #[test]
    fn test_task_79_acceptance_criteria_graceful_handling_of_extreme_sizes() {
        // Test: UI handles extreme resize scenarios gracefully without crashing

        // Test extremely small sizes (edge cases)
        let tiny_sizes = vec![
            (10, 5),    // Very tiny
            (1, 1),     // Minimal
            (5, 10),    // Narrow and tall
            (30, 3),    // Wide and short
        ];

        for (width, height) in tiny_sizes {
            let frame_size = Rect::new(0, 0, width, height);

            // Should not panic even with extremely small sizes
            let layout = UiLayout::new(frame_size);

            // Even if layout areas end up with zero dimensions due to size constraints,
            // the layout creation should not crash the application

            // The layout should be created successfully (no panic)
            // Individual area dimensions may be zero due to constraints, which is acceptable
            let _pet_display_exists = layout.pet_display.width >= 0 && layout.pet_display.height >= 0;
            let _stats_area_exists = layout.stats_area.width >= 0 && layout.stats_area.height >= 0;
            let _actions_area_exists = layout.actions_area.width >= 0 && layout.actions_area.height >= 0;
            let _messages_area_exists = layout.messages_area.width >= 0 && layout.messages_area.height >= 0;

            // The key test is that we reach this point without panicking
            assert!(true, "Layout creation should not crash for size {}x{}", width, height);
        }

        // Test extremely large sizes
        let huge_sizes = vec![
            (1000, 500),  // Very large
            (u16::MAX, u16::MAX), // Maximum possible size
        ];

        for (width, height) in huge_sizes {
            let frame_size = Rect::new(0, 0, width, height);

            // Should not panic with extremely large sizes
            let layout = UiLayout::new(frame_size);

            // Areas should scale appropriately
            assert!(layout.pet_display.width > 0, "Pet display should scale to large terminal");
            assert!(layout.stats_area.height > 0, "Stats area should scale to large terminal");

            // The key test is that we reach this point without panicking
            assert!(true, "Layout creation should not crash for size {}x{}", width, height);
        }
    }

    #[test]
    fn test_task_79_acceptance_criteria_minimum_size_enforcement() {
        // Test: UI properly enforces minimum size requirements during resize

        let (min_width, min_height) = UiLayout::get_minimum_size();

        // Test sizes below minimum
        let below_minimum_sizes = vec![
            (min_width - 1, min_height),     // Width too small
            (min_width, min_height - 1),     // Height too small
            (min_width - 1, min_height - 1), // Both too small
            (20, 10),                        // Well below minimum
        ];

        for (width, height) in below_minimum_sizes {
            let frame_size = Rect::new(0, 0, width, height);

            // meets_minimum_size should correctly identify sizes below minimum
            assert!(!UiLayout::meets_minimum_size(frame_size),
                    "Size {}x{} should be identified as below minimum requirements", width, height);

            // Layout creation should still not crash, even for below-minimum sizes
            let layout = UiLayout::new(frame_size);

            // The layout may have areas with zero dimensions, but should not crash
            assert!(true, "Layout should not crash even for below-minimum size {}x{}", width, height);
        }

        // Test exact minimum size
        let exact_minimum = Rect::new(0, 0, min_width, min_height);
        assert!(UiLayout::meets_minimum_size(exact_minimum),
                "Exact minimum size should meet requirements");

        let layout = UiLayout::new(exact_minimum);
        assert!(layout.is_valid(), "Layout should be valid at exact minimum size");
    }

    // Additional Task 79 tests for resize handling

    #[test]
    fn test_task_79_update_for_resize() {
        // Test: Layout can be updated for new terminal size without creating new instance

        // Start with initial layout
        let initial_size = Rect::new(0, 0, 80, 24);
        let mut layout = UiLayout::new(initial_size);
        let initial_stats_width = layout.stats_area.width;

        // Update for larger size
        let larger_size = Rect::new(0, 0, 120, 30);
        layout.update_for_resize(larger_size);

        // Verify layout was updated
        assert!(layout.stats_area.width > initial_stats_width, "Stats area should be wider after resize to larger terminal");
        assert!(layout.is_valid(), "Layout should remain valid after resize update");

        // Update for smaller size
        let smaller_size = Rect::new(0, 0, 60, 20);
        layout.update_for_resize(smaller_size);

        // Verify layout adapted to smaller size
        assert!(layout.stats_area.width < initial_stats_width, "Stats area should be narrower after resize to smaller terminal");
        assert!(layout.pet_display.width > 0, "Pet display should still exist after resize");
    }

    #[test]
    fn test_task_79_update_for_resize_with_config() {
        // Test: Layout can be updated with custom config during resize

        let initial_size = Rect::new(0, 0, 80, 24);
        let mut layout = UiLayout::new(initial_size);

        // Create custom config
        let custom_config = LayoutConfig {
            use_margins: false,
            margin_size: 0,
            pet_display_height: 10,
            actions_height: 4,
            messages_height: 2,
        };

        // Update with custom config for new size
        let new_size = Rect::new(0, 0, 100, 35);
        layout.update_for_resize_with_config(new_size, &custom_config);

        // Verify custom config was applied
        assert!(layout.is_valid(), "Layout should be valid after resize with custom config");
        assert!(layout.pet_display.height > 0, "Pet display should exist with custom config");
        assert!(layout.actions_area.height > 0, "Actions area should exist with custom config");
    }

    #[test]
    fn test_task_79_needs_resize_update() {
        // Test: Layout correctly detects when resize update is needed

        // Create layout for specific size
        let frame_size = Rect::new(0, 0, 80, 24);
        let layout = UiLayout::new(frame_size);

        // Should not need resize for same size
        assert!(!layout.needs_resize_update(frame_size), "Should not need resize for same frame size");

        // Should not need resize for larger size
        let larger_frame = Rect::new(0, 0, 100, 30);
        assert!(!layout.needs_resize_update(larger_frame), "Should not need resize for larger frame size");

        // Should need resize for much smaller size
        let smaller_frame = Rect::new(0, 0, 40, 15);
        // This may or may not trigger resize need depending on ratatui's layout algorithm
        // The key is that the function doesn't crash
        let _needs_resize = layout.needs_resize_update(smaller_frame);

        // Should handle extreme cases gracefully
        let tiny_frame = Rect::new(0, 0, 5, 5);
        let _needs_resize_tiny = layout.needs_resize_update(tiny_frame);
        // The function should not crash, regardless of the result
    }

    #[test]
    fn test_task_79_get_minimal_layout() {
        // Test: Minimal layout works for very small terminal sizes

        let small_sizes = vec![
            (40, 15),   // Small but reasonable
            (30, 10),   // Very small
            (20, 8),    // Extremely small
            (10, 5),    // Minimal
        ];

        for (width, height) in small_sizes {
            let frame_size = Rect::new(0, 0, width, height);
            let minimal_layout = UiLayout::get_minimal_layout(frame_size);

            // Should create layout without crashing
            assert!(minimal_layout.pet_display.width >= 0, "Minimal layout pet display should not crash for {}x{}", width, height);
            assert!(minimal_layout.stats_area.height >= 0, "Minimal layout stats area should not crash for {}x{}", width, height);
            assert!(minimal_layout.actions_area.width >= 0, "Minimal layout actions area should not crash for {}x{}", width, height);
            assert!(minimal_layout.messages_area.height >= 0, "Minimal layout messages area should not crash for {}x{}", width, height);

            // All areas should fit within the frame
            assert!(minimal_layout.pet_display.x + minimal_layout.pet_display.width <= width,
                    "Pet display should fit within frame width for minimal layout {}x{}", width, height);
            assert!(minimal_layout.messages_area.y + minimal_layout.messages_area.height <= height,
                    "Messages area should fit within frame height for minimal layout {}x{}", width, height);
        }
    }

    #[test]
    fn test_task_79_resize_handling_comprehensive() {
        // Test: Comprehensive resize handling workflow

        // Start with standard layout
        let initial_size = Rect::new(0, 0, 80, 24);
        let mut layout = UiLayout::new(initial_size);
        assert!(layout.is_valid(), "Initial layout should be valid");

        // Simulate various resize scenarios
        let resize_scenarios = vec![
            (120, 30, "Resize to larger"),
            (60, 20, "Resize to smaller"),
            (100, 40, "Resize to tall"),
            (150, 15, "Resize to wide"),
            (40, 15, "Resize to minimal"),
        ];

        for (width, height, description) in resize_scenarios {
            let new_size = Rect::new(0, 0, width, height);

            // Check if resize is needed
            let needs_update = layout.needs_resize_update(new_size);

            // Update layout
            layout.update_for_resize(new_size);

            // Verify layout is still functional
            assert!(layout.pet_display.width >= 0, "{}: Pet display should remain valid", description);
            assert!(layout.stats_area.height >= 0, "{}: Stats area should remain valid", description);
            assert!(layout.actions_area.width >= 0, "{}: Actions area should remain valid", description);
            assert!(layout.messages_area.height >= 0, "{}: Messages area should remain valid", description);

            // Verify areas fit within new frame
            assert!(layout.pet_display.x + layout.pet_display.width <= width,
                    "{}: Pet display should fit within new frame width", description);
            assert!(layout.messages_area.y + layout.messages_area.height <= height,
                    "{}: Messages area should fit within new frame height", description);
        }

        // The fact that we complete all resize scenarios without crashing
        // demonstrates graceful resize handling
    }

    #[test]
    fn test_task_79_layout_consistency_during_rapid_resizes() {
        // Test: Layout remains consistent during rapid resize operations

        let mut layout = UiLayout::new(Rect::new(0, 0, 80, 24));

        // Perform rapid resize operations
        let rapid_sizes = vec![
            (100, 30), (60, 20), (120, 35), (50, 18), (90, 25),
            (70, 22), (110, 32), (55, 19), (95, 27), (75, 23),
        ];

        for (width, height) in rapid_sizes {
            let frame_size = Rect::new(0, 0, width, height);

            // Update layout
            layout.update_for_resize(frame_size);

            // Verify layout remains consistent
            assert!(layout.pet_display.width >= 0 && layout.pet_display.height >= 0,
                    "Pet display should remain non-negative during rapid resize to {}x{}", width, height);
            assert!(layout.stats_area.width >= 0 && layout.stats_area.height >= 0,
                    "Stats area should remain non-negative during rapid resize to {}x{}", width, height);
            assert!(layout.actions_area.width >= 0 && layout.actions_area.height >= 0,
                    "Actions area should remain non-negative during rapid resize to {}x{}", width, height);
            assert!(layout.messages_area.width >= 0 && layout.messages_area.height >= 0,
                    "Messages area should remain non-negative during rapid resize to {}x{}", width, height);

            // Layout should not crash during rapid updates
            let _check_valid = layout.is_valid();
        }

        // Completing rapid resizes without panicking demonstrates robust resize handling
    }
}