/// Sleep display component for DigiPet TUI application
///
/// This module provides UI components and functionality for displaying sleep state
/// information and managing the sleep state interface.
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::pet::Pet;
use chrono::{DateTime, Utc, Duration};

/// Sleep display component that shows sleep status and related information
pub struct SleepDisplay {
    /// The area allocated for sleep display
    area: Rect,
    /// Whether to show borders around the display
    show_borders: bool,
    /// Title for the sleep display
    title: String,
    /// Current sleep status
    sleep_status: SleepStatus,
}

/// Represents the different sleep states for display purposes
#[derive(Debug, Clone, PartialEq)]
pub enum SleepStatus {
    /// Pet is awake and not sleeping
    Awake,
    /// Pet is currently sleeping
    Sleeping {
        /// When the pet started sleeping
        start_time: DateTime<Utc>,
        /// Duration the pet has been sleeping
        duration: Duration,
    },
    /// Pet just woke up (transition state)
    JustAwoke,
}

impl SleepDisplay {
    /// Create a new sleep display component
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the sleep display within
    ///
    /// # Returns
    /// A new SleepDisplay instance configured for the given area
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            show_borders: true,
            title: "Sleep Status".to_string(),
            sleep_status: SleepStatus::Awake,
        }
    }

    /// Create a sleep display without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the sleep display within
    ///
    /// # Returns
    /// A new SleepDisplay instance without borders
    pub fn without_borders(area: Rect) -> Self {
        Self {
            area,
            show_borders: false,
            title: String::new(),
            sleep_status: SleepStatus::Awake,
        }
    }

    /// Set a custom title for the sleep display
    ///
    /// # Arguments
    /// * `title` - The title to display
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_title<S: Into<String>>(mut self, title: S) -> Self {
        self.title = title.into();
        self
    }

    /// Update the sleep status based on current pet state
    ///
    /// # Arguments
    /// * `pet` - The pet to check sleep status for
    pub fn update_sleep_status(&mut self, pet: &Pet) {
        let now = Utc::now();

        if pet.is_sleeping {
            if let Some(start_time) = pet.sleep_start_time {
                let duration = now - start_time;
                self.sleep_status = SleepStatus::Sleeping { start_time, duration };
            } else {
                // Sleeping but no start time recorded - treat as just started
                self.sleep_status = SleepStatus::Sleeping {
                    start_time: now,
                    duration: Duration::zero(),
                };
            }
        } else {
            // Check if pet just woke up (was sleeping in previous update)
            if matches!(self.sleep_status, SleepStatus::Sleeping { .. }) {
                self.sleep_status = SleepStatus::JustAwoke;
            } else {
                self.sleep_status = SleepStatus::Awake;
            }
        }
    }

    /// Get the current sleep status
    ///
    /// # Returns
    /// The current sleep status
    pub fn get_sleep_status(&self) -> &SleepStatus {
        &self.sleep_status
    }

    /// Check if the pet is currently sleeping
    ///
    /// # Returns
    /// true if the pet is sleeping, false otherwise
    pub fn is_sleeping(&self) -> bool {
        matches!(self.sleep_status, SleepStatus::Sleeping { .. })
    }

    /// Get a text description of the current sleep status
    ///
    /// # Returns
    /// A formatted string describing the sleep state
    pub fn get_sleep_status_text(&self) -> String {
        match &self.sleep_status {
            SleepStatus::Awake => "Pet is awake and active".to_string(),
            SleepStatus::Sleeping { duration, .. } => {
                let hours = duration.num_hours();
                let minutes = duration.num_minutes() % 60;
                format!("Sleeping for {}h {}m", hours, minutes)
            }
            SleepStatus::JustAwoke => "Pet just woke up!".to_string(),
        }
    }

    /// Get the sleep indicator symbol based on current status
    ///
    /// # Returns
    /// A string symbol representing the sleep state
    pub fn get_sleep_indicator(&self) -> &'static str {
        match &self.sleep_status {
            SleepStatus::Awake => "○", // Empty circle for awake
            SleepStatus::Sleeping { .. } => "●", // Filled circle for sleeping
            SleepStatus::JustAwoke => "◐", // Half circle for just awoke
        }
    }

    /// Get the color for the sleep indicator based on current status
    ///
    /// # Returns
    /// The appropriate color for the current sleep state
    pub fn get_sleep_indicator_color(&self) -> Color {
        match &self.sleep_status {
            SleepStatus::Awake => Color::Green, // Green for awake/active
            SleepStatus::Sleeping { .. } => Color::Blue, // Blue for sleeping
            SleepStatus::JustAwoke => Color::Yellow, // Yellow for transition
        }
    }

    /// Render the sleep display component
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    pub fn render(&mut self, frame: &mut Frame) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Create the content based on sleep status
        let content = self.create_sleep_content();

        // Create paragraph widget
        let paragraph = Paragraph::new(content)
            .style(Style::default().fg(Color::White));

        // Render the paragraph
        frame.render_widget(paragraph, render_area);
    }

    /// Create the content lines for the sleep display
    ///
    /// # Returns
    /// Vector of formatted lines for display
    fn create_sleep_content(&self) -> Vec<Line<'static>> {
        match &self.sleep_status {
            SleepStatus::Awake => vec![
                Line::from(vec![
                    Span::styled(
                        self.get_sleep_indicator(),
                        Style::default()
                            .fg(self.get_sleep_indicator_color())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(
                        "Awake",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(Span::styled(
                    "Pet is active",
                    Style::default().fg(Color::Gray),
                )),
            ],
            SleepStatus::Sleeping { duration, .. } => {
                let hours = duration.num_hours();
                let minutes = duration.num_minutes() % 60;
                let seconds = duration.num_seconds() % 60;

                let time_text = if hours > 0 {
                    format!("{}h {}m {}s", hours, minutes, seconds)
                } else if minutes > 0 {
                    format!("{}m {}s", minutes, seconds)
                } else {
                    format!("{}s", seconds)
                };

                vec![
                    Line::from(vec![
                        Span::styled(
                            self.get_sleep_indicator(),
                            Style::default()
                                .fg(self.get_sleep_indicator_color())
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" "),
                        Span::styled(
                            "Sleeping",
                            Style::default()
                                .fg(Color::Blue)
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::raw("Duration: "),
                        Span::styled(
                            time_text,
                            Style::default()
                                .fg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(Span::styled(
                        "Actions disabled",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::ITALIC),
                    )),
                ]
            }
            SleepStatus::JustAwoke => vec![
                Line::from(vec![
                    Span::styled(
                        self.get_sleep_indicator(),
                        Style::default()
                            .fg(self.get_sleep_indicator_color())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(
                        "Just Awoke",
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(Span::styled(
                    "Pet is refreshed!",
                    Style::default().fg(Color::Green),
                )),
            ],
        }
    }

    /// Update the display area for this sleep display
    ///
    /// # Arguments
    /// * `new_area` - The new rectangular area to use for rendering
    pub fn update_area(&mut self, new_area: Rect) {
        self.area = new_area;
    }

    /// Get the current display area
    ///
    /// # Returns
    /// The rectangular area currently used for rendering
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Get the effective rendering area (excluding borders if present)
    ///
    /// # Returns
    /// The rectangular area available for content rendering
    pub fn get_content_area(&self) -> Rect {
        if self.show_borders {
            Rect {
                x: self.area.x + 1,
                y: self.area.y + 1,
                width: self.area.width.saturating_sub(2),
                height: self.area.height.saturating_sub(2),
            }
        } else {
            self.area
        }
    }

    /// Check if actions should be disabled based on sleep state
    ///
    /// This provides information for the action menu to properly disable
    /// actions when the pet is sleeping.
    ///
    /// # Returns
    /// true if actions should be disabled due to sleep state
    pub fn should_disable_actions(&self) -> bool {
        matches!(self.sleep_status, SleepStatus::Sleeping { .. })
    }

    /// Get the reason why actions are disabled (if they are)
    ///
    /// # Returns
    /// Optional string explaining why actions are disabled
    pub fn get_action_disable_reason(&self) -> Option<String> {
        if self.should_disable_actions() {
            Some("Pet is sleeping".to_string())
        } else {
            None
        }
    }

    /// Get minimum sleep duration information
    ///
    /// # Returns
    /// Information about minimum sleep duration for display purposes
    pub fn get_min_sleep_info(&self) -> String {
        "Minimum sleep: 1 hour".to_string()
    }

    /// Check if enough time has passed for the pet to wake up naturally
    ///
    /// # Arguments
    /// * `min_sleep_hours` - Minimum sleep duration in hours
    ///
    /// # Returns
    /// true if the pet can wake up naturally
    pub fn can_wake_naturally(&self, min_sleep_hours: i64) -> bool {
        match &self.sleep_status {
            SleepStatus::Sleeping { duration, .. } => {
                duration.num_hours() >= min_sleep_hours
            }
            _ => false,
        }
    }

    /// Get sleep progress as a percentage (for potential progress bar)
    ///
    /// # Arguments
    /// * `target_sleep_hours` - Target sleep duration in hours
    ///
    /// # Returns
    /// Sleep progress as a percentage (0.0 to 1.0)
    pub fn get_sleep_progress(&self, target_sleep_hours: i64) -> f32 {
        match &self.sleep_status {
            SleepStatus::Sleeping { duration, .. } => {
                let progress = duration.num_minutes() as f32 / (target_sleep_hours * 60) as f32;
                progress.min(1.0).max(0.0)
            }
            _ => 0.0,
        }
    }
}

impl Default for SleepDisplay {
    fn default() -> Self {
        Self::new(Rect::new(0, 0, 20, 5))
    }
}

/// Helper function to format duration for display
///
/// # Arguments
/// * `duration` - The duration to format
///
/// # Returns
/// A human-readable string representation of the duration
#[allow(dead_code)]
pub fn format_sleep_duration(duration: Duration) -> String {
    let hours = duration.num_hours();
    let minutes = duration.num_minutes() % 60;
    let seconds = duration.num_seconds() % 60;

    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}

/// Helper function to check if pet should naturally wake up
///
/// # Arguments
/// * `pet` - The pet to check
/// * `min_hours` - Minimum sleep hours required
///
/// # Returns
/// true if the pet should naturally wake up
#[allow(dead_code)]
pub fn should_pet_wake_naturally(pet: &Pet, min_hours: i64) -> bool {
    if !pet.is_sleeping {
        return false;
    }

    if let Some(start_time) = pet.sleep_start_time {
        let now = Utc::now();
        let duration = now - start_time;
        duration.num_hours() >= min_hours
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use ratatui::layout::Rect;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    #[test]
    fn test_sleep_display_creation() {
        let area = Rect::new(0, 0, 20, 10);
        let display = SleepDisplay::new(area);

        assert_eq!(display.area, area);
        assert_eq!(display.show_borders, true);
        assert_eq!(display.title, "Sleep Status");
        assert_eq!(display.sleep_status, SleepStatus::Awake);
    }

    #[test]
    fn test_sleep_display_without_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let display = SleepDisplay::without_borders(area);

        assert_eq!(display.show_borders, false);
        assert_eq!(display.title, "");
    }

    #[test]
    fn test_sleep_display_with_custom_title() {
        let area = Rect::new(0, 0, 20, 10);
        let display = SleepDisplay::new(area).with_title("Pet Sleep");

        assert_eq!(display.title, "Pet Sleep");
    }

    #[test]
    fn test_update_sleep_status_awake_pet() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);
        let pet = create_test_pet();

        display.update_sleep_status(&pet);

        assert_eq!(display.sleep_status, SleepStatus::Awake);
        assert!(!display.is_sleeping());
        assert!(!display.should_disable_actions());
        assert_eq!(display.get_action_disable_reason(), None);
    }

    #[test]
    fn test_update_sleep_status_sleeping_pet() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);
        let mut pet = create_test_pet();

        // Make pet sleep
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(Utc::now() - Duration::hours(1));

        display.update_sleep_status(&pet);

        assert!(display.is_sleeping());
        assert!(display.should_disable_actions());
        assert_eq!(display.get_action_disable_reason(), Some("Pet is sleeping".to_string()));

        if let SleepStatus::Sleeping { duration, .. } = display.sleep_status {
            assert!(duration.num_hours() >= 0);
        } else {
            panic!("Expected sleeping status");
        }
    }

    #[test]
    fn test_sleep_status_text() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);

        // Test awake status
        assert_eq!(display.get_sleep_status_text(), "Pet is awake and active");

        // Test sleeping status
        let start_time = Utc::now() - Duration::hours(2) - Duration::minutes(30);
        display.sleep_status = SleepStatus::Sleeping {
            start_time,
            duration: Duration::hours(2) + Duration::minutes(30),
        };
        let text = display.get_sleep_status_text();
        assert!(text.contains("Sleeping for"));
        assert!(text.contains("2h"));
        assert!(text.contains("30m"));

        // Test just awoke status
        display.sleep_status = SleepStatus::JustAwoke;
        assert_eq!(display.get_sleep_status_text(), "Pet just woke up!");
    }

    #[test]
    fn test_sleep_indicator() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);

        // Test awake indicator
        assert_eq!(display.get_sleep_indicator(), "○");
        assert_eq!(display.get_sleep_indicator_color(), Color::Green);

        // Test sleeping indicator
        display.sleep_status = SleepStatus::Sleeping {
            start_time: Utc::now(),
            duration: Duration::hours(1),
        };
        assert_eq!(display.get_sleep_indicator(), "●");
        assert_eq!(display.get_sleep_indicator_color(), Color::Blue);

        // Test just awoke indicator
        display.sleep_status = SleepStatus::JustAwoke;
        assert_eq!(display.get_sleep_indicator(), "◐");
        assert_eq!(display.get_sleep_indicator_color(), Color::Yellow);
    }

    #[test]
    fn test_area_management() {
        let initial_area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(initial_area);

        assert_eq!(display.get_area(), initial_area);

        let new_area = Rect::new(5, 5, 30, 15);
        display.update_area(new_area);
        assert_eq!(display.get_area(), new_area);
    }

    #[test]
    fn test_content_area_calculation() {
        let area = Rect::new(10, 5, 20, 10);

        // Test with borders
        let display_with_borders = SleepDisplay::new(area);
        let content_area = display_with_borders.get_content_area();
        assert_eq!(content_area.x, 11);
        assert_eq!(content_area.y, 6);
        assert_eq!(content_area.width, 18);
        assert_eq!(content_area.height, 8);

        // Test without borders
        let display_without_borders = SleepDisplay::without_borders(area);
        let content_area_no_border = display_without_borders.get_content_area();
        assert_eq!(content_area_no_border, area);
    }

    #[test]
    fn test_can_wake_naturally() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);

        // Test awake pet cannot wake naturally
        assert!(!display.can_wake_naturally(1));

        // Test sleeping pet with insufficient sleep
        display.sleep_status = SleepStatus::Sleeping {
            start_time: Utc::now(),
            duration: Duration::minutes(30),
        };
        assert!(!display.can_wake_naturally(1));

        // Test sleeping pet with sufficient sleep
        display.sleep_status = SleepStatus::Sleeping {
            start_time: Utc::now(),
            duration: Duration::hours(2),
        };
        assert!(display.can_wake_naturally(1));
    }

    #[test]
    fn test_sleep_progress() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);

        // Test awake pet progress
        assert_eq!(display.get_sleep_progress(8), 0.0);

        // Test sleeping pet progress
        display.sleep_status = SleepStatus::Sleeping {
            start_time: Utc::now(),
            duration: Duration::hours(4), // 4 hours out of 8
        };
        let progress = display.get_sleep_progress(8);
        assert!((progress - 0.5).abs() < 0.01); // Should be ~50%

        // Test progress capped at 100%
        display.sleep_status = SleepStatus::Sleeping {
            start_time: Utc::now(),
            duration: Duration::hours(10), // More than target
        };
        assert_eq!(display.get_sleep_progress(8), 1.0);
    }

    #[test]
    fn test_min_sleep_info() {
        let area = Rect::new(0, 0, 20, 10);
        let display = SleepDisplay::new(area);

        assert_eq!(display.get_min_sleep_info(), "Minimum sleep: 1 hour");
    }

    #[test]
    fn test_format_sleep_duration_helper() {
        // Test seconds only
        let duration = Duration::seconds(45);
        assert_eq!(format_sleep_duration(duration), "45s");

        // Test minutes and seconds
        let duration = Duration::minutes(2) + Duration::seconds(30);
        assert_eq!(format_sleep_duration(duration), "2m 30s");

        // Test hours and minutes
        let duration = Duration::hours(1) + Duration::minutes(30) + Duration::seconds(45);
        assert_eq!(format_sleep_duration(duration), "1h 30m");
    }

    #[test]
    fn test_should_pet_wake_naturally_helper() {
        let mut pet = create_test_pet();

        // Test awake pet
        assert!(!should_pet_wake_naturally(&pet, 1));

        // Test sleeping pet without start time
        pet.is_sleeping = true;
        assert!(!should_pet_wake_naturally(&pet, 1));

        // Test sleeping pet with insufficient sleep
        pet.sleep_start_time = Some(Utc::now() - Duration::minutes(30));
        assert!(!should_pet_wake_naturally(&pet, 1));

        // Test sleeping pet with sufficient sleep
        pet.sleep_start_time = Some(Utc::now() - Duration::hours(2));
        assert!(should_pet_wake_naturally(&pet, 1));
    }

    #[test]
    fn test_sleep_status_transition() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = SleepDisplay::new(area);
        let mut pet = create_test_pet();

        // Start awake
        display.update_sleep_status(&pet);
        assert_eq!(display.sleep_status, SleepStatus::Awake);

        // Go to sleep
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(Utc::now());
        display.update_sleep_status(&pet);
        assert!(matches!(display.sleep_status, SleepStatus::Sleeping { .. }));

        // Wake up
        pet.is_sleeping = false;
        display.update_sleep_status(&pet);
        assert_eq!(display.sleep_status, SleepStatus::JustAwoke);

        // Stay awake (should transition from JustAwoke to Awake)
        display.update_sleep_status(&pet);
        assert_eq!(display.sleep_status, SleepStatus::Awake);
    }

    // QA Test for Task 73 Acceptance Criteria
    #[test]
    fn test_task_73_acceptance_criteria_ui_shows_sleeping_indicator() {
        // **Task 73 Acceptance Criteria Test**
        // Test: "UI shows 'sleeping' indicator during sleep"

        let area = Rect::new(0, 0, 30, 10);
        let mut display = SleepDisplay::new(area);
        let mut pet = create_test_pet();

        // Test awake pet - no sleeping indicator
        display.update_sleep_status(&pet);
        assert!(!display.is_sleeping(), "Should not show sleeping indicator for awake pet");
        assert_eq!(display.get_sleep_indicator(), "○", "Awake pet should show empty circle indicator");
        assert_eq!(display.get_sleep_indicator_color(), Color::Green, "Awake pet should have green indicator");

        // Test sleeping pet - should show sleeping indicator
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(Utc::now() - Duration::hours(1));
        display.update_sleep_status(&pet);

        assert!(display.is_sleeping(), "Should show sleeping indicator for sleeping pet");
        assert_eq!(display.get_sleep_indicator(), "●", "Sleeping pet should show filled circle indicator");
        assert_eq!(display.get_sleep_indicator_color(), Color::Blue, "Sleeping pet should have blue indicator");

        // Verify sleeping status text contains "Sleeping"
        let status_text = display.get_sleep_status_text();
        assert!(status_text.contains("Sleeping"), "Status text should indicate pet is sleeping");
        assert!(status_text.contains("1h"), "Status text should show sleep duration");
    }

    #[test]
    fn test_task_73_acceptance_criteria_ui_disables_non_wake_actions_during_sleep() {
        // **Task 73 Acceptance Criteria Test**
        // Test: "UI disables non-wake actions during sleep"

        let area = Rect::new(0, 0, 30, 10);
        let mut display = SleepDisplay::new(area);
        let mut pet = create_test_pet();

        // Test awake pet - actions should not be disabled
        display.update_sleep_status(&pet);
        assert!(!display.should_disable_actions(), "Actions should not be disabled for awake pet");
        assert_eq!(display.get_action_disable_reason(), None, "No disable reason for awake pet");

        // Test sleeping pet - actions should be disabled
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(Utc::now());
        display.update_sleep_status(&pet);

        assert!(display.should_disable_actions(), "Actions should be disabled for sleeping pet");
        assert_eq!(
            display.get_action_disable_reason(),
            Some("Pet is sleeping".to_string()),
            "Should provide reason for disabled actions"
        );

        // Verify the sleep display provides the necessary information for action menu integration
        assert!(display.is_sleeping(), "Sleep display should report pet as sleeping");

        // Test that the display can provide comprehensive sleep information
        let sleep_content = display.create_sleep_content();
        let has_actions_disabled_info = sleep_content.iter()
            .any(|line| {
                line.spans.iter().any(|span| {
                    span.content.contains("Actions disabled") ||
                    span.content.contains("disabled")
                })
            });
        assert!(has_actions_disabled_info, "Sleep display should indicate actions are disabled");
    }

    #[test]
    fn test_task_73_acceptance_criteria_complete_sleep_state_ui_functionality() {
        // **Task 73 Comprehensive Acceptance Test**
        // Test: Complete sleep state UI modifications implementation

        let area = Rect::new(0, 0, 40, 15);
        let mut display = SleepDisplay::new(area);
        let mut pet = create_test_pet();

        // 1. Test awake state display
        display.update_sleep_status(&pet);
        assert_eq!(display.get_sleep_status_text(), "Pet is awake and active");
        assert!(!display.should_disable_actions());

        // 2. Test sleeping state display with duration tracking
        pet.is_sleeping = true;
        pet.sleep_start_time = Some(Utc::now() - Duration::hours(2) - Duration::minutes(30));
        display.update_sleep_status(&pet);

        // Verify sleeping indicator
        assert!(display.is_sleeping());
        assert_eq!(display.get_sleep_indicator(), "●");
        assert_eq!(display.get_sleep_indicator_color(), Color::Blue);

        // Verify sleeping status text includes duration
        let status_text = display.get_sleep_status_text();
        assert!(status_text.contains("Sleeping for"));
        assert!(status_text.contains("2h"));
        assert!(status_text.contains("30m"));

        // Verify actions are disabled with proper reason
        assert!(display.should_disable_actions());
        assert_eq!(display.get_action_disable_reason(), Some("Pet is sleeping".to_string()));

        // 3. Test wake functionality support
        assert!(display.can_wake_naturally(1)); // After 2.5 hours, can wake after 1 hour minimum
        let progress = display.get_sleep_progress(8); // 8 hour target sleep
        assert!(progress > 0.0 && progress < 1.0); // Should show partial progress

        // 4. Test transition to just awoke state
        pet.is_sleeping = false;
        display.update_sleep_status(&pet);

        assert_eq!(display.sleep_status, SleepStatus::JustAwoke);
        assert_eq!(display.get_sleep_indicator(), "◐");
        assert_eq!(display.get_sleep_indicator_color(), Color::Yellow);
        assert_eq!(display.get_sleep_status_text(), "Pet just woke up!");
        assert!(!display.should_disable_actions()); // Actions re-enabled after waking

        // 5. Test return to normal awake state
        display.update_sleep_status(&pet);
        assert_eq!(display.sleep_status, SleepStatus::Awake);
        assert!(!display.should_disable_actions());

        // 6. Test display area functionality
        assert!(display.get_area().width >= 30);
        assert!(display.get_area().height >= 10);
        let content_area = display.get_content_area();
        assert!(content_area.width > 0 && content_area.height > 0);

        // 7. Test minimum sleep information
        assert_eq!(display.get_min_sleep_info(), "Minimum sleep: 1 hour");
    }
}