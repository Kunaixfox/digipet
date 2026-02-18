/// Centralized TUI error handling and recovery system for DigiPet
///
/// This module provides a comprehensive error handling framework that coordinates
/// between all UI components to ensure graceful error handling, user feedback,
/// and automatic recovery attempts across the entire TUI application.
use std::time::{Duration, Instant};
use std::collections::VecDeque;

use crate::save::{SaveData, SaveError};
use crate::actions::{ActionValidationResult, DetailedActionResult, ActionCooldowns};
use crate::pet::{Pet, PetState};
use crate::ui::{
    ErrorDisplay, ErrorMessage, ErrorSeverity,
    StartupScreen, StatusMessage
};

/// Types of recoverable errors that the error handler can attempt to resolve
#[derive(Debug, Clone, PartialEq)]
pub enum RecoverableError {
    /// Save file corrupted or unreadable - can recover by creating new game
    SaveFileCorrupted,
    /// Save file not found - can recover by creating new game
    SaveFileNotFound,
    /// Permission denied for save operations - can suggest alternative save location
    SavePermissionDenied,
    /// Invalid action attempted - can provide action guidance
    #[allow(dead_code)]
    InvalidAction,
    /// Action failed due to pet state - can suggest appropriate actions
    ActionFailed,
    /// Terminal resize caused display issues - can refresh layout
    TerminalResize,
    /// Input validation failed - can provide input guidance
    InvalidInput,
}

impl RecoverableError {
    /// Get a user-friendly description of this error
    pub fn description(&self) -> &'static str {
        match self {
            RecoverableError::SaveFileCorrupted => "Save file is corrupted or unreadable",
            RecoverableError::SaveFileNotFound => "Save file could not be found",
            RecoverableError::SavePermissionDenied => "Permission denied for save operations",
            RecoverableError::InvalidAction => "Action cannot be performed at this time",
            RecoverableError::ActionFailed => "Action failed due to pet's current state",
            RecoverableError::TerminalResize => "Terminal window was resized",
            RecoverableError::InvalidInput => "Input is not valid in current context",
        }
    }

    /// Get suggested recovery action for this error
    #[allow(dead_code)]
    pub fn recovery_suggestion(&self) -> &'static str {
        match self {
            RecoverableError::SaveFileCorrupted => "Creating new game to continue",
            RecoverableError::SaveFileNotFound => "Starting fresh game",
            RecoverableError::SavePermissionDenied => "Try running with different permissions",
            RecoverableError::InvalidAction => "Try a different action or wait for cooldown",
            RecoverableError::ActionFailed => "Check pet's current state and needs",
            RecoverableError::TerminalResize => "Refreshing display layout",
            RecoverableError::InvalidInput => "Use valid keys (1-5 for actions, q to quit)",
        }
    }

    /// Determine if this error can be automatically recovered from
    pub fn can_auto_recover(&self) -> bool {
        match self {
            RecoverableError::SaveFileCorrupted | RecoverableError::SaveFileNotFound => true,
            RecoverableError::TerminalResize => true,
            RecoverableError::SavePermissionDenied => false,
            RecoverableError::InvalidAction | RecoverableError::ActionFailed => false,
            RecoverableError::InvalidInput => false,
        }
    }

    /// Get the error severity level
    #[allow(dead_code)]
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            RecoverableError::SaveFileCorrupted | RecoverableError::SavePermissionDenied => ErrorSeverity::Critical,
            RecoverableError::SaveFileNotFound | RecoverableError::ActionFailed => ErrorSeverity::Warning,
            RecoverableError::InvalidAction | RecoverableError::TerminalResize | RecoverableError::InvalidInput => ErrorSeverity::Info,
        }
    }
}

/// Result of an attempted error recovery operation
#[derive(Debug, Clone, PartialEq)]
pub enum RecoveryResult {
    /// Recovery was successful
    Success { message: String },
    /// Recovery was attempted but failed
    Failed { message: String, can_retry: bool },
    /// Recovery requires user action
    RequiresUserAction { message: String, instructions: String },
}

/// Recovery attempt record for tracking recovery history
#[derive(Debug, Clone)]
struct RecoveryAttempt {
    error: RecoverableError,
    #[allow(dead_code)]
    result: RecoveryResult,
    timestamp: Instant,
    #[allow(dead_code)]
    attempt_count: usize,
}

