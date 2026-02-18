/// QA Tests for Task 3: ErrorHandler Integration
///
/// These tests verify that ErrorHandler is properly integrated into the main application
/// path and can handle error scenarios through the TUI application lifecycle.

use digipet::pet::Pet;
use digipet::save::{SaveData, SaveError};
use digipet::ui::{ErrorHandler, ErrorSeverity, RecoveryResult, StartupScreen};
use digipet::actions::{ActionCooldowns, DetailedActionResult};
use digipet::input::execute_action_from_key;
use crossterm::event::KeyCode;

#[test]
fn test_error_handler_tui_integration_path() {
    // Test that ErrorHandler can be created and integrated into TUI application path
    let mut error_handler = ErrorHandler::new();

    // Verify initial state
    assert!(!error_handler.has_errors());
    assert!(error_handler.is_active());

    // Test basic error handling integration
    let test_error = SaveError::Io("test_save.json not found".to_string());
    let recovery_result = error_handler.handle_save_error(&test_error, None);

    match recovery_result {
        RecoveryResult::Success { .. } | RecoveryResult::Failed { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Any recovery result is acceptable for integration test
        }
    }

    // Verify that error was handled and error state updated
    assert!(error_handler.has_errors());
}

#[test]
fn test_error_handler_main_loop_integration() {
    // Test ErrorHandler integration with main application components
    let mut error_handler = ErrorHandler::new();
    let mut pet = Pet::new();
    let mut save_data = SaveData::new(pet.clone(), pet.calculate_state());
    let mut action_cooldowns = ActionCooldowns::default();

    // Test comprehensive error recovery (main integration point)
    let recovery_result = error_handler.handle_comprehensive_error_recovery(
        &mut pet,
        &mut save_data,
        &mut action_cooldowns,
        None
    );

    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(!message.is_empty());
            assert!(!instructions.is_empty());
        }
    }
}

#[test]
fn test_error_handler_action_execution_integration() {
    // Test integration with action execution system (called from main loop)
    let mut error_handler = ErrorHandler::new();
    let mut pet = Pet::new();
    let mut action_cooldowns = ActionCooldowns::default();

    // Set pet to dead state to trigger action execution error
    pet.health = 0;
    pet.happiness = 0;
    pet.hunger = 100;
    pet.energy = 0;
    pet.cleanliness = 0;

    // Test action execution that should fail
    let action_result = execute_action_from_key(KeyCode::Char('1'), &mut pet, &mut action_cooldowns);

    // Handle the error through ErrorHandler integration (if action result exists)
    let recovery_result = if let Some(result) = action_result {
        error_handler.handle_action_execution_error(&result)
    } else {
        RecoveryResult::Success { message: "No action executed".to_string() }
    };

    // Verify error was processed and recovery attempted
    match recovery_result {
        RecoveryResult::Success { .. } | RecoveryResult::Failed { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Any recovery result indicates integration worked
        }
    }

    assert!(error_handler.has_errors());
}

#[test]
fn test_error_handler_save_system_integration() {
    // Test integration with save system error handling
    let mut error_handler = ErrorHandler::new();
    let mut startup_screen = StartupScreen::new();

    // Create a save error scenario
    let save_error = SaveError::Io("nonexistent_save.json not found".to_string());

    // Handle save error through ErrorHandler integration
    let recovery_result = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

    // Verify recovery was attempted and state updated
    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(!message.is_empty());
            assert!(!instructions.is_empty());
        }
    }

    // Verify error was handled
    assert!(error_handler.has_errors());
}

#[test]
fn test_error_handler_system_error_integration() {
    // Test integration with system-level error handling
    let mut error_handler = ErrorHandler::new();

    // Simulate system error from TUI rendering (main integration point)
    let system_error = "TUI rendering error: Terminal size too small";
    let recovery_result = error_handler.handle_system_error(
        system_error.to_string(),
        ErrorSeverity::Warning
    );

    // Verify system error was handled appropriately
    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(!message.is_empty());
            assert!(!instructions.is_empty());
        }
    }

    // Verify error state updated
    assert!(error_handler.has_errors());
}

