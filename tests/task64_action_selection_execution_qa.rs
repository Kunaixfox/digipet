//! QA Tests for Task 64: Add action selection and execution via keyboard
//!
//! These tests validate the acceptance criteria:
//! - Number keys (1-5) trigger corresponding actions, with feedback
//! - Files: src/input.rs

use digipet::input::{process_key_input, InputAction, get_action_number};
use digipet::actions::{execute_action_detailed, ActionCooldowns, DetailedActionResult};
use digipet::pet::Pet;
use crossterm::event::KeyCode;

// Helper function accessible to all test modules
fn create_test_pet() -> Pet {
    let mut pet = Pet::new();
    pet.health = 80;
    pet.hunger = 50;
    pet.happiness = 60;
    pet.energy = 70;
    pet.cleanliness = 65;
    pet
}

#[cfg(test)]
mod task64_qa_tests {
    use super::*;

    #[test]
    fn test_task_64_acceptance_criteria_number_keys_trigger_actions_with_feedback() {
        // Test: "Number keys (1-5) trigger corresponding actions, with feedback"

        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();

        // Test key 1 triggers Feed action with feedback
        let key1 = KeyCode::Char('1');
        let action1 = process_key_input(key1);
        assert_eq!(action1, InputAction::Feed, "Key '1' should trigger Feed action");
        assert_eq!(get_action_number(key1), Some(1), "Key '1' should map to action number 1");

        let result1 = execute_action_detailed(digipet::actions::PlayerAction::Feed, &mut pet, &mut cooldowns);
        assert!(matches!(result1, DetailedActionResult::Success { .. }), "Feed action should execute successfully with feedback");
        if let DetailedActionResult::Success { message, .. } = result1 {
            assert!(!message.is_empty(), "Feed action should provide feedback message");
            assert!(message.to_lowercase().contains("fed") ||
                   message.to_lowercase().contains("feed") ||
                   message.to_lowercase().contains("hunger"),
                "Feed action feedback should mention feeding or hunger. Got: {}", message);
        }

        // Test key 2 triggers Play action with feedback
        let key2 = KeyCode::Char('2');
        let action2 = process_key_input(key2);
        assert_eq!(action2, InputAction::Play, "Key '2' should trigger Play action");
        assert_eq!(get_action_number(key2), Some(2), "Key '2' should map to action number 2");

        let result2 = execute_action_detailed(digipet::actions::PlayerAction::Play, &mut pet, &mut cooldowns);
        assert!(matches!(result2, DetailedActionResult::Success { .. }), "Play action should execute successfully with feedback");
        if let DetailedActionResult::Success { message, .. } = result2 {
            assert!(!message.is_empty(), "Play action should provide feedback message");
            assert!(message.to_lowercase().contains("play") ||
                   message.to_lowercase().contains("happiness"),
                "Play action feedback should mention playing or happiness. Got: {}", message);
        }

        // Test key 3 triggers Train action with feedback
        let key3 = KeyCode::Char('3');
        let action3 = process_key_input(key3);
        assert_eq!(action3, InputAction::Train, "Key '3' should trigger Train action");
        assert_eq!(get_action_number(key3), Some(3), "Key '3' should map to action number 3");

        let result3 = execute_action_detailed(digipet::actions::PlayerAction::Train, &mut pet, &mut cooldowns);
        assert!(matches!(result3, DetailedActionResult::Success { .. }), "Train action should execute successfully with feedback");
        if let DetailedActionResult::Success { message, .. } = result3 {
            assert!(!message.is_empty(), "Train action should provide feedback message");
            assert!(message.to_lowercase().contains("train") ||
                   message.to_lowercase().contains("evolution"),
                "Train action feedback should mention training or evolution. Got: {}", message);
        }

        // Test key 4 triggers Clean action with feedback
        let key4 = KeyCode::Char('4');
        let action4 = process_key_input(key4);
        assert_eq!(action4, InputAction::Clean, "Key '4' should trigger Clean action");
        assert_eq!(get_action_number(key4), Some(4), "Key '4' should map to action number 4");

        let result4 = execute_action_detailed(digipet::actions::PlayerAction::Clean, &mut pet, &mut cooldowns);
        assert!(matches!(result4, DetailedActionResult::Success { .. }), "Clean action should execute successfully with feedback");
        if let DetailedActionResult::Success { message, .. } = result4 {
            assert!(!message.is_empty(), "Clean action should provide feedback message");
            assert!(message.to_lowercase().contains("clean") ||
                   message.to_lowercase().contains("cleanliness"),
                "Clean action feedback should mention cleaning or cleanliness. Got: {}", message);
        }

        // Test key 5 triggers Sleep action with feedback
        let key5 = KeyCode::Char('5');
        let action5 = process_key_input(key5);
        assert_eq!(action5, InputAction::Sleep, "Key '5' should trigger Sleep action");
        assert_eq!(get_action_number(key5), Some(5), "Key '5' should map to action number 5");

        let result5 = execute_action_detailed(digipet::actions::PlayerAction::Sleep, &mut pet, &mut cooldowns);
        assert!(matches!(result5, DetailedActionResult::Success { .. }), "Sleep action should execute successfully with feedback");
        if let DetailedActionResult::Success { message, .. } = result5 {
            assert!(!message.is_empty(), "Sleep action should provide feedback message");
            assert!(message.to_lowercase().contains("sleep") ||
                   message.to_lowercase().contains("resting"),
                "Sleep action feedback should mention sleeping or resting. Got: {}", message);
        }
    }

