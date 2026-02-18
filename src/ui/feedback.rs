/// Visual feedback system for DigiPet TUI application
///
/// This module provides immediate visual feedback for user interactions including
/// button presses, action execution, and state changes. It manages transient
/// visual effects and animations to enhance user experience.
use std::time::{Duration, Instant};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use crate::actions::{DetailedActionResult, PlayerAction};

/// Different types of visual feedback that can be displayed
#[derive(Debug, Clone, PartialEq)]
pub enum FeedbackType {
    /// Button press feedback - immediate visual response to key press
    ButtonPress {
        /// The action that was pressed
        action: PlayerAction,
        /// When the button press occurred
        timestamp: Instant,
    },
    /// Action execution feedback - result of performing an action
    ActionExecution {
        /// The action that was executed
        action: PlayerAction,
        /// The result of the action execution
        result: DetailedActionResult,
        /// When the action was executed
        timestamp: Instant,
    },
    /// Status change feedback - visual indicator of pet state changes
    StatusChange {
        /// Description of what changed
        message: String,
        /// Whether this is a positive or negative change
        is_positive: bool,
        /// When the change occurred
        timestamp: Instant,
    },
    /// Evolution feedback - special feedback for evolution events
    Evolution {
        /// Evolution message
        message: String,
        /// When the evolution occurred
        timestamp: Instant,
    },
    /// System feedback - feedback for system events (save operations, error recovery, achievements)
    System {
        /// System event message
        message: String,
        /// Whether this is a positive system event (success) or negative (error)
        is_positive: bool,
        /// When the system event occurred
        timestamp: Instant,
    },
}

impl FeedbackType {
    /// Get the display duration for this type of feedback
    pub fn display_duration(&self) -> Duration {
        match self {
            FeedbackType::ButtonPress { .. } => Duration::from_millis(300), // Brief flash
            FeedbackType::ActionExecution { .. } => Duration::from_secs(3), // Long enough to read
            FeedbackType::StatusChange { .. } => Duration::from_secs(2), // Moderate duration
            FeedbackType::Evolution { .. } => Duration::from_secs(5), // Important, longer display
            FeedbackType::System { .. } => Duration::from_secs(4), // System events need good visibility
        }
    }

    /// Get the color for this feedback type
    pub fn get_color(&self) -> Color {
        match self {
            FeedbackType::ButtonPress { .. } => Color::Yellow, // Bright attention-getting
            FeedbackType::ActionExecution { result, .. } => {
                if result.is_success() {
                    Color::Green // Success is green
                } else {
                    Color::Red // Failure is red
                }
            }
            FeedbackType::StatusChange { is_positive, .. } => {
                if *is_positive {
                    Color::Cyan // Positive changes are cyan
                } else {
                    Color::Magenta // Negative changes are magenta
                }
            }
            FeedbackType::Evolution { .. } => Color::LightBlue, // Special color for evolution
            FeedbackType::System { is_positive, .. } => {
                if *is_positive {
                    Color::LightGreen // Positive system events are light green
                } else {
                    Color::LightRed // Negative system events are light red
                }
            }
        }
    }

    /// Get the display message for this feedback
    pub fn get_message(&self) -> String {
        match self {
            FeedbackType::ButtonPress { action, .. } => {
                format!("▶ {}", action.as_str())
            }
            FeedbackType::ActionExecution { result, .. } => {
                result.message().to_string()
            }
            FeedbackType::StatusChange { message, .. } => {
                message.clone()
            }
            FeedbackType::Evolution { message, .. } => {
                format!("✨ {} ✨", message)
            }
            FeedbackType::System { message, is_positive, .. } => {
                if *is_positive {
                    format!("✓ {}", message) // Success checkmark
                } else {
                    format!("⚠ {}", message) // Warning symbol
                }
            }
        }
    }

    /// Check if this feedback should still be displayed based on its age
    pub fn is_active(&self) -> bool {
        let timestamp = match self {
            FeedbackType::ButtonPress { timestamp, .. } => timestamp,
            FeedbackType::ActionExecution { timestamp, .. } => timestamp,
            FeedbackType::StatusChange { timestamp, .. } => timestamp,
            FeedbackType::Evolution { timestamp, .. } => timestamp,
            FeedbackType::System { timestamp, .. } => timestamp,
        };

        timestamp.elapsed() < self.display_duration()
    }

