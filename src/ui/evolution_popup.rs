/// Evolution popup component for DigiPet TUI application
///
/// This module provides a temporary notification display that shows when a pet evolves
/// to a new stage, providing visual feedback to the player about evolution events.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use std::time::{Duration, Instant};
use crate::evolution::EvolutionStage;

/// Evolution popup component that displays temporary evolution notifications
pub struct EvolutionPopup {
    /// Whether the popup is currently active and should be displayed
    is_active: bool,
    /// The evolution stage that the pet evolved to
    evolved_stage: EvolutionStage,
    /// The timestamp when the popup was shown
    show_time: Option<Instant>,
    /// How long the popup should remain visible (in seconds)
    display_duration: Duration,
    /// The area allocated for popup display
    area: Rect,
    /// Whether to show borders around the popup
    show_borders: bool,
    /// Custom title for the popup (defaults to "Evolution!")
    title: String,
}

impl EvolutionPopup {
    /// Creates a new evolution popup component
    ///
    /// # Arguments
    /// * `area` - The area where the popup should be displayed
    ///
    /// # Returns
    /// A new EvolutionPopup instance
    pub fn new(area: Rect) -> Self {
        Self {
            is_active: false,
            evolved_stage: EvolutionStage::Egg, // Default, will be overwritten when shown
            show_time: None,
            display_duration: Duration::from_secs(3), // Show for 3 seconds by default
            area,
            show_borders: true,
            title: "Evolution!".to_string(),
        }
    }

    /// Creates a new evolution popup with custom display duration
    ///
    /// # Arguments
    /// * `area` - The area where the popup should be displayed
    /// * `duration` - How long the popup should remain visible
    ///
    /// # Returns
    /// A new EvolutionPopup instance with custom duration
    #[allow(dead_code)]
    pub fn with_duration(area: Rect, duration: Duration) -> Self {
        let mut popup = Self::new(area);
        popup.display_duration = duration;
        popup
    }

    /// Creates a new evolution popup with custom title
    ///
    /// # Arguments
    /// * `area` - The area where the popup should be displayed
    /// * `title` - Custom title for the popup
    ///
    /// # Returns
    /// A new EvolutionPopup instance with custom title
    #[allow(dead_code)]
    pub fn with_title(area: Rect, title: String) -> Self {
        let mut popup = Self::new(area);
        popup.title = title;
        popup
    }

    /// Shows the evolution popup for the specified stage
    ///
    /// # Arguments
    /// * `stage` - The evolution stage that the pet evolved to
    pub fn show_evolution(&mut self, stage: EvolutionStage) {
        self.is_active = true;
        self.evolved_stage = stage;
        self.show_time = Some(Instant::now());
    }

    /// Hides the evolution popup
    pub fn hide(&mut self) {
        self.is_active = false;
        self.show_time = None;
    }

    /// Checks if the popup is currently active and should be displayed
    ///
    /// # Returns
    /// true if the popup should be displayed, false otherwise
    pub fn is_visible(&self) -> bool {
        if !self.is_active {
            return false;
        }

        // Check if the display duration has expired
        if let Some(show_time) = self.show_time {
            if show_time.elapsed() >= self.display_duration {
                return false;
            }
        }

        true
    }

    /// Updates the popup state, automatically hiding it when the duration expires
    ///
    /// This should be called each frame to maintain proper popup timing.
    pub fn update(&mut self) {
        if self.is_active {
            if let Some(show_time) = self.show_time {
                if show_time.elapsed() >= self.display_duration {
                    self.hide();
                }
            }
        }
    }

    /// Sets the display area for the popup
    ///
    /// # Arguments
    /// * `area` - The new area for popup display
    pub fn set_area(&mut self, area: Rect) {
        self.area = area;
    }

    /// Gets the current display area
    ///
    /// # Returns
    /// The current display area
    #[allow(dead_code)]
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Sets whether to show borders around the popup
    ///
    /// # Arguments
    /// * `show_borders` - Whether to show borders
    #[allow(dead_code)]
    pub fn set_show_borders(&mut self, show_borders: bool) {
        self.show_borders = show_borders;
    }

