/// PlayerAction enum representing the different actions a player can perform on their pet
///
/// This enum defines all possible player actions that can be performed to interact with
/// and care for the pet. Each action affects the pet's stats and behavior in different ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum PlayerAction {
    /// Feed the pet to reduce hunger
    /// - Reduces hunger by 20-30 points
    /// - Has cooldown prevention
    /// - Bounded by stat limits (0-100)
    Feed,

    /// Play with the pet to increase happiness
    /// - Increases happiness by 15-25 points
    /// - Decreases energy by 10-15 points
    /// - Bounded by stat limits (0-100)
    Play,

    /// Train the pet to gain evolution points
    /// - Increases evolution points
    /// - Decreases energy by 15-20 points
    /// - Requires minimum energy threshold
    Train,

    /// Clean the pet to increase cleanliness
    /// - Increases cleanliness by 25-35 points
    /// - Has cooldown system
    /// - Bounded by stat limits (0-100)
    Clean,

    /// Put the pet to sleep for rest
    /// - Transitions pet to Sleeping state
    /// - Prevents other actions during sleep
    /// - Minimum duration and automatic wake after 8 hours
    /// - Restores energy during sleep
    Sleep,
}

impl PlayerAction {
    /// Returns a string representation of the action for display purposes
    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            PlayerAction::Feed => "Feed",
            PlayerAction::Play => "Play",
            PlayerAction::Train => "Train",
            PlayerAction::Clean => "Clean",
            PlayerAction::Sleep => "Sleep",
        }
    }

    /// Returns a description of what the action does
    #[allow(dead_code)]
    pub fn description(&self) -> &'static str {
        match self {
            PlayerAction::Feed => "Give food to reduce pet's hunger",
            PlayerAction::Play => "Play with pet to increase happiness",
            PlayerAction::Train => "Train pet to gain evolution points",
            PlayerAction::Clean => "Clean pet to increase cleanliness",
            PlayerAction::Sleep => "Put pet to sleep to restore energy",
        }
    }

    /// Returns all available player actions
    #[allow(dead_code)]
    pub fn all_actions() -> &'static [PlayerAction] {
        &[
            PlayerAction::Feed,
            PlayerAction::Play,
            PlayerAction::Train,
            PlayerAction::Clean,
            PlayerAction::Sleep,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_action_variants_exist() {
        // Ensure all required variants exist
        let _feed = PlayerAction::Feed;
        let _play = PlayerAction::Play;
        let _train = PlayerAction::Train;
        let _clean = PlayerAction::Clean;
        let _sleep = PlayerAction::Sleep;
    }

    #[test]
    fn test_player_action_equality() {
        assert_eq!(PlayerAction::Feed, PlayerAction::Feed);
        assert_ne!(PlayerAction::Feed, PlayerAction::Play);
    }

    #[test]
    fn test_player_action_as_str() {
        assert_eq!(PlayerAction::Feed.as_str(), "Feed");
        assert_eq!(PlayerAction::Play.as_str(), "Play");
        assert_eq!(PlayerAction::Train.as_str(), "Train");
        assert_eq!(PlayerAction::Clean.as_str(), "Clean");
        assert_eq!(PlayerAction::Sleep.as_str(), "Sleep");
    }

    #[test]
    fn test_player_action_description() {
        assert_eq!(PlayerAction::Feed.description(), "Give food to reduce pet's hunger");
        assert_eq!(PlayerAction::Play.description(), "Play with pet to increase happiness");
        assert_eq!(PlayerAction::Train.description(), "Train pet to gain evolution points");
        assert_eq!(PlayerAction::Clean.description(), "Clean pet to increase cleanliness");
        assert_eq!(PlayerAction::Sleep.description(), "Put pet to sleep to restore energy");
    }

    #[test]
    fn test_all_actions_completeness() {
        let actions = PlayerAction::all_actions();
        assert_eq!(actions.len(), 5);
        assert!(actions.contains(&PlayerAction::Feed));
        assert!(actions.contains(&PlayerAction::Play));
        assert!(actions.contains(&PlayerAction::Train));
        assert!(actions.contains(&PlayerAction::Clean));
        assert!(actions.contains(&PlayerAction::Sleep));
    }

    #[test]
    fn test_player_action_debug_formatting() {
        assert_eq!(format!("{:?}", PlayerAction::Feed), "Feed");
        assert_eq!(format!("{:?}", PlayerAction::Play), "Play");
    }

    #[test]
    fn test_player_action_clone_and_copy() {
        let original = PlayerAction::Feed;
        let cloned = original.clone();
        let copied = original;

        assert_eq!(original, cloned);
        assert_eq!(original, copied);
    }

    #[test]
    fn test_player_action_hash_trait() {
        use std::collections::HashSet;

        let mut actions = HashSet::new();
        actions.insert(PlayerAction::Feed);
        actions.insert(PlayerAction::Play);
        actions.insert(PlayerAction::Feed); // Duplicate should not increase size

        assert_eq!(actions.len(), 2);
        assert!(actions.contains(&PlayerAction::Feed));
        assert!(actions.contains(&PlayerAction::Play));
        assert!(!actions.contains(&PlayerAction::Train));
    }
}

