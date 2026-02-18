//! QA Tests for Task 63: Implement keyboard input handling system
//!
//! These tests validate the acceptance criteria:
//! - Keyboard input processing for navigation and action selection
//! - Files: src/input.rs

use digipet::input::{process_key_input, InputAction, is_quit_key, is_action_key, is_navigation_key, get_action_number};
use crossterm::event::KeyCode;

#[cfg(test)]
mod task63_qa_tests {
    use super::*;

    #[test]
    fn test_task_63_acceptance_criteria_keyboard_input_processing_for_action_selection() {
        // Test: "Keyboard input processing for navigation and action selection"
        // Focus: Action selection (numbered keys 1-5)

        // Test all action keys return correct actions
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed);
        assert_eq!(process_key_input(KeyCode::Char('2')), InputAction::Play);
        assert_eq!(process_key_input(KeyCode::Char('3')), InputAction::Train);
        assert_eq!(process_key_input(KeyCode::Char('4')), InputAction::Clean);
        assert_eq!(process_key_input(KeyCode::Char('5')), InputAction::Sleep);

        // Test action helper functions work correctly
        assert!(is_action_key(KeyCode::Char('1')));
        assert!(is_action_key(KeyCode::Char('2')));
        assert!(is_action_key(KeyCode::Char('3')));
        assert!(is_action_key(KeyCode::Char('4')));
        assert!(is_action_key(KeyCode::Char('5')));

        // Test get_action_number function
        assert_eq!(get_action_number(KeyCode::Char('1')), Some(1));
        assert_eq!(get_action_number(KeyCode::Char('2')), Some(2));
        assert_eq!(get_action_number(KeyCode::Char('3')), Some(3));
        assert_eq!(get_action_number(KeyCode::Char('4')), Some(4));
        assert_eq!(get_action_number(KeyCode::Char('5')), Some(5));