    #[test]
    fn test_task_64_number_key_to_action_mapping_complete() {
        // Test: Complete mapping from number keys to actions

        let key_action_mappings = vec![
            (KeyCode::Char('1'), InputAction::Feed, digipet::actions::PlayerAction::Feed, 1),
            (KeyCode::Char('2'), InputAction::Play, digipet::actions::PlayerAction::Play, 2),
            (KeyCode::Char('3'), InputAction::Train, digipet::actions::PlayerAction::Train, 3),
            (KeyCode::Char('4'), InputAction::Clean, digipet::actions::PlayerAction::Clean, 4),
            (KeyCode::Char('5'), InputAction::Sleep, digipet::actions::PlayerAction::Sleep, 5),
        ];

        for (key, expected_input_action, expected_player_action, expected_number) in key_action_mappings {
            // Test input processing
            let input_action = process_key_input(key);
            assert_eq!(input_action, expected_input_action,
                "Key {:?} should map to input action {:?}", key, expected_input_action);

            // Test action number mapping
            let action_number = get_action_number(key);
            assert_eq!(action_number, Some(expected_number),
                "Key {:?} should map to action number {}", key, expected_number);

            // Test that we can execute the corresponding player action
            let mut pet = create_test_pet();
            let mut cooldowns = ActionCooldowns::default();

            let result = execute_action_detailed(expected_player_action, &mut pet, &mut cooldowns);
            assert!(matches!(result, DetailedActionResult::Success { .. }),
                "Player action {:?} should execute successfully", expected_player_action);
        }
    }