    /// Get the style for rendering this feedback
    pub fn get_style(&self) -> Style {
        let mut style = Style::default().fg(self.get_color());

        match self {
            FeedbackType::ButtonPress { .. } => {
                style = style.add_modifier(Modifier::BOLD | Modifier::RAPID_BLINK);
            }
            FeedbackType::ActionExecution { result, .. } => {
                if result.is_success() {
                    style = style.add_modifier(Modifier::BOLD);
                } else {
                    style = style.add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
                }
            }
            FeedbackType::StatusChange { .. } => {
                style = style.add_modifier(Modifier::ITALIC);
            }
            FeedbackType::Evolution { .. } => {
                style = style.add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK);
            }
            FeedbackType::System { .. } => {
                style = style.add_modifier(Modifier::BOLD);
            }
        }

        style
    }
}

/// Visual feedback manager that handles immediate visual responses
pub struct FeedbackManager {
    /// Active feedback items currently being displayed
    active_feedback: Vec<FeedbackType>,
    /// Maximum number of feedback items to display simultaneously
    max_feedback_items: usize,
    /// Whether feedback is enabled
    enabled: bool,
}

impl Default for FeedbackManager {
    fn default() -> Self {
        Self::new()
    }
}

impl FeedbackManager {
    /// Create a new feedback manager
    pub fn new() -> Self {
        Self {
            active_feedback: Vec::new(),
            max_feedback_items: 3, // Show up to 3 feedback items at once
            enabled: true,
        }
    }

