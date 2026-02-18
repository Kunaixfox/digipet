//! QA Tests for Task 65: Implement Navigation Controls
//!
//! These tests validate the acceptance criteria for Task 65:
//! - Arrow keys for menu navigation
//! - Enter for selection
//! - 'q' for quit
//!
//! The tests verify that the navigation control system properly handles
//! keyboard input for menu navigation, selection, and quitting.

use digipet::input::{process_key_input, InputAction, is_quit_key, is_navigation_key};
use crossterm::event::KeyCode;

#[cfg(test)]
mod task_65_qa_tests {
    use super::*;

    #[test]
    fn test_qa_acceptance_criterion_arrow_keys_for_menu_navigation() {
        // QA Test: "Arrow keys for menu navigation"
        // This test verifies that all arrow keys map to the correct navigation actions

        // Test Up arrow key for menu navigation
        let up_action = process_key_input(KeyCode::Up);
        assert_eq!(up_action, InputAction::NavigateUp,
            "Up arrow key should map to NavigateUp for menu navigation");

        // Test Down arrow key for menu navigation
        let down_action = process_key_input(KeyCode::Down);
        assert_eq!(down_action, InputAction::NavigateDown,
            "Down arrow key should map to NavigateDown for menu navigation");

        // Test Left arrow key for menu navigation
        let left_action = process_key_input(KeyCode::Left);
        assert_eq!(left_action, InputAction::NavigateLeft,
            "Left arrow key should map to NavigateLeft for menu navigation");

        // Test Right arrow key for menu navigation
        let right_action = process_key_input(KeyCode::Right);
        assert_eq!(right_action, InputAction::NavigateRight,
            "Right arrow key should map to NavigateRight for menu navigation");

        // Verify arrow keys are properly identified as navigation keys
        assert!(is_navigation_key(KeyCode::Up), "Up arrow should be identified as navigation key");
        assert!(is_navigation_key(KeyCode::Down), "Down arrow should be identified as navigation key");
        assert!(is_navigation_key(KeyCode::Left), "Left arrow should be identified as navigation key");
        assert!(is_navigation_key(KeyCode::Right), "Right arrow should be identified as navigation key");
    }

    #[test]
    fn test_qa_acceptance_criterion_enter_for_selection() {
        // QA Test: "Enter for selection"
        // This test verifies that the Enter key maps to selection functionality

        // Test Enter key for selection
        let enter_action = process_key_input(KeyCode::Enter);
        assert_eq!(enter_action, InputAction::Select,
            "Enter key should map to Select action for selection");

        // Verify Enter key is not misidentified as other action types
        assert!(!is_navigation_key(KeyCode::Enter), "Enter should not be identified as navigation key");
        assert!(!is_quit_key(KeyCode::Enter), "Enter should not be identified as quit key");

        // Test that Enter key specifically maps to Select (not other actions)
        assert_ne!(enter_action, InputAction::Quit, "Enter should not be Quit");
        assert_ne!(enter_action, InputAction::NavigateUp, "Enter should not be NavigateUp");
        assert_ne!(enter_action, InputAction::Feed, "Enter should not be Feed action");
        assert_ne!(enter_action, InputAction::Unknown, "Enter should not be Unknown");
    }

    #[test]
    fn test_qa_acceptance_criterion_q_for_quit() {
        // QA Test: "'q' for quit"
        // This test verifies that the 'q' key maps to quit functionality

        // Test 'q' key for quit
        let q_action = process_key_input(KeyCode::Char('q'));
        assert_eq!(q_action, InputAction::Quit,
            "'q' key should map to Quit action");

        // Verify 'q' key is properly identified as quit key
        assert!(is_quit_key(KeyCode::Char('q')), "'q' should be identified as quit key");

        // Verify 'q' key is not misidentified as other action types
        assert!(!is_navigation_key(KeyCode::Char('q')), "'q' should not be identified as navigation key");

        // Test that 'q' key specifically maps to Quit (not other actions)
        assert_ne!(q_action, InputAction::Select, "'q' should not be Select");
        assert_ne!(q_action, InputAction::NavigateUp, "'q' should not be NavigateUp");
        assert_ne!(q_action, InputAction::Feed, "'q' should not be Feed action");
        assert_ne!(q_action, InputAction::Unknown, "'q' should not be Unknown");
    }