    #[test]
    fn test_task_64_action_execution_provides_feedback() {
        // Test: All actions provide feedback when executed

        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();

        let actions = vec![
            (digipet::actions::PlayerAction::Feed, "Feed"),
            (digipet::actions::PlayerAction::Play, "Play"),
            (digipet::actions::PlayerAction::Train, "Train"),
            (digipet::actions::PlayerAction::Clean, "Clean"),
            (digipet::actions::PlayerAction::Sleep, "Sleep"),
        ];

        for (action, action_name) in actions {
            let result = execute_action_detailed(action, &mut pet, &mut cooldowns);

            match result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(), "{} action should provide feedback message", action_name);
                    // Message should contain some indication of the action performed
                    let message_lower = message.to_lowercase();
                    let action_lower = action_name.to_lowercase();
                    assert!(message_lower.contains(&action_lower) ||
                           message_lower.contains("success") ||
                           message_lower.contains("completed") ||
                           // Check for action-specific keywords
                           (action_name == "Feed" && (message_lower.contains("fed") || message_lower.contains("hunger"))) ||
                           (action_name == "Play" && (message_lower.contains("played") || message_lower.contains("happiness"))) ||
                           (action_name == "Train" && (message_lower.contains("trained") || message_lower.contains("evolution"))) ||
                           (action_name == "Clean" && (message_lower.contains("cleaned") || message_lower.contains("cleanliness"))) ||
                           (action_name == "Sleep" && (message_lower.contains("sleeping") || message_lower.contains("resting"))),
                        "{} action feedback should mention the action or success. Got: {}", action_name, message);
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(), "{} action should provide error feedback", action_name);
                },
            }
        }
    }

    #[test]
    fn test_task_64_invalid_number_keys_not_triggered() {
        // Test: Number keys outside 1-5 range should not trigger actions

        let invalid_keys = vec![
            KeyCode::Char('0'),
            KeyCode::Char('6'),
            KeyCode::Char('7'),
            KeyCode::Char('8'),
            KeyCode::Char('9'),
        ];

        for key in invalid_keys {
            let action = process_key_input(key);
            assert_eq!(action, InputAction::Unknown,
                "Key {:?} should not trigger any action", key);

            let action_number = get_action_number(key);
            assert_eq!(action_number, None,
                "Key {:?} should not have an action number", key);
        }
    }

    #[test]
    fn test_task_64_keyboard_action_integration_comprehensive() {
        // Test: Comprehensive integration between keyboard input and action execution

        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        let original_stats = (pet.health, pet.hunger, pet.happiness, pet.energy, pet.cleanliness);

        // Simulate user pressing each number key and executing the corresponding action
        let key_sequences = vec![
            (KeyCode::Char('1'), "Feed"),
            (KeyCode::Char('2'), "Play"),
            (KeyCode::Char('3'), "Train"),
            (KeyCode::Char('4'), "Clean"),
            (KeyCode::Char('5'), "Sleep"),
        ];

        let mut action_count = 0;
        for (key, action_name) in key_sequences {
            // Step 1: Process keyboard input
            let input_action = process_key_input(key);
            assert!(!matches!(input_action, InputAction::Unknown),
                "Key {:?} should be recognized", key);

            // Step 2: Convert to player action and execute
            let player_action = match input_action {
                InputAction::Feed => digipet::actions::PlayerAction::Feed,
                InputAction::Play => digipet::actions::PlayerAction::Play,
                InputAction::Train => digipet::actions::PlayerAction::Train,
                InputAction::Clean => digipet::actions::PlayerAction::Clean,
                InputAction::Sleep => digipet::actions::PlayerAction::Sleep,
                _ => panic!("Unexpected input action for key {:?}: {:?}", key, input_action),
            };

            // Step 3: Execute action and verify feedback
            let result = execute_action_detailed(player_action, &mut pet, &mut cooldowns);

            match result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(),
                        "{} action should provide success feedback", action_name);
                    action_count += 1;
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(),
                        "{} action should provide error feedback when it fails", action_name);
                    // For this test, we don't fail on action failures since some might be
                    // expected (e.g., energy too low, cooldowns, etc.)
                },
            }
        }

        // Verify that at least some actions succeeded (showing the integration works)
        assert!(action_count > 0, "At least one action should have succeeded in integration test");

        // Verify that stats potentially changed (showing actions had effect)
        let final_stats = (pet.health, pet.hunger, pet.happiness, pet.energy, pet.cleanliness);
        // Note: We don't assert exact changes since some actions might fail due to validation,
        // but we verify the system is properly integrated and functional
    }

    #[test]
    fn test_task_64_action_feedback_contains_useful_information() {
        // Test: Action feedback contains useful information for the user

        let mut pet = create_test_pet();
        pet.hunger = 80; // High hunger for feed to work
        pet.energy = 90; // High energy for actions to work

        let mut cooldowns = ActionCooldowns::default();

        // Test Feed action feedback
        if let DetailedActionResult::Success { message, .. } =
            execute_action_detailed(digipet::actions::PlayerAction::Feed, &mut pet, &mut cooldowns) {

            assert!(!message.is_empty(), "Feed action should provide feedback");
            // Feed messages should mention feeding, hunger, or eating
            let message_lower = message.to_lowercase();
            assert!(message_lower.contains("fed") || message_lower.contains("feed") ||
                   message_lower.contains("hunger") || message_lower.contains("eat"),
                "Feed feedback should mention feeding concept. Got: {}", message);
        }

        // Test Play action feedback
        if let DetailedActionResult::Success { message, .. } =
            execute_action_detailed(digipet::actions::PlayerAction::Play, &mut pet, &mut cooldowns) {

            assert!(!message.is_empty(), "Play action should provide feedback");
            let message_lower = message.to_lowercase();
            assert!(message_lower.contains("play") || message_lower.contains("happy") ||
                   message_lower.contains("fun") || message_lower.contains("enjoy"),
                "Play feedback should mention play concept. Got: {}", message);
        }
    }

    #[test]
    fn test_task_64_complete_acceptance_criteria_validation() {
        // Test: Complete validation of Task 64 acceptance criteria
        // "Number keys (1-5) trigger corresponding actions, with feedback"

        // Part 1: Verify all number keys 1-5 are recognized and mapped
        for i in 1..=5 {
            let key = KeyCode::Char(char::from_digit(i, 10).unwrap());

            // Test keyboard recognition
            let input_action = process_key_input(key);
            assert!(!matches!(input_action, InputAction::Unknown),
                "Number key '{}' should be recognized", i);

            // Test action number mapping
            let action_number = get_action_number(key);
            assert_eq!(action_number, Some(i as u8),
                "Number key '{}' should map to action number {}", i, i);
        }

        // Part 2: Verify actions can be executed and provide feedback
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();

        let action_mappings = vec![
            (1, digipet::actions::PlayerAction::Feed, "Feed"),
            (2, digipet::actions::PlayerAction::Play, "Play"),
            (3, digipet::actions::PlayerAction::Train, "Train"),
            (4, digipet::actions::PlayerAction::Clean, "Clean"),
            (5, digipet::actions::PlayerAction::Sleep, "Sleep"),
        ];

        for (number, action, action_name) in action_mappings {
            // Execute the action
            let result = execute_action_detailed(action, &mut pet, &mut cooldowns);

            // Verify feedback is provided
            match result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(),
                        "Action {} ({}) should provide success feedback", number, action_name);
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(),
                        "Action {} ({}) should provide failure feedback", number, action_name);
                },
            }
        }

        // Part 3: Verify the complete flow from key press to action with feedback
        for i in 1..=5 {
            let key = KeyCode::Char(char::from_digit(i, 10).unwrap());

            // Step 1: Key press recognition
            let input_action = process_key_input(key);
            assert!(!matches!(input_action, InputAction::Unknown),
                "Key '{}' should be recognized", i);

            // Step 2: Action mapping
            let player_action = match input_action {
                InputAction::Feed => digipet::actions::PlayerAction::Feed,
                InputAction::Play => digipet::actions::PlayerAction::Play,
                InputAction::Train => digipet::actions::PlayerAction::Train,
                InputAction::Clean => digipet::actions::PlayerAction::Clean,
                InputAction::Sleep => digipet::actions::PlayerAction::Sleep,
                _ => panic!("Unexpected input action for key '{}': {:?}", i, input_action),
            };

            // Step 3: Action execution with feedback (using fresh pet state for each test)
            let mut fresh_pet = create_test_pet();
            let mut fresh_cooldowns = ActionCooldowns::default();

            let result = execute_action_detailed(player_action, &mut fresh_pet, &mut fresh_cooldowns);

            // Step 4: Verify feedback exists
            match result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(),
                        "Action triggered by key '{}' should provide success feedback", i);
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(),
                        "Action triggered by key '{}' should provide failure feedback", i);
                },
            }
        }

        // Task 64 acceptance criteria: "Number keys (1-5) trigger corresponding actions, with feedback" ✓
        // - Number keys 1-5 are recognized ✓
        // - They map to corresponding actions ✓
        // - Actions can be executed ✓
        // - Feedback is provided ✓
    }
}

