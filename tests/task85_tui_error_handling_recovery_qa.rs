/// QA tests for Task 85: Add TUI error handling and recovery
///
/// Acceptance Criteria:
/// - UI handles errors gracefully
/// - Provides user feedback for errors
/// - Attempts recovery when possible
///
/// This test suite validates that the TUI properly handles errors from various sources,
/// displays meaningful user feedback, and provides recovery mechanisms.

use digipet::ui::{ErrorDisplay, ErrorMessage, ErrorType, ErrorSeverity};
use digipet::ui::{StartupScreen, LoadingState, StartupOption};
use digipet::save::SaveError;
use digipet::pet::PetState;
use digipet::actions::{ActionValidationResult, DetailedActionResult, StatChanges};
use ratatui::layout::Rect;

/// Test that ErrorDisplay properly categorizes and displays different error types
#[test]
fn test_qa_ui_handles_errors_gracefully() {
    let mut error_display = ErrorDisplay::new(Rect::new(0, 0, 50, 10), true, "Test Errors".to_string());

    // Test different error types are handled gracefully
    let validation_error = ErrorMessage::action_validation("Cannot feed: Pet is sleeping".to_string());
    let system_error = ErrorMessage::system("Save operation failed".to_string(), ErrorSeverity::Critical);
    let input_error = ErrorMessage::input_validation("Invalid key pressed".to_string());

    error_display.add_error(validation_error);
    error_display.add_error(system_error);
    error_display.add_error(input_error);

    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 3, "All error types should be handled");

    // Verify proper categorization
    assert!(errors.iter().any(|e| e.error_type == ErrorType::ActionValidation));
    assert!(errors.iter().any(|e| e.error_type == ErrorType::System));
    assert!(errors.iter().any(|e| e.error_type == ErrorType::InputValidation));

    // Verify graceful display capabilities
    assert!(error_display.can_display_errors(), "Error display should be capable of showing errors");
    assert!(error_display.has_errors(), "Should detect presence of errors");
    assert!(error_display.is_visible(), "Should be visible to show errors");
}

/// Test that various error sources are converted to appropriate error messages
#[test]
fn test_qa_ui_provides_user_feedback_for_errors() {
    let mut error_display = ErrorDisplay::new(Rect::new(0, 0, 50, 10), true, "Feedback Test".to_string());

    // Test SaveError feedback
    let save_error = SaveError::Io("Permission denied".to_string());
    error_display.add_save_error(&save_error);

    let errors = error_display.get_errors();
    assert!(!errors.is_empty(), "SaveError should generate user feedback");
    assert_eq!(errors[0].error_type, ErrorType::SaveSystem);
    assert_eq!(errors[0].severity, ErrorSeverity::Critical);
    assert!(errors[0].content.contains("Permission denied"), "Error message should contain specific details");

    // Test ActionValidationResult feedback
    let invalid_action = ActionValidationResult::Invalid("Pet has no energy for this action".to_string());
    error_display.add_validation_error(&invalid_action);

    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 2, "ActionValidationResult should generate additional feedback");
    assert!(errors[0].content.contains("Pet has no energy"), "Validation error should have descriptive message");

    // Test DetailedActionResult feedback
    let failed_action = DetailedActionResult::Failed {
        message: "Action execution interrupted".to_string(),
    };
    error_display.add_action_error(&failed_action);

    let errors = error_display.get_errors();
    assert_eq!(errors.len(), 3, "Failed actions should generate user feedback");
    assert!(errors[0].content.contains("Action execution interrupted"), "Action failure should have specific message");
}

/// Test that error messages have appropriate styling and display characteristics
#[test]
fn test_qa_error_message_user_feedback_styling() {
    // Test different severity levels have appropriate characteristics
    let info_error = ErrorMessage::system("Info level message".to_string(), ErrorSeverity::Info);
    let warning_error = ErrorMessage::system("Warning level message".to_string(), ErrorSeverity::Warning);
    let critical_error = ErrorMessage::system("Critical level message".to_string(), ErrorSeverity::Critical);

    // Verify error types and severities are set correctly for visual distinction
    assert_eq!(info_error.severity, ErrorSeverity::Info, "Info messages should have info severity");
    assert_eq!(warning_error.severity, ErrorSeverity::Warning, "Warning messages should have warning severity");
    assert_eq!(critical_error.severity, ErrorSeverity::Critical, "Critical messages should have critical severity");

    // Verify different error types have different severities (indirect style testing)
    assert_ne!(info_error.severity, warning_error.severity, "Different severities should differ");
    assert_ne!(warning_error.severity, critical_error.severity, "Warning and critical should differ");

    // Test timing characteristics
    assert!(info_error.display_duration.is_some(), "Error messages should have display duration");
    assert!(warning_error.display_duration.is_some(), "Warning messages should have display duration");
    assert!(critical_error.display_duration.is_some(), "Critical messages should have display duration");
}

