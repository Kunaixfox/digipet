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

/// Action execution system for performing actions on pets
use chrono::{DateTime, Utc, Duration};
use rand::Rng;

/// Action execution result
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResult {
    /// Action succeeded with description of what happened
    Success(String),
    /// Action failed with error message
    Failed(String),
}

impl ActionResult {
    /// Returns true if the action was successful
    pub fn is_success(&self) -> bool {
        matches!(self, ActionResult::Success(_))
    }

    /// Returns the message associated with the result
    pub fn message(&self) -> &str {
        match self {
            ActionResult::Success(msg) => msg,
            ActionResult::Failed(msg) => msg,
        }
    }
}

/// Cooldown tracking for actions
#[derive(Debug, Clone, Default)]
pub struct ActionCooldowns {
    pub last_feed: Option<DateTime<Utc>>,
    pub last_play: Option<DateTime<Utc>>,
    pub last_train: Option<DateTime<Utc>>,
    pub last_clean: Option<DateTime<Utc>>,
    pub last_sleep: Option<DateTime<Utc>>,
}

impl ActionCooldowns {
    /// Check if an action is on cooldown
    pub fn is_on_cooldown(&self, action: PlayerAction, cooldown_minutes: i64) -> bool {
        let last_time = match action {
            PlayerAction::Feed => &self.last_feed,
            PlayerAction::Play => &self.last_play,
            PlayerAction::Train => &self.last_train,
            PlayerAction::Clean => &self.last_clean,
            PlayerAction::Sleep => &self.last_sleep,
        };

        if let Some(last) = last_time {
            let now = Utc::now();
            let elapsed = now.signed_duration_since(*last);
            elapsed < Duration::minutes(cooldown_minutes)
        } else {
            false
        }
    }

    /// Update the cooldown for an action
    pub fn update_cooldown(&mut self, action: PlayerAction) {
        let now = Utc::now();
        match action {
            PlayerAction::Feed => self.last_feed = Some(now),
            PlayerAction::Play => self.last_play = Some(now),
            PlayerAction::Train => self.last_train = Some(now),
            PlayerAction::Clean => self.last_clean = Some(now),
            PlayerAction::Sleep => self.last_sleep = Some(now),
        }
    }
}

/// Execute the Feed action on a pet
///
/// # Arguments
/// * `pet` - The pet to feed (will be modified)
/// * `cooldowns` - The cooldown tracker for actions
///
/// # Returns
/// * `Result<(), String>` - Ok if successful, Err with message if failed
pub fn execute_feed_action(pet: &mut Pet, cooldowns: &mut ActionCooldowns) -> Result<(), String> {
    // Check if pet is dead
    if pet.health == 0 {
        return Err("Cannot feed a dead pet".to_string());
    }

    // Check validation first
    let validation = validate_feed_action(pet);
    if !validation.is_valid() {
        return Err(validation.error_message().unwrap_or("Feed action is not valid").to_string());
    }

    // Check cooldown (5 minutes for feed action)
    if cooldowns.is_on_cooldown(PlayerAction::Feed, 5) {
        return Err("Pet was fed recently - please wait before feeding again".to_string());
    }

    // Execute the action: reduce hunger by 20-30 points
    let mut rng = rand::thread_rng();
    let hunger_reduction = rng.gen_range(20..=30);

    // Apply hunger reduction with bounds checking
    pet.hunger = pet.hunger.saturating_sub(hunger_reduction);

    // Update cooldown
    cooldowns.update_cooldown(PlayerAction::Feed);

    Ok(())
}

