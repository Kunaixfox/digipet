// Task 5: Action System Error Integration - Main Loop Integration Test
//
// This test verifies that the main loop correctly integrates action error handling
// and displays failed actions through the ErrorDisplay component with visual feedback.

use digipet::ui::{DisplayManager, ErrorHandler};
use digipet::actions::{DetailedActionResult, ActionCooldowns};
use digipet::pet::Pet;
use digipet::input;
use crossterm::event::KeyCode;
use ratatui::layout::Rect;

/// Test that simulates the main loop action error handling integration
#[test]
fn test_main_loop_action_error_integration() {
    // Simulate main loop setup
    let mut display_manager = DisplayManager::new();
    let mut error_handler = ErrorHandler::new();
    let frame_size = Rect::new(0, 0, 80, 24);

    // Create pet with low energy to trigger action failures
    let mut pet = Pet::new();
    pet.energy = 5; // Too low for most actions
    let mut action_cooldowns = ActionCooldowns::default();

    // Simulate action key press that should fail (Play requires 15 energy)
    let key = KeyCode::Char('2'); // Play action

    // Execute the same integration path as main.rs
    if input::can_execute_action_from_key(key) {
        let action_result = input::execute_action_from_key(key, &mut pet, &mut action_cooldowns);

        if let Some(result) = action_result {
            // Handle action execution result through error handler (main.rs integration)
            let recovery_result = error_handler.handle_action_execution_error(&result);

            // Update display manager with latest cooldowns
            display_manager.set_action_cooldowns(action_cooldowns.clone());

            match result {
                DetailedActionResult::Success { message, stat_changes: _ } => {
                    panic!("Expected action to fail with low energy, but it succeeded: {}", message);
                }
                DetailedActionResult::Failed { message: _ } => {
                    // Task 5 Integration: Show error through visual ErrorDisplay system
                    if let Some(error_message) = digipet::ui::ErrorMessage::from_action_result(&result) {
                        display_manager.add_error(error_message, frame_size);
                    }

                    // Also show recovery guidance as status message
                    let status_msg = error_handler.recovery_result_to_status_message(&recovery_result);
                    display_manager.add_message(status_msg, std::time::Duration::from_secs(3));

                    // Force refresh to show error indicators
                    display_manager.force_refresh();
                }
            }
        }
    }

    // Verify integration worked correctly
    assert!(error_handler.has_errors(), "Error handler should track failed action");
    assert!(display_manager.should_render_error_display(), "DisplayManager should show error display for failed action");

    // Verify the error has correct properties
    let errors = error_handler.get_errors();
    assert_eq!(errors.len(), 1, "Should have exactly one error from failed action");
    assert_eq!(errors[0].error_type, digipet::ui::error_display::ErrorType::ActionExecution);
    assert_eq!(errors[0].severity, digipet::ui::ErrorSeverity::Warning);
}

/// Test that successful actions don't trigger error display in main loop integration
#[test]
fn test_main_loop_successful_action_integration() {
    // Simulate main loop setup
    let mut display_manager = DisplayManager::new();
    let mut error_handler = ErrorHandler::new();
    let _frame_size = Rect::new(0, 0, 80, 24);

    // Create pet with good stats for successful actions
    let mut pet = Pet::new();
    pet.energy = 80; // High energy for actions
    pet.hunger = 50; // Hungry enough to be fed
    let mut action_cooldowns = ActionCooldowns::default();

    // Simulate action key press that should succeed (Feed action)
    let key = KeyCode::Char('1'); // Feed action

    // Execute the same integration path as main.rs
    if input::can_execute_action_from_key(key) {
        let action_result = input::execute_action_from_key(key, &mut pet, &mut action_cooldowns);

        if let Some(result) = action_result {
            // Handle action execution result through error handler
            let _recovery_result = error_handler.handle_action_execution_error(&result);

            // Update display manager with latest cooldowns
            display_manager.set_action_cooldowns(action_cooldowns.clone());

            match result {
                DetailedActionResult::Success { message, stat_changes: _ } => {
                    // Show success message in UI (main.rs integration)
                    let status_message = digipet::ui::StatusMessage::action_result(message, false);
                    display_manager.add_message(status_message, std::time::Duration::from_secs(3));
                    display_manager.force_refresh();
                }
                DetailedActionResult::Failed { message } => {
                    panic!("Expected action to succeed with good stats, but it failed: {}", message);
                }
            }
        }
    }

    // Verify successful action doesn't trigger error display
    assert!(!error_handler.has_errors(), "Error handler should not have errors for successful action");
    assert!(!display_manager.should_render_error_display(), "DisplayManager should not show error display for successful action");
}

/// Test that multiple failed actions accumulate correctly in the main loop integration
#[test]
fn test_main_loop_multiple_failed_actions_integration() {
    // Simulate main loop setup
    let mut display_manager = DisplayManager::new();
    let mut error_handler = ErrorHandler::new();
    let frame_size = Rect::new(0, 0, 80, 24);

    // Create pet with problematic stats to trigger multiple failures
    let mut pet = Pet::new();
    pet.energy = 5;    // Too low for play/train
    pet.hunger = 0;    // Not hungry (can't feed)
    pet.cleanliness = 100; // Already clean (can't clean)
    let mut action_cooldowns = ActionCooldowns::default();

    // Array of action keys that should all fail
    let failing_actions = [
        KeyCode::Char('1'), // Feed - not hungry
        KeyCode::Char('2'), // Play - too tired
        KeyCode::Char('3'), // Train - too tired
        KeyCode::Char('4'), // Clean - already clean
    ];

    // Execute multiple failing actions through main loop integration path
    for key in failing_actions.iter() {
        if input::can_execute_action_from_key(*key) {
            let action_result = input::execute_action_from_key(*key, &mut pet, &mut action_cooldowns);

            if let Some(result) = action_result {
                // Handle through error handler
                let recovery_result = error_handler.handle_action_execution_error(&result);
                display_manager.set_action_cooldowns(action_cooldowns.clone());

                match result {
                    DetailedActionResult::Success { .. } => {
                        // Some actions might still succeed despite low stats
                    }
                    DetailedActionResult::Failed { message: _ } => {
                        // Task 5 Integration: Show error through ErrorDisplay
                        if let Some(error_message) = digipet::ui::ErrorMessage::from_action_result(&result) {
                            display_manager.add_error(error_message, frame_size);
                        }

                        let status_msg = error_handler.recovery_result_to_status_message(&recovery_result);
                        display_manager.add_message(status_msg, std::time::Duration::from_secs(3));
                        display_manager.force_refresh();
                    }
                }
            }
        }
    }

    // Verify that at least some actions failed and are tracked
    assert!(error_handler.has_errors(), "Error handler should have errors from failed actions");
    assert!(display_manager.should_render_error_display(), "DisplayManager should show error display");

    // All errors should be action execution type with warning severity
    let errors = error_handler.get_errors();
    for error in errors {
        assert_eq!(error.error_type, digipet::ui::error_display::ErrorType::ActionExecution);
        assert_eq!(error.severity, digipet::ui::ErrorSeverity::Warning);
    }
}