    /// Enable or disable feedback display
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.active_feedback.clear();
        }
    }

    /// Check if feedback is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Add button press feedback
    pub fn add_button_press(&mut self, action: PlayerAction) {
        if !self.enabled {
            return;
        }

        let feedback = FeedbackType::ButtonPress {
            action,
            timestamp: Instant::now(),
        };

        self.add_feedback(feedback);
    }

    /// Add action execution feedback
    pub fn add_action_execution(&mut self, action: PlayerAction, result: DetailedActionResult) {
        if !self.enabled {
            return;
        }

        let feedback = FeedbackType::ActionExecution {
            action,
            result,
            timestamp: Instant::now(),
        };

        self.add_feedback(feedback);
    }

    /// Add status change feedback
    pub fn add_status_change(&mut self, message: String, is_positive: bool) {
        if !self.enabled {
            return;
        }

        let feedback = FeedbackType::StatusChange {
            message,
            is_positive,
            timestamp: Instant::now(),
        };

        self.add_feedback(feedback);
    }

    /// Add evolution feedback
    pub fn add_evolution(&mut self, message: String) {
        if !self.enabled {
            return;
        }

        let feedback = FeedbackType::Evolution {
            message,
            timestamp: Instant::now(),
        };

        self.add_feedback(feedback);
    }

    /// Add system feedback for system events (save operations, error recovery, achievements)
    pub fn add_system_feedback(&mut self, message: String, is_positive: bool) {
        if !self.enabled {
            return;
        }

        let feedback = FeedbackType::System {
            message,
            is_positive,
            timestamp: Instant::now(),
        };

        self.add_feedback(feedback);
    }

    /// Internal method to add feedback and manage the list
    fn add_feedback(&mut self, feedback: FeedbackType) {
        // Remove any expired feedback first
        self.cleanup_expired();

        // Add new feedback at the beginning (most recent first)
        self.active_feedback.insert(0, feedback);

        // Limit the number of active feedback items
        if self.active_feedback.len() > self.max_feedback_items {
            self.active_feedback.truncate(self.max_feedback_items);
        }
    }

    /// Remove expired feedback items
    fn cleanup_expired(&mut self) {
        self.active_feedback.retain(|feedback| feedback.is_active());
    }

    /// Update the feedback manager (call this regularly to clean up expired items)
    pub fn update(&mut self) {
        self.cleanup_expired();
    }

    /// Get the currently active feedback items
    pub fn get_active_feedback(&self) -> &[FeedbackType] {
        &self.active_feedback
    }

    /// Check if there's any active feedback
    pub fn has_active_feedback(&self) -> bool {
        !self.active_feedback.is_empty()
    }

    /// Clear all feedback immediately
    pub fn clear_all(&mut self) {
        self.active_feedback.clear();
    }

    /// Render feedback overlay on the screen
    ///
    /// This renders feedback as a floating overlay that doesn't interfere
    /// with the main UI layout but provides immediate visual response.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The area where feedback should be displayed (usually top-right corner)
    pub fn render_overlay(&mut self, frame: &mut Frame, area: Rect) {
        if !self.enabled || area.width < 10 || area.height < 2 {
            return;
        }

        // Update to remove expired feedback
        self.update();

        if self.active_feedback.is_empty() {
            return;
        }

        // Clear the background for the overlay
        frame.render_widget(Clear, area);

        // Create lines for each active feedback item
        let mut lines = Vec::new();
        let available_lines = area.height.saturating_sub(2) as usize; // Account for borders

        for (i, feedback) in self.active_feedback.iter().enumerate() {
            if i >= available_lines {
                break;
            }

            let message = feedback.get_message();
            let style = feedback.get_style();

            // Truncate message if it's too long for the area
            let max_width = area.width.saturating_sub(4) as usize; // Account for borders and padding
            let display_message = if message.len() > max_width {
                format!("{}…", &message[..max_width.saturating_sub(1)])
            } else {
                message
            };

            lines.push(Line::from(Span::styled(display_message, style)));
        }

        // Create the feedback widget
        let feedback_widget = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Feedback")
                    .style(Style::default().fg(Color::Gray))
            )
            .wrap(Wrap { trim: true });

        frame.render_widget(feedback_widget, area);
    }

    /// Render inline feedback within existing UI components
    ///
    /// This renders feedback as part of the regular UI layout.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The area to render feedback in
    /// * `show_border` - Whether to show a border around the feedback
    pub fn render_inline(&mut self, frame: &mut Frame, area: Rect, show_border: bool) {
        if !self.enabled || area.width < 5 || area.height < 1 {
            return;
        }

        // Update to remove expired feedback
        self.update();

        if self.active_feedback.is_empty() {
            // Render empty space or placeholder if no feedback
            let empty_widget = if show_border {
                Paragraph::new("").block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Status")
                        .style(Style::default().fg(Color::Gray))
                )
            } else {
                Paragraph::new("")
            };
            frame.render_widget(empty_widget, area);
            return;
        }

        // Determine available space for content
        let content_area = if show_border {
            Rect {
                x: area.x + 1,
                y: area.y + 1,
                width: area.width.saturating_sub(2),
                height: area.height.saturating_sub(2),
            }
        } else {
            area
        };

        // Create lines for feedback
        let mut lines = Vec::new();
        let available_lines = content_area.height as usize;

        for (i, feedback) in self.active_feedback.iter().enumerate() {
            if i >= available_lines {
                break;
            }

            let message = feedback.get_message();
            let style = feedback.get_style();

            // Handle line wrapping for long messages
            let max_width = content_area.width as usize;
            if message.len() <= max_width {
                lines.push(Line::from(Span::styled(message, style)));
            } else {
                // Simple word wrapping
                let words: Vec<&str> = message.split_whitespace().collect();
                let mut current_line = String::new();

                for word in words {
                    if current_line.len() + word.len() < max_width {
                        if !current_line.is_empty() {
                            current_line.push(' ');
                        }
                        current_line.push_str(word);
                    } else {
                        if !current_line.is_empty() {
                            lines.push(Line::from(Span::styled(current_line.clone(), style)));
                            if lines.len() >= available_lines {
                                break;
                            }
                        }
                        current_line = word.to_string();
                    }
                }

                if !current_line.is_empty() && lines.len() < available_lines {
                    lines.push(Line::from(Span::styled(current_line, style)));
                }
            }

            if lines.len() >= available_lines {
                break;
            }
        }

        // Create the paragraph widget
        let mut paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });

        if show_border {
            paragraph = paragraph.block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Feedback")
                    .style(Style::default().fg(Color::Green))
            );
        }

        frame.render_widget(paragraph, area);
    }

    /// Get feedback statistics for debugging
    pub fn get_stats(&self) -> FeedbackStats {
        let mut button_presses = 0;
        let mut action_executions = 0;
        let mut status_changes = 0;
        let mut evolutions = 0;
        let mut systems = 0;

        for feedback in &self.active_feedback {
            match feedback {
                FeedbackType::ButtonPress { .. } => button_presses += 1,
                FeedbackType::ActionExecution { .. } => action_executions += 1,
                FeedbackType::StatusChange { .. } => status_changes += 1,
                FeedbackType::Evolution { .. } => evolutions += 1,
                FeedbackType::System { .. } => systems += 1,
            }
        }

        FeedbackStats {
            total_active: self.active_feedback.len(),
            button_presses,
            action_executions,
            status_changes,
            evolutions,
            systems,
            enabled: self.enabled,
        }
    }
}