        // Test non-action keys are properly rejected
        assert!(!is_action_key(KeyCode::Char('6')));
        assert!(!is_action_key(KeyCode::Char('0')));
        assert!(!is_action_key(KeyCode::Char('q')));
        assert_eq!(get_action_number(KeyCode::Char('6')), None);
    }

    #[test]
    fn test_task_63_acceptance_criteria_keyboard_input_processing_for_navigation() {
        // Test: "Keyboard input processing for navigation and action selection"
        // Focus: Navigation (arrow keys and vim keys)

        // Test arrow keys for navigation
        assert_eq!(process_key_input(KeyCode::Up), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Down), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Left), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Right), InputAction::NavigateRight);

        // Test vim-style navigation keys
        assert_eq!(process_key_input(KeyCode::Char('k')), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Char('j')), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Char('h')), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Char('l')), InputAction::NavigateRight);

        // Test navigation helper function
        assert!(is_navigation_key(KeyCode::Up));
        assert!(is_navigation_key(KeyCode::Down));
        assert!(is_navigation_key(KeyCode::Left));
        assert!(is_navigation_key(KeyCode::Right));
        assert!(is_navigation_key(KeyCode::Char('k')));
        assert!(is_navigation_key(KeyCode::Char('j')));
        assert!(is_navigation_key(KeyCode::Char('h')));
        assert!(is_navigation_key(KeyCode::Char('l')));

        // Test non-navigation keys are properly rejected
        assert!(!is_navigation_key(KeyCode::Char('1')));
        assert!(!is_navigation_key(KeyCode::Char('q')));
        assert!(!is_navigation_key(KeyCode::Enter));
    }

    #[test]
    fn test_task_63_keyboard_input_system_comprehensive() {
        // Test: Comprehensive keyboard input processing system

        // Test quit functionality
        assert_eq!(process_key_input(KeyCode::Char('q')), InputAction::Quit);
        assert_eq!(process_key_input(KeyCode::Esc), InputAction::Quit);
        assert!(is_quit_key(KeyCode::Char('q')));
        assert!(is_quit_key(KeyCode::Esc));

        // Test selection and confirmation
        assert_eq!(process_key_input(KeyCode::Enter), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Char(' ')), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Backspace), InputAction::Cancel);
        assert_eq!(process_key_input(KeyCode::Char('c')), InputAction::Cancel);

        // Test unknown input handling
        assert_eq!(process_key_input(KeyCode::Char('z')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::F(1)), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Tab), InputAction::CycleStatsDisplayMode);

        // Test that the system handles all expected input categories
        let test_keys = vec![
            // Action keys
            (KeyCode::Char('1'), "action"),
            (KeyCode::Char('5'), "action"),
            // Navigation keys
            (KeyCode::Up, "navigation"),
            (KeyCode::Char('j'), "navigation"),
            // Quit keys
            (KeyCode::Char('q'), "quit"),
            (KeyCode::Esc, "quit"),
            // Selection keys
            (KeyCode::Enter, "selection"),
            (KeyCode::Char(' '), "selection"),
            // Unknown keys
            (KeyCode::Char('z'), "unknown"),
        ];

        for (key, category) in test_keys {
            let action = process_key_input(key);

            match category {
                "action" => assert!(matches!(action,
                    InputAction::Feed | InputAction::Play | InputAction::Train |
                    InputAction::Clean | InputAction::Sleep)),
                "navigation" => assert!(matches!(action,
                    InputAction::NavigateUp | InputAction::NavigateDown |
                    InputAction::NavigateLeft | InputAction::NavigateRight)),
                "quit" => assert_eq!(action, InputAction::Quit),
                "selection" => assert!(matches!(action, InputAction::Select | InputAction::Cancel)),
                "unknown" => assert_eq!(action, InputAction::Unknown),
                _ => panic!("Unexpected test category: {}", category),
            }
        }
    }

    #[test]
    fn test_task_63_input_action_enum_design() {
        // Test: InputAction enum provides comprehensive action representation

        // Test that all InputAction variants can be created and compared
        let all_actions = vec![
            InputAction::Quit,
            InputAction::Feed,
            InputAction::Play,
            InputAction::Train,
            InputAction::Clean,
            InputAction::Sleep,
            InputAction::NavigateUp,
            InputAction::NavigateDown,
            InputAction::NavigateLeft,
            InputAction::NavigateRight,
            InputAction::Select,
            InputAction::Cancel,
            InputAction::Unknown,
        ];

        // Test that all actions are unique
        for i in 0..all_actions.len() {
            for j in (i+1)..all_actions.len() {
                assert_ne!(all_actions[i], all_actions[j],
                    "Actions at indices {} and {} should be different", i, j);
            }
        }

        // Test that actions implement required traits
        for action in &all_actions {
            // Test Clone
            let cloned = action.clone();
            assert_eq!(*action, cloned);

            // Test Debug
            let debug_str = format!("{:?}", action);
            assert!(!debug_str.is_empty());
            assert!(debug_str.contains("InputAction") || debug_str.len() > 3); // Basic formatting check
        }
    }

    #[test]
    fn test_task_63_keyboard_processing_consistency() {
        // Test: Keyboard processing is consistent across helper functions

        let test_cases = vec![
            // (key, expected_action, is_quit, is_action, is_navigation, action_number)
            (KeyCode::Char('q'), InputAction::Quit, true, false, false, None),
            (KeyCode::Esc, InputAction::Quit, true, false, false, None),
            (KeyCode::Char('1'), InputAction::Feed, false, true, false, Some(1)),
            (KeyCode::Char('2'), InputAction::Play, false, true, false, Some(2)),
            (KeyCode::Char('3'), InputAction::Train, false, true, false, Some(3)),
            (KeyCode::Char('4'), InputAction::Clean, false, true, false, Some(4)),
            (KeyCode::Char('5'), InputAction::Sleep, false, true, false, Some(5)),
            (KeyCode::Up, InputAction::NavigateUp, false, false, true, None),
            (KeyCode::Down, InputAction::NavigateDown, false, false, true, None),
            (KeyCode::Left, InputAction::NavigateLeft, false, false, true, None),
            (KeyCode::Right, InputAction::NavigateRight, false, false, true, None),
            (KeyCode::Char('k'), InputAction::NavigateUp, false, false, true, None),
            (KeyCode::Char('j'), InputAction::NavigateDown, false, false, true, None),
            (KeyCode::Char('h'), InputAction::NavigateLeft, false, false, true, None),
            (KeyCode::Char('l'), InputAction::NavigateRight, false, false, true, None),
            (KeyCode::Enter, InputAction::Select, false, false, false, None),
            (KeyCode::Char(' '), InputAction::Select, false, false, false, None),
            (KeyCode::Backspace, InputAction::Cancel, false, false, false, None),
            (KeyCode::Char('c'), InputAction::Cancel, false, false, false, None),
            (KeyCode::Char('z'), InputAction::Unknown, false, false, false, None),
        ];

        for (key, expected_action, should_quit, should_be_action, should_be_navigation, expected_number) in test_cases {
            // Test process_key_input consistency
            assert_eq!(process_key_input(key), expected_action, "process_key_input failed for key: {:?}", key);

            // Test helper function consistency
            assert_eq!(is_quit_key(key), should_quit, "is_quit_key failed for key: {:?}", key);
            assert_eq!(is_action_key(key), should_be_action, "is_action_key failed for key: {:?}", key);
            assert_eq!(is_navigation_key(key), should_be_navigation, "is_navigation_key failed for key: {:?}", key);
            assert_eq!(get_action_number(key), expected_number, "get_action_number failed for key: {:?}", key);
        }
    }

    #[test]
    fn test_task_63_edge_cases_and_boundaries() {
        // Test: Edge cases and boundary conditions for keyboard input processing

        // Test numeric boundaries
        assert_eq!(process_key_input(KeyCode::Char('0')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('6')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('9')), InputAction::Unknown);

        // Test case sensitivity (should be case-sensitive for action keys)
        assert_eq!(process_key_input(KeyCode::Char('Q')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('K')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('J')), InputAction::Unknown);

        // Test special characters
        assert_eq!(process_key_input(KeyCode::Char('!')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('@')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('#')), InputAction::Unknown);

        // Test control and function keys
        assert_eq!(process_key_input(KeyCode::Tab), InputAction::CycleStatsDisplayMode);
        assert_eq!(process_key_input(KeyCode::Delete), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Insert), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Home), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::End), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::PageUp), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::PageDown), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::F(1)), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::F(12)), InputAction::Unknown);
    }

    #[test]
    fn test_task_63_integration_with_tui_system() {
        // Test: Input system integrates properly with TUI expectations

        // Test that quit keys work as expected for TUI exit
        let quit_keys = vec![KeyCode::Char('q'), KeyCode::Esc];
        for key in quit_keys {
            assert_eq!(process_key_input(key), InputAction::Quit);
            assert!(is_quit_key(key));
        }

        // Test that action keys map to expected pet actions
        let action_mappings = vec![
            (KeyCode::Char('1'), InputAction::Feed, 1),
            (KeyCode::Char('2'), InputAction::Play, 2),
            (KeyCode::Char('3'), InputAction::Train, 3),
            (KeyCode::Char('4'), InputAction::Clean, 4),
            (KeyCode::Char('5'), InputAction::Sleep, 5),
        ];

        for (key, expected_action, expected_number) in action_mappings {
            assert_eq!(process_key_input(key), expected_action);
            assert!(is_action_key(key));
            assert_eq!(get_action_number(key), Some(expected_number));
        }

        // Test that navigation keys support menu navigation
        let nav_keys = vec![
            KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right,
            KeyCode::Char('k'), KeyCode::Char('j'), KeyCode::Char('h'), KeyCode::Char('l')
        ];

        for key in nav_keys {
            let action = process_key_input(key);
            assert!(matches!(action,
                InputAction::NavigateUp | InputAction::NavigateDown |
                InputAction::NavigateLeft | InputAction::NavigateRight));
            assert!(is_navigation_key(key));
        }
    }

    #[test]
    fn test_task_63_performance_and_efficiency() {
        // Test: Input processing is efficient and performs well

        use std::time::Instant;

        let test_keys = vec![
            KeyCode::Char('1'), KeyCode::Char('2'), KeyCode::Char('3'),
            KeyCode::Char('4'), KeyCode::Char('5'), KeyCode::Char('q'),
            KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right,
            KeyCode::Enter, KeyCode::Esc, KeyCode::Char('z'),
        ];

        // Test that processing many keys is fast
        let start = Instant::now();
        for _ in 0..1000 {
            for &key in &test_keys {
                let _action = process_key_input(key);
                let _is_quit = is_quit_key(key);
                let _is_action = is_action_key(key);
                let _is_nav = is_navigation_key(key);
                let _action_num = get_action_number(key);
            }
        }
        let duration = start.elapsed();

        // Should be very fast - processing 13,000 operations in under 100ms
        assert!(duration.as_millis() < 100,
            "Input processing should be fast, took {}ms", duration.as_millis());
    }

    #[test]
    fn test_task_63_complete_acceptance_criteria_validation() {
        // Test: Complete validation of Task 63 acceptance criteria
        // "Keyboard input processing for navigation and action selection"

        // Part 1: Action Selection - Test that all action keys work
        let action_tests = vec![
            (KeyCode::Char('1'), InputAction::Feed, "Feed action"),
            (KeyCode::Char('2'), InputAction::Play, "Play action"),
            (KeyCode::Char('3'), InputAction::Train, "Train action"),
            (KeyCode::Char('4'), InputAction::Clean, "Clean action"),
            (KeyCode::Char('5'), InputAction::Sleep, "Sleep action"),
        ];

        for (key, expected_action, description) in action_tests {
            let actual_action = process_key_input(key);
            assert_eq!(actual_action, expected_action, "{} should be processed correctly", description);
            assert!(is_action_key(key), "{} should be recognized as an action key", description);
            assert!(get_action_number(key).is_some(), "{} should return an action number", description);
        }

        // Part 2: Navigation - Test that all navigation keys work
        let navigation_tests = vec![
            (KeyCode::Up, InputAction::NavigateUp, "Up arrow navigation"),
            (KeyCode::Down, InputAction::NavigateDown, "Down arrow navigation"),
            (KeyCode::Left, InputAction::NavigateLeft, "Left arrow navigation"),
            (KeyCode::Right, InputAction::NavigateRight, "Right arrow navigation"),
            (KeyCode::Char('k'), InputAction::NavigateUp, "Vim-style up navigation"),
            (KeyCode::Char('j'), InputAction::NavigateDown, "Vim-style down navigation"),
            (KeyCode::Char('h'), InputAction::NavigateLeft, "Vim-style left navigation"),
            (KeyCode::Char('l'), InputAction::NavigateRight, "Vim-style right navigation"),
        ];

        for (key, expected_action, description) in navigation_tests {
            let actual_action = process_key_input(key);
            assert_eq!(actual_action, expected_action, "{} should be processed correctly", description);
            assert!(is_navigation_key(key), "{} should be recognized as a navigation key", description);
        }

        // Part 3: Additional Controls - Test quit, selection, and unknown input
        let control_tests = vec![
            (KeyCode::Char('q'), InputAction::Quit, "Quit with 'q'"),
            (KeyCode::Esc, InputAction::Quit, "Quit with Escape"),
            (KeyCode::Enter, InputAction::Select, "Select with Enter"),
            (KeyCode::Char(' '), InputAction::Select, "Select with Space"),
            (KeyCode::Backspace, InputAction::Cancel, "Cancel with Backspace"),
            (KeyCode::Char('c'), InputAction::Cancel, "Cancel with 'c'"),
            (KeyCode::Char('z'), InputAction::Unknown, "Unknown key handling"),
        ];

        for (key, expected_action, description) in control_tests {
            let actual_action = process_key_input(key);
            assert_eq!(actual_action, expected_action, "{} should be processed correctly", description);
        }

        // Part 4: System Completeness - Verify the input system is comprehensive
        assert!(matches!(process_key_input(KeyCode::Char('1')), InputAction::Feed),
            "Action selection must work");
        assert!(matches!(process_key_input(KeyCode::Up), InputAction::NavigateUp),
            "Navigation must work");
        assert!(matches!(process_key_input(KeyCode::Char('q')), InputAction::Quit),
            "Quit functionality must work");
        assert!(matches!(process_key_input(KeyCode::Char('z')), InputAction::Unknown),
            "Unknown input handling must work");
    }
}