    /// Gets the evolved stage being displayed
    ///
    /// # Returns
    /// The evolution stage that triggered this popup
    #[allow(dead_code)]
    pub fn get_evolved_stage(&self) -> EvolutionStage {
        self.evolved_stage
    }

    /// Gets how much time is remaining for the popup display
    ///
    /// # Returns
    /// Remaining display time, or None if popup is not active
    #[allow(dead_code)]
    pub fn get_remaining_time(&self) -> Option<Duration> {
        if !self.is_active {
            return None;
        }

        if let Some(show_time) = self.show_time {
            let elapsed = show_time.elapsed();
            if elapsed >= self.display_duration {
                Some(Duration::ZERO)
            } else {
                Some(self.display_duration - elapsed)
            }
        } else {
            Some(self.display_duration)
        }
    }

    /// Renders the evolution popup on the terminal frame
    ///
    /// This method draws the popup as an overlay that appears on top of other UI components.
    ///
    /// # Arguments
    /// * `frame` - The terminal frame to render to
    pub fn render(&self, frame: &mut Frame) {
        if !self.is_visible() {
            return;
        }

        // Calculate popup area (centered within the provided area)
        let popup_width = 40.min(self.area.width);
        let popup_height = 8.min(self.area.height);

        let popup_area = Rect {
            x: self.area.x + (self.area.width.saturating_sub(popup_width)) / 2,
            y: self.area.y + (self.area.height.saturating_sub(popup_height)) / 2,
            width: popup_width,
            height: popup_height,
        };

        // Clear the background area for the popup
        frame.render_widget(Clear, popup_area);

        // Create the popup content
        let stage_name = format!("{:?}", self.evolved_stage);
        let message = format!("🎉 Congratulations! 🎉\n\nYour pet has evolved to\n{} stage!", stage_name);

        let text = Text::from(message);

        let popup_widget = if self.show_borders {
            Paragraph::new(text)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.title.clone())
                        .title_alignment(Alignment::Center)
                        .border_style(Style::default().fg(Color::Yellow))
                )
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true })
                .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        } else {
            Paragraph::new(text)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true })
                .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        };

        // Render the popup
        frame.render_widget(popup_widget, popup_area);
    }

    /// Creates a message for the status area based on the evolution
    ///
    /// This provides an alternative way to display evolution notifications
    /// through the existing status message system.
    ///
    /// # Returns
    /// A formatted message describing the evolution
    pub fn create_status_message(&self) -> String {
        let stage_name = format!("{:?}", self.evolved_stage);
        format!("Pet evolved to {} stage!", stage_name)
    }
}

