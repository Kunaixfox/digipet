//! Keyboard Input Handling System
//!
//! This module provides keyboard input processing for navigation and action selection
//! in the DigiPet TUI application. It abstracts keyboard input handling to provide
//! a clean interface for the main application loop.

use crossterm::event::KeyCode;
use crate::actions::{PlayerAction, execute_action_detailed, DetailedActionResult, ActionCooldowns};
use crate::pet::Pet;

/// Represents the different types of input actions the user can perform
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    /// Quit the application
    Quit,
    /// Feed the pet (action 1)
    Feed,
    /// Play with the pet (action 2)
    Play,
    /// Train the pet (action 3)
    Train,
    /// Clean the pet (action 4)
    Clean,
    /// Make the pet sleep (action 5)
    Sleep,
    /// Navigate up in menus
    NavigateUp,
    /// Navigate down in menus
    NavigateDown,
    /// Navigate left in menus
    NavigateLeft,
    /// Navigate right in menus
    NavigateRight,
    /// Confirm/select current option
    Select,
    /// Cancel/go back
    Cancel,
    /// Cycle through stats display modes (Tab key)
    CycleStatsDisplayMode,
    /// Toggle detailed view for stats (S key)
    ToggleDetailedView,
    /// Show history view for stats (H key)
    ShowHistoryView,
    /// Unknown or unhandled input
    Unknown,
}

/// Maps a KeyCode to an InputAction for processing
///
/// This function processes keyboard input and returns the corresponding action
/// that should be taken by the application. It provides the core keyboard
/// input processing for navigation and action selection.
///
/// # Arguments
///
/// * `key` - The KeyCode received from the terminal input
///
/// # Returns
///
/// An InputAction representing what the application should do in response
/// to the keyboard input.
///
/// # Examples
///
/// ```
/// use digipet::input::{process_key_input, InputAction};
/// use crossterm::event::KeyCode;
///
/// let action = process_key_input(KeyCode::Char('1'));
/// assert_eq!(action, InputAction::Feed);
///
/// let action = process_key_input(KeyCode::Char('q'));
/// assert_eq!(action, InputAction::Quit);
/// ```
pub fn process_key_input(key: KeyCode) -> InputAction {
    match key {
        // Quit keys
        KeyCode::Char('q') | KeyCode::Esc => InputAction::Quit,

        // Action keys (numbered 1-5)
        KeyCode::Char('1') => InputAction::Feed,
        KeyCode::Char('2') => InputAction::Play,
        KeyCode::Char('3') => InputAction::Train,
        KeyCode::Char('4') => InputAction::Clean,
        KeyCode::Char('5') => InputAction::Sleep,

        // Navigation keys
        KeyCode::Up | KeyCode::Char('k') => InputAction::NavigateUp,
        KeyCode::Down | KeyCode::Char('j') => InputAction::NavigateDown,
        KeyCode::Left | KeyCode::Char('h') => InputAction::NavigateLeft,
        KeyCode::Right | KeyCode::Char('l') => InputAction::NavigateRight,

        // Selection keys
        KeyCode::Enter | KeyCode::Char(' ') => InputAction::Select,
        KeyCode::Backspace | KeyCode::Char('c') => InputAction::Cancel,

        // Stats display management keys
        KeyCode::Tab => InputAction::CycleStatsDisplayMode,
        KeyCode::Char('s') | KeyCode::Char('S') => InputAction::ToggleDetailedView,
        KeyCode::Char('i') | KeyCode::Char('I') => InputAction::ShowHistoryView,

        // Unknown input
        _ => InputAction::Unknown,
    }
}

/// Checks if a key should quit the application
///
/// This is a convenience function that returns true if the given KeyCode
/// represents a quit action (ESC or 'q').
///
/// # Arguments
///
/// * `key` - The KeyCode to check
///
/// # Returns
///
/// True if the key should quit the application, false otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::is_quit_key;
/// use crossterm::event::KeyCode;
///
/// assert!(is_quit_key(KeyCode::Char('q')));
/// assert!(is_quit_key(KeyCode::Esc));
/// assert!(!is_quit_key(KeyCode::Char('1')));
/// ```
#[allow(dead_code)]
pub fn is_quit_key(key: KeyCode) -> bool {
    matches!(process_key_input(key), InputAction::Quit)
}

