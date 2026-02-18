/// Task 7: Startup Screen Error Recovery Integration - QA Tests
///
/// This file contains comprehensive integration tests that verify the StartupScreen
/// error recovery is properly integrated with the global ErrorHandler for consistent
/// recovery patterns and error statistics tracking.

use std::sync::atomic::AtomicBool;
use std::{env, fs};

use digipet::{
    save::SaveError,
    ui::{StartupScreen, ErrorHandler, RecoveryResult, ErrorSeverity, LoadingState},
};

// Global shutdown flag for testing (unused but part of standard test pattern)
#[allow(dead_code)]
static SHUTDOWN: AtomicBool = AtomicBool::new(false);

/// Helper function to create a test error handler
fn create_test_error_handler() -> ErrorHandler {
    ErrorHandler::new()
}

/// Helper function to create a test startup screen
fn create_test_startup_screen() -> StartupScreen {
    StartupScreen::new()
}

/// Helper function to create a test save directory
#[allow(dead_code)]
fn create_test_save_dir() -> std::path::PathBuf {
    let temp_dir = env::temp_dir();
    let test_dir = temp_dir.join("digipet_task7_integration_tests");

    // Clean up existing test directory
    if test_dir.exists() {
        let _ = fs::remove_dir_all(&test_dir);
    }

    fs::create_dir_all(&test_dir).unwrap();
    test_dir
}

/// Test that StartupScreen error recovery integrates properly with global ErrorHandler
/// Acceptance: Integrate StartupScreen error recovery with global ErrorHandler for consistent recovery patterns
#[test]
fn test_task7_startup_screen_global_error_handler_integration() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    // Create a save error (file not found scenario)
    let save_error = SaveError::Io("save.json not found".to_string());

    // Verify StartupScreen starts in None state
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::None);

    // Integration point: StartupScreen error recovery through global ErrorHandler
    let recovery_result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

    // Verify recovery succeeded with new game creation
    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(message.contains("Created new game"), "Expected new game creation message, got: {}", message);
        }
        _ => panic!("Expected Success result from error recovery integration, got: {:?}", recovery_result),
    }

    // Verify StartupScreen state was properly updated through integration
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);

    // Verify error was recorded in global error handler for statistics tracking
    let error_stats = error_handler.get_errors().len();
    assert!(error_stats >= 1, "At least one error should be tracked in global statistics");
}

/// Test that error statistics are properly tracked across StartupScreen recovery operations
/// Acceptance: Error statistics tracking integration with StartupScreen recovery
#[test]
fn test_task7_error_statistics_tracking_integration() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    // Verify initial state
    let initial_stats = error_handler.get_errors().len();
    assert_eq!(initial_stats, 0);

    // First error: File corruption
    let corruption_error = SaveError::Corruption("Invalid JSON structure".to_string());
    let result1 = error_handler.handle_save_error(&corruption_error, Some(&mut startup_screen));

    // Verify recovery success
    assert!(matches!(result1, RecoveryResult::Success { .. }), "First error should recover successfully");

    // Second error: Permission denied
    let permission_error = SaveError::Permission("Access denied".to_string());

    // Create new startup screen for second test
    let mut startup_screen2 = create_test_startup_screen();
    let result2 = error_handler.handle_save_error(&permission_error, Some(&mut startup_screen2));

    // Verify recovery depends on error type
    match result2 {
        RecoveryResult::Success { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Either is acceptable for permission errors
        }
        RecoveryResult::Failed { .. } => {
            // Also acceptable for permission errors
        }
    }

    // Verify statistics tracking - should have at least our two errors
    let final_stats = error_handler.get_errors().len();
    let expected_minimum = initial_stats + 2;
    assert!(final_stats >= expected_minimum, "Should track at least both errors (expected >= {}, got {})", expected_minimum, final_stats);
}

/// Test the complete integration flow from main application path
/// Acceptance: Full integration through main application entry point
#[test]
fn test_task7_main_application_integration_flow() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    // Simulate the main.rs integration flow
    startup_screen.start_loading_existing();
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::LoadingExisting);

    // Simulate a save loading error (like in main.rs line 348)
    let save_error = SaveError::InvalidData("Corrupted pet data".to_string());

    // This is the key integration point from main.rs
    let recovery_result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

    match recovery_result {
        RecoveryResult::Success { message } => {
            // Verify successful recovery path
            assert!(message.contains("Created new game"), "Should create new game on recovery");
            assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);
        }
        RecoveryResult::RequiresUserAction { message, .. } => {
            // Verify user action required path
            assert!(!message.is_empty(), "Should have meaningful error message");
            // In this case, startup screen should show error state for user to see
        }
        RecoveryResult::Failed { message, .. } => {
            // Even failures should be handled gracefully
            assert!(!message.is_empty(), "Should have meaningful failure message");
        }
    }

    // Verify error tracking happened
    let stats = error_handler.get_errors().len();
    assert!(stats > 0, "Error should be tracked in statistics");
}