/// Test that error display updates and clears expired messages
#[test]
fn test_qa_error_display_lifecycle_management() {
    let mut error_display = ErrorDisplay::new(Rect::new(0, 0, 40, 8), true, "Lifecycle Test".to_string());

    // Add some errors
    error_display.add_system_error("Test error 1".to_string(), ErrorSeverity::Info);
    error_display.add_system_error("Test error 2".to_string(), ErrorSeverity::Warning);

    assert_eq!(error_display.get_errors().len(), 2, "Should have initial errors");

    // Test clearing errors
    error_display.clear_errors();
    assert!(!error_display.has_errors(), "Should have no errors after clearing");
    assert_eq!(error_display.get_errors().len(), 0, "Error list should be empty");

    // Test error limit (max_errors = 5)
    for i in 0..8 {
        error_display.add_system_error(format!("Overflow error {}", i), ErrorSeverity::Info);
    }

    assert_eq!(error_display.get_errors().len(), 5, "Should be limited to maximum number of errors");
    // Most recent should be first
    assert_eq!(error_display.get_errors()[0].content, "Overflow error 7");
}

/// Test that StartupScreen provides error recovery mechanisms
#[test]
fn test_qa_startup_screen_error_recovery() {
    let mut startup_screen = StartupScreen::new();

    // Test error state setting
    let error_message = "Failed to load save file: corruption detected".to_string();
    startup_screen.set_error(error_message.clone());

    match startup_screen.get_loading_state() {
        LoadingState::Error(msg) => {
            assert_eq!(msg, &error_message, "Error message should be preserved");
        }
        _ => panic!("Loading state should be Error after setting error"),
    }

    // Test recovery mechanism
    let recovery_result = startup_screen.recover_with_new_game();
    assert!(recovery_result.is_ok(), "Recovery should succeed");

    // After recovery, should be in success state
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success, "Should be in success state after recovery");

    // Recovery should provide valid save data
    if let Ok(save_data) = recovery_result {
        assert!(save_data.pet.health > 0, "Recovered pet should be healthy");
        assert_ne!(save_data.pet.calculate_state(), PetState::Dead, "Recovered pet should be alive");
    }
}

/// Test that startup screen handles save/load errors gracefully with proper state management
#[test]
fn test_qa_startup_screen_save_load_error_handling() {
    let mut startup_screen = StartupScreen::new();

    // Initially should be in None state
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::None);

    // Test loading state progression
    startup_screen.start_loading_existing();
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::LoadingExisting);
    assert!(startup_screen.is_loading(), "Should be in loading state");

    // Test error state from loading
    startup_screen.set_error("Mock save load error".to_string());
    assert!(matches!(startup_screen.get_loading_state(), LoadingState::Error(_)), "Should be in error state");
    assert!(!startup_screen.is_loading(), "Should not be loading when in error state");

    // Test creating new game state progression
    startup_screen.clear_loading_state();
    startup_screen.start_creating_new();
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::CreatingNew);
    assert!(startup_screen.is_loading(), "Should be in loading state for new game creation");

    // Test success state
    startup_screen.set_success();
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);
    assert!(!startup_screen.is_loading(), "Should not be loading when successful");
}

