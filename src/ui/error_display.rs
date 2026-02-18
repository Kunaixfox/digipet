/// Error message display system for DigiPet TUI application
///
/// This module provides a dedicated error display system that can show
/// error messages for invalid actions, save/load failures, and other system errors.
/// It builds upon the existing StatusArea but provides specialized error handling.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use std::time::{Duration, Instant};

use crate::save::SaveError;
use crate::actions::{ActionValidationResult, DetailedActionResult};

/// Types of errors that can be displayed
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorType {
    /// Action validation failure (action cannot be performed)
    ActionValidation,
    /// Action execution failure (action attempted but failed)
    ActionExecution,
    /// Save/load system error
    SaveSystem,
    /// General system error
    System,
    /// User input validation error
    InputValidation,
}

/// Severity levels for error messages
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorSeverity {
    /// Low severity - informational error (e.g., action not available)
    Info,
    /// Medium severity - warning error (e.g., cooldown active)
    Warning,
    /// High severity - critical error (e.g., save failed)
    Critical,
}

/// An error message to be displayed
#[derive(Debug, Clone)]
pub struct ErrorMessage {
    /// The error message content
    pub content: String,
    /// The type of error for categorization
    #[allow(dead_code)]
    pub error_type: ErrorType,
    /// The severity level of the error
    pub severity: ErrorSeverity,
    /// When the error was created
    pub created_at: Instant,
    /// How long to display the error (None = until manually cleared)
    pub display_duration: Option<Duration>,
}

impl ErrorMessage {
    /// Create a new action validation error message
    ///
    /// # Arguments
    /// * `content` - The error message text
    pub fn action_validation(content: String) -> Self {
        Self {
            content,
            error_type: ErrorType::ActionValidation,
            severity: ErrorSeverity::Info,
            created_at: Instant::now(),
            display_duration: Some(Duration::from_secs(3)),
        }
    }

    /// Create a new action execution error message
    ///
    /// # Arguments
    /// * `content` - The error message text
    pub fn action_execution(content: String) -> Self {
        Self {
            content,
            error_type: ErrorType::ActionExecution,
            severity: ErrorSeverity::Warning,
            created_at: Instant::now(),
            display_duration: Some(Duration::from_secs(5)),
        }
    }

    /// Create a new save system error message
    ///
    /// # Arguments
    /// * `content` - The error message text
    /// * `severity` - The severity level of the error
    pub fn save_system(content: String, severity: ErrorSeverity) -> Self {
        Self {
            content,
            error_type: ErrorType::SaveSystem,
            severity,
            created_at: Instant::now(),
            display_duration: Some(Duration::from_secs(8)),
        }
    }

    /// Create a new system error message
    ///
    /// # Arguments
    /// * `content` - The error message text
    /// * `severity` - The severity level of the error
    pub fn system(content: String, severity: ErrorSeverity) -> Self {
        Self {
            content,
            error_type: ErrorType::System,
            severity,
            created_at: Instant::now(),
            display_duration: Some(Duration::from_secs(6)),
        }
    }

    /// Create a new input validation error message
    ///
    /// # Arguments
    /// * `content` - The error message text
    pub fn input_validation(content: String) -> Self {
        Self {
            content,
            error_type: ErrorType::InputValidation,
            severity: ErrorSeverity::Info,
            created_at: Instant::now(),
            display_duration: Some(Duration::from_secs(2)),
        }
    }

    /// Create error message from SaveError
    ///
    /// # Arguments
    /// * `save_error` - The SaveError to convert
    pub fn from_save_error(save_error: &SaveError) -> Self {
        let severity = match save_error {
            SaveError::Io(_) | SaveError::Permission(_) => ErrorSeverity::Critical,
            SaveError::Serialization(_) | SaveError::Corruption(_) => ErrorSeverity::Critical,
            SaveError::Version(_) => ErrorSeverity::Warning,
            SaveError::InvalidData(_) => ErrorSeverity::Warning,
        };

        Self::save_system(save_error.to_string(), severity)
    }

    /// Create error message from ActionValidationResult
    ///
    /// # Arguments
    /// * `validation_result` - The ActionValidationResult to convert
    pub fn from_action_validation(validation_result: &ActionValidationResult) -> Option<Self> {
        match validation_result {
            ActionValidationResult::Valid => None,
            ActionValidationResult::Invalid(message) => {
                Some(Self::action_validation(message.clone()))
            }
        }
    }

    /// Create error message from failed DetailedActionResult
    ///
    /// # Arguments
    /// * `action_result` - The DetailedActionResult to convert
    pub fn from_action_result(action_result: &DetailedActionResult) -> Option<Self> {
        match action_result {
            DetailedActionResult::Success { .. } => None,
            DetailedActionResult::Failed { message } => {
                Some(Self::action_execution(message.clone()))
            }
        }
    }

