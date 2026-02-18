/// QA validation tests for Task 78: Add error message display system
///
/// These tests validate that the error message display system meets all acceptance criteria:
/// - System to show error messages for invalid actions, save/load failures, etc.
/// - Error messages are implemented in src/ui/error_display.rs
/// - Integration with existing error types (SaveError, ActionValidationResult, DetailedActionResult)

use digipet::ui::{ErrorDisplay, ErrorMessage, ErrorSeverity};
use digipet::ui::error_display::ErrorType;
use digipet::save::SaveError;
use digipet::actions::{ActionValidationResult, DetailedActionResult};
use ratatui::layout::Rect;
use std::time::Duration;

#[test]
fn test_task78_error_display_file_exists() {
    // QA Acceptance Criteria: Error display system implemented in src/ui/error_display.rs
    // This test validates that the ErrorDisplay struct exists and is properly exported
    let area = Rect::new(0, 0, 40, 10);
    let error_display = ErrorDisplay::new(area, true, "Test Errors".to_string());

    // Verify the error display can be created
    assert_eq!(error_display.get_area(), area);
    assert!(error_display.is_visible());
    assert!(!error_display.has_errors());
}

#[test]
fn test_task78_show_error_messages_for_invalid_actions() {
    // QA Acceptance Criteria: System to show error messages for invalid actions
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 8));

    // Test ActionValidationResult::Invalid error display
    let invalid_action = ActionValidationResult::Invalid("Pet is sleeping, cannot feed".to_string());
    error_display.add_validation_error(&invalid_action);

    // Verify the error was added
    assert!(error_display.has_errors());
    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].content, "Pet is sleeping, cannot feed");
    assert_eq!(errors[0].error_type, ErrorType::ActionValidation);
    assert_eq!(errors[0].severity, ErrorSeverity::Info);
}

#[test]
fn test_task78_show_error_messages_for_save_load_failures() {
    // QA Acceptance Criteria: System to show error messages for save/load failures
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 8));

    // Test SaveError display
    let save_error = SaveError::Io("Failed to write save file".to_string());
    error_display.add_save_error(&save_error);

    // Verify the error was added with correct severity
    assert!(error_display.has_errors());
    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].content.contains("Failed to write save file"));
    assert_eq!(errors[0].error_type, ErrorType::SaveSystem);
    assert_eq!(errors[0].severity, ErrorSeverity::Critical);
}

#[test]
fn test_task78_show_error_messages_for_action_execution_failures() {
    // QA Acceptance Criteria: System to show error messages for failed action execution
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 8));

    // Test DetailedActionResult::Failed error display
    let failed_action = DetailedActionResult::Failed {
        message: "Action execution failed due to system error".to_string(),
    };
    error_display.add_action_error(&failed_action);

    // Verify the error was added
    assert!(error_display.has_errors());
    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].content, "Action execution failed due to system error");
    assert_eq!(errors[0].error_type, ErrorType::ActionExecution);
    assert_eq!(errors[0].severity, ErrorSeverity::Warning);
}

#[test]
fn test_task78_error_message_severity_levels() {
    // QA Acceptance Criteria: Error messages have appropriate severity levels
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 8));

    // Add errors of different severities
    error_display.add_input_error("Invalid input".to_string()); // Info
    error_display.add_system_error("Warning condition".to_string(), ErrorSeverity::Warning);
    error_display.add_system_error("Critical system failure".to_string(), ErrorSeverity::Critical);

    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 3);

    // Verify severity levels are correctly set (most recent first)
    assert_eq!(errors[0].severity, ErrorSeverity::Critical);
    assert_eq!(errors[1].severity, ErrorSeverity::Warning);
    assert_eq!(errors[2].severity, ErrorSeverity::Info);
}

#[test]
fn test_task78_error_message_auto_expiration() {
    // QA Acceptance Criteria: Error messages have configurable display duration
    let error = ErrorMessage::action_validation("Temporary error".to_string());

    // Verify error has display duration
    assert!(error.display_duration.is_some());
    assert_eq!(error.display_duration.unwrap(), Duration::from_secs(3));

    // Verify error is not immediately expired
    assert!(!error.is_expired());
}