/// Centralized error handler that coordinates all TUI error handling and recovery
pub struct ErrorHandler {
    /// Display component for showing error messages
    error_display: ErrorDisplay,
    /// Queue of recent errors for analysis and recovery
    error_history: VecDeque<ErrorMessage>,
    /// Recovery attempts history
    recovery_history: VecDeque<RecoveryAttempt>,
    /// Maximum errors to keep in history
    max_error_history: usize,
    /// Maximum recovery attempts per error type
    max_recovery_attempts: usize,
    /// Whether error handler is currently active
    active: bool,
    /// Time of last automatic recovery attempt
    last_auto_recovery: Option<Instant>,
    /// Minimum time between automatic recovery attempts
    auto_recovery_cooldown: Duration,
}

impl ErrorHandler {
    /// Create a new error handler with default settings
    pub fn new() -> Self {
        // Use default area - will be updated when integrated with UI layout
        let error_display = ErrorDisplay::default(ratatui::layout::Rect::new(0, 0, 80, 10));

        Self {
            error_display,
            error_history: VecDeque::new(),
            recovery_history: VecDeque::new(),
            max_error_history: 50,
            max_recovery_attempts: 3,
            active: true,
            last_auto_recovery: None,
            auto_recovery_cooldown: Duration::from_secs(5),
        }
    }

    /// Create an error handler with custom error display area
    #[allow(dead_code)]
    pub fn with_display_area(area: ratatui::layout::Rect) -> Self {
        let error_display = ErrorDisplay::default(area);

        Self {
            error_display,
            error_history: VecDeque::new(),
            recovery_history: VecDeque::new(),
            max_error_history: 50,
            max_recovery_attempts: 3,
            active: true,
            last_auto_recovery: None,
            auto_recovery_cooldown: Duration::from_secs(5),
        }
    }

    /// Update the display area for error messages
    #[allow(dead_code)]
    pub fn set_display_area(&mut self, area: ratatui::layout::Rect) {
        self.error_display.set_area(area);
    }

    /// Get the current display area
    #[allow(dead_code)]
    pub fn get_display_area(&self) -> ratatui::layout::Rect {
        self.error_display.get_area()
    }