/// Action validation system for checking if actions can be performed
use crate::pet::Pet;

/// Validation result for action attempts
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionValidationResult {
    /// Action can be performed
    Valid,
    /// Action cannot be performed with the reason
    Invalid(String),
}

impl ActionValidationResult {
    /// Returns true if the action is valid
    pub fn is_valid(&self) -> bool {
        matches!(self, ActionValidationResult::Valid)
    }

    /// Returns the error message if invalid
    pub fn error_message(&self) -> Option<&str> {
        match self {
            ActionValidationResult::Valid => None,
            ActionValidationResult::Invalid(msg) => Some(msg),
        }
    }
}

/// Validates if a player action can be performed on the given pet
///
/// # Arguments
/// * `action` - The action to validate
/// * `pet` - The pet to perform the action on
///
/// # Returns
/// `ActionValidationResult` indicating if the action is valid or why it's invalid
pub fn validate_action(action: PlayerAction, pet: &Pet) -> ActionValidationResult {
    match action {
        PlayerAction::Feed => validate_feed_action(pet),
        PlayerAction::Play => validate_play_action(pet),
        PlayerAction::Train => validate_train_action(pet),
        PlayerAction::Clean => validate_clean_action(pet),
        PlayerAction::Sleep => validate_sleep_action(pet),
    }
}

/// Validates if the pet can be fed
/// Feed action is invalid when hunger is already at maximum (100)
fn validate_feed_action(pet: &Pet) -> ActionValidationResult {
    if pet.hunger >= 100 {
        ActionValidationResult::Invalid("Pet is not hungry - hunger is already full".to_string())
    } else {
        ActionValidationResult::Valid
    }
}

/// Validates if the pet can play
/// Play action is invalid when energy is too low (less than 15)
fn validate_play_action(pet: &Pet) -> ActionValidationResult {
    if pet.energy < 15 {
        ActionValidationResult::Invalid("Pet is too tired to play - needs more energy".to_string())
    } else {
        ActionValidationResult::Valid
    }
}

/// Validates if the pet can train
/// Train action is invalid when energy is too low (less than 20)
fn validate_train_action(pet: &Pet) -> ActionValidationResult {
    if pet.energy < 20 {
        ActionValidationResult::Invalid("Pet is too tired to train - needs more energy".to_string())
    } else {
        ActionValidationResult::Valid
    }
}

/// Validates if the pet can be cleaned
/// Clean action is invalid when cleanliness is already at maximum (100)
fn validate_clean_action(pet: &Pet) -> ActionValidationResult {
    if pet.cleanliness >= 100 {
        ActionValidationResult::Invalid("Pet is already perfectly clean".to_string())
    } else {
        ActionValidationResult::Valid
    }
}