/// Test error conversion from various error types
#[test]
fn test_qa_comprehensive_error_conversion() {
    // Test SaveError conversion
    let io_error = SaveError::Io("File not found".to_string());
    let error_msg = ErrorMessage::from_save_error(&io_error);
    assert_eq!(error_msg.error_type, ErrorType::SaveSystem);
    assert_eq!(error_msg.severity, ErrorSeverity::Critical);

    let version_error = SaveError::Version("Unsupported version".to_string());
    let version_msg = ErrorMessage::from_save_error(&version_error);
    assert_eq!(version_msg.severity, ErrorSeverity::Warning, "Version errors should be warnings");

    // Test ActionValidationResult conversion
    let valid_action = ActionValidationResult::Valid;
    assert!(ErrorMessage::from_action_validation(&valid_action).is_none(), "Valid actions should not generate error messages");

    let invalid_action = ActionValidationResult::Invalid("Pet is dead".to_string());
    let action_msg = ErrorMessage::from_action_validation(&invalid_action);
    assert!(action_msg.is_some(), "Invalid actions should generate error messages");
    assert_eq!(action_msg.unwrap().error_type, ErrorType::ActionValidation);

    // Test DetailedActionResult conversion
    let success_result = DetailedActionResult::Success {
        message: "Action successful".to_string(),
        stat_changes: StatChanges {
            happiness_change: 0,
            health_change: 0,
            hunger_change: 0,
            energy_change: 0,
            cleanliness_change: 0,
            evolution_points_change: 0,
        },
    };
    assert!(ErrorMessage::from_action_result(&success_result).is_none(), "Successful actions should not generate error messages");

    let failed_result = DetailedActionResult::Failed {
        message: "Execution failed".to_string(),
    };
    let result_msg = ErrorMessage::from_action_result(&failed_result);
    assert!(result_msg.is_some(), "Failed actions should generate error messages");
    assert_eq!(result_msg.unwrap().error_type, ErrorType::ActionExecution);
}

/// Test that error display handles small areas gracefully
#[test]
fn test_qa_error_display_small_area_handling() {
    // Test very small area
    let small_display = ErrorDisplay::new(Rect::new(0, 0, 5, 1), false, "Small".to_string());
    assert!(!small_display.can_display_errors(), "Very small areas should not be able to display errors");

    // Test minimum viable area
    let minimal_display = ErrorDisplay::new(Rect::new(0, 0, 15, 1), false, "Minimal".to_string());
    assert!(minimal_display.can_display_errors(), "Minimal viable area should be able to display errors");

    // Test display area calculation with borders
    let bordered_display = ErrorDisplay::new(Rect::new(5, 5, 20, 8), true, "Bordered".to_string());
    let display_area = bordered_display.get_display_area();
    assert_eq!(display_area.x, 6, "Display area should account for left border");
    assert_eq!(display_area.y, 6, "Display area should account for top border");
    assert_eq!(display_area.width, 18, "Display area width should account for borders");
    assert_eq!(display_area.height, 6, "Display area height should account for borders");

    // Test without borders
    let borderless_display = ErrorDisplay::new(Rect::new(5, 5, 20, 8), false, "Borderless".to_string());
    let borderless_area = borderless_display.get_display_area();
    assert_eq!(borderless_area, Rect::new(5, 5, 20, 8), "Borderless display should use full area");
}

/// Test comprehensive error handling and recovery workflow
#[test]
fn test_qa_complete_error_handling_recovery_workflow() {
    let mut error_display = ErrorDisplay::new(Rect::new(0, 0, 60, 12), true, "Workflow Test".to_string());
    let mut startup_screen = StartupScreen::new();

    // Simulate a complete error workflow:

    // 1. Attempt to load existing save
    startup_screen.select_option(0); // Select "Load Existing Game"
    assert_eq!(startup_screen.get_selected_option(), StartupOption::LoadExistingGame);

    // 2. Simulate load failure and error handling
    startup_screen.start_loading_existing();
    let simulated_error = SaveError::Corruption("Save file corrupted".to_string());
    startup_screen.set_error(format!("Load failed: {}", simulated_error));

    // 3. Add error to display system
    error_display.add_save_error(&simulated_error);

    // Verify error state
    assert!(matches!(startup_screen.get_loading_state(), LoadingState::Error(_)));
    assert!(error_display.has_errors());
    assert_eq!(error_display.get_errors()[0].error_type, ErrorType::SaveSystem);

    // 4. Attempt recovery
    let recovery_result = startup_screen.recover_with_new_game();
    assert!(recovery_result.is_ok(), "Recovery should succeed");

    // 5. Verify recovery success
    assert_eq!(startup_screen.get_loading_state(), &LoadingState::Success);

    if let Ok(recovered_data) = recovery_result {
        assert!(recovered_data.pet.health > 0, "Recovered pet should have some health");
        assert_ne!(recovered_data.pet.calculate_state(), PetState::Dead, "Recovered pet should be alive");
    }

    // 6. Test that error display can be updated and managed
    error_display.update(); // Should not remove non-expired errors yet
    assert!(error_display.has_errors(), "Errors should still be present");

    error_display.clear_errors(); // Manual clear for recovery
    assert!(!error_display.has_errors(), "Errors should be cleared after recovery");
}