// Additional integration tests for the input system
#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_input_system_module_exists_and_accessible() {
        // Test that the input module is properly accessible
        // This validates that src/input.rs exists and is properly integrated

        // Test that we can import and use all public functions
        let _action = process_key_input(KeyCode::Char('1'));
        let _is_quit = is_quit_key(KeyCode::Char('q'));
        let _is_action = is_action_key(KeyCode::Char('1'));
        let _is_nav = is_navigation_key(KeyCode::Up);
        let _action_num = get_action_number(KeyCode::Char('1'));

        // Test that InputAction enum is accessible
        let _quit_action = InputAction::Quit;
        let _feed_action = InputAction::Feed;
    }

    #[test]
    fn test_input_system_matches_main_app_expectations() {
        // Test that the input system matches what the main application expects
        // Based on main.rs TUI event loop patterns

        // Test quit keys work as expected for TUI loop
        assert!(is_quit_key(KeyCode::Char('q')));
        assert!(is_quit_key(KeyCode::Esc));

        // Test action keys match the main.rs action handling
        let expected_actions = vec![
            (KeyCode::Char('1'), InputAction::Feed),
            (KeyCode::Char('2'), InputAction::Play),
            (KeyCode::Char('3'), InputAction::Train),
            (KeyCode::Char('4'), InputAction::Clean),
            (KeyCode::Char('5'), InputAction::Sleep),
        ];

        for (key, expected_action) in expected_actions {
            assert_eq!(process_key_input(key), expected_action);
        }
    }
}