/// Simple execution of feed action for QA tests
/// This version is designed for testing and uses a simplified cooldown system
pub fn execute_feed_action_simple(pet: &mut Pet) -> Result<(), String> {
    use std::sync::Mutex;
    use std::collections::HashMap;

    // Thread-safe map to track last feeding time per pet (using pet's health+hunger as simple ID)
    static LAST_FED_MAP: std::sync::OnceLock<Mutex<HashMap<u64, chrono::DateTime<chrono::Utc>>>> = std::sync::OnceLock::new();

    // Check if pet is dead
    if pet.health == 0 {
        return Err("Cannot feed a dead pet".to_string());
    }

    // Check validation first
    let validation = validate_feed_action(pet);
    if !validation.is_valid() {
        return Err(validation.error_message().unwrap_or("Feed action is not valid").to_string());
    }

    // Create a unique pet identifier for cooldown tracking
    // Using birth_time + memory address to ensure uniqueness across tests
    let pet_id = pet.birth_time.timestamp_nanos_opt().unwrap_or(0) as u64 +
                 std::ptr::addr_of!(*pet) as usize as u64;

    // Check cooldown
    let map = LAST_FED_MAP.get_or_init(|| Mutex::new(HashMap::new()));
    let mut last_fed_times = map.lock().unwrap();

    let now = chrono::Utc::now();
    if let Some(&last_fed) = last_fed_times.get(&pet_id) {
        let time_since_feeding = now.signed_duration_since(last_fed);
        if time_since_feeding < chrono::Duration::minutes(5) {
            return Err("Pet was fed recently - please wait before feeding again".to_string());
        }
    }

    // Execute the action: reduce hunger by 20-30 points
    let mut rng = rand::thread_rng();
    let hunger_reduction = rng.gen_range(20..=30);

    // Apply hunger reduction with bounds checking
    pet.hunger = pet.hunger.saturating_sub(hunger_reduction);

    // Update cooldown tracking
    last_fed_times.insert(pet_id, now);

    Ok(())
}

#[cfg(test)]
mod execution_tests {
    use super::*;
    use crate::pet::Pet;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    #[test]
    fn test_action_result_is_success() {
        let success = ActionResult::Success("test success".to_string());
        let failed = ActionResult::Failed("test error".to_string());

        assert!(success.is_success());
        assert!(!failed.is_success());
    }

    #[test]
    fn test_action_result_message() {
        let success = ActionResult::Success("success message".to_string());
        let failed = ActionResult::Failed("error message".to_string());

        assert_eq!(success.message(), "success message");
        assert_eq!(failed.message(), "error message");
    }

    #[test]
    fn test_action_cooldowns_default() {
        let cooldowns = ActionCooldowns::default();
        assert!(cooldowns.last_feed.is_none());
        assert!(cooldowns.last_play.is_none());
        assert!(cooldowns.last_train.is_none());
        assert!(cooldowns.last_clean.is_none());
        assert!(cooldowns.last_sleep.is_none());
    }

    #[test]
    fn test_cooldown_mechanism() {
        let mut cooldowns = ActionCooldowns::default();

        // Initially no cooldown
        assert!(!cooldowns.is_on_cooldown(PlayerAction::Feed, 5));

        // Update cooldown
        cooldowns.update_cooldown(PlayerAction::Feed);

        // Now should be on cooldown
        assert!(cooldowns.is_on_cooldown(PlayerAction::Feed, 5));
    }

    #[test]
    fn test_execute_feed_action_success() {
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        pet.hunger = 80;

        let result = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result.is_ok());

        // Hunger should be reduced
        assert!(pet.hunger < 80);
        assert!(pet.hunger >= 50); // Should be reduced by 20-30 from 80
    }

    #[test]
    fn test_execute_feed_action_dead_pet() {
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        pet.health = 0; // Dead pet

        let result = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("dead"));
    }

    #[test]
    fn test_execute_feed_action_cooldown() {
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        pet.hunger = 80;

        // First feed should succeed
        let result1 = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result1.is_ok());

        // Second feed should fail due to cooldown
        pet.hunger = 80; // Reset hunger
        let result2 = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result2.is_err());
        let error_msg = result2.unwrap_err();
        assert!(error_msg.contains("recently") || error_msg.contains("wait"));
    }

    #[test]
    fn test_execute_feed_action_bounds() {
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        pet.hunger = 15; // Low hunger

        let result = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result.is_ok());

        // Hunger should not go below 0
        assert_eq!(pet.hunger, 0);
    }

    #[test]
    fn test_execute_feed_action_validation_failure() {
        let mut pet = create_test_pet();
        let mut cooldowns = ActionCooldowns::default();
        pet.hunger = 100; // Not hungry

        let result = execute_feed_action(&mut pet, &mut cooldowns);
        assert!(result.is_err());
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("not hungry") || error_msg.contains("full"));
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