    /// Check if this error message has expired
    pub fn is_expired(&self) -> bool {
        if let Some(duration) = self.display_duration {
            self.created_at.elapsed() >= duration
        } else {
            false
        }
    }

    /// Get the appropriate style for this error message
    fn get_style(&self) -> Style {
        match self.severity {
            ErrorSeverity::Info => Style::default().fg(Color::LightBlue),
            ErrorSeverity::Warning => Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ErrorSeverity::Critical => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        }
    }

    /// Get the prefix symbol for the error severity
    fn get_prefix(&self) -> &'static str {
        match self.severity {
            ErrorSeverity::Info => "ℹ",
            ErrorSeverity::Warning => "⚠",
            ErrorSeverity::Critical => "✖",
        }
    }
}

/// Error display component that shows error messages with appropriate styling and timing
pub struct ErrorDisplay {
    /// The area allocated for error display
    area: Rect,
    /// Whether to show borders around the error area
    show_borders: bool,
    /// Title for the error area
    title: String,
    /// Current error messages to display (most recent first)
    errors: Vec<ErrorMessage>,
    /// Maximum number of errors to keep
    max_errors: usize,
    /// Whether the error display is currently visible
    visible: bool,
}

impl ErrorDisplay {
    /// Create a new error display component
    ///
    /// # Arguments
    /// * `area` - The rectangular area for error display
    /// * `show_borders` - Whether to draw borders around the error area
    /// * `title` - Title to display (if borders are shown)
    pub fn new(area: Rect, show_borders: bool, title: String) -> Self {
        Self {
            area,
            show_borders,
            title,
            errors: Vec::new(),
            max_errors: 5,
            visible: true,
        }
    }

    /// Create a new error display with default settings
    ///
    /// # Arguments
    /// * `area` - The rectangular area for error display
    pub fn default(area: Rect) -> Self {
        Self::new(area, true, "Errors".to_string())
    }

    /// Update the area allocated to this error display
    ///
    /// # Arguments
    /// * `new_area` - The new rectangular area for display
    pub fn set_area(&mut self, new_area: Rect) {
        self.area = new_area;
    }

    /// Get the current area allocated to this error display
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Set the visibility of the error display
    ///
    /// # Arguments
    /// * `visible` - Whether the error display should be visible
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Check if the error display is visible
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Add a new error message
    ///
    /// # Arguments
    /// * `error` - The error message to add
    pub fn add_error(&mut self, error: ErrorMessage) {
        // Insert at the beginning to keep most recent errors first
        self.errors.insert(0, error);

        // Keep only the maximum number of errors
        if self.errors.len() > self.max_errors {
            self.errors.truncate(self.max_errors);
        }
    }

    /// Add an error from a SaveError
    ///
    /// # Arguments
    /// * `save_error` - The SaveError to display
    #[allow(dead_code)]
    pub fn add_save_error(&mut self, save_error: &SaveError) {
        let error = ErrorMessage::from_save_error(save_error);
        self.add_error(error);
    }

    /// Add an error from an ActionValidationResult if it's invalid
    ///
    /// # Arguments
    /// * `validation_result` - The ActionValidationResult to check
    #[allow(dead_code)]
    pub fn add_validation_error(&mut self, validation_result: &ActionValidationResult) {
        if let Some(error) = ErrorMessage::from_action_validation(validation_result) {
            self.add_error(error);
        }
    }

    /// Add an error from a failed DetailedActionResult
    ///
    /// # Arguments
    /// * `action_result` - The DetailedActionResult to check
    #[allow(dead_code)]
    pub fn add_action_error(&mut self, action_result: &DetailedActionResult) {
        if let Some(error) = ErrorMessage::from_action_result(action_result) {
            self.add_error(error);
        }
    }

    /// Add a custom system error
    ///
    /// # Arguments
    /// * `message` - The error message
    /// * `severity` - The severity level
    pub fn add_system_error(&mut self, message: String, severity: ErrorSeverity) {
        let error = ErrorMessage::system(message, severity);
        self.add_error(error);
    }

    /// Add a custom input validation error
    ///
    /// # Arguments
    /// * `message` - The error message
    #[allow(dead_code)]
    pub fn add_input_error(&mut self, message: String) {
        let error = ErrorMessage::input_validation(message);
        self.add_error(error);
    }

    /// Update the error display, removing expired errors
    pub fn update(&mut self) {
        // Remove expired errors
        self.errors.retain(|error| !error.is_expired());
    }

    /// Clear all error messages
    pub fn clear_errors(&mut self) {
        self.errors.clear();
    }

    /// Get the current error messages (most recent first)
    pub fn get_errors(&self) -> &[ErrorMessage] {
        &self.errors
    }

