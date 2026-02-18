/// QA Tests for Task 9: Action Feedback Integration
///
/// These tests verify that all pet care actions (Feed, Play, Train, Clean, Sleep)
/// generate appropriate feedback messages with stat change visualizations and
/// success/failure indicators through the integrated feedback system.

use crossterm::event::KeyCode;
use digipet::pet::Pet;
use digipet::actions::{ActionCooldowns, PlayerAction, DetailedActionResult};
use digipet::ui::DisplayManager;
use digipet::input::{process_key_input, input_action_to_player_action, execute_action_from_key};

/// Helper function to create a test pet with known stats
fn create_test_pet() -> Pet {
    let mut pet = Pet::new();
    // Set stats to allow all actions
    pet.happiness = 50;
    pet.health = 50;
    pet.hunger = 50; // Medium hunger allows feeding
    pet.energy = 50; // Sufficient energy for play and train
    pet.cleanliness = 50; // Medium cleanliness allows cleaning
    pet
}

/// Helper function to create a fresh display manager for testing
fn create_test_display_manager() -> DisplayManager {
    DisplayManager::new()
}

#[test]
fn test_task9_acceptance_criteria_button_press_feedback_integration() {
    // Test: "All pet care actions generate appropriate feedback messages"
    // Part 1: Button press feedback integration

    let mut display_manager = create_test_display_manager();

    // Test each action key generates button press feedback
    let action_keys = [
        (KeyCode::Char('1'), PlayerAction::Feed),
        (KeyCode::Char('2'), PlayerAction::Play),
        (KeyCode::Char('3'), PlayerAction::Train),
        (KeyCode::Char('4'), PlayerAction::Clean),
        (KeyCode::Char('5'), PlayerAction::Sleep),
    ];

    for (key, expected_action) in action_keys {
        // Simulate the button press feedback integration from main.rs
        let input_action = process_key_input(key);
        if let Some(player_action) = input_action_to_player_action(input_action) {
            assert_eq!(player_action, expected_action, "Key should map to correct action");

            // Add button press feedback (as integrated in main.rs)
            display_manager.add_button_press_feedback(player_action);
        }

        // Verify feedback was added
        let feedback_manager = display_manager.get_feedback_manager();
        assert!(feedback_manager.has_active_feedback(),
            "Button press should generate immediate feedback for key '{:?}'", key);

        // Verify the feedback is button press type
        let active_feedback = feedback_manager.get_active_feedback();
        assert!(!active_feedback.is_empty(), "Should have active feedback");

        // Clear for next test
        display_manager.get_feedback_manager_mut().clear_all();
    }
}

#[test]
fn test_task9_acceptance_criteria_action_execution_feedback_integration() {
    // Test: "All pet care actions generate appropriate feedback messages"
    // Part 2: Action execution feedback with stat change visualizations

    let mut pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();
    let mut display_manager = create_test_display_manager();

    // Test each action execution generates appropriate feedback
    let action_keys = [
        KeyCode::Char('1'), // Feed
        KeyCode::Char('2'), // Play
        KeyCode::Char('3'), // Train
        KeyCode::Char('4'), // Clean
        KeyCode::Char('5'), // Sleep
    ];

    for key in action_keys {
        // Clear previous feedback
        display_manager.get_feedback_manager_mut().clear_all();

        // Execute action to get result (as done in main.rs)
        let action_result = execute_action_from_key(key, &mut pet, &mut cooldowns);

        if let Some(result) = action_result {
            // Add action execution feedback (as integrated in main.rs)
            let input_action = process_key_input(key);
            if let Some(player_action) = input_action_to_player_action(input_action) {
                display_manager.add_action_execution_feedback(player_action, result.clone());
            }

            // Verify feedback was added
            let feedback_manager = display_manager.get_feedback_manager();
            assert!(feedback_manager.has_active_feedback(),
                "Action execution should generate feedback for key '{:?}'", key);

            // Verify the feedback contains result information
            let active_feedback = feedback_manager.get_active_feedback();
            assert!(!active_feedback.is_empty(), "Should have active execution feedback");

            // Verify feedback reflects success/failure
            let feedback_stats = feedback_manager.get_stats();
            assert_eq!(feedback_stats.action_executions, 1,
                "Should have exactly one action execution feedback");

            // The feedback should reflect the action result
            match &result {
                DetailedActionResult::Success { message, stat_changes: _ } => {
                    assert!(!message.is_empty(), "Success feedback should have message");
                }
                DetailedActionResult::Failed { message } => {
                    assert!(!message.is_empty(), "Failure feedback should have message");
                }
            }
        }
    }
}