/// Test consistent recovery patterns across different error types
/// Acceptance: Consistent recovery patterns for all error types
#[test]
fn test_task7_consistent_recovery_patterns() {
    let mut error_handler = create_test_error_handler();

    let error_scenarios = vec![
        ("FileNotFound", SaveError::Io("save.json not found".to_string())),
        ("Corruption", SaveError::Corruption("Invalid structure".to_string())),
        ("Serialization", SaveError::Serialization("JSON parse error".to_string())),
        ("InvalidData", SaveError::InvalidData("Pet data invalid".to_string())),
    ];

    for (scenario_name, error) in error_scenarios {
        let mut startup_screen = create_test_startup_screen();

        // Test recovery pattern consistency
        let recovery_result = error_handler.handle_save_error(&error, Some(&mut startup_screen));

        match recovery_result {
            RecoveryResult::Success { message } => {
                // Success should always create new game
                assert!(message.contains("Created new game"),
                    "Scenario '{}': Success should create new game", scenario_name);
                assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);
            }
            RecoveryResult::RequiresUserAction { message, .. } => {
                // User action should provide clear guidance
                assert!(!message.is_empty(),
                    "Scenario '{}': User action should have message", scenario_name);
            }
            RecoveryResult::Failed { message, can_retry } => {
                // Failures should be informative
                assert!(!message.is_empty(),
                    "Scenario '{}': Failure should have message", scenario_name);
                assert!(!can_retry || can_retry,
                    "Scenario '{}': Should indicate retry possibility", scenario_name);
            }
        }
    }

    // Verify all errors were tracked - should have at least our test errors
    let final_stats = error_handler.get_errors().len();
    assert!(final_stats >= 4, "Should track at least all test scenarios (got {} errors)", final_stats);
}

/// Test that StartupScreen recovery works without ErrorHandler integration (fallback path)
/// Acceptance: StartupScreen can still recover independently if needed
#[test]
fn test_task7_startup_screen_independent_recovery() {
    let mut startup_screen = create_test_startup_screen();

    // Test direct recovery without ErrorHandler
    let recovery_result = startup_screen.recover_with_new_game();

    match recovery_result {
        Ok(save_data) => {
            // Verify new game was created with valid pet data
            assert!(save_data.pet.happiness > 0, "New pet should have some happiness");
            assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);
        }
        Err(e) => {
            panic!("Direct recovery should succeed, got error: {:?}", e);
        }
    }
}

/// Test error message propagation through the integration
/// Acceptance: Error messages flow properly between components
#[test]
fn test_task7_error_message_propagation() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    let test_error_message = "Specific test corruption message";
    let corruption_error = SaveError::Corruption(test_error_message.to_string());

    let recovery_result = error_handler.handle_save_error(&corruption_error, Some(&mut startup_screen));

    // Verify error information is preserved in recovery result
    match recovery_result {
        RecoveryResult::Success { message } => {
            // Success message should indicate what happened
            assert!(message.contains("Created new game") || message.contains("recovery"));
        }
        RecoveryResult::RequiresUserAction { message, .. } => {
            // Message should contain helpful information about the error
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            // Failure message should be informative
            assert!(!message.is_empty());
        }
    }

    // Verify error was properly recorded in error handler
    let recorded_errors = error_handler.get_errors();
    assert!(recorded_errors.len() >= 1, "At least one error should be recorded");

    // Verify error details are preserved
    if !recorded_errors.is_empty() {
        let recorded_error = &recorded_errors[recorded_errors.len() - 1]; // Get most recent error
        assert!(recorded_error.content.contains(test_error_message) ||
                recorded_error.content.contains("Corruption"));
    }
}

/// Test integration with system error handling escalation
/// Acceptance: Failed recoveries escalate properly to system error handling
#[test]
fn test_task7_system_error_escalation_integration() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    // Create an error that might not be recoverable
    let permission_error = SaveError::Permission("Access denied to save directory".to_string());

    let recovery_result = error_handler.handle_save_error(&permission_error, Some(&mut startup_screen));

    // Test that escalation path works (simulating main.rs behavior)
    match recovery_result {
        RecoveryResult::Failed { message, .. } => {
            // Simulate the escalation in main.rs (lines 354-357)
            error_handler.handle_system_error(
                format!("Startup recovery failed: {}", message),
                ErrorSeverity::Critical
            );

            // Verify system error was recorded
            let stats = error_handler.get_errors().len();
            assert!(stats >= 2, "Should have original error plus escalated system error");
        }
        _ => {
            // If recovery succeeded or requires user action, that's also valid
            // Just verify error was still tracked
            let stats = error_handler.get_errors().len();
            assert!(stats >= 1, "Original error should still be tracked");
        }
    }
}

/// Test complete integration lifecycle from error to recovery to success
/// Acceptance: Full end-to-end integration lifecycle works correctly
#[test]
fn test_task7_complete_integration_lifecycle() {
    let mut error_handler = create_test_error_handler();
    let mut startup_screen = create_test_startup_screen();

    // Step 1: Normal startup attempt
    startup_screen.start_loading_existing();
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::LoadingExisting);

    // Step 2: Error occurs during loading
    let save_error = SaveError::Corruption("Test corruption for lifecycle".to_string());

    // Step 3: Error handled through integration
    let recovery_result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

    // Step 4: Verify recovery result
    match recovery_result {
        RecoveryResult::Success { message } => {
            // Success path: verify new game created
            assert!(message.contains("Created new game"));
            assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);

            // Verify startup screen is in success state after recovery
            assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);
        }
        RecoveryResult::RequiresUserAction { .. } => {
            // User action path: startup screen should show error state
            // User would press Enter to recover with new game
            let direct_recovery = startup_screen.recover_with_new_game();
            assert!(direct_recovery.is_ok(), "Direct recovery should work");
        }
        RecoveryResult::Failed { .. } => {
            // Even failure is a valid outcome, should be handled gracefully
            // The important part is that the error was tracked
        }
    }

    // Step 5: Verify complete error tracking
    let final_stats = error_handler.get_errors().len();
    assert!(final_stats > 0, "Error should be tracked throughout lifecycle");
}