/// Validates if the pet can sleep
/// Sleep action is invalid when energy is already at maximum (100)
fn validate_sleep_action(pet: &Pet) -> ActionValidationResult {
    if pet.energy >= 100 {
        ActionValidationResult::Invalid("Pet is already fully energized and doesn't need sleep".to_string())
    } else {
        ActionValidationResult::Valid
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    use crate::pet::Pet;

    fn create_test_pet() -> Pet {
        Pet::new() // Default stats: all at 50
    }

    #[test]
    fn test_action_validation_result_is_valid() {
        assert!(ActionValidationResult::Valid.is_valid());
        assert!(!ActionValidationResult::Invalid("error".to_string()).is_valid());
    }

    #[test]
    fn test_action_validation_result_error_message() {
        assert_eq!(ActionValidationResult::Valid.error_message(), None);
        assert_eq!(
            ActionValidationResult::Invalid("test error".to_string()).error_message(),
            Some("test error")
        );
    }

    #[test]
    fn test_validate_feed_action_when_not_hungry() {
        let mut pet = create_test_pet();
        pet.hunger = 100; // Maximum hunger (not hungry)

        let result = validate_feed_action(&pet);
        assert!(!result.is_valid());
        assert_eq!(
            result.error_message(),
            Some("Pet is not hungry - hunger is already full")
        );
    }

    #[test]
    fn test_validate_feed_action_when_hungry() {
        let mut pet = create_test_pet();
        pet.hunger = 30; // Pet is hungry

        let result = validate_feed_action(&pet);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validate_play_action_when_too_tired() {
        let mut pet = create_test_pet();
        pet.energy = 10; // Below minimum threshold of 15

        let result = validate_play_action(&pet);
        assert!(!result.is_valid());
        assert_eq!(
            result.error_message(),
            Some("Pet is too tired to play - needs more energy")
        );
    }

    #[test]
    fn test_validate_play_action_when_energetic() {
        let mut pet = create_test_pet();
        pet.energy = 50; // Above minimum threshold

        let result = validate_play_action(&pet);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validate_train_action_when_too_tired() {
        let mut pet = create_test_pet();
        pet.energy = 15; // Below minimum threshold of 20

        let result = validate_train_action(&pet);
        assert!(!result.is_valid());
        assert_eq!(
            result.error_message(),
            Some("Pet is too tired to train - needs more energy")
        );
    }

    #[test]
    fn test_validate_train_action_when_energetic() {
        let mut pet = create_test_pet();
        pet.energy = 50; // Above minimum threshold

        let result = validate_train_action(&pet);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validate_clean_action_when_already_clean() {
        let mut pet = create_test_pet();
        pet.cleanliness = 100; // Maximum cleanliness

        let result = validate_clean_action(&pet);
        assert!(!result.is_valid());
        assert_eq!(
            result.error_message(),
            Some("Pet is already perfectly clean")
        );
    }

    #[test]
    fn test_validate_clean_action_when_dirty() {
        let mut pet = create_test_pet();
        pet.cleanliness = 30; // Pet needs cleaning

        let result = validate_clean_action(&pet);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validate_sleep_action_when_already_energized() {
        let mut pet = create_test_pet();
        pet.energy = 100; // Maximum energy

        let result = validate_sleep_action(&pet);
        assert!(!result.is_valid());
        assert_eq!(
            result.error_message(),
            Some("Pet is already fully energized and doesn't need sleep")
        );
    }

    #[test]
    fn test_validate_sleep_action_when_tired() {
        let mut pet = create_test_pet();
        pet.energy = 30; // Pet needs rest

        let result = validate_sleep_action(&pet);
        assert!(result.is_valid());
    }

    #[test]
    fn test_validate_action_dispatcher() {
        let mut pet = create_test_pet();

        // Test feed validation
        pet.hunger = 100;
        assert!(!validate_action(PlayerAction::Feed, &pet).is_valid());
        pet.hunger = 30;
        assert!(validate_action(PlayerAction::Feed, &pet).is_valid());

        // Test play validation
        pet.energy = 10;
        assert!(!validate_action(PlayerAction::Play, &pet).is_valid());
        pet.energy = 50;
        assert!(validate_action(PlayerAction::Play, &pet).is_valid());

        // Test train validation
        pet.energy = 15;
        assert!(!validate_action(PlayerAction::Train, &pet).is_valid());
        pet.energy = 50;
        assert!(validate_action(PlayerAction::Train, &pet).is_valid());

        // Test clean validation
        pet.cleanliness = 100;
        assert!(!validate_action(PlayerAction::Clean, &pet).is_valid());
        pet.cleanliness = 30;
        assert!(validate_action(PlayerAction::Clean, &pet).is_valid());

        // Test sleep validation
        pet.energy = 100;
        assert!(!validate_action(PlayerAction::Sleep, &pet).is_valid());
        pet.energy = 30;
        assert!(validate_action(PlayerAction::Sleep, &pet).is_valid());
    }

    #[test]
    fn test_boundary_conditions() {
        let mut pet = create_test_pet();

        // Test exact boundary values
        pet.hunger = 99; // Just below max
        assert!(validate_action(PlayerAction::Feed, &pet).is_valid());

        pet.energy = 15; // Exactly at play threshold
        assert!(validate_action(PlayerAction::Play, &pet).is_valid());

        pet.energy = 14; // Just below play threshold
        assert!(!validate_action(PlayerAction::Play, &pet).is_valid());

        pet.energy = 20; // Exactly at train threshold
        assert!(validate_action(PlayerAction::Train, &pet).is_valid());

        pet.energy = 19; // Just below train threshold
        assert!(!validate_action(PlayerAction::Train, &pet).is_valid());

        pet.cleanliness = 99; // Just below max
        assert!(validate_action(PlayerAction::Clean, &pet).is_valid());

        pet.energy = 99; // Just below max
        assert!(validate_action(PlayerAction::Sleep, &pet).is_valid());
    }
}