/// Checks if a key represents an action key (1-5)
///
/// This function returns true if the given KeyCode represents one of the
/// five main pet care actions (feed, play, train, clean, sleep).
///
/// # Arguments
///
/// * `key` - The KeyCode to check
///
/// # Returns
///
/// True if the key is an action key (1-5), false otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::is_action_key;
/// use crossterm::event::KeyCode;
///
/// assert!(is_action_key(KeyCode::Char('1')));
/// assert!(is_action_key(KeyCode::Char('5')));
/// assert!(!is_action_key(KeyCode::Char('6')));
/// assert!(!is_action_key(KeyCode::Char('q')));
/// ```
#[allow(dead_code)]
pub fn is_action_key(key: KeyCode) -> bool {
    matches!(
        process_key_input(key),
        InputAction::Feed | InputAction::Play | InputAction::Train | InputAction::Clean | InputAction::Sleep
    )
}

/// Checks if a key represents a navigation key
///
/// This function returns true if the given KeyCode represents a navigation
/// action (arrow keys or vim-style hjkl keys).
///
/// # Arguments
///
/// * `key` - The KeyCode to check
///
/// # Returns
///
/// True if the key is a navigation key, false otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::is_navigation_key;
/// use crossterm::event::KeyCode;
///
/// assert!(is_navigation_key(KeyCode::Up));
/// assert!(is_navigation_key(KeyCode::Char('j')));
/// assert!(!is_navigation_key(KeyCode::Char('1')));
/// ```
#[allow(dead_code)]
pub fn is_navigation_key(key: KeyCode) -> bool {
    matches!(
        process_key_input(key),
        InputAction::NavigateUp | InputAction::NavigateDown | InputAction::NavigateLeft | InputAction::NavigateRight
    )
}

/// Gets the action number (1-5) for action keys
///
/// This function returns the numeric action number for action keys (1-5),
/// or None if the key is not an action key.
///
/// # Arguments
///
/// * `key` - The KeyCode to convert to action number
///
/// # Returns
///
/// Some(number) if the key is an action key (1-5), None otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::get_action_number;
/// use crossterm::event::KeyCode;
///
/// assert_eq!(get_action_number(KeyCode::Char('1')), Some(1));
/// assert_eq!(get_action_number(KeyCode::Char('5')), Some(5));
/// assert_eq!(get_action_number(KeyCode::Char('q')), None);
/// ```
#[allow(dead_code)]
pub fn get_action_number(key: KeyCode) -> Option<u8> {
    match process_key_input(key) {
        InputAction::Feed => Some(1),
        InputAction::Play => Some(2),
        InputAction::Train => Some(3),
        InputAction::Clean => Some(4),
        InputAction::Sleep => Some(5),
        _ => None,
    }
}

/// Converts an InputAction to a PlayerAction
///
/// This function converts input actions that correspond to pet care actions
/// into the appropriate PlayerAction enum variant for execution.
///
/// # Arguments
///
/// * `input_action` - The InputAction to convert
///
/// # Returns
///
/// Some(PlayerAction) if the input action is a pet care action, None otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::{InputAction, input_action_to_player_action};
/// use digipet::actions::PlayerAction;
///
/// assert_eq!(input_action_to_player_action(InputAction::Feed), Some(PlayerAction::Feed));
/// assert_eq!(input_action_to_player_action(InputAction::Quit), None);
/// ```
pub fn input_action_to_player_action(input_action: InputAction) -> Option<PlayerAction> {
    match input_action {
        InputAction::Feed => Some(PlayerAction::Feed),
        InputAction::Play => Some(PlayerAction::Play),
        InputAction::Train => Some(PlayerAction::Train),
        InputAction::Clean => Some(PlayerAction::Clean),
        InputAction::Sleep => Some(PlayerAction::Sleep),
        _ => None,
    }
}

/// Executes an action based on keyboard input with detailed feedback
///
/// This function takes a KeyCode, processes it to determine if it's an action key,
/// and if so, executes the corresponding action on the pet with detailed feedback.
/// This is the main function for handling number key (1-5) action execution.
///
/// # Arguments
///
/// * `key` - The KeyCode from keyboard input
/// * `pet` - The pet to perform the action on
/// * `cooldowns` - The action cooldowns tracker
///
/// # Returns
///
/// Some(DetailedActionResult) if the key triggered an action, None if not an action key.
///
/// # Examples
///
/// ```no_run
/// use digipet::input::execute_action_from_key;
/// use digipet::pet::Pet;
/// use digipet::actions::ActionCooldowns;
/// use crossterm::event::KeyCode;
///
/// let mut pet = Pet::new();
/// let mut cooldowns = ActionCooldowns::default();
/// let result = execute_action_from_key(KeyCode::Char('1'), &mut pet, &mut cooldowns);
/// // result would be Some(DetailedActionResult) for feed action
/// ```
#[allow(dead_code)]
pub fn execute_action_from_key(
    key: KeyCode,
    pet: &mut Pet,
    cooldowns: &mut ActionCooldowns,
) -> Option<DetailedActionResult> {
    let input_action = process_key_input(key);

    input_action_to_player_action(input_action).map(|player_action| execute_action_detailed(player_action, pet, cooldowns))
}

