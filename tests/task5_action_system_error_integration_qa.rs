// Task 5: Action System Error Integration - Integration QA Tests
//
// Acceptance Criteria:
// - Convert DetailedActionResult::Failed messages to visual ErrorMessage display in TUI with proper error categorization and user feedback
// - Files: src/main.rs, src/actions.rs
// - Dependencies: Task 3
//
// This test suite verifies that action system errors are properly integrated with the ErrorDisplay component
// in the main application path, ensuring failed actions are handled through structured error messages
// with proper categorization and visual feedback rather than simple status messages.

use digipet::ui::{DisplayManager, ErrorMessage, ErrorSeverity, ErrorHandler, RecoveryResult};
use digipet::ui::error_display::ErrorType;
use digipet::actions::{DetailedActionResult, StatChanges, ActionCooldowns};
use digipet::pet::Pet;
use digipet::input;
use ratatui::layout::Rect;
use crossterm::event::KeyCode;
use std::time::Duration;

/// Test that ErrorHandler can properly handle DetailedActionResult::Failed through error display
#[test]
fn test_error_handler_action_execution_integration() {
    // Test: ErrorHandler properly converts DetailedActionResult::Failed to ErrorMessage
    let mut error_handler = ErrorHandler::new();
    let failed_action = DetailedActionResult::Failed {
        message: "Pet is too tired to play".to_string(),
    };

    let recovery_result = error_handler.handle_action_execution_error(&failed_action);

    match recovery_result {
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(message.contains("Action failed"), "Recovery result should indicate action failure");
            assert!(instructions.contains("feeding, playing"), "Recovery instructions should suggest alternative actions");
        }
        _ => panic!("Expected RequiresUserAction recovery result for failed action"),
    }

    // Verify error was added to error handler
    assert!(error_handler.has_errors(), "Error handler should have errors after failed action");
    let errors = error_handler.get_errors();
    assert_eq!(errors.len(), 1, "Should have exactly one error");
    assert_eq!(errors[0].content, "Pet is too tired to play", "Error message should match action failure message");
    assert_eq!(errors[0].error_type, ErrorType::ActionExecution, "Error type should be ActionExecution");
    assert_eq!(errors[0].severity, ErrorSeverity::Warning, "Action execution errors should be Warning severity");
}

/// Test that ErrorHandler handles successful actions correctly (no errors added)
#[test]
fn test_error_handler_successful_action_integration() {
    // Test: ErrorHandler does not add errors for successful actions
    let mut error_handler = ErrorHandler::new();
    let successful_action = DetailedActionResult::Success {
        message: "Fed pet successfully!".to_string(),
        stat_changes: StatChanges::default(),
    };

    let recovery_result = error_handler.handle_action_execution_error(&successful_action);

    match recovery_result {
        RecoveryResult::Success { message } => {
            assert_eq!(message, "Action executed successfully", "Success message should be standard");
        }
        _ => panic!("Expected Success recovery result for successful action"),
    }

    // Verify no errors were added
    assert!(!error_handler.has_errors(), "Error handler should not have errors for successful actions");
}

/// Test that DisplayManager can integrate action errors through ErrorDisplay
#[test]
fn test_display_manager_action_error_integration() {
    // Test: DisplayManager can show action errors through ErrorDisplay component
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 80, 24);

    // Create an action error message
    let failed_action = DetailedActionResult::Failed {
        message: "Pet is sleeping and cannot be fed".to_string(),
    };
    let error_message = ErrorMessage::from_action_result(&failed_action).unwrap();

    // Add error to display manager
    display_manager.add_error(error_message, frame_size);

    // Verify error display is properly initialized and has errors
    assert!(display_manager.should_render_error_display(), "DisplayManager should indicate error display is needed");

    // Update error display (simulates normal update cycle)
    display_manager.update_error_display();
    assert!(display_manager.should_render_error_display(), "Error display should still be visible after update");
}