    /// Set whether the error handler is active
    #[allow(dead_code)]
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
        self.error_display.set_visible(active);
    }

    /// Check if the error handler is active
    #[allow(dead_code)]
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Handle a save system error with automatic recovery attempt
    pub fn handle_save_error(&mut self, error: &SaveError, startup_screen: Option<&mut StartupScreen>) -> RecoveryResult {
        let error_message = ErrorMessage::from_save_error(error);
        self.add_error(error_message);

        // Determine recoverable error type
        let recoverable_error = match error {
            SaveError::Io(_) => {
                if error.to_string().contains("No such file") || error.to_string().contains("not found") {
                    RecoverableError::SaveFileNotFound
                } else if error.to_string().contains("Permission denied") {
                    RecoverableError::SavePermissionDenied
                } else {
                    RecoverableError::SaveFileCorrupted
                }
            }
            SaveError::Corruption(_) | SaveError::Serialization(_) | SaveError::InvalidData(_) => {
                RecoverableError::SaveFileCorrupted
            }
            SaveError::Version(_) => RecoverableError::SaveFileCorrupted,
            SaveError::Permission(_) => RecoverableError::SavePermissionDenied,
        };

        self.attempt_recovery(recoverable_error, startup_screen)
    }

    /// Handle an action validation error
    #[allow(dead_code)]
    pub fn handle_action_validation_error(&mut self, result: &ActionValidationResult) -> RecoveryResult {
        if let Some(error_message) = ErrorMessage::from_action_validation(result) {
            self.add_error(error_message);
            self.attempt_recovery(RecoverableError::InvalidAction, None)
        } else {
            RecoveryResult::Success { message: "Action is valid".to_string() }
        }
    }

    /// Handle an action execution error
    pub fn handle_action_execution_error(&mut self, result: &DetailedActionResult) -> RecoveryResult {
        if let Some(error_message) = ErrorMessage::from_action_result(result) {
            self.add_error(error_message);
            self.attempt_recovery(RecoverableError::ActionFailed, None)
        } else {
            RecoveryResult::Success { message: "Action executed successfully".to_string() }
        }
    }

    /// Handle a system error with manual recovery options
    pub fn handle_system_error(&mut self, message: String, severity: ErrorSeverity) -> RecoveryResult {
        let error_message = ErrorMessage::system(message.clone(), severity);
        self.add_error(error_message);

        RecoveryResult::RequiresUserAction {
            message: format!("System error: {}", message),
            instructions: "Check system state and try again, or restart the application".to_string(),
        }
    }

    /// Handle an input validation error
    pub fn handle_input_error(&mut self, message: String) -> RecoveryResult {
        let error_message = ErrorMessage::input_validation(message);
        self.add_error(error_message);
        self.attempt_recovery(RecoverableError::InvalidInput, None)
    }

    /// Handle terminal resize event
    pub fn handle_terminal_resize(&mut self) -> RecoveryResult {
        self.attempt_recovery(RecoverableError::TerminalResize, None)
    }

    /// Add an error message directly to the display
    pub fn add_error(&mut self, error: ErrorMessage) {
        if self.active {
            // Add to history
            self.error_history.push_back(error.clone());
            if self.error_history.len() > self.max_error_history {
                self.error_history.pop_front();
            }

            // Add to display
            self.error_display.add_error(error);
        }
    }

    /// Attempt automatic recovery for a recoverable error
    fn attempt_recovery(&mut self, error: RecoverableError, startup_screen: Option<&mut StartupScreen>) -> RecoveryResult {
        // Check if we're in cooldown period for auto recovery
        if let Some(last_recovery) = self.last_auto_recovery {
            if last_recovery.elapsed() < self.auto_recovery_cooldown {
                return RecoveryResult::RequiresUserAction {
                    message: "Too many recent recovery attempts".to_string(),
                    instructions: "Wait a moment before trying again".to_string(),
                };
            }
        }

        // Check recovery attempt count for this error type
        let recent_attempts = self.recovery_history
            .iter()
            .filter(|attempt| attempt.error == error && attempt.timestamp.elapsed() < Duration::from_secs(300)) // 5 minutes
            .count();

        if recent_attempts >= self.max_recovery_attempts {
            return RecoveryResult::Failed {
                message: format!("Maximum recovery attempts exceeded for: {}", error.description()),
                can_retry: false,
            };
        }

        // Attempt recovery based on error type
        let result = match error {
            RecoverableError::SaveFileCorrupted | RecoverableError::SaveFileNotFound => {
                self.recover_save_error(startup_screen)
            }
            RecoverableError::SavePermissionDenied => {
                RecoveryResult::RequiresUserAction {
                    message: "Permission denied for save operations".to_string(),
                    instructions: "Check file permissions or try running with elevated privileges".to_string(),
                }
            }
            RecoverableError::InvalidAction => {
                RecoveryResult::RequiresUserAction {
                    message: "Action cannot be performed".to_string(),
                    instructions: "Check pet's current state and action availability".to_string(),
                }
            }
            RecoverableError::ActionFailed => {
                RecoveryResult::RequiresUserAction {
                    message: "Action failed due to pet's state".to_string(),
                    instructions: "Try feeding, playing, or caring for your pet first".to_string(),
                }
            }
            RecoverableError::TerminalResize => {
                RecoveryResult::Success {
                    message: "Display refreshed for new terminal size".to_string(),
                }
            }
            RecoverableError::InvalidInput => {
                RecoveryResult::RequiresUserAction {
                    message: "Invalid input received".to_string(),
                    instructions: "Use keys 1-5 for actions, arrow keys for navigation, 'q' to quit".to_string(),
                }
            }
        };

        // Record recovery attempt
        let attempt = RecoveryAttempt {
            error: error.clone(),
            result: result.clone(),
            timestamp: Instant::now(),
            attempt_count: recent_attempts + 1,
        };

        self.recovery_history.push_back(attempt);
        if self.recovery_history.len() > self.max_error_history {
            self.recovery_history.pop_front();
        }

        // Update last auto recovery time for cooldown
        if error.can_auto_recover() {
            self.last_auto_recovery = Some(Instant::now());
        }

        result
    }

    /// Recover from save system errors by creating a new game
    fn recover_save_error(&mut self, startup_screen: Option<&mut StartupScreen>) -> RecoveryResult {
        if let Some(screen) = startup_screen {
            match screen.recover_with_new_game() {
                Ok(_save_data) => {
                    let success_message = "Created new game after save error".to_string();
                    self.error_display.add_system_error(success_message.clone(), ErrorSeverity::Info);
                    RecoveryResult::Success { message: success_message }
                }
                Err(error) => {
                    RecoveryResult::Failed {
                        message: format!("Failed to create new game: {}", error),
                        can_retry: true,
                    }
                }
            }
        } else {
            RecoveryResult::RequiresUserAction {
                message: "Save error occurred".to_string(),
                instructions: "Restart the application to create a new game".to_string(),
            }
        }
    }

    /// Check for expired errors and update display
    pub fn update(&mut self) {
        if self.active {
            self.error_display.update();
        }
    }

    /// Clear all current error messages
    #[allow(dead_code)]
    pub fn clear_errors(&mut self) {
        self.error_display.clear_errors();
    }

    /// Check if there are any active errors
    #[allow(dead_code)]
    pub fn has_errors(&self) -> bool {
        self.error_display.has_errors()
    }

    /// Get the current error messages
    #[allow(dead_code)]
    pub fn get_errors(&self) -> &[ErrorMessage] {
        self.error_display.get_errors()
    }

    /// Get error handler statistics for debugging
    #[allow(dead_code)]
    pub fn get_stats(&self) -> ErrorHandlerStats {
        ErrorHandlerStats {
            total_errors: self.error_history.len(),
            active_errors: self.error_display.get_errors().len(),
            recovery_attempts: self.recovery_history.len(),
            last_recovery_time: self.last_auto_recovery,
            is_in_cooldown: self.last_auto_recovery
                .map(|last| last.elapsed() < self.auto_recovery_cooldown)
                .unwrap_or(false),
        }
    }

    /// Render the error display to the terminal
    pub fn render(&self, frame: &mut ratatui::Frame) {
        if self.active {
            self.error_display.render(frame);
        }
    }

    /// Create a status message from a recovery result
    pub fn recovery_result_to_status_message(&self, result: &RecoveryResult) -> StatusMessage {
        match result {
            RecoveryResult::Success { message } => {
                StatusMessage::system(message.clone(), false)
            }
            RecoveryResult::Failed { message, .. } => {
                StatusMessage::system(message.clone(), true)
            }
            RecoveryResult::RequiresUserAction { message, instructions } => {
                StatusMessage::system(
                    format!("{} - {}", message, instructions),
                    true,
                )
            }
        }
    }

    /// Handle comprehensive error recovery with full system coordination
    #[allow(dead_code)]
    pub fn handle_comprehensive_error_recovery(
        &mut self,
        pet: &mut Pet,
        save_data: &mut SaveData,
        action_cooldowns: &mut ActionCooldowns,
        startup_screen: Option<&mut StartupScreen>
    ) -> RecoveryResult {
        // Check for critical pet state that might require intervention
        if pet.health <= 10 && matches!(pet.calculate_state(), PetState::Dead) {
            let error_message = ErrorMessage::system(
                "Pet has died - consider restarting with a new pet".to_string(),
                ErrorSeverity::Critical
            );
            self.add_error(error_message);

            return RecoveryResult::RequiresUserAction {
                message: "Pet has died due to neglect".to_string(),
                instructions: "Restart the application or use recovery options to continue".to_string(),
            };
        }

        // Check for save system integrity
        let save_path = match SaveData::get_default_save_file_path() {
            Ok(path) => path,
            Err(error) => {
                return self.handle_save_error(&error, startup_screen);
            }
        };

        // Attempt to save current state to verify save system health
        if let Err(save_error) = save_data.save_pet(&save_path) {
            return self.handle_save_error(&save_error, startup_screen);
        }

        // Reset cooldowns as a recovery measure if there are system issues
        // This is a simple recovery strategy that creates fresh cooldowns
        *action_cooldowns = ActionCooldowns::default();

        RecoveryResult::Success {
            message: "System state verified and recovered".to_string(),
        }
    }
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about error handler performance and state
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ErrorHandlerStats {
    pub total_errors: usize,
    pub active_errors: usize,
    pub recovery_attempts: usize,
    pub last_recovery_time: Option<Instant>,
    pub is_in_cooldown: bool,
}