/// Checks if a keyboard input represents a valid action that can be executed
///
/// This function determines if the given KeyCode corresponds to one of the
/// five pet care actions (keys 1-5) that can trigger action execution.
///
/// # Arguments
///
/// * `key` - The KeyCode to check
///
/// # Returns
///
/// True if the key can trigger action execution, false otherwise.
///
/// # Examples
///
/// ```
/// use digipet::input::can_execute_action_from_key;
/// use crossterm::event::KeyCode;
///
/// assert!(can_execute_action_from_key(KeyCode::Char('1')));
/// assert!(can_execute_action_from_key(KeyCode::Char('5')));
/// assert!(!can_execute_action_from_key(KeyCode::Char('q')));
/// ```
#[allow(dead_code)]
pub fn can_execute_action_from_key(key: KeyCode) -> bool {
    let input_action = process_key_input(key);
    input_action_to_player_action(input_action).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;

    #[test]
    fn test_process_key_input_quit_keys() {
        // Test quit keys
        assert_eq!(process_key_input(KeyCode::Char('q')), InputAction::Quit);
        assert_eq!(process_key_input(KeyCode::Esc), InputAction::Quit);
    }

    #[test]
    fn test_process_key_input_action_keys() {
        // Test action keys (1-5)
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed);
        assert_eq!(process_key_input(KeyCode::Char('2')), InputAction::Play);
        assert_eq!(process_key_input(KeyCode::Char('3')), InputAction::Train);
        assert_eq!(process_key_input(KeyCode::Char('4')), InputAction::Clean);
        assert_eq!(process_key_input(KeyCode::Char('5')), InputAction::Sleep);
    }

    #[test]
    fn test_process_key_input_navigation_keys() {
        // Test arrow keys
        assert_eq!(process_key_input(KeyCode::Up), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Down), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Left), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Right), InputAction::NavigateRight);

        // Test vim-style navigation
        assert_eq!(process_key_input(KeyCode::Char('k')), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Char('j')), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Char('h')), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Char('l')), InputAction::NavigateRight);
    }

    #[test]
    fn test_process_key_input_selection_keys() {
        // Test selection keys
        assert_eq!(process_key_input(KeyCode::Enter), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Char(' ')), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Backspace), InputAction::Cancel);
        assert_eq!(process_key_input(KeyCode::Char('c')), InputAction::Cancel);
    }

    #[test]
    fn test_process_key_input_unknown_keys() {
        // Test unknown keys
        assert_eq!(process_key_input(KeyCode::Char('z')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('6')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::F(1)), InputAction::Unknown);
    }

    #[test]
    fn test_is_quit_key() {
        // Test quit keys return true
        assert!(is_quit_key(KeyCode::Char('q')));
        assert!(is_quit_key(KeyCode::Esc));

        // Test non-quit keys return false
        assert!(!is_quit_key(KeyCode::Char('1')));
        assert!(!is_quit_key(KeyCode::Enter));
        assert!(!is_quit_key(KeyCode::Up));
    }

    #[test]
    fn test_is_action_key() {
        // Test action keys return true
        assert!(is_action_key(KeyCode::Char('1')));
        assert!(is_action_key(KeyCode::Char('2')));
        assert!(is_action_key(KeyCode::Char('3')));
        assert!(is_action_key(KeyCode::Char('4')));
        assert!(is_action_key(KeyCode::Char('5')));

        // Test non-action keys return false
        assert!(!is_action_key(KeyCode::Char('6')));
        assert!(!is_action_key(KeyCode::Char('q')));
        assert!(!is_action_key(KeyCode::Up));
        assert!(!is_action_key(KeyCode::Enter));
    }

    #[test]
    fn test_is_navigation_key() {
        // Test arrow keys return true
        assert!(is_navigation_key(KeyCode::Up));
        assert!(is_navigation_key(KeyCode::Down));
        assert!(is_navigation_key(KeyCode::Left));
        assert!(is_navigation_key(KeyCode::Right));

        // Test vim-style navigation keys return true
        assert!(is_navigation_key(KeyCode::Char('k')));
        assert!(is_navigation_key(KeyCode::Char('j')));
        assert!(is_navigation_key(KeyCode::Char('h')));
        assert!(is_navigation_key(KeyCode::Char('l')));

        // Test non-navigation keys return false
        assert!(!is_navigation_key(KeyCode::Char('1')));
        assert!(!is_navigation_key(KeyCode::Char('q')));
        assert!(!is_navigation_key(KeyCode::Enter));
    }

    #[test]
    fn test_get_action_number() {
        // Test action keys return correct numbers
        assert_eq!(get_action_number(KeyCode::Char('1')), Some(1));
        assert_eq!(get_action_number(KeyCode::Char('2')), Some(2));
        assert_eq!(get_action_number(KeyCode::Char('3')), Some(3));
        assert_eq!(get_action_number(KeyCode::Char('4')), Some(4));
        assert_eq!(get_action_number(KeyCode::Char('5')), Some(5));

        // Test non-action keys return None
        assert_eq!(get_action_number(KeyCode::Char('6')), None);
        assert_eq!(get_action_number(KeyCode::Char('q')), None);
        assert_eq!(get_action_number(KeyCode::Up), None);
        assert_eq!(get_action_number(KeyCode::Enter), None);
    }

    #[test]
    fn test_task_63_acceptance_criteria_keyboard_input_processing() {
        // Test: "Keyboard input processing for navigation and action selection"

        // Verify keyboard input processing for action selection
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed);
        assert_eq!(process_key_input(KeyCode::Char('2')), InputAction::Play);
        assert_eq!(process_key_input(KeyCode::Char('3')), InputAction::Train);
        assert_eq!(process_key_input(KeyCode::Char('4')), InputAction::Clean);
        assert_eq!(process_key_input(KeyCode::Char('5')), InputAction::Sleep);

        // Verify keyboard input processing for navigation
        assert_eq!(process_key_input(KeyCode::Up), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Down), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Left), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Right), InputAction::NavigateRight);

        // Verify vim-style navigation processing
        assert_eq!(process_key_input(KeyCode::Char('k')), InputAction::NavigateUp);
        assert_eq!(process_key_input(KeyCode::Char('j')), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Char('h')), InputAction::NavigateLeft);
        assert_eq!(process_key_input(KeyCode::Char('l')), InputAction::NavigateRight);

        // Verify selection and confirmation processing
        assert_eq!(process_key_input(KeyCode::Enter), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Char(' ')), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Backspace), InputAction::Cancel);

        // Verify quit processing
        assert_eq!(process_key_input(KeyCode::Char('q')), InputAction::Quit);
        assert_eq!(process_key_input(KeyCode::Esc), InputAction::Quit);

        // Verify unknown input handling
        assert_eq!(process_key_input(KeyCode::Char('z')), InputAction::Unknown);
    }

    #[test]
    fn test_input_action_enum_completeness() {
        // Test that InputAction enum covers all expected use cases

        // Test that all enum variants are accessible and comparable
        assert_ne!(InputAction::Quit, InputAction::Feed);
        assert_ne!(InputAction::Play, InputAction::Train);
        assert_ne!(InputAction::NavigateUp, InputAction::NavigateDown);
        assert_ne!(InputAction::Select, InputAction::Cancel);
        assert_ne!(InputAction::Unknown, InputAction::Feed);

        // Test that enum implements required traits
        let action = InputAction::Feed;
        let cloned_action = action.clone();
        assert_eq!(action, cloned_action);

        // Test debug formatting
        let debug_str = format!("{:?}", InputAction::Feed);
        assert!(!debug_str.is_empty());
    }

    #[test]
    fn test_helper_function_consistency() {
        // Test that helper functions are consistent with process_key_input

        // Test is_quit_key consistency
        for key_char in ['q'] {
            let key = KeyCode::Char(key_char);
            assert_eq!(is_quit_key(key), process_key_input(key) == InputAction::Quit);
        }
        assert_eq!(is_quit_key(KeyCode::Esc), process_key_input(KeyCode::Esc) == InputAction::Quit);

        // Test is_action_key consistency
        for key_char in ['1', '2', '3', '4', '5'] {
            let key = KeyCode::Char(key_char);
            assert_eq!(is_action_key(key), matches!(process_key_input(key),
                InputAction::Feed | InputAction::Play | InputAction::Train | InputAction::Clean | InputAction::Sleep));
        }

        // Test is_navigation_key consistency
        for key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            assert_eq!(is_navigation_key(key), matches!(process_key_input(key),
                InputAction::NavigateUp | InputAction::NavigateDown | InputAction::NavigateLeft | InputAction::NavigateRight));
        }

        // Test get_action_number consistency
        assert_eq!(get_action_number(KeyCode::Char('1')).is_some(), is_action_key(KeyCode::Char('1')));
        assert_eq!(get_action_number(KeyCode::Char('5')).is_some(), is_action_key(KeyCode::Char('5')));
        assert_eq!(get_action_number(KeyCode::Char('q')).is_some(), is_action_key(KeyCode::Char('q')));
    }

    #[test]
    fn test_boundary_conditions() {
        // Test edge cases and boundary conditions

        // Test character boundaries
        assert_eq!(process_key_input(KeyCode::Char('0')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('6')), InputAction::Unknown);

        // Test special characters
        assert_eq!(process_key_input(KeyCode::Char('!')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('@')), InputAction::Unknown);

        // Test function keys
        assert_eq!(process_key_input(KeyCode::F(1)), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::F(12)), InputAction::Unknown);

        // Test modifier combinations (these would be handled at a higher level)
        assert_eq!(process_key_input(KeyCode::Delete), InputAction::Unknown);
    }

    #[test]
    fn test_case_sensitivity() {
        // Test that input processing handles case correctly

        // Action keys should be case-sensitive (only lowercase digits work)
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed);

        // Navigation keys should work with lowercase letters
        assert_eq!(process_key_input(KeyCode::Char('j')), InputAction::NavigateDown);
        assert_eq!(process_key_input(KeyCode::Char('k')), InputAction::NavigateUp);

        // Quit key should work with lowercase
        assert_eq!(process_key_input(KeyCode::Char('q')), InputAction::Quit);

        // Test that uppercase letters are treated as unknown (for now)
        assert_eq!(process_key_input(KeyCode::Char('Q')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('J')), InputAction::Unknown);
    }

    #[test]
    fn test_input_action_to_player_action() {
        use crate::actions::PlayerAction;

        // Test action conversions
        assert_eq!(input_action_to_player_action(InputAction::Feed), Some(PlayerAction::Feed));
        assert_eq!(input_action_to_player_action(InputAction::Play), Some(PlayerAction::Play));
        assert_eq!(input_action_to_player_action(InputAction::Train), Some(PlayerAction::Train));
        assert_eq!(input_action_to_player_action(InputAction::Clean), Some(PlayerAction::Clean));
        assert_eq!(input_action_to_player_action(InputAction::Sleep), Some(PlayerAction::Sleep));

        // Test non-action inputs return None
        assert_eq!(input_action_to_player_action(InputAction::Quit), None);
        assert_eq!(input_action_to_player_action(InputAction::NavigateUp), None);
        assert_eq!(input_action_to_player_action(InputAction::Select), None);
        assert_eq!(input_action_to_player_action(InputAction::Unknown), None);
    }

    #[test]
    fn test_can_execute_action_from_key() {
        // Test action keys return true
        assert!(can_execute_action_from_key(KeyCode::Char('1')));
        assert!(can_execute_action_from_key(KeyCode::Char('2')));
        assert!(can_execute_action_from_key(KeyCode::Char('3')));
        assert!(can_execute_action_from_key(KeyCode::Char('4')));
        assert!(can_execute_action_from_key(KeyCode::Char('5')));

        // Test non-action keys return false
        assert!(!can_execute_action_from_key(KeyCode::Char('q')));
        assert!(!can_execute_action_from_key(KeyCode::Up));
        assert!(!can_execute_action_from_key(KeyCode::Enter));
        assert!(!can_execute_action_from_key(KeyCode::Char('6')));
    }

    #[test]
    fn test_execute_action_from_key() {
        use crate::pet::Pet;
        use crate::actions::ActionCooldowns;

        let mut pet = Pet::new();
        let mut cooldowns = ActionCooldowns::default();

        // Test that action keys return Some(DetailedActionResult)
        let result = execute_action_from_key(KeyCode::Char('1'), &mut pet, &mut cooldowns);
        assert!(result.is_some());

        // Test that non-action keys return None
        let result = execute_action_from_key(KeyCode::Char('q'), &mut pet, &mut cooldowns);
        assert!(result.is_none());

        let result = execute_action_from_key(KeyCode::Up, &mut pet, &mut cooldowns);
        assert!(result.is_none());
    }

    #[test]
    fn test_task_64_acceptance_criteria_action_selection_and_execution() {
        // Test: "Number keys (1-5) trigger corresponding actions, with feedback"
        use crate::pet::Pet;
        use crate::actions::ActionCooldowns;

        let mut pet = Pet::new();
        let mut cooldowns = ActionCooldowns::default();

        // Test that number keys 1-5 trigger corresponding actions
        for (key_char, expected_action) in [
            ('1', InputAction::Feed),
            ('2', InputAction::Play),
            ('3', InputAction::Train),
            ('4', InputAction::Clean),
            ('5', InputAction::Sleep),
        ] {
            let key = KeyCode::Char(key_char);

            // Verify key maps to correct action
            assert_eq!(process_key_input(key), expected_action);

            // Verify key can execute action
            assert!(can_execute_action_from_key(key));

            // Verify action execution provides feedback (returns Some result)
            let result = execute_action_from_key(key, &mut pet, &mut cooldowns);
            assert!(result.is_some(), "Key '{}' should provide feedback", key_char);

            // Verify the result contains feedback information
            if let Some(detailed_result) = result {
                // The result should have some form of feedback (message or status)
                // This verifies the "with feedback" part of the acceptance criteria
                assert!(!detailed_result.message().is_empty() || detailed_result.is_success(),
                    "Action result should provide feedback");
            }
        }

        // Test that non-number keys don't trigger actions
        for key in [KeyCode::Char('q'), KeyCode::Up, KeyCode::Enter, KeyCode::Char('6')] {
            let result = execute_action_from_key(key, &mut pet, &mut cooldowns);
            assert!(result.is_none(), "Non-action key should not trigger action execution");
        }
    }

    #[test]
    fn test_action_execution_integration() {
        // Test integration between input processing and action execution
        use crate::pet::Pet;
        use crate::actions::ActionCooldowns;

        let mut pet = Pet::new();
        let mut cooldowns = ActionCooldowns::default();

        // Test that each number key properly executes its action
        let feed_result = execute_action_from_key(KeyCode::Char('1'), &mut pet, &mut cooldowns);
        assert!(feed_result.is_some());

        let play_result = execute_action_from_key(KeyCode::Char('2'), &mut pet, &mut cooldowns);
        assert!(play_result.is_some());

        let train_result = execute_action_from_key(KeyCode::Char('3'), &mut pet, &mut cooldowns);
        assert!(train_result.is_some());

        let clean_result = execute_action_from_key(KeyCode::Char('4'), &mut pet, &mut cooldowns);
        assert!(clean_result.is_some());

        let sleep_result = execute_action_from_key(KeyCode::Char('5'), &mut pet, &mut cooldowns);
        assert!(sleep_result.is_some());

        // Verify all results provide feedback
        for result in [feed_result, play_result, train_result, clean_result, sleep_result] {
            if let Some(detailed_result) = result {
                // Each action should provide some form of feedback
                assert!(!detailed_result.message().is_empty() || detailed_result.is_success());
            }
        }
    }

    // QA Tests for Task 81 Acceptance Criteria: Create comprehensive input validation

    #[test]
    fn test_task_81_acceptance_criteria_all_keyboard_inputs_properly_validated() {
        // Test: "All keyboard inputs properly validated"
        // This test verifies that every possible keyboard input is properly handled and validated

        // Test all basic character inputs (a-z, A-Z, 0-9)
        for c in 'a'..='z' {
            let input_action = process_key_input(KeyCode::Char(c));
            // Verify that all inputs return valid InputAction variants (never panics)
            assert!(matches!(input_action, InputAction::Quit | InputAction::Feed | InputAction::Play |
                InputAction::Train | InputAction::Clean | InputAction::Sleep | InputAction::NavigateUp |
                InputAction::NavigateDown | InputAction::NavigateLeft | InputAction::NavigateRight |
                InputAction::Select | InputAction::Cancel | InputAction::CycleStatsDisplayMode |
                InputAction::ToggleDetailedView | InputAction::ShowHistoryView | InputAction::Unknown));
        }

        for c in 'A'..='Z' {
            let input_action = process_key_input(KeyCode::Char(c));
            // All uppercase letters should be handled (currently as Unknown, but not panic)
            assert!(matches!(input_action, InputAction::Quit | InputAction::Feed | InputAction::Play |
                InputAction::Train | InputAction::Clean | InputAction::Sleep | InputAction::NavigateUp |
                InputAction::NavigateDown | InputAction::NavigateLeft | InputAction::NavigateRight |
                InputAction::Select | InputAction::Cancel | InputAction::CycleStatsDisplayMode |
                InputAction::ToggleDetailedView | InputAction::ShowHistoryView | InputAction::Unknown));
        }

        for c in '0'..='9' {
            let input_action = process_key_input(KeyCode::Char(c));
            // All numeric inputs should be handled properly
            assert!(matches!(input_action, InputAction::Feed | InputAction::Play |
                InputAction::Train | InputAction::Clean | InputAction::Sleep | InputAction::Unknown));
        }

        // Test special characters
        let special_chars = ['!', '@', '#', '$', '%', '^', '&', '*', '(', ')', '-', '_', '=', '+',
                           '[', ']', '{', '}', '\\', '|', ';', ':', '"', '\'', ',', '.', '<', '>', '/', '?'];
        for c in special_chars {
            let input_action = process_key_input(KeyCode::Char(c));
            // All special characters should be handled (as Unknown, but not panic)
            assert_eq!(input_action, InputAction::Unknown);
        }

        // Test whitespace characters
        assert_eq!(process_key_input(KeyCode::Char(' ')), InputAction::Select);
        assert_eq!(process_key_input(KeyCode::Char('\t')), InputAction::Unknown);
        assert_eq!(process_key_input(KeyCode::Char('\n')), InputAction::Unknown);
    }

    #[test]
    fn test_task_81_acceptance_criteria_invalid_inputs_handled_gracefully() {
        // Test: "invalid inputs handled gracefully"
        // This test verifies that all invalid inputs are handled without crashing

        // Test all function keys (F1-F12)
        for i in 1..=12 {
            let input_action = process_key_input(KeyCode::F(i));
            assert_eq!(input_action, InputAction::Unknown);
        }

        // Test special key codes
        let special_keys = [
            KeyCode::Insert, KeyCode::Delete, KeyCode::Home, KeyCode::End,
            KeyCode::PageUp, KeyCode::PageDown, KeyCode::Null
        ];
        for key in special_keys {
            let input_action = process_key_input(key);
            // Should return Unknown but not panic
            assert_eq!(input_action, InputAction::Unknown);
        }

        // Test modifier key combinations (these are represented as regular KeyCodes in crossterm)
        // Testing that unusual inputs don't cause issues
        for c in ['\0', '\x01', '\x1f', '\x7f'] {  // Control characters
            let input_action = process_key_input(KeyCode::Char(c));
            // Should be handled gracefully (as Unknown)
            assert_eq!(input_action, InputAction::Unknown);
        }
    }

    #[test]
    fn test_task_81_acceptance_criteria_comprehensive_input_validation_functions() {
        // Test: Verify all validation helper functions work correctly for comprehensive input validation

        // Test is_quit_key validation function
        assert!(is_quit_key(KeyCode::Char('q')));
        assert!(is_quit_key(KeyCode::Esc));
        assert!(!is_quit_key(KeyCode::Char('1')));
        assert!(!is_quit_key(KeyCode::F(1)));

        // Test is_action_key validation function
        for i in 1..=5 {
            assert!(is_action_key(KeyCode::Char(std::char::from_digit(i, 10).unwrap())));
        }
        for i in 6..=9 {
            assert!(!is_action_key(KeyCode::Char(std::char::from_digit(i, 10).unwrap())));
        }
        assert!(!is_action_key(KeyCode::Char('0')));
        assert!(!is_action_key(KeyCode::Char('a')));

        // Test is_navigation_key validation function
        let nav_keys = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right,
                       KeyCode::Char('h'), KeyCode::Char('j'), KeyCode::Char('k'), KeyCode::Char('l')];
        for key in nav_keys {
            assert!(is_navigation_key(key));
        }

        let non_nav_keys = [KeyCode::Char('1'), KeyCode::Char('q'), KeyCode::Enter];
        for key in non_nav_keys {
            assert!(!is_navigation_key(key));
        }

        // Test get_action_number validation function
        assert_eq!(get_action_number(KeyCode::Char('1')), Some(1));
        assert_eq!(get_action_number(KeyCode::Char('2')), Some(2));
        assert_eq!(get_action_number(KeyCode::Char('3')), Some(3));
        assert_eq!(get_action_number(KeyCode::Char('4')), Some(4));
        assert_eq!(get_action_number(KeyCode::Char('5')), Some(5));
        assert_eq!(get_action_number(KeyCode::Char('0')), None);
        assert_eq!(get_action_number(KeyCode::Char('6')), None);
        assert_eq!(get_action_number(KeyCode::Char('q')), None);

        // Test can_execute_action_from_key validation function
        for i in 1..=5 {
            assert!(can_execute_action_from_key(KeyCode::Char(std::char::from_digit(i, 10).unwrap())));
        }
        assert!(!can_execute_action_from_key(KeyCode::Char('0')));
        assert!(!can_execute_action_from_key(KeyCode::Char('6')));
        assert!(!can_execute_action_from_key(KeyCode::Char('q')));
        assert!(!can_execute_action_from_key(KeyCode::Up));
    }

    #[test]
    fn test_task_81_acceptance_criteria_input_validation_robustness() {
        // Test: Comprehensive validation robustness across all input scenarios

        // Test that validation is consistent across all input methods
        let test_inputs = [
            (KeyCode::Char('1'), "action key 1"),
            (KeyCode::Char('5'), "action key 5"),
            (KeyCode::Char('6'), "invalid action key"),
            (KeyCode::Char('q'), "quit key"),
            (KeyCode::Esc, "escape key"),
            (KeyCode::Up, "navigation up"),
            (KeyCode::Char('j'), "vim down"),
            (KeyCode::Enter, "select key"),
            (KeyCode::Char(' '), "space select"),
            (KeyCode::Backspace, "cancel key"),
            (KeyCode::F(1), "function key"),
            (KeyCode::Tab, "tab key"),
            (KeyCode::Char('Z'), "uppercase letter"),
            (KeyCode::Char('!'), "special character"),
        ];

        for (key, description) in test_inputs {
            // All inputs should be processed without panicking
            let action = process_key_input(key);

            // Verify consistency across validation functions
            if matches!(action, InputAction::Feed | InputAction::Play | InputAction::Train | InputAction::Clean | InputAction::Sleep) {
                assert!(is_action_key(key), "{} should be detected as action key", description);
                assert!(can_execute_action_from_key(key), "{} should be executable", description);
                assert!(get_action_number(key).is_some(), "{} should have action number", description);
            } else {
                if !matches!(action, InputAction::Quit) {
                    assert!(!is_quit_key(key), "{} should not be quit key", description);
                }
                if !matches!(action, InputAction::NavigateUp | InputAction::NavigateDown | InputAction::NavigateLeft | InputAction::NavigateRight) {
                    assert!(!is_navigation_key(key), "{} should not be navigation key", description);
                }
            }
        }
    }

    #[test]
    fn test_task_81_acceptance_criteria_input_validation_edge_cases() {
        // Test: Edge cases and boundary conditions for comprehensive input validation

        // Test null and control characters
        assert_eq!(process_key_input(KeyCode::Null), InputAction::Unknown);

        // Test that validation functions handle edge cases gracefully
        assert!(!is_quit_key(KeyCode::Null));
        assert!(!is_action_key(KeyCode::Null));
        assert!(!is_navigation_key(KeyCode::Null));
        assert_eq!(get_action_number(KeyCode::Null), None);
        assert!(!can_execute_action_from_key(KeyCode::Null));

        // Test boundary values for action keys
        assert_eq!(process_key_input(KeyCode::Char('0')), InputAction::Unknown);  // Below valid range
        assert_eq!(process_key_input(KeyCode::Char('1')), InputAction::Feed);    // Start of valid range
        assert_eq!(process_key_input(KeyCode::Char('5')), InputAction::Sleep);   // End of valid range
        assert_eq!(process_key_input(KeyCode::Char('6')), InputAction::Unknown);  // Above valid range

        // Test that all validation functions are consistent for boundary cases
        for c in ['0', '6', '7', '8', '9'] {
            let key = KeyCode::Char(c);
            assert!(!is_action_key(key), "Character '{}' should not be action key", c);
            assert!(!can_execute_action_from_key(key), "Character '{}' should not be executable", c);
            assert_eq!(get_action_number(key), None, "Character '{}' should not have action number", c);
        }

        // Test case sensitivity edge cases
        for c in ['Q', 'H', 'J', 'K', 'L'] {
            let key = KeyCode::Char(c);
            let action = process_key_input(key);
            assert_eq!(action, InputAction::Unknown, "Uppercase '{}' should be unknown", c);
        }
    }

    #[test]
    fn test_task_81_acceptance_criteria_input_action_conversion_validation() {
        // Test: Validate input action conversion for comprehensive input validation

        // Test input_action_to_player_action validation
        use crate::actions::PlayerAction;

        // Valid action conversions
        let valid_conversions = [
            (InputAction::Feed, Some(PlayerAction::Feed)),
            (InputAction::Play, Some(PlayerAction::Play)),
            (InputAction::Train, Some(PlayerAction::Train)),
            (InputAction::Clean, Some(PlayerAction::Clean)),
            (InputAction::Sleep, Some(PlayerAction::Sleep)),
        ];

        for (input_action, expected_player_action) in valid_conversions {
            assert_eq!(input_action_to_player_action(input_action), expected_player_action);
        }

        // Invalid conversions (should return None)
        let invalid_conversions = [
            InputAction::Quit,
            InputAction::NavigateUp,
            InputAction::NavigateDown,
            InputAction::NavigateLeft,
            InputAction::NavigateRight,
            InputAction::Select,
            InputAction::Cancel,
            InputAction::Unknown,
        ];

        for input_action in invalid_conversions {
            assert_eq!(input_action_to_player_action(input_action), None);
        }

        // Test execute_action_from_key validation with various inputs
        use crate::pet::Pet;
        use crate::actions::ActionCooldowns;

        let mut pet = Pet::new();
        let mut cooldowns = ActionCooldowns::default();

        // Valid action keys should return Some(DetailedActionResult)
        for c in ['1', '2', '3', '4', '5'] {
            let result = execute_action_from_key(KeyCode::Char(c), &mut pet, &mut cooldowns);
            assert!(result.is_some(), "Action key '{}' should execute and return result", c);
        }

        // Invalid keys should return None
        let invalid_keys = [
            KeyCode::Char('0'), KeyCode::Char('6'), KeyCode::Char('q'),
            KeyCode::Up, KeyCode::Enter, KeyCode::F(1)
        ];
        for key in invalid_keys {
            let result = execute_action_from_key(key, &mut pet, &mut cooldowns);
            assert!(result.is_none(), "Non-action key should not execute action");
        }
    }
}