/// Test ErrorMessage conversion from DetailedActionResult produces correct categorization
#[test]
fn test_error_message_action_result_conversion() {
    // Test: ErrorMessage::from_action_result creates properly categorized error messages

    // Test failed action conversion
    let failed_action = DetailedActionResult::Failed {
        message: "Cannot clean pet when dirty level is already at minimum".to_string(),
    };
    let error_msg = ErrorMessage::from_action_result(&failed_action);

    assert!(error_msg.is_some(), "Failed action should produce error message");
    let error = error_msg.unwrap();
    assert_eq!(error.content, "Cannot clean pet when dirty level is already at minimum");
    assert_eq!(error.error_type, ErrorType::ActionExecution);
    assert_eq!(error.severity, ErrorSeverity::Warning);

    // Test successful action conversion (should be None)
    let success_action = DetailedActionResult::Success {
        message: "Training completed successfully!".to_string(),
        stat_changes: StatChanges::default(),
    };
    let error_msg = ErrorMessage::from_action_result(&success_action);
    assert!(error_msg.is_none(), "Successful action should not produce error message");
}

/// Test the complete integration flow from input to error display
#[test]
fn test_complete_action_error_integration_flow() {
    // Test: Complete flow from action execution to error display in TUI
    let mut display_manager = DisplayManager::new();
    let mut error_handler = ErrorHandler::new();
    let frame_size = Rect::new(0, 0, 100, 30);

    // Create a pet with low energy to trigger action failure
    let mut pet = Pet::new();
    pet.energy = 5; // Very low energy to trigger play failure
    let mut cooldowns = ActionCooldowns::default();

    // Execute action that should fail (Play requires 15 energy)
    let action_result = input::execute_action_from_key(
        KeyCode::Char('2'), // Play action
        &mut pet,
        &mut cooldowns
    );

    assert!(action_result.is_some(), "Should get action result for play key");
    let result = action_result.unwrap();

    // Verify action failed due to insufficient energy
    match &result {
        DetailedActionResult::Failed { message } => {
            assert!(message.contains("energy") || message.contains("tired") || message.contains("play"),
                   "Failed action message should relate to energy/playing, got: {}", message);
        }
        DetailedActionResult::Success { .. } => {
            panic!("Expected action to fail due to low energy");
        }
    }

    // Handle the error through error handler (simulating main.rs integration)
    let recovery_result = error_handler.handle_action_execution_error(&result);

    // Verify recovery result indicates user action needed
    match recovery_result {
        RecoveryResult::RequiresUserAction { .. } => {
            // Expected for action failures
        }
        _ => panic!("Expected RequiresUserAction recovery result"),
    }

    // Convert to ErrorMessage and add to DisplayManager (integration path)
    if let Some(error_msg) = ErrorMessage::from_action_result(&result) {
        display_manager.add_error(error_msg, frame_size);
    }

    // Verify DisplayManager shows the error
    assert!(display_manager.should_render_error_display(), "DisplayManager should show error display");
    assert!(error_handler.has_errors(), "ErrorHandler should track the error");
}

/// Test that action errors are properly categorized by severity and type
#[test]
fn test_action_error_categorization_integration() {
    // Test: Action errors are properly categorized for different failure scenarios
    let test_cases = vec![
        (
            DetailedActionResult::Failed {
                message: "Pet is dead and cannot perform actions".to_string()
            },
            ErrorSeverity::Warning, // Action execution errors are warnings
            ErrorType::ActionExecution
        ),
        (
            DetailedActionResult::Failed {
                message: "Insufficient energy to train".to_string()
            },
            ErrorSeverity::Warning,
            ErrorType::ActionExecution
        ),
        (
            DetailedActionResult::Failed {
                message: "Pet is already at maximum cleanliness".to_string()
            },
            ErrorSeverity::Warning,
            ErrorType::ActionExecution
        ),
    ];

    for (action_result, expected_severity, expected_type) in test_cases {
        let error_msg = ErrorMessage::from_action_result(&action_result);
        assert!(error_msg.is_some(), "Failed action should produce error message");

        let error = error_msg.unwrap();
        assert_eq!(error.severity, expected_severity, "Error severity should match expected");
        assert_eq!(error.error_type, expected_type, "Error type should match expected");
    }
}