#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use crate::ui::MessageType;

    fn create_test_error_handler() -> ErrorHandler {
        ErrorHandler::with_display_area(Rect::new(0, 0, 40, 10))
    }

    #[test]
    fn test_error_handler_creation() {
        let error_handler = create_test_error_handler();
        assert!(error_handler.is_active());
        assert!(!error_handler.has_errors());
        assert_eq!(error_handler.get_errors().len(), 0);
    }

    #[test]
    fn test_error_handler_activation() {
        let mut error_handler = create_test_error_handler();

        assert!(error_handler.is_active());

        error_handler.set_active(false);
        assert!(!error_handler.is_active());

        error_handler.set_active(true);
        assert!(error_handler.is_active());
    }

    #[test]
    fn test_add_error_message() {
        let mut error_handler = create_test_error_handler();

        let error = ErrorMessage::system("Test error".to_string(), ErrorSeverity::Warning);
        error_handler.add_error(error.clone());

        assert!(error_handler.has_errors());
        assert_eq!(error_handler.get_errors().len(), 1);
        assert_eq!(error_handler.get_errors()[0].content, "Test error");
    }

    #[test]
    fn test_handle_save_error_file_not_found() {
        let mut error_handler = create_test_error_handler();
        let save_error = SaveError::Io("No such file or directory".to_string());

        let result = error_handler.handle_save_error(&save_error, None);

        // Should require user action since no startup screen provided
        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Save error occurred"));
                assert!(instructions.contains("Restart the application"));
            }
            _ => panic!("Expected RequiresUserAction result"),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_save_error_with_startup_screen() {
        let mut error_handler = create_test_error_handler();
        let mut startup_screen = StartupScreen::new();
        let save_error = SaveError::Corruption("Invalid data".to_string());

        let result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

        // Should succeed with new game creation
        match result {
            RecoveryResult::Success { message } => {
                assert!(message.contains("Created new game"));
            }
            _ => panic!("Expected Success result, got: {:?}", result),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_action_validation_error() {
        let mut error_handler = create_test_error_handler();
        let validation_result = ActionValidationResult::Invalid("Pet is sleeping".to_string());

        let result = error_handler.handle_action_validation_error(&validation_result);

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Action cannot be performed"));
                assert!(instructions.contains("Check pet's current state"));
            }
            _ => panic!("Expected RequiresUserAction result"),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_action_execution_error() {
        let mut error_handler = create_test_error_handler();
        let action_result = DetailedActionResult::Failed {
            message: "Action execution failed".to_string(),
        };

        let result = error_handler.handle_action_execution_error(&action_result);

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Action failed"));
                assert!(instructions.contains("feeding, playing"));
            }
            _ => panic!("Expected RequiresUserAction result"),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_system_error() {
        let mut error_handler = create_test_error_handler();

        let result = error_handler.handle_system_error(
            "Critical system failure".to_string(),
            ErrorSeverity::Critical
        );

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("System error"));
                assert!(instructions.contains("restart the application"));
            }
            _ => panic!("Expected RequiresUserAction result"),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_input_error() {
        let mut error_handler = create_test_error_handler();

        let result = error_handler.handle_input_error("Invalid key pressed".to_string());

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Invalid input"));
                assert!(instructions.contains("keys 1-5"));
            }
            _ => panic!("Expected RequiresUserAction result"),
        }

        assert!(error_handler.has_errors());
    }

    #[test]
    fn test_handle_terminal_resize() {
        let mut error_handler = create_test_error_handler();

        let result = error_handler.handle_terminal_resize();

        match result {
            RecoveryResult::Success { message } => {
                assert!(message.contains("Display refreshed"));
            }
            _ => panic!("Expected Success result"),
        }
    }

    #[test]
    fn test_recovery_attempt_cooldown() {
        let mut error_handler = create_test_error_handler();
        let save_error = SaveError::Io("File not found".to_string());

        // First recovery attempt
        let result1 = error_handler.handle_save_error(&save_error, None);
        assert!(matches!(result1, RecoveryResult::RequiresUserAction { .. }));

        // Second immediate attempt should be blocked by cooldown
        let result2 = error_handler.handle_save_error(&save_error, None);
        match result2 {
            RecoveryResult::RequiresUserAction { message, .. } => {
                assert!(message.contains("Too many recent recovery attempts"));
            }
            _ => panic!("Expected cooldown block"),
        }
    }

    #[test]
    fn test_error_handler_stats() {
        let mut error_handler = create_test_error_handler();

        // Add some errors
        error_handler.add_error(ErrorMessage::system("Error 1".to_string(), ErrorSeverity::Info));
        error_handler.add_error(ErrorMessage::system("Error 2".to_string(), ErrorSeverity::Warning));

        // Attempt recovery
        let _result = error_handler.handle_terminal_resize();

        let stats = error_handler.get_stats();
        assert_eq!(stats.total_errors, 2);
        assert_eq!(stats.active_errors, 2);
        assert_eq!(stats.recovery_attempts, 1);
        assert!(stats.last_recovery_time.is_some());
    }

    #[test]
    fn test_clear_errors() {
        let mut error_handler = create_test_error_handler();

        error_handler.add_error(ErrorMessage::system("Test error".to_string(), ErrorSeverity::Info));
        assert!(error_handler.has_errors());

        error_handler.clear_errors();
        assert!(!error_handler.has_errors());
    }

    #[test]
    fn test_update_removes_expired_errors() {
        let mut error_handler = create_test_error_handler();

        // Add an error that will expire quickly
        let mut error = ErrorMessage::system("Expiring error".to_string(), ErrorSeverity::Info);
        error.display_duration = Some(Duration::from_millis(1));
        error_handler.add_error(error);

        assert!(error_handler.has_errors());

        // Wait for expiration and update
        std::thread::sleep(Duration::from_millis(10));
        error_handler.update();

        // Error should be removed
        assert!(!error_handler.has_errors());
    }

    #[test]
    fn test_recovery_result_to_status_message() {
        let error_handler = create_test_error_handler();

        let success_result = RecoveryResult::Success {
            message: "Recovery successful".to_string()
        };
        let status_msg = error_handler.recovery_result_to_status_message(&success_result);
        assert_eq!(status_msg.message_type, MessageType::System);
        assert!(!status_msg.is_error);

        let failed_result = RecoveryResult::Failed {
            message: "Recovery failed".to_string(),
            can_retry: false,
        };
        let status_msg = error_handler.recovery_result_to_status_message(&failed_result);
        assert_eq!(status_msg.message_type, MessageType::System);
        assert!(status_msg.is_error);

        let user_action_result = RecoveryResult::RequiresUserAction {
            message: "User action needed".to_string(),
            instructions: "Do something".to_string(),
        };
        let status_msg = error_handler.recovery_result_to_status_message(&user_action_result);
        assert_eq!(status_msg.message_type, MessageType::System);
        assert!(status_msg.is_error);
    }

    #[test]
    fn test_recoverable_error_properties() {
        assert_eq!(RecoverableError::SaveFileCorrupted.description(), "Save file is corrupted or unreadable");
        assert_eq!(RecoverableError::SaveFileCorrupted.severity(), ErrorSeverity::Critical);
        assert!(RecoverableError::SaveFileCorrupted.can_auto_recover());

        assert_eq!(RecoverableError::InvalidInput.description(), "Input is not valid in current context");
        assert_eq!(RecoverableError::InvalidInput.severity(), ErrorSeverity::Info);
        assert!(!RecoverableError::InvalidInput.can_auto_recover());
    }

    // QA Tests for Task 85: TUI Error Handling and Recovery

    #[test]
    fn test_task85_ui_handles_errors_gracefully() {
        // Test: UI handles errors gracefully, provides user feedback, attempts recovery
        let mut error_handler = create_test_error_handler();

        // Test graceful handling of critical save error
        let critical_error = SaveError::Corruption("Data corruption detected".to_string());
        let result = error_handler.handle_save_error(&critical_error, None);

        // Should handle gracefully without panicking
        assert!(matches!(result, RecoveryResult::RequiresUserAction { .. }));
        assert!(error_handler.has_errors());

        // Test graceful handling of action errors
        let action_error = ActionValidationResult::Invalid("Pet is sleeping".to_string());
        let result = error_handler.handle_action_validation_error(&action_error);

        assert!(matches!(result, RecoveryResult::RequiresUserAction { .. }));
        assert_eq!(error_handler.get_errors().len(), 2);
    }

    #[test]
    fn test_task85_provides_user_feedback() {
        // Test: UI provides user feedback for errors
        let mut error_handler = create_test_error_handler();

        // Test feedback for system error
        let result = error_handler.handle_system_error(
            "Network connection lost".to_string(),
            ErrorSeverity::Warning
        );

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                // User should receive clear feedback about the error
                assert!(message.contains("System error"));
                assert!(message.contains("Network connection lost"));
                assert!(!instructions.is_empty());
                assert!(instructions.contains("restart"));
            }
            _ => panic!("Expected user feedback"),
        }

        // Test feedback for input error
        let result = error_handler.handle_input_error("Invalid keypress".to_string());

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Invalid input"));
                assert!(instructions.contains("keys 1-5"));
                assert!(instructions.contains("arrow keys"));
            }
            _ => panic!("Expected user input guidance"),
        }

        // Verify errors are displayed to user
        assert!(error_handler.has_errors());
        assert_eq!(error_handler.get_errors().len(), 2);
    }

    #[test]
    fn test_task85_attempts_recovery() {
        // Test: UI attempts recovery from errors
        let mut error_handler = create_test_error_handler();
        let mut startup_screen = StartupScreen::new();

        // Test automatic recovery attempt for save error
        let save_error = SaveError::Io("Save file not found".to_string());
        let result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

        // Should attempt recovery by creating new game
        match result {
            RecoveryResult::Success { message } => {
                assert!(message.contains("Created new game"));
            }
            _ => panic!("Expected successful recovery, got: {:?}", result),
        }

        // Test recovery attempt for terminal resize (create fresh error handler to avoid cooldown)
        let mut fresh_error_handler = create_test_error_handler();
        let result = fresh_error_handler.handle_terminal_resize();

        match result {
            RecoveryResult::Success { message } => {
                assert!(message.contains("Display refreshed"));
            }
            _ => panic!("Expected successful terminal resize recovery, got: {:?}", result),
        }

        // Verify recovery attempts are tracked
        let stats = fresh_error_handler.get_stats();
        assert!(stats.recovery_attempts > 0);
        assert!(stats.last_recovery_time.is_some());
    }

    #[test]
    fn test_task85_comprehensive_error_recovery() {
        // Test comprehensive error handling and recovery system
        let mut error_handler = create_test_error_handler();
        let mut pet = Pet::new();
        let mut save_data = SaveData::new(pet.clone(), pet.calculate_state());
        let mut action_cooldowns = ActionCooldowns::default();
        let mut startup_screen = StartupScreen::new();

        // Test comprehensive recovery with healthy system
        let result = error_handler.handle_comprehensive_error_recovery(
            &mut pet,
            &mut save_data,
            &mut action_cooldowns,
            Some(&mut startup_screen)
        );

        match result {
            RecoveryResult::Success { message } => {
                assert!(message.contains("System state verified"));
            }
            _ => panic!("Expected successful comprehensive recovery"),
        }

        // Test comprehensive recovery with dead pet
        pet.set_health(0);
        save_data.pet_state = pet.calculate_state();

        let result = error_handler.handle_comprehensive_error_recovery(
            &mut pet,
            &mut save_data,
            &mut action_cooldowns,
            Some(&mut startup_screen)
        );

        match result {
            RecoveryResult::RequiresUserAction { message, instructions } => {
                assert!(message.contains("Pet has died"));
                assert!(instructions.contains("Restart"));
            }
            _ => panic!("Expected user action for dead pet"),
        }
    }

    #[test]
    fn test_task85_error_handling_integration() {
        // Test integration of error handling across different error types
        let mut error_handler = create_test_error_handler();

        // Mix of different error types
        let save_error = SaveError::Permission("Access denied".to_string());
        let _result1 = error_handler.handle_save_error(&save_error, None);

        let action_result = DetailedActionResult::Failed {
            message: "Pet too tired to play".to_string(),
        };
        let _result2 = error_handler.handle_action_execution_error(&action_result);

        let _result3 = error_handler.handle_input_error("Unknown key".to_string());

        // All errors should be tracked and displayed
        assert_eq!(error_handler.get_errors().len(), 3);
        assert!(error_handler.has_errors());

        // Should have different severity levels
        let errors = error_handler.get_errors();
        let severities: Vec<_> = errors.iter().map(|e| &e.severity).collect();
        assert!(severities.contains(&&ErrorSeverity::Critical)); // Permission error
        assert!(severities.contains(&&ErrorSeverity::Warning));  // Action failed
        assert!(severities.contains(&&ErrorSeverity::Info));     // Input error

        // Update should manage error lifecycle
        error_handler.update();

        // Stats should reflect the error handling activity
        let stats = error_handler.get_stats();
        assert_eq!(stats.total_errors, 3);
        assert!(stats.recovery_attempts > 0);
    }
}