    #[test]
    fn test_qa_navigation_controls_completeness() {
        // QA Test: Verify complete navigation control implementation
        // This test ensures all navigation controls work together as a cohesive system

        // Test all arrow keys produce navigation actions
        let arrow_keys = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right];
        let expected_nav_actions = [
            InputAction::NavigateUp,
            InputAction::NavigateDown,
            InputAction::NavigateLeft,
            InputAction::NavigateRight,
        ];

        for (key, expected_action) in arrow_keys.iter().zip(expected_nav_actions.iter()) {
            let actual_action = process_key_input(*key);
            assert_eq!(actual_action, *expected_action,
                "Arrow key {:?} should map to {:?}", key, expected_action);
        }

        // Test Enter for selection works
        assert_eq!(process_key_input(KeyCode::Enter), InputAction::Select,
            "Enter key must work for selection");

        // Test 'q' for quit works
        assert_eq!(process_key_input(KeyCode::Char('q')), InputAction::Quit,
            "'q' key must work for quit");

        // Verify navigation system doesn't interfere with other controls
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed,
            "Number keys should still work for actions");
    }

    #[test]
    fn test_qa_navigation_vs_other_keys() {
        // QA Test: Verify navigation keys are distinct from other keys
        // This test ensures navigation controls don't conflict with other functionality

        // Test that navigation keys are not action keys (1-5)
        for nav_key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            let action = process_key_input(nav_key);
            assert!(!matches!(action, InputAction::Feed | InputAction::Play |
                             InputAction::Train | InputAction::Clean | InputAction::Sleep),
                "Navigation key {:?} should not be an action key", nav_key);
        }

        // Test that Enter is not a navigation key
        assert!(!is_navigation_key(KeyCode::Enter), "Enter should not be navigation key");

        // Test that 'q' is not a navigation key
        assert!(!is_navigation_key(KeyCode::Char('q')), "'q' should not be navigation key");

        // Test that action keys (1-5) are not navigation keys
        for action_key in ['1', '2', '3', '4', '5'] {
            assert!(!is_navigation_key(KeyCode::Char(action_key)),
                "Action key '{}' should not be navigation key", action_key);
        }
    }

    #[test]
    fn test_qa_vim_style_navigation_support() {
        // QA Test: Verify vim-style navigation keys also work (hjkl)
        // This extends the basic arrow key requirement with common alternative keys

        // Test vim-style navigation keys
        assert_eq!(process_key_input(KeyCode::Char('h')), InputAction::NavigateLeft,
            "'h' should work for left navigation (vim style)");
        assert_eq!(process_key_input(KeyCode::Char('j')), InputAction::NavigateDown,
            "'j' should work for down navigation (vim style)");
        assert_eq!(process_key_input(KeyCode::Char('k')), InputAction::NavigateUp,
            "'k' should work for up navigation (vim style)");
        assert_eq!(process_key_input(KeyCode::Char('l')), InputAction::NavigateRight,
            "'l' should work for right navigation (vim style)");

        // Verify vim-style keys are identified as navigation keys
        assert!(is_navigation_key(KeyCode::Char('h')), "'h' should be navigation key");
        assert!(is_navigation_key(KeyCode::Char('j')), "'j' should be navigation key");
        assert!(is_navigation_key(KeyCode::Char('k')), "'k' should be navigation key");
        assert!(is_navigation_key(KeyCode::Char('l')), "'l' should be navigation key");
    }

    #[test]
    fn test_qa_alternative_selection_keys() {
        // QA Test: Verify alternative selection keys work
        // This tests that space bar also works for selection (common UI pattern)

        // Test space bar for selection (alternative to Enter)
        let space_action = process_key_input(KeyCode::Char(' '));
        assert_eq!(space_action, InputAction::Select,
            "Space bar should also work for selection");

        // Test that both Enter and space produce the same selection result
        let enter_action = process_key_input(KeyCode::Enter);
        assert_eq!(enter_action, space_action,
            "Enter and space should both produce Select action");
    }

    #[test]
    fn test_qa_escape_as_quit_alternative() {
        // QA Test: Verify Escape key also works for quit
        // This tests that Esc key works as an alternative to 'q' for quit

        // Test Escape key for quit (alternative to 'q')
        let esc_action = process_key_input(KeyCode::Esc);
        assert_eq!(esc_action, InputAction::Quit,
            "Escape key should also work for quit");

        // Test that both 'q' and Esc produce the same quit result
        let q_action = process_key_input(KeyCode::Char('q'));
        assert_eq!(q_action, esc_action,
            "'q' and Esc should both produce Quit action");

        // Verify both are identified as quit keys
        assert!(is_quit_key(KeyCode::Char('q')), "'q' should be quit key");
        assert!(is_quit_key(KeyCode::Esc), "Esc should be quit key");
    }

    #[test]
    fn test_qa_invalid_keys_not_navigation() {
        // QA Test: Verify invalid/unknown keys don't interfere with navigation
        // This test ensures random keys don't accidentally trigger navigation

        // Test that non-navigation keys don't produce navigation actions
        let non_nav_keys = [
            KeyCode::Char('a'), KeyCode::Char('z'), KeyCode::Char('6'),
            KeyCode::F(1), KeyCode::Tab, KeyCode::Delete, KeyCode::Home
        ];

        for key in non_nav_keys.iter() {
            let action = process_key_input(*key);
            assert!(!matches!(action, InputAction::NavigateUp | InputAction::NavigateDown |
                             InputAction::NavigateLeft | InputAction::NavigateRight),
                "Key {:?} should not produce navigation action", key);

            // Most should be unknown (except specific mapped keys)
            if !matches!(key, KeyCode::Char('a') | KeyCode::Char('z') | KeyCode::Char('6') | KeyCode::Tab) {
                assert_eq!(action, InputAction::Unknown,
                    "Unmapped key {:?} should produce Unknown action", key);
            }
        }
    }

    #[test]
    fn test_qa_case_sensitivity_navigation() {
        // QA Test: Verify navigation controls handle case sensitivity properly
        // This ensures uppercase letters don't accidentally trigger navigation

        // Test that uppercase vim-style keys don't work (should be Unknown)
        assert_eq!(process_key_input(KeyCode::Char('H')), InputAction::Unknown,
            "Uppercase 'H' should not trigger navigation");
        assert_eq!(process_key_input(KeyCode::Char('J')), InputAction::Unknown,
            "Uppercase 'J' should not trigger navigation");
        assert_eq!(process_key_input(KeyCode::Char('K')), InputAction::Unknown,
            "Uppercase 'K' should not trigger navigation");
        assert_eq!(process_key_input(KeyCode::Char('L')), InputAction::Unknown,
            "Uppercase 'L' should not trigger navigation");

        // Test that uppercase 'Q' doesn't quit (should be Unknown)
        assert_eq!(process_key_input(KeyCode::Char('Q')), InputAction::Unknown,
            "Uppercase 'Q' should not trigger quit");

        // Verify case sensitivity doesn't affect arrow keys or Enter
        assert_eq!(process_key_input(KeyCode::Up), InputAction::NavigateUp,
            "Arrow keys should work regardless of case sensitivity");
        assert_eq!(process_key_input(KeyCode::Enter), InputAction::Select,
            "Enter should work regardless of case sensitivity");
    }

    #[test]
    fn test_qa_integration_navigation_with_actions() {
        // QA Test: Integration test for navigation controls with action system
        // This verifies navigation controls work alongside action execution

        use digipet::pet::Pet;
        use digipet::actions::ActionCooldowns;
        use digipet::input::{execute_action_from_key, can_execute_action_from_key};

        let mut pet = Pet::new();
        let mut cooldowns = ActionCooldowns::default();

        // Test that navigation keys don't execute actions
        assert!(!can_execute_action_from_key(KeyCode::Up), "Up arrow should not execute actions");
        assert!(!can_execute_action_from_key(KeyCode::Down), "Down arrow should not execute actions");
        assert!(!can_execute_action_from_key(KeyCode::Left), "Left arrow should not execute actions");
        assert!(!can_execute_action_from_key(KeyCode::Right), "Right arrow should not execute actions");
        assert!(!can_execute_action_from_key(KeyCode::Enter), "Enter should not execute actions");
        assert!(!can_execute_action_from_key(KeyCode::Char('q')), "'q' should not execute actions");

        // Test that navigation keys return None when attempting action execution
        assert!(execute_action_from_key(KeyCode::Up, &mut pet, &mut cooldowns).is_none(),
            "Up arrow should not execute any action");
        assert!(execute_action_from_key(KeyCode::Enter, &mut pet, &mut cooldowns).is_none(),
            "Enter should not execute any action");
        assert!(execute_action_from_key(KeyCode::Char('q'), &mut pet, &mut cooldowns).is_none(),
            "'q' should not execute any action");

        // Test that action keys still work properly alongside navigation
        assert!(can_execute_action_from_key(KeyCode::Char('1')), "Action key '1' should still work");
        assert!(execute_action_from_key(KeyCode::Char('1'), &mut pet, &mut cooldowns).is_some(),
            "Action key '1' should still execute actions");
    }

    #[test]
    fn test_qa_all_acceptance_criteria_comprehensive() {
        // QA Test: Comprehensive test covering all acceptance criteria together
        // This is the master test that validates the complete Task 65 implementation

        // 1. Test "Arrow keys for menu navigation"
        let arrow_navigation_tests = [
            (KeyCode::Up, InputAction::NavigateUp),
            (KeyCode::Down, InputAction::NavigateDown),
            (KeyCode::Left, InputAction::NavigateLeft),
            (KeyCode::Right, InputAction::NavigateRight),
        ];

        for (key, expected_action) in arrow_navigation_tests.iter() {
            let actual_action = process_key_input(*key);
            assert_eq!(actual_action, *expected_action,
                "Acceptance Criterion 1: Arrow key {:?} must map to {:?} for menu navigation",
                key, expected_action);

            assert!(is_navigation_key(*key),
                "Acceptance Criterion 1: Arrow key {:?} must be identified as navigation key", key);
        }

        // 2. Test "Enter for selection"
        let enter_action = process_key_input(KeyCode::Enter);
        assert_eq!(enter_action, InputAction::Select,
            "Acceptance Criterion 2: Enter key must map to Select for selection");

        // 3. Test "'q' for quit"
        let q_action = process_key_input(KeyCode::Char('q'));
        assert_eq!(q_action, InputAction::Quit,
            "Acceptance Criterion 3: 'q' key must map to Quit action");

        assert!(is_quit_key(KeyCode::Char('q')),
            "Acceptance Criterion 3: 'q' key must be identified as quit key");

        // Verify all three criteria work independently and don't conflict
        assert_ne!(enter_action, q_action, "Selection and quit should be different actions");

        for (_nav_key, nav_action) in arrow_navigation_tests.iter() {
            assert_ne!(*nav_action, enter_action, "Navigation should differ from selection");
            assert_ne!(*nav_action, q_action, "Navigation should differ from quit");
        }

        println!("✓ All Task 65 acceptance criteria validated:");
        println!("  ✓ Arrow keys for menu navigation");
        println!("  ✓ Enter for selection");
        println!("  ✓ 'q' for quit");
    }
}