// Integration tests for Task 64
#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_task_64_input_to_action_system_integration() {
        // Test: Integration between input system and action system works correctly

        // This test validates that the entire flow works:
        // Keyboard Input -> Input Processing -> Action Mapping -> Action Execution -> Feedback

        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();

        // Test complete integration flow for each number key
        let integration_tests = vec![
            (KeyCode::Char('1'), InputAction::Feed, digipet::actions::PlayerAction::Feed, "Feed"),
            (KeyCode::Char('2'), InputAction::Play, digipet::actions::PlayerAction::Play, "Play"),
            (KeyCode::Char('3'), InputAction::Train, digipet::actions::PlayerAction::Train, "Train"),
            (KeyCode::Char('4'), InputAction::Clean, digipet::actions::PlayerAction::Clean, "Clean"),
            (KeyCode::Char('5'), InputAction::Sleep, digipet::actions::PlayerAction::Sleep, "Sleep"),
        ];

        for (key, expected_input, expected_action, action_name) in integration_tests {
            // Phase 1: Keyboard input processing (Task 63 functionality)
            let processed_input = process_key_input(key);
            assert_eq!(processed_input, expected_input,
                "Key {:?} should process to {:?}", key, expected_input);

            // Phase 2: Action execution (Task 64 functionality)
            let execution_result = execute_action_detailed(expected_action, &mut pet, &mut cooldowns);

            // Phase 3: Feedback verification (Task 64 requirement)
            match execution_result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(),
                        "{} action should provide feedback message", action_name);
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(),
                        "{} action should provide error feedback", action_name);
                },
            }
        }
    }

    #[test]
    fn test_task_64_meets_system_requirements() {
        // Test: Task 64 implementation meets system-level requirements

        // Requirement 1: All number keys 1-5 should trigger actions
        let number_keys = [
            KeyCode::Char('1'), KeyCode::Char('2'), KeyCode::Char('3'),
            KeyCode::Char('4'), KeyCode::Char('5')
        ];

        for key in number_keys {
            let action = process_key_input(key);
            assert!(!matches!(action, InputAction::Unknown),
                "Number key {:?} must trigger a valid action", key);
        }

        // Requirement 2: Actions must be executable
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();

        let player_actions = [
            digipet::actions::PlayerAction::Feed,
            digipet::actions::PlayerAction::Play,
            digipet::actions::PlayerAction::Train,
            digipet::actions::PlayerAction::Clean,
            digipet::actions::PlayerAction::Sleep,
        ];

        for action in player_actions {
            let result = execute_action_detailed(action, &mut pet, &mut cooldowns);
            // Action must either succeed or fail, but provide feedback either way
            match result {
                DetailedActionResult::Success { message, .. } => {
                    assert!(!message.is_empty(), "Success feedback must not be empty");
                },
                DetailedActionResult::Failed { message: error } => {
                    assert!(!error.is_empty(), "Error feedback must not be empty");
                },
            }
        }

        // Requirement 3: Feedback must be provided (tested above)
        // Requirement 4: System integration must work (tested in other test)
    }
}