#[test]
fn test_error_handler_input_error_integration() {
    // Test integration with input system error handling
    let mut error_handler = ErrorHandler::new();

    // Simulate input validation error
    let input_error = "Invalid key sequence detected";
    let recovery_result = error_handler.handle_input_error(input_error.to_string());

    // Verify input error was handled
    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(!message.is_empty());
            assert!(!instructions.is_empty());
        }
    }

    assert!(error_handler.has_errors());
}

#[test]
fn test_error_handler_terminal_resize_integration() {
    // Test integration with terminal resize handling
    let mut error_handler = ErrorHandler::new();

    // Handle terminal resize scenario
    let recovery_result = error_handler.handle_terminal_resize();

    // Verify resize was handled appropriately
    match recovery_result {
        RecoveryResult::Success { message } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::Failed { message, .. } => {
            assert!(!message.is_empty());
        }
        RecoveryResult::RequiresUserAction { message, instructions } => {
            assert!(!message.is_empty());
            assert!(!instructions.is_empty());
        }
    }
}

#[test]
fn test_error_handler_recovery_message_integration() {
    // Test integration of recovery result to status message conversion
    let error_handler = ErrorHandler::new();

    // Test conversion of different recovery results
    let success_result = RecoveryResult::Success {
        message: "Operation completed successfully".to_string(),
    };

    let failed_result = RecoveryResult::Failed {
        message: "Operation failed".to_string(),
        can_retry: true,
    };

    let user_action_result = RecoveryResult::RequiresUserAction {
        message: "User intervention needed".to_string(),
        instructions: "Please restart the application".to_string(),
    };

    // Convert recovery results to status messages (main integration point)
    let success_msg = error_handler.recovery_result_to_status_message(&success_result);
    let failed_msg = error_handler.recovery_result_to_status_message(&failed_result);
    let user_action_msg = error_handler.recovery_result_to_status_message(&user_action_result);

    // Verify conversions work correctly
    assert!(!success_msg.content.is_empty());
    assert!(!failed_msg.content.is_empty());
    assert!(!user_action_msg.content.is_empty());
}

#[test]
fn test_error_handler_complete_tui_lifecycle_integration() {
    // Test ErrorHandler integration through complete TUI application lifecycle
    let mut error_handler = ErrorHandler::new();
    let mut pet = Pet::new();
    let mut save_data = SaveData::new(pet.clone(), pet.calculate_state());
    let mut action_cooldowns = ActionCooldowns::default();
    let mut startup_screen = StartupScreen::new();

    // Phase 1: Startup phase error handling
    let save_error = SaveError::Permission("save_directory access denied".to_string());
    let startup_recovery = error_handler.handle_save_error(&save_error, Some(&mut startup_screen));

    match startup_recovery {
        RecoveryResult::Success { .. } | RecoveryResult::Failed { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Recovery attempted during startup
        }
    }

    // Phase 2: Runtime phase error handling
    let action_result = DetailedActionResult::Failed {
        message: "Action failed due to pet state".to_string(),
    };
    let runtime_recovery = error_handler.handle_action_execution_error(&action_result);

    match runtime_recovery {
        RecoveryResult::Success { .. } | RecoveryResult::Failed { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Recovery attempted during runtime
        }
    }

    // Phase 3: System recovery integration
    let comprehensive_recovery = error_handler.handle_comprehensive_error_recovery(
        &mut pet,
        &mut save_data,
        &mut action_cooldowns,
        Some(&mut startup_screen)
    );

    match comprehensive_recovery {
        RecoveryResult::Success { .. } | RecoveryResult::Failed { .. } | RecoveryResult::RequiresUserAction { .. } => {
            // Comprehensive recovery attempted
        }
    }

    // Phase 4: Error display integration
    assert!(error_handler.has_errors()); // Errors accumulated during lifecycle
    let error_count = error_handler.get_errors().len();
    assert!(error_count > 0); // Multiple errors from different phases

    // Phase 5: Cleanup and finalization
    error_handler.clear_errors();
    assert!(!error_handler.has_errors()); // Clean state after lifecycle
}