    /// Check if there are any active errors
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Check if the area can display errors effectively
    pub fn can_display_errors(&self) -> bool {
        self.area.width >= 15 && self.area.height >= 1
    }

    /// Get the effective display area (accounting for borders)
    pub fn get_display_area(&self) -> Rect {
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

    /// Render the error display to the terminal
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    pub fn render(&self, frame: &mut Frame) {
        if !self.visible || !self.can_display_errors() || self.errors.is_empty() {
            return;
        }

        let display_area = self.get_display_area();
        let lines_available = display_area.height as usize;

        // Create styled text lines from error messages
        let mut lines = Vec::new();
        let mut lines_used = 0;

        for error in &self.errors {
            if lines_used >= lines_available {
                break;
            }

            // Format error message with prefix
            let formatted_message = format!("{} {}", error.get_prefix(), error.content);

            // Split long messages across multiple lines if needed
            let max_width = display_area.width as usize;
            if formatted_message.len() <= max_width {
                // Message fits on one line
                lines.push(Line::from(Span::styled(
                    formatted_message,
                    error.get_style(),
                )));
                lines_used += 1;
            } else {
                // Message needs to wrap - simple word wrapping
                let words: Vec<&str> = formatted_message.split_whitespace().collect();
                let mut current_line = String::new();

                for word in words {
                    #[allow(clippy::int_plus_one)]
                    if current_line.len() + word.len() + 1 <= max_width {
                        if !current_line.is_empty() {
                            current_line.push(' ');
                        }
                        current_line.push_str(word);
                    } else {
                        // Current line is full, start a new one
                        if !current_line.is_empty() {
                            lines.push(Line::from(Span::styled(
                                current_line.clone(),
                                error.get_style(),
                            )));
                            lines_used += 1;
                            if lines_used >= lines_available {
                                break;
                            }
                        }
                        current_line = word.to_string();
                    }
                }

                // Add the remaining line if there's content and space
                if !current_line.is_empty() && lines_used < lines_available {
                    lines.push(Line::from(Span::styled(
                        current_line,
                        error.get_style(),
                    )));
                    lines_used += 1;
                }

                if lines_used >= lines_available {
                    break;
                }
            }
        }

        // Create the paragraph widget
        let mut paragraph = Paragraph::new(Text::from(lines))
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: false });

        // Add borders if requested with error-specific styling
        if self.show_borders {
            let border_style = if self.errors.iter().any(|e| matches!(e.severity, ErrorSeverity::Critical)) {
                Style::default().fg(Color::Red)
            } else if self.errors.iter().any(|e| matches!(e.severity, ErrorSeverity::Warning)) {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::LightBlue)
            };