/// Test ErrorHandler integration with multiple consecutive action failures
#[test]
fn test_multiple_action_failures_integration() {
    // Test: Multiple action failures are properly tracked and displayed
    let mut error_handler = ErrorHandler::new();

    let failures = vec![
        DetailedActionResult::Failed {
            message: "Cannot feed - pet is not hungry".to_string()
        },
        DetailedActionResult::Failed {
            message: "Cannot play - pet is too tired".to_string()
        },
        DetailedActionResult::Failed {
            message: "Cannot train - pet is sleeping".to_string()
        },
    ];

    // Handle all failures through error handler
    for failure in &failures {
        let _recovery_result = error_handler.handle_action_execution_error(failure);
    }

    // Verify all errors are tracked
    assert!(error_handler.has_errors(), "Error handler should have errors");
    let errors = error_handler.get_errors();
    assert_eq!(errors.len(), 3, "Should have all three errors tracked");

    // Verify all are action execution errors with correct severity
    for error in errors {
        assert_eq!(error.error_type, ErrorType::ActionExecution, "All should be action execution errors");
        assert_eq!(error.severity, ErrorSeverity::Warning, "All action errors should be warnings");
    }
}

/// Test that error display lifecycle works properly with action errors
#[test]
fn test_action_error_display_lifecycle() {
    // Test: Action errors follow proper lifecycle (display -> expiration -> cleanup)
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 80, 24);

    // Create action error with short expiration for testing
    let failed_action = DetailedActionResult::Failed {
        message: "Test action failure for lifecycle".to_string(),
    };
    let mut error_msg = ErrorMessage::from_action_result(&failed_action).unwrap();

    // Manually set short expiration for testing (normally would be default duration)
    error_msg.created_at = std::time::Instant::now() - Duration::from_secs(10);

    // Add error to display manager
    display_manager.add_error(error_msg, frame_size);
    assert!(display_manager.should_render_error_display(), "Error should be displayable initially");

    // Simulate time passing and update
    display_manager.update_error_display();

    // Note: In real implementation, error expiration depends on ErrorDisplay::update() logic
    // This test verifies the integration exists and methods are callable
}

/// Test recovery result conversion to status messages for action errors
#[test]
fn test_action_error_recovery_status_integration() {
    // Test: RecoveryResult from action errors converts to appropriate status messages
    let mut error_handler = ErrorHandler::new();
    let failed_action = DetailedActionResult::Failed {
        message: "Pet needs rest before playing again".to_string(),
    };

    let recovery_result = error_handler.handle_action_execution_error(&failed_action);
    let status_msg = error_handler.recovery_result_to_status_message(&recovery_result);

    // Verify status message contains recovery guidance
    assert!(status_msg.content.len() > 0, "Status message should not be empty");
    // The message content depends on error_handler implementation, but should be informative

    // Verify message type is appropriate for action error
    // For RequiresUserAction recovery results, is_error should be true to indicate user attention needed
    assert!(status_msg.is_error, "Action recovery status requiring user action should be marked as error type");
}

/// Test QA acceptance criteria: Visual ErrorMessage display for failed actions
#[test]
fn test_qa_visual_error_message_display() {
    // QA Test: Failed actions produce visual ErrorMessage display rather than just status messages
    let mut display_manager = DisplayManager::new();
    let mut error_handler = ErrorHandler::new();
    let frame_size = Rect::new(0, 0, 80, 24);

    // Simulate the main.rs integration path for action failures
    let failed_action = DetailedActionResult::Failed {
        message: "QA Test: Action failed for visual error display".to_string(),
    };

    // Step 1: Handle through error handler (adds to ErrorDisplay)
    let _recovery_result = error_handler.handle_action_execution_error(&failed_action);

    // Step 2: Convert to visual error message for DisplayManager
    if let Some(error_msg) = ErrorMessage::from_action_result(&failed_action) {
        display_manager.add_error(error_msg, frame_size);
    }

    // QA Verification: Error is shown through ErrorDisplay system, not just status
    assert!(display_manager.should_render_error_display(), "Failed actions should trigger ErrorDisplay rendering");
    assert!(error_handler.has_errors(), "Failed actions should be tracked as errors");

    // Verify error has proper categorization for visual display
    let errors = error_handler.get_errors();
    assert_eq!(errors.len(), 1, "Should have one error from failed action");
    let error = &errors[0];
    assert_eq!(error.error_type, ErrorType::ActionExecution, "Should be categorized as action execution error");
    assert_eq!(error.severity, ErrorSeverity::Warning, "Action failures should be Warning severity");
    assert_eq!(error.content, "QA Test: Action failed for visual error display", "Error message should match action failure");
}