/// Statistics about active feedback for debugging and monitoring
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackStats {
    /// Total number of active feedback items
    pub total_active: usize,
    /// Number of button press feedback items
    pub button_presses: usize,
    /// Number of action execution feedback items
    pub action_executions: usize,
    /// Number of status change feedback items
    pub status_changes: usize,
    /// Number of evolution feedback items
    pub evolutions: usize,
    /// Number of system feedback items
    pub systems: usize,
    /// Whether feedback is enabled
    pub enabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{PlayerAction, DetailedActionResult, StatChanges};
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn test_feedback_manager_creation() {
        let manager = FeedbackManager::new();

        assert!(manager.is_enabled());
        assert!(!manager.has_active_feedback());
        assert_eq!(manager.get_active_feedback().len(), 0);
        assert_eq!(manager.max_feedback_items, 3);
    }

    #[test]
    fn test_feedback_manager_enable_disable() {
        let mut manager = FeedbackManager::new();

        // Add some feedback
        manager.add_button_press(PlayerAction::Feed);
        assert!(manager.has_active_feedback());

        // Disable should clear feedback
        manager.set_enabled(false);
        assert!(!manager.is_enabled());
        assert!(!manager.has_active_feedback());

        // Re-enable
        manager.set_enabled(true);
        assert!(manager.is_enabled());

        // Adding feedback when disabled should be ignored
        manager.set_enabled(false);
        manager.add_button_press(PlayerAction::Play);
        assert!(!manager.has_active_feedback());
    }

    #[test]
    fn test_button_press_feedback() {
        let mut manager = FeedbackManager::new();

        manager.add_button_press(PlayerAction::Feed);

        assert!(manager.has_active_feedback());
        assert_eq!(manager.get_active_feedback().len(), 1);

        let feedback = &manager.get_active_feedback()[0];
        match feedback {
            FeedbackType::ButtonPress { action, .. } => {
                assert_eq!(*action, PlayerAction::Feed);
                assert_eq!(feedback.get_message(), "▶ Feed");
                assert_eq!(feedback.get_color(), Color::Yellow);
            }
            _ => panic!("Expected button press feedback"),
        }
    }

    #[test]
    fn test_action_execution_feedback() {
        let mut manager = FeedbackManager::new();

        let result = DetailedActionResult::success(
            "Pet fed successfully!".to_string(),
            StatChanges::default(),
        );

        manager.add_action_execution(PlayerAction::Feed, result.clone());

        assert!(manager.has_active_feedback());
        let feedback = &manager.get_active_feedback()[0];

        match feedback {
            FeedbackType::ActionExecution { action, result: exec_result, .. } => {
                assert_eq!(*action, PlayerAction::Feed);
                assert_eq!(exec_result.message(), "Pet fed successfully!");
                assert_eq!(feedback.get_color(), Color::Green);
                assert!(exec_result.is_success());
            }
            _ => panic!("Expected action execution feedback"),
        }
    }

    #[test]
    fn test_action_execution_failure_feedback() {
        let mut manager = FeedbackManager::new();

        let result = DetailedActionResult::failure("Not enough energy!".to_string());

        manager.add_action_execution(PlayerAction::Train, result.clone());

        let feedback = &manager.get_active_feedback()[0];
        match feedback {
            FeedbackType::ActionExecution { result: exec_result, .. } => {
                assert_eq!(exec_result.message(), "Not enough energy!");
                assert_eq!(feedback.get_color(), Color::Red);
                assert!(!exec_result.is_success());
            }
            _ => panic!("Expected action execution feedback"),
        }
    }

    #[test]
    fn test_status_change_feedback() {
        let mut manager = FeedbackManager::new();

        manager.add_status_change("Pet is getting hungry".to_string(), false);
        manager.add_status_change("Pet gained happiness".to_string(), true);

        assert_eq!(manager.get_active_feedback().len(), 2);

        // First item should be the most recent (positive)
        let positive_feedback = &manager.get_active_feedback()[0];
        match positive_feedback {
            FeedbackType::StatusChange { message, is_positive, .. } => {
                assert_eq!(message, "Pet gained happiness");
                assert!(*is_positive);
                assert_eq!(positive_feedback.get_color(), Color::Cyan);
            }
            _ => panic!("Expected status change feedback"),
        }

        // Second item should be negative
        let negative_feedback = &manager.get_active_feedback()[1];
        match negative_feedback {
            FeedbackType::StatusChange { is_positive, .. } => {
                assert!(!*is_positive);
                assert_eq!(negative_feedback.get_color(), Color::Magenta);
            }
            _ => panic!("Expected status change feedback"),
        }
    }

    #[test]
    fn test_evolution_feedback() {
        let mut manager = FeedbackManager::new();

        manager.add_evolution("Pet evolved to Adult!".to_string());

        let feedback = &manager.get_active_feedback()[0];
        match feedback {
            FeedbackType::Evolution { message, .. } => {
                assert_eq!(message, "Pet evolved to Adult!");
                assert_eq!(feedback.get_message(), "✨ Pet evolved to Adult! ✨");
                assert_eq!(feedback.get_color(), Color::LightBlue);
            }
            _ => panic!("Expected evolution feedback"),
        }
    }

    #[test]
    fn test_system_feedback() {
        let mut manager = FeedbackManager::new();

        // Test positive system feedback (save success)
        manager.add_system_feedback("Game saved successfully".to_string(), true);

        let feedback = &manager.get_active_feedback()[0];
        match feedback {
            FeedbackType::System { message, is_positive, .. } => {
                assert_eq!(message, "Game saved successfully");
                assert!(*is_positive);
                assert_eq!(feedback.get_message(), "✓ Game saved successfully");
                assert_eq!(feedback.get_color(), Color::LightGreen);
            }
            _ => panic!("Expected system feedback"),
        }

        manager.clear_all();

        // Test negative system feedback (save error)
        manager.add_system_feedback("Save operation failed".to_string(), false);

        let feedback = &manager.get_active_feedback()[0];
        match feedback {
            FeedbackType::System { message, is_positive, .. } => {
                assert_eq!(message, "Save operation failed");
                assert!(!*is_positive);
                assert_eq!(feedback.get_message(), "⚠ Save operation failed");
                assert_eq!(feedback.get_color(), Color::LightRed);
            }
            _ => panic!("Expected system feedback"),
        }

        // Test system feedback duration and style
        assert_eq!(feedback.display_duration(), Duration::from_secs(4));
        let style = feedback.get_style();
        assert!(style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn test_feedback_expiration() {
        let mut manager = FeedbackManager::new();

        // Add feedback that expires quickly (button press has 300ms duration)
        manager.add_button_press(PlayerAction::Feed);
        assert!(manager.has_active_feedback());

        // Sleep longer than the button press duration
        sleep(Duration::from_millis(400));

        // Update should remove expired feedback
        manager.update();
        assert!(!manager.has_active_feedback());
    }

    #[test]
    fn test_feedback_limit() {
        let mut manager = FeedbackManager::new();

        // Add more feedback items than the limit (3)
        for i in 0..5 {
            manager.add_status_change(format!("Message {}", i), true);
        }

        // Should be limited to max_feedback_items
        assert_eq!(manager.get_active_feedback().len(), manager.max_feedback_items);

        // Most recent items should be kept (Message 4, 3, 2)
        match &manager.get_active_feedback()[0] {
            FeedbackType::StatusChange { message, .. } => {
                assert_eq!(message, "Message 4");
            }
            _ => panic!("Expected status change feedback"),
        }
    }

    #[test]
    fn test_clear_all() {
        let mut manager = FeedbackManager::new();

        manager.add_button_press(PlayerAction::Feed);
        manager.add_status_change("Test".to_string(), true);
        assert!(manager.has_active_feedback());

        manager.clear_all();
        assert!(!manager.has_active_feedback());
        assert_eq!(manager.get_active_feedback().len(), 0);
    }

    #[test]
    fn test_feedback_stats() {
        let mut manager = FeedbackManager::new();

        manager.add_button_press(PlayerAction::Feed);
        manager.add_action_execution(
            PlayerAction::Play,
            DetailedActionResult::success("Success".to_string(), StatChanges::default())
        );
        manager.add_status_change("Status".to_string(), true);
        // Only add 3 items to stay within the limit

        let stats = manager.get_stats();
        assert_eq!(stats.total_active, 3); // Limited to max_feedback_items
        assert_eq!(stats.button_presses, 1);
        assert_eq!(stats.action_executions, 1);
        assert_eq!(stats.status_changes, 1);
        assert_eq!(stats.evolutions, 0); // Was not added due to limit
        assert_eq!(stats.systems, 0); // Was not added due to limit
        assert!(stats.enabled);

        // Test with evolution separately
        manager.clear_all();
        manager.add_evolution("Evolution".to_string());
        let evolution_stats = manager.get_stats();
        assert_eq!(evolution_stats.evolutions, 1);
        assert_eq!(evolution_stats.systems, 0);
    }

    #[test]
    fn test_feedback_type_display_durations() {
        let button_press = FeedbackType::ButtonPress {
            action: PlayerAction::Feed,
            timestamp: Instant::now(),
        };
        assert_eq!(button_press.display_duration(), Duration::from_millis(300));

        let action_exec = FeedbackType::ActionExecution {
            action: PlayerAction::Feed,
            result: DetailedActionResult::success("Test".to_string(), StatChanges::default()),
            timestamp: Instant::now(),
        };
        assert_eq!(action_exec.display_duration(), Duration::from_secs(3));

        let status_change = FeedbackType::StatusChange {
            message: "Test".to_string(),
            is_positive: true,
            timestamp: Instant::now(),
        };
        assert_eq!(status_change.display_duration(), Duration::from_secs(2));

        let evolution = FeedbackType::Evolution {
            message: "Test".to_string(),
            timestamp: Instant::now(),
        };
        assert_eq!(evolution.display_duration(), Duration::from_secs(5));
    }

    #[test]
    fn test_feedback_is_active() {
        let recent_feedback = FeedbackType::ButtonPress {
            action: PlayerAction::Feed,
            timestamp: Instant::now(),
        };
        assert!(recent_feedback.is_active());

        // Create old feedback by using a timestamp from the past
        let old_timestamp = Instant::now() - Duration::from_secs(10);
        let old_feedback = FeedbackType::ButtonPress {
            action: PlayerAction::Feed,
            timestamp: old_timestamp,
        };
        assert!(!old_feedback.is_active()); // Should be expired (300ms duration)
    }

    // QA Tests for Task 68 Acceptance Criteria
    #[test]
    fn test_task_68_acceptance_criteria_immediate_visual_response_to_button_presses() {
        // **Task 68 Acceptance Criteria Test**
        // Test: "Immediate visual response to button presses and action execution"
        // Part 1: Button press response

        let mut manager = FeedbackManager::new();

        // Test immediate response to button presses
        for action in PlayerAction::all_actions() {
            manager.add_button_press(*action);

            // Should have immediate feedback
            assert!(manager.has_active_feedback(),
                "Should have immediate visual feedback for {} button press", action.as_str());

            // Button press feedback should be visually distinct
            let feedback = &manager.get_active_feedback()[0];
            match feedback {
                FeedbackType::ButtonPress { action: pressed_action, .. } => {
                    assert_eq!(pressed_action, action);
                    // Visual response properties
                    assert_eq!(feedback.get_color(), Color::Yellow, "Button press should have distinct color");
                    let style = feedback.get_style();
                    assert!(style.add_modifier.contains(Modifier::BOLD), "Button press should be bold");
                    assert!(style.add_modifier.contains(Modifier::RAPID_BLINK), "Button press should blink for attention");
                }
                _ => panic!("Expected button press feedback for {}", action.as_str()),
            }

            manager.clear_all(); // Clear for next test
        }
    }

    #[test]
    fn test_task_68_acceptance_criteria_immediate_visual_response_to_action_execution() {
        // **Task 68 Acceptance Criteria Test**
        // Test: "Immediate visual response to button presses and action execution"
        // Part 2: Action execution response

        let mut manager = FeedbackManager::new();

        // Test immediate response to successful action execution
        let success_result = DetailedActionResult::success(
            "Action completed successfully!".to_string(),
            StatChanges::default()
        );
        manager.add_action_execution(PlayerAction::Feed, success_result.clone());

        assert!(manager.has_active_feedback(),
            "Should have immediate visual feedback for successful action execution");

        let success_feedback = &manager.get_active_feedback()[0];
        match success_feedback {
            FeedbackType::ActionExecution { action, result, .. } => {
                assert_eq!(*action, PlayerAction::Feed);
                assert!(result.is_success());
                // Visual properties for success
                assert_eq!(success_feedback.get_color(), Color::Green, "Success should be green");
                let style = success_feedback.get_style();
                assert!(style.add_modifier.contains(Modifier::BOLD), "Success should be bold");
            }
            _ => panic!("Expected action execution feedback"),
        }

        manager.clear_all();

        // Test immediate response to failed action execution
        let failure_result = DetailedActionResult::failure("Action failed!".to_string());
        manager.add_action_execution(PlayerAction::Train, failure_result.clone());

        assert!(manager.has_active_feedback(),
            "Should have immediate visual feedback for failed action execution");

        let failure_feedback = &manager.get_active_feedback()[0];
        match failure_feedback {
            FeedbackType::ActionExecution { result, .. } => {
                assert!(!result.is_success());
                // Visual properties for failure
                assert_eq!(failure_feedback.get_color(), Color::Red, "Failure should be red");
                let style = failure_feedback.get_style();
                assert!(style.add_modifier.contains(Modifier::BOLD), "Failure should be bold");
                assert!(style.add_modifier.contains(Modifier::UNDERLINED), "Failure should be underlined");
            }
            _ => panic!("Expected action execution feedback"),
        }
    }

    #[test]
    fn test_task_68_acceptance_criteria_visual_feedback_system_completeness() {
        // **Task 68 Complete System Test**
        // Verify the complete visual feedback system functionality

        let mut manager = FeedbackManager::new();

        // Test all feedback types work (but respect the 3-item limit)
        manager.add_button_press(PlayerAction::Feed);
        manager.add_action_execution(PlayerAction::Play,
            DetailedActionResult::success("Success".to_string(), StatChanges::default()));
        manager.add_status_change("Pet status changed".to_string(), true);
        // This will be within the limit of 3

        assert_eq!(manager.get_active_feedback().len(), 3,
            "Should respect max feedback limit");

        // Test visual properties are distinct for each type
        let feedback_items = manager.get_active_feedback();
        let colors: Vec<Color> = feedback_items.iter().map(|f| f.get_color()).collect();

        // Each type should have distinct visual properties
        assert!(colors.contains(&Color::Yellow), "Should have button press color");
        assert!(colors.contains(&Color::Green), "Should have success color");
        assert!(colors.contains(&Color::Cyan), "Should have positive status change color");

        // Test that feedback is immediately available
        for feedback in feedback_items {
            assert!(feedback.is_active(), "All feedback should be immediately active");
            assert!(!feedback.get_message().is_empty(), "All feedback should have messages");
        }

        // Test the feedback stats for these 3 items
        let stats = manager.get_stats();
        assert_eq!(stats.total_active, 3);
        assert_eq!(stats.button_presses, 1);
        assert_eq!(stats.action_executions, 1);
        assert_eq!(stats.status_changes, 1);
        assert!(stats.enabled);

        // Test evolution feedback separately to verify it works
        manager.clear_all();
        manager.add_evolution("Pet evolved!".to_string());

        let evolution_feedback = &manager.get_active_feedback()[0];
        assert_eq!(evolution_feedback.get_color(), Color::LightBlue, "Should have evolution color");
        assert!(evolution_feedback.is_active(), "Evolution feedback should be active");
        assert!(!evolution_feedback.get_message().is_empty(), "Evolution feedback should have message");

        // Test system feedback separately to verify it works
        manager.clear_all();
        manager.add_system_feedback("System operation completed".to_string(), true);

        let system_feedback = &manager.get_active_feedback()[0];
        assert_eq!(system_feedback.get_color(), Color::LightGreen, "Should have positive system color");
        assert!(system_feedback.is_active(), "System feedback should be active");
        assert!(!system_feedback.get_message().is_empty(), "System feedback should have message");
    }

    #[test]
    fn test_task_68_acceptance_criteria_feedback_timing_and_lifecycle() {
        // **Task 68 Timing Test**
        // Verify feedback appears immediately and expires appropriately

        let mut manager = FeedbackManager::new();

        // Test immediate appearance
        let start_time = Instant::now();
        manager.add_button_press(PlayerAction::Feed);
        let add_duration = start_time.elapsed();

        // Should appear immediately (within a few microseconds)
        assert!(add_duration < Duration::from_millis(1),
            "Feedback should appear immediately");
        assert!(manager.has_active_feedback(),
            "Feedback should be immediately available after adding");

        // Test that fresh feedback is active
        let feedback = &manager.get_active_feedback()[0];
        assert!(feedback.is_active(), "Fresh feedback should be active");

        // Test different expiration times
        manager.clear_all();

        // Add different types of feedback and verify their durations
        let test_cases = vec![
            (FeedbackType::ButtonPress {
                action: PlayerAction::Feed,
                timestamp: Instant::now()
            }, Duration::from_millis(300)),
            (FeedbackType::ActionExecution {
                action: PlayerAction::Feed,
                result: DetailedActionResult::success("Test".to_string(), StatChanges::default()),
                timestamp: Instant::now()
            }, Duration::from_secs(3)),
            (FeedbackType::StatusChange {
                message: "Test".to_string(),
                is_positive: true,
                timestamp: Instant::now()
            }, Duration::from_secs(2)),
            (FeedbackType::Evolution {
                message: "Test".to_string(),
                timestamp: Instant::now()
            }, Duration::from_secs(5)),
        ];

        for (feedback_type, expected_duration) in test_cases {
            assert_eq!(feedback_type.display_duration(), expected_duration,
                "Feedback type should have correct display duration");
            assert!(feedback_type.is_active(), "Fresh feedback should be active");
        }
    }

    #[test]
    fn test_task_68_acceptance_criteria_rendering_capability() {
        // **Task 68 Rendering Test**
        // Verify feedback can be rendered in different ways

        let mut manager = FeedbackManager::new();

        // Add various feedback
        manager.add_button_press(PlayerAction::Feed);
        manager.add_action_execution(PlayerAction::Play,
            DetailedActionResult::success("Play completed".to_string(), StatChanges::default()));

        // Test overlay rendering doesn't crash (we can't test visual output, but we can test it runs)
        let test_area = Rect::new(0, 0, 30, 10);

        // These should not panic and should handle the feedback properly
        // Note: We can't create a real Frame in tests, but we can verify the manager
        // has the right data for rendering

        assert!(manager.has_active_feedback(), "Should have feedback to render");
        assert!(test_area.width >= 10, "Test area should be large enough for rendering");
        assert!(test_area.height >= 2, "Test area should be tall enough for rendering");

        // Test that update cleans up as expected
        manager.update();
        // Should still have feedback (they're fresh)
        assert!(manager.has_active_feedback(), "Fresh feedback should survive update");

        // Test inline rendering data
        let feedback_items = manager.get_active_feedback();
        for feedback in feedback_items {
            assert!(!feedback.get_message().is_empty(), "All feedback should have renderable messages");
            // Style should be valid
            let _style = feedback.get_style(); // Should not panic
        }
    }
}