#[test]
fn test_task78_comprehensive_error_type_support() {
    // QA Acceptance Criteria: Support for all major error types in the system
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 12));

    // Test all supported error types
    error_display.add_input_error("Invalid input".to_string());

    let save_error = SaveError::Version("Incompatible save version".to_string());
    error_display.add_save_error(&save_error);

    let validation_error = ActionValidationResult::Invalid("Pet is dead".to_string());
    error_display.add_validation_error(&validation_error);

    let action_error = DetailedActionResult::Failed {
        message: "Feed action failed".to_string(),
    };
    error_display.add_action_error(&action_error);

    error_display.add_system_error("System malfunction".to_string(), ErrorSeverity::Critical);

    // Verify all error types are supported
    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 5);

    let error_types: Vec<ErrorType> = errors.iter().map(|e| e.error_type.clone()).collect();
    assert!(error_types.contains(&ErrorType::System));
    assert!(error_types.contains(&ErrorType::ActionExecution));
    assert!(error_types.contains(&ErrorType::ActionValidation));
    assert!(error_types.contains(&ErrorType::SaveSystem));
    assert!(error_types.contains(&ErrorType::InputValidation));
}

#[test]
fn test_task78_error_display_ui_integration() {
    // QA Acceptance Criteria: Error display integrates with TUI rendering system
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 10));

    // Add an error
    error_display.add_system_error("Test error for rendering".to_string(), ErrorSeverity::Info);

    // Verify display properties for UI integration
    assert!(error_display.is_visible());
    assert!(error_display.can_display_errors());
    assert!(error_display.has_errors());

    // Verify display area calculations work
    let display_area = error_display.get_display_area();
    assert!(display_area.width > 0);
    assert!(display_area.height > 0);
}

#[test]
fn test_task78_error_message_update_and_cleanup() {
    // QA Acceptance Criteria: Error display system manages error lifecycle
    let mut error_display = ErrorDisplay::default(Rect::new(0, 0, 50, 8));

    // Add errors
    error_display.add_input_error("Error 1".to_string());
    error_display.add_input_error("Error 2".to_string());
    assert_eq!(error_display.get_errors().len(), 2);

    // Test update mechanism (normally removes expired errors)
    error_display.update();

    // Test manual clearing
    error_display.clear_errors();
    assert!(!error_display.has_errors());
    assert_eq!(error_display.get_errors().len(), 0);
}

/// Integration test demonstrating complete Task 78 functionality
#[test]
fn test_task78_complete_error_display_system_acceptance_criteria() {
    // This test validates the complete acceptance criteria for Task 78:
    // "System to show error messages for invalid actions, save/load failures, etc."

    let mut error_display = ErrorDisplay::new(
        Rect::new(5, 5, 60, 12),
        true,
        "DigiPet Errors".to_string()
    );

    // 1. Invalid action errors
    let invalid_feed = ActionValidationResult::Invalid("Cannot feed: pet is full".to_string());
    error_display.add_validation_error(&invalid_feed);

    // 2. Save/load failure errors
    let corruption_error = SaveError::Corruption("Save file corrupted".to_string());
    error_display.add_save_error(&corruption_error);

    // 3. Action execution failures
    let failed_action = DetailedActionResult::Failed {
        message: "Train action failed: insufficient energy".to_string(),
    };
    error_display.add_action_error(&failed_action);

    // 4. General system errors
    error_display.add_system_error("Memory allocation failed".to_string(), ErrorSeverity::Critical);

    // Verify comprehensive error handling
    assert_eq!(error_display.get_errors().len(), 4);
    assert!(error_display.has_errors());
    assert!(error_display.can_display_errors());

    // Verify error types and content
    let errors = error_display.get_errors();
    assert!(errors.iter().any(|e| e.content.contains("Memory allocation")));
    assert!(errors.iter().any(|e| e.content.contains("Train action failed")));
    assert!(errors.iter().any(|e| e.content.contains("Save file corrupted")));
    assert!(errors.iter().any(|e| e.content.contains("Cannot feed")));

    // Verify severity levels are appropriate
    assert!(errors.iter().any(|e| matches!(e.severity, ErrorSeverity::Critical)));
    assert!(errors.iter().any(|e| matches!(e.severity, ErrorSeverity::Warning)));
    assert!(errors.iter().any(|e| matches!(e.severity, ErrorSeverity::Info)));

    // Task 78 acceptance criteria fully validated:
    // ✓ System shows error messages for invalid actions
    // ✓ System shows error messages for save/load failures
    // ✓ System shows error messages for other system errors
    // ✓ Error display system implemented in src/ui/error_display.rs
    // ✓ Integration with existing error types (SaveError, ActionValidationResult, etc.)
}