            paragraph = paragraph.block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.title.clone())
                    .style(border_style)
            );
        }

        // Render to the frame
        frame.render_widget(paragraph, self.area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_error_display() -> ErrorDisplay {
        ErrorDisplay::new(Rect::new(0, 0, 40, 5), true, "Test Errors".to_string())
    }

    #[test]
    fn test_error_display_creation() {
        let error_display = create_test_error_display();

        assert_eq!(error_display.area, Rect::new(0, 0, 40, 5));
        assert!(error_display.show_borders);
        assert_eq!(error_display.title, "Test Errors");
        assert!(error_display.errors.is_empty());
        assert_eq!(error_display.max_errors, 5);
        assert!(error_display.visible);
    }

    #[test]
    fn test_default_error_display() {
        let area = Rect::new(10, 10, 30, 4);
        let error_display = ErrorDisplay::default(area);

        assert_eq!(error_display.area, area);
        assert!(error_display.show_borders);
        assert_eq!(error_display.title, "Errors");
    }

    #[test]
    fn test_area_management() {
        let mut error_display = create_test_error_display();
        let new_area = Rect::new(5, 5, 50, 6);

        error_display.set_area(new_area);
        assert_eq!(error_display.get_area(), new_area);
    }

    #[test]
    fn test_visibility_management() {
        let mut error_display = create_test_error_display();

        assert!(error_display.is_visible());

        error_display.set_visible(false);
        assert!(!error_display.is_visible());

        error_display.set_visible(true);
        assert!(error_display.is_visible());
    }

    #[test]
    fn test_add_error_messages() {
        let mut error_display = create_test_error_display();

        let error1 = ErrorMessage::action_validation("Cannot feed pet".to_string());
        let error2 = ErrorMessage::system("Save failed".to_string(), ErrorSeverity::Critical);

        error_display.add_error(error1);
        error_display.add_error(error2);

        let errors = error_display.get_errors();
        assert_eq!(errors.len(), 2);

        // Most recent error should be first
        assert_eq!(errors[0].content, "Save failed");
        assert_eq!(errors[0].error_type, ErrorType::System);
        assert_eq!(errors[1].content, "Cannot feed pet");
        assert_eq!(errors[1].error_type, ErrorType::ActionValidation);
    }

    #[test]
    fn test_save_error_conversion() {
        let mut error_display = create_test_error_display();
        let save_error = SaveError::Io("File not found".to_string());

        error_display.add_save_error(&save_error);

        let errors = error_display.get_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].error_type, ErrorType::SaveSystem);
        assert_eq!(errors[0].severity, ErrorSeverity::Critical);
        assert!(errors[0].content.contains("File not found"));
    }

    #[test]
    fn test_action_validation_error_conversion() {
        let mut error_display = create_test_error_display();
        let validation_result = ActionValidationResult::Invalid("Pet is sleeping".to_string());

        error_display.add_validation_error(&validation_result);

        let errors = error_display.get_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].error_type, ErrorType::ActionValidation);
        assert_eq!(errors[0].content, "Pet is sleeping");
    }

    #[test]
    fn test_action_result_error_conversion() {
        let mut error_display = create_test_error_display();
        let action_result = DetailedActionResult::Failed {
            message: "Action execution failed".to_string(),
        };

        error_display.add_action_error(&action_result);

        let errors = error_display.get_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].error_type, ErrorType::ActionExecution);
        assert_eq!(errors[0].content, "Action execution failed");
    }

    #[test]
    fn test_error_limit() {
        let mut error_display = create_test_error_display();

        // Add more errors than the limit (max_errors = 5)
        for i in 0..8 {
            let error = ErrorMessage::system(format!("Error {}", i), ErrorSeverity::Info);
            error_display.add_error(error);
        }

        let errors = error_display.get_errors();
        assert_eq!(errors.len(), 5); // Should be limited to max_errors

        // Most recent error should be first
        assert_eq!(errors[0].content, "Error 7");
        assert_eq!(errors[4].content, "Error 3");
    }

    #[test]
    fn test_clear_errors() {
        let mut error_display = create_test_error_display();

        let error = ErrorMessage::system("Test error".to_string(), ErrorSeverity::Info);
        error_display.add_error(error);
        assert_eq!(error_display.get_errors().len(), 1);
        assert!(error_display.has_errors());

        error_display.clear_errors();
        assert!(error_display.get_errors().is_empty());
        assert!(!error_display.has_errors());
    }

    #[test]
    fn test_can_display_errors() {
        let large_area = ErrorDisplay::new(Rect::new(0, 0, 20, 5), false, "Test".to_string());
        assert!(large_area.can_display_errors());

        let small_area = ErrorDisplay::new(Rect::new(0, 0, 10, 1), false, "Test".to_string());
        assert!(!small_area.can_display_errors());

        let zero_area = ErrorDisplay::new(Rect::new(0, 0, 0, 0), false, "Test".to_string());
        assert!(!zero_area.can_display_errors());
    }

    #[test]
    fn test_display_area_with_borders() {
        let error_display = ErrorDisplay::new(Rect::new(5, 5, 20, 8), true, "Test".to_string());
        let display_area = error_display.get_display_area();

        assert_eq!(display_area.x, 6); // x + 1
        assert_eq!(display_area.y, 6); // y + 1
        assert_eq!(display_area.width, 18); // width - 2
        assert_eq!(display_area.height, 6); // height - 2
    }

    #[test]
    fn test_display_area_without_borders() {
        let error_display = ErrorDisplay::new(Rect::new(5, 5, 20, 8), false, "Test".to_string());
        let display_area = error_display.get_display_area();

        assert_eq!(display_area, Rect::new(5, 5, 20, 8)); // Same as original area
    }

    #[test]
    fn test_error_message_prefixes() {
        let info_error = ErrorMessage::system("Info".to_string(), ErrorSeverity::Info);
        let warning_error = ErrorMessage::system("Warning".to_string(), ErrorSeverity::Warning);
        let critical_error = ErrorMessage::system("Critical".to_string(), ErrorSeverity::Critical);

        assert_eq!(info_error.get_prefix(), "ℹ");
        assert_eq!(warning_error.get_prefix(), "⚠");
        assert_eq!(critical_error.get_prefix(), "✖");
    }

    #[test]
    fn test_error_message_styling() {
        let info_error = ErrorMessage::system("Info".to_string(), ErrorSeverity::Info);
        let warning_error = ErrorMessage::system("Warning".to_string(), ErrorSeverity::Warning);
        let critical_error = ErrorMessage::system("Critical".to_string(), ErrorSeverity::Critical);

        // Test that different severities have different styles
        assert_ne!(info_error.get_style(), warning_error.get_style());
        assert_ne!(warning_error.get_style(), critical_error.get_style());
        assert_ne!(info_error.get_style(), critical_error.get_style());
    }
}