impl Default for EvolutionPopup {
    fn default() -> Self {
        Self::new(Rect::new(0, 0, 80, 24))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn create_test_area() -> Rect {
        Rect::new(10, 5, 60, 20)
    }

    #[test]
    fn test_evolution_popup_creation() {
        let area = create_test_area();
        let popup = EvolutionPopup::new(area);

        assert!(!popup.is_active);
        assert_eq!(popup.area, area);
        assert!(popup.show_borders);
        assert_eq!(popup.title, "Evolution!");
        assert_eq!(popup.display_duration, Duration::from_secs(3));
    }

    #[test]
    fn test_evolution_popup_with_duration() {
        let area = create_test_area();
        let duration = Duration::from_secs(5);
        let popup = EvolutionPopup::with_duration(area, duration);

        assert_eq!(popup.display_duration, duration);
        assert_eq!(popup.area, area);
    }

    #[test]
    fn test_evolution_popup_with_title() {
        let area = create_test_area();
        let title = "Super Evolution!".to_string();
        let popup = EvolutionPopup::with_title(area, title.clone());

        assert_eq!(popup.title, title);
        assert_eq!(popup.area, area);
    }

    #[test]
    fn test_show_evolution() {
        let mut popup = EvolutionPopup::new(create_test_area());
        let stage = EvolutionStage::Baby;

        popup.show_evolution(stage);

        assert!(popup.is_active);
        assert_eq!(popup.evolved_stage, stage);
        assert!(popup.show_time.is_some());
    }

    #[test]
    fn test_hide_popup() {
        let mut popup = EvolutionPopup::new(create_test_area());
        popup.show_evolution(EvolutionStage::Baby);

        assert!(popup.is_active);

        popup.hide();

        assert!(!popup.is_active);
        assert!(popup.show_time.is_none());
    }

    #[test]
    fn test_is_visible_when_active() {
        let mut popup = EvolutionPopup::new(create_test_area());

        assert!(!popup.is_visible());

        popup.show_evolution(EvolutionStage::Baby);
        assert!(popup.is_visible());
    }

    #[test]
    fn test_is_visible_when_inactive() {
        let mut popup = EvolutionPopup::new(create_test_area());
        popup.show_evolution(EvolutionStage::Baby);
        popup.hide();

        assert!(!popup.is_visible());
    }

    #[test]
    fn test_popup_expires_after_duration() {
        let mut popup = EvolutionPopup::with_duration(create_test_area(), Duration::from_millis(10));
        popup.show_evolution(EvolutionStage::Baby);

        assert!(popup.is_visible());

        // Wait for the popup to expire
        thread::sleep(Duration::from_millis(20));

        assert!(!popup.is_visible());
    }

    #[test]
    fn test_update_hides_expired_popup() {
        let mut popup = EvolutionPopup::with_duration(create_test_area(), Duration::from_millis(10));
        popup.show_evolution(EvolutionStage::Baby);

        assert!(popup.is_active);

        // Wait for expiration
        thread::sleep(Duration::from_millis(20));

        popup.update();

        assert!(!popup.is_active);
        assert!(popup.show_time.is_none());
    }

    #[test]
    fn test_set_area() {
        let mut popup = EvolutionPopup::new(create_test_area());
        let new_area = Rect::new(5, 5, 70, 25);

        popup.set_area(new_area);

        assert_eq!(popup.area, new_area);
    }

    #[test]
    fn test_get_area() {
        let area = create_test_area();
        let popup = EvolutionPopup::new(area);

        assert_eq!(popup.get_area(), area);
    }

    #[test]
    fn test_set_show_borders() {
        let mut popup = EvolutionPopup::new(create_test_area());

        assert!(popup.show_borders);

        popup.set_show_borders(false);
        assert!(!popup.show_borders);

        popup.set_show_borders(true);
        assert!(popup.show_borders);
    }

    #[test]
    fn test_get_evolved_stage() {
        let mut popup = EvolutionPopup::new(create_test_area());
        let stage = EvolutionStage::Teen;

        popup.show_evolution(stage);

        assert_eq!(popup.get_evolved_stage(), stage);
    }

    #[test]
    fn test_get_remaining_time_when_inactive() {
        let popup = EvolutionPopup::new(create_test_area());

        assert!(popup.get_remaining_time().is_none());
    }

    #[test]
    fn test_get_remaining_time_when_active() {
        let mut popup = EvolutionPopup::with_duration(create_test_area(), Duration::from_secs(5));
        popup.show_evolution(EvolutionStage::Adult);

        let remaining = popup.get_remaining_time();
        assert!(remaining.is_some());

        let remaining_time = remaining.unwrap();
        // Should be close to 5 seconds (allowing for some execution time)
        assert!(remaining_time.as_secs() >= 4);
        assert!(remaining_time.as_secs() <= 5);
    }

    #[test]
    fn test_get_remaining_time_when_expired() {
        let mut popup = EvolutionPopup::with_duration(create_test_area(), Duration::from_millis(10));
        popup.show_evolution(EvolutionStage::Elder);

        thread::sleep(Duration::from_millis(20));

        let remaining = popup.get_remaining_time();
        assert!(remaining.is_some());
        assert_eq!(remaining.unwrap(), Duration::ZERO);
    }

    #[test]
    fn test_create_status_message() {
        let mut popup = EvolutionPopup::new(create_test_area());
        popup.show_evolution(EvolutionStage::Child);

        let message = popup.create_status_message();
        assert_eq!(message, "Pet evolved to Child stage!");
    }

    #[test]
    fn test_create_status_message_all_stages() {
        let stages_and_messages = vec![
            (EvolutionStage::Egg, "Pet evolved to Egg stage!"),
            (EvolutionStage::Baby, "Pet evolved to Baby stage!"),
            (EvolutionStage::Child, "Pet evolved to Child stage!"),
            (EvolutionStage::Teen, "Pet evolved to Teen stage!"),
            (EvolutionStage::Adult, "Pet evolved to Adult stage!"),
            (EvolutionStage::Elder, "Pet evolved to Elder stage!"),
        ];

        for (stage, expected_message) in stages_and_messages {
            let mut popup = EvolutionPopup::new(create_test_area());
            popup.show_evolution(stage);
            let message = popup.create_status_message();
            assert_eq!(message, expected_message);
        }
    }

    #[test]
    fn test_default_popup() {
        let popup = EvolutionPopup::default();

        assert!(!popup.is_active);
        assert_eq!(popup.area, Rect::new(0, 0, 80, 24));
        assert!(popup.show_borders);
        assert_eq!(popup.title, "Evolution!");
        assert_eq!(popup.display_duration, Duration::from_secs(3));
    }

    // QA Test 1: Temporary notification display when pet evolves to new stage
    #[test]
    fn test_qa_temporary_notification_display() {
        let mut popup = EvolutionPopup::new(create_test_area());

        // Initially not visible
        assert!(!popup.is_visible(), "Popup should not be visible initially");

        // Show evolution notification
        popup.show_evolution(EvolutionStage::Baby);
        assert!(popup.is_visible(), "Popup should be visible after showing evolution");

        // Popup should disappear after duration
        let mut popup_short = EvolutionPopup::with_duration(create_test_area(), Duration::from_millis(50));
        popup_short.show_evolution(EvolutionStage::Child);
        assert!(popup_short.is_visible(), "Short popup should be visible initially");

        thread::sleep(Duration::from_millis(100));
        assert!(!popup_short.is_visible(), "Short popup should expire after duration");
    }

    // QA Test 2: Evolution popup shows correct stage information
    #[test]
    fn test_qa_evolution_popup_shows_correct_stage() {
        let test_stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in test_stages {
            let mut popup = EvolutionPopup::new(create_test_area());
            popup.show_evolution(stage);

            assert_eq!(popup.get_evolved_stage(), stage,
                      "Popup should display the correct evolution stage");

            let status_msg = popup.create_status_message();
            let expected_msg = format!("Pet evolved to {:?} stage!", stage);
            assert_eq!(status_msg, expected_msg,
                      "Status message should match expected format for stage {:?}", stage);
        }
    }

    // QA Test 3: Evolution popup integrates properly with UI system
    #[test]
    fn test_qa_evolution_popup_ui_integration() {
        let area = create_test_area();
        let mut popup = EvolutionPopup::new(area);

        // Test area management
        assert_eq!(popup.get_area(), area, "Popup should use provided area");

        let new_area = Rect::new(0, 0, 100, 30);
        popup.set_area(new_area);
        assert_eq!(popup.get_area(), new_area, "Popup should update area correctly");

        // Test border configuration
        popup.set_show_borders(false);
        assert!(!popup.show_borders, "Should be able to disable borders");
        popup.set_show_borders(true);
        assert!(popup.show_borders, "Should be able to enable borders");

        // Test update mechanism
        popup.show_evolution(EvolutionStage::Teen);
        assert!(popup.is_visible(), "Popup should be visible after showing");

        popup.update(); // Should not hide immediately
        assert!(popup.is_visible(), "Update should not hide unexpired popup");

        // Test manual hide
        popup.hide();
        assert!(!popup.is_visible(), "Hide should make popup invisible");
    }
}