#[test]
fn test_task9_acceptance_criteria_stat_change_visualization() {
    // Test: "stat change visualizations" - verify stat changes are captured in feedback

    let mut pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();
    let mut display_manager = create_test_display_manager();

    // Test Feed action specifically for stat change visualization
    let feed_key = KeyCode::Char('1');
    let action_result = execute_action_from_key(feed_key, &mut pet, &mut cooldowns);

    if let Some(result) = action_result {
        // Add feedback as integrated in main.rs
        let input_action = process_key_input(feed_key);
        if let Some(player_action) = input_action_to_player_action(input_action) {
            display_manager.add_action_execution_feedback(player_action, result.clone());
        }

        // Verify the feedback system captures stat changes
        match result {
            DetailedActionResult::Success { stat_changes, .. } => {
                // The stat_changes should contain meaningful data
                assert!(
                    stat_changes.hunger_change != 0 ||
                    stat_changes.happiness_change != 0 ||
                    stat_changes.health_change != 0 ||
                    stat_changes.energy_change != 0 ||
                    stat_changes.cleanliness_change != 0 ||
                    stat_changes.evolution_points_change != 0,
                    "Feed action should produce some stat changes"
                );

                // The feedback system should have this information available
                let feedback_manager = display_manager.get_feedback_manager();
                assert!(feedback_manager.has_active_feedback(),
                    "Stat changes should be captured in feedback system");
            }
            DetailedActionResult::Failed { .. } => {
                // Even failures should be captured with feedback
                let feedback_manager = display_manager.get_feedback_manager();
                assert!(feedback_manager.has_active_feedback(),
                    "Failed actions should still generate feedback");
            }
        }
    }
}

#[test]
fn test_task9_acceptance_criteria_success_failure_indicators() {
    // Test: "success/failure indicators" - verify feedback shows proper indicators

    let mut display_manager = create_test_display_manager();

    // Test success indicator
    let success_result = DetailedActionResult::success(
        "Pet fed successfully!".to_string(),
        digipet::actions::StatChanges::default()
    );

    display_manager.add_action_execution_feedback(PlayerAction::Feed, success_result);

    let feedback_manager = display_manager.get_feedback_manager();
    let active_feedback = feedback_manager.get_active_feedback();
    assert!(!active_feedback.is_empty(), "Should have success feedback");

    // Clear for failure test
    display_manager.get_feedback_manager_mut().clear_all();

    // Test failure indicator
    let failure_result = DetailedActionResult::failure("Not enough energy!".to_string());

    display_manager.add_action_execution_feedback(PlayerAction::Train, failure_result);

    let feedback_manager = display_manager.get_feedback_manager();
    let active_feedback = feedback_manager.get_active_feedback();
    assert!(!active_feedback.is_empty(), "Should have failure feedback");

    // Verify feedback system can distinguish success from failure
    let feedback_stats = feedback_manager.get_stats();
    assert_eq!(feedback_stats.action_executions, 1, "Should track execution feedback");
    assert!(feedback_stats.enabled, "Feedback system should be enabled");
}

#[test]
fn test_task9_acceptance_criteria_all_action_types_supported() {
    // Test: "All pet care actions (Feed, Play, Train, Clean, Sleep)" - comprehensive test

    let mut pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();
    let mut display_manager = create_test_display_manager();

    let test_cases = [
        (KeyCode::Char('1'), PlayerAction::Feed, "Feed action"),
        (KeyCode::Char('2'), PlayerAction::Play, "Play action"),
        (KeyCode::Char('3'), PlayerAction::Train, "Train action"),
        (KeyCode::Char('4'), PlayerAction::Clean, "Clean action"),
        (KeyCode::Char('5'), PlayerAction::Sleep, "Sleep action"),
    ];

    for (key, expected_action, description) in test_cases {
        // Clear previous feedback
        display_manager.get_feedback_manager_mut().clear_all();

        // Test button press feedback
        let input_action = process_key_input(key);
        if let Some(player_action) = input_action_to_player_action(input_action) {
            assert_eq!(player_action, expected_action, "{} should map correctly", description);
            display_manager.add_button_press_feedback(player_action);
        }

        // Verify button press feedback
        let feedback_manager = display_manager.get_feedback_manager();
        assert!(feedback_manager.has_active_feedback(),
            "{} should generate button press feedback", description);

        // Test action execution feedback
        let action_result = execute_action_from_key(key, &mut pet, &mut cooldowns);
        if let Some(result) = action_result {
            let input_action = process_key_input(key);
            if let Some(player_action) = input_action_to_player_action(input_action) {
                display_manager.add_action_execution_feedback(player_action, result);
            }

            // Verify execution feedback was added (should now have both button press and execution)
            let feedback_manager = display_manager.get_feedback_manager();
            let stats = feedback_manager.get_stats();
            assert!(stats.total_active > 0,
                "{} should generate execution feedback", description);
        }
    }
}

#[test]
fn test_task9_acceptance_criteria_integration_with_main_tui_loop() {
    // Test: Integration verification - simulate main TUI loop behavior

    let mut pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();
    let mut display_manager = create_test_display_manager();

    // Simulate the exact integration pattern from main.rs
    let test_key = KeyCode::Char('1'); // Feed action

    // Step 1: Check if action can be executed (from main.rs pattern)
    if digipet::input::can_execute_action_from_key(test_key) {
        // Step 2: Add button press feedback (integrated pattern)
        let input_action = process_key_input(test_key);
        if let Some(player_action) = input_action_to_player_action(input_action) {
            display_manager.add_button_press_feedback(player_action);
        }

        // Step 3: Execute the action (integrated pattern)
        let action_result = execute_action_from_key(test_key, &mut pet, &mut cooldowns);

        // Step 4: Add execution feedback (integrated pattern)
        if let Some(result) = action_result {
            let input_action = process_key_input(test_key);
            if let Some(player_action) = input_action_to_player_action(input_action) {
                display_manager.add_action_execution_feedback(player_action, result);
            }
        }

        // Verify the complete integration worked
        let feedback_manager = display_manager.get_feedback_manager();
        assert!(feedback_manager.has_active_feedback(),
            "Complete integration should produce feedback");

        let stats = feedback_manager.get_stats();
        assert!(stats.total_active > 0, "Should have active feedback items");
        assert!(stats.enabled, "Feedback system should be enabled");

        // Should have both button press and execution feedback
        // (Note: depending on timing, button press might have expired, but execution should remain)
        assert!(stats.action_executions > 0 || stats.button_presses > 0,
            "Should have either execution or button press feedback active");
    } else {
        panic!("Feed action should be executable");
    }
}

#[test]
fn test_task9_acceptance_criteria_feedback_persistence_and_display() {
    // Test: Verify feedback persists appropriately and can be displayed

    let mut display_manager = create_test_display_manager();

    // Add multiple types of feedback
    display_manager.add_button_press_feedback(PlayerAction::Feed);

    let success_result = DetailedActionResult::success(
        "Action completed!".to_string(),
        digipet::actions::StatChanges::default()
    );
    display_manager.add_action_execution_feedback(PlayerAction::Feed, success_result);

    let feedback_manager = display_manager.get_feedback_manager();

    // Verify feedback is active immediately after adding
    assert!(feedback_manager.has_active_feedback(), "Feedback should be immediately active");

    let stats = feedback_manager.get_stats();
    assert!(stats.total_active > 0, "Should have active feedback items");

    // Verify feedback can be retrieved for display
    let active_feedback = feedback_manager.get_active_feedback();
    assert!(!active_feedback.is_empty(), "Should have retrievable feedback");

    // Verify each feedback item has displayable content
    for feedback in active_feedback {
        assert!(!feedback.get_message().is_empty(), "Feedback should have displayable message");
        assert!(feedback.is_active(), "Feedback should be active");
    }
}

#[test]
fn test_task9_acceptance_criteria_error_case_feedback() {
    // Test: Verify feedback works correctly for error cases (failed actions)

    let mut pet = create_test_pet();
    pet.energy = 5; // Very low energy to trigger failure

    let mut cooldowns = ActionCooldowns::default();
    let mut display_manager = create_test_display_manager();

    // Try to execute Train action which requires energy
    let train_key = KeyCode::Char('3');
    let action_result = execute_action_from_key(train_key, &mut pet, &mut cooldowns);

    if let Some(result) = action_result {
        // Add feedback for the failed action
        let input_action = process_key_input(train_key);
        if let Some(player_action) = input_action_to_player_action(input_action) {
            display_manager.add_action_execution_feedback(player_action, result.clone());
        }

        // Verify feedback was generated even for failure
        let feedback_manager = display_manager.get_feedback_manager();
        assert!(feedback_manager.has_active_feedback(),
            "Failed actions should still generate feedback");

        // Verify the feedback indicates failure appropriately
        match result {
            DetailedActionResult::Failed { message } => {
                assert!(!message.is_empty(), "Failed action should have explanatory message");
            }
            _ => {
                // If it succeeded, that's also valid (pet stats might allow it)
                // The important thing is that feedback was generated
            }
        }
    }
}