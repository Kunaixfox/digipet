use chrono::{DateTime, Utc};
use crate::evolution::EvolutionStage;
use crate::actions::{ActionCooldowns, PlayerAction, ActionValidationResult, DetailedActionResult, ActionInfo, ActionCooldownConfig, validate_action, get_action_info, get_all_action_info, execute_feed_action, execute_play_action, execute_train_action, execute_clean_action, execute_sleep_action, execute_feed_action_detailed, execute_play_action_detailed, execute_train_action_detailed, execute_clean_action_detailed, execute_sleep_action_detailed};

/// Pet struct representing a virtual pet with basic stats
///
/// Each stat is represented as a u8 value in the range 0-100:
/// - happiness: How happy the pet is (affects overall mood)
/// - health: Physical wellness (death occurs when this reaches 0)
/// - hunger: How hungry the pet is (lower values mean hungrier)
/// - energy: Energy level (affects ability to perform actions)
/// - cleanliness: How clean the pet is (affects health and happiness)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub struct Pet {
    /// Pet's happiness level (0-100)
    pub happiness: u8,
    /// Pet's health level (0-100, death occurs at 0)
    pub health: u8,
    /// Pet's hunger level (0-100, lower means hungrier)
    pub hunger: u8,
    /// Pet's energy level (0-100)
    pub energy: u8,
    /// Pet's cleanliness level (0-100)
    pub cleanliness: u8,
    /// When the pet was last updated (for offline time tracking)
    pub last_updated: DateTime<Utc>,
    /// Current evolution stage of the pet
    pub evolution_stage: EvolutionStage,
    /// When the pet was born (for age calculation)
    pub birth_time: DateTime<Utc>,
    /// Evolution points accumulated through care and actions
    pub evolution_points: u32,
    /// Whether the pet is currently sleeping
    pub is_sleeping: bool,
    /// When the pet started sleeping (None if not sleeping)
    pub sleep_start_time: Option<DateTime<Utc>>,
    /// Action cooldown timers to prevent spamming actions
    pub action_cooldowns: ActionCooldowns,
}

impl Default for Pet {
    fn default() -> Self {
        Self::new()
    }
}

impl Pet {
    /// Creates a new Pet with balanced default starting stats
    /// All stats are initialized to 50, representing a healthy, balanced state
    /// The last_updated timestamp is set to the current time
    /// Evolution starts at Egg stage with birth_time set to current time
    #[allow(dead_code)]
    pub fn new() -> Self {
        let now = Utc::now();
        Pet {
            happiness: 50,
            health: 50,
            hunger: 50,
            energy: 50,
            cleanliness: 50,
            last_updated: now,
            evolution_stage: EvolutionStage::default(), // Starts as Egg
            birth_time: now,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        }
    }

    /// Clamps a stat value to the valid range (0-100)
    /// Values below 0 are set to 0, values above 100 are set to 100
    #[allow(dead_code)]
    fn clamp_stat(value: i16) -> u8 {
        if value < 0 {
            0
        } else if value > 100 {
            100
        } else {
            value as u8
        }
    }

    /// Sets happiness with bounds validation (0-100)
    #[allow(dead_code)]
    pub fn set_happiness(&mut self, value: i16) {
        self.happiness = Self::clamp_stat(value);
    }

    /// Sets health with bounds validation (0-100)
    #[allow(dead_code)]
    pub fn set_health(&mut self, value: i16) {
        self.health = Self::clamp_stat(value);
    }

    /// Sets hunger with bounds validation (0-100)
    #[allow(dead_code)]
    pub fn set_hunger(&mut self, value: i16) {
        self.hunger = Self::clamp_stat(value);
    }

    /// Sets energy with bounds validation (0-100)
    #[allow(dead_code)]
    pub fn set_energy(&mut self, value: i16) {
        self.energy = Self::clamp_stat(value);
    }

    /// Sets cleanliness with bounds validation (0-100)
    #[allow(dead_code)]
    pub fn set_cleanliness(&mut self, value: i16) {
        self.cleanliness = Self::clamp_stat(value);
    }

    /// Adjusts happiness by the given amount, with bounds validation
    #[allow(dead_code)]
    pub fn adjust_happiness(&mut self, delta: i16) {
        let new_value = self.happiness as i16 + delta;
        self.happiness = Self::clamp_stat(new_value);
    }

    /// Adjusts health by the given amount, with bounds validation
    #[allow(dead_code)]
    pub fn adjust_health(&mut self, delta: i16) {
        let new_value = self.health as i16 + delta;
        self.health = Self::clamp_stat(new_value);
    }

    /// Adjusts hunger by the given amount, with bounds validation
    #[allow(dead_code)]
    pub fn adjust_hunger(&mut self, delta: i16) {
        let new_value = self.hunger as i16 + delta;
        self.hunger = Self::clamp_stat(new_value);
    }

    /// Adjusts energy by the given amount, with bounds validation
    #[allow(dead_code)]
    pub fn adjust_energy(&mut self, delta: i16) {
        let new_value = self.energy as i16 + delta;
        self.energy = Self::clamp_stat(new_value);
    }

    /// Adjusts cleanliness by the given amount, with bounds validation
    #[allow(dead_code)]
    pub fn adjust_cleanliness(&mut self, delta: i16) {
        let new_value = self.cleanliness as i16 + delta;
        self.cleanliness = Self::clamp_stat(new_value);
    }

    /// Calculates the current state of the pet based on stat values
    ///
    /// State priority (checked in order):
    /// 1. Dead - health is 0
    /// 2. Sick - health is very low (≤20) or multiple stats are critically low
    /// 3. Sad - happiness is low (≤30) or most stats are below average
    /// 4. Happy - most stats are good (≥60)
    /// 5. Default - returns Happy if no other conditions match
    #[allow(dead_code)]
    pub fn calculate_state(&self) -> PetState {
        // Check for death first (highest priority)
        if self.health == 0 {
            return PetState::Dead;
        }

        // Check if pet is sleeping (second highest priority)
        if self.is_sleeping {
            return PetState::Sleeping;
        }

        // Check for sickness - very low health or critically low stats
        if self.health <= 20 {
            return PetState::Sick;
        }

        // Count critically low stats (≤10)
        let critical_stats = [self.happiness, self.hunger, self.energy, self.cleanliness]
            .iter()
            .filter(|&&stat| stat <= 10)
            .count();

        if critical_stats >= 2 {
            return PetState::Sick;
        }

        // Check for sadness - low happiness or multiple low stats
        if self.happiness <= 30 {
            return PetState::Sad;
        }

        // Count low stats (≤40)
        let low_stats = [self.health, self.happiness, self.hunger, self.energy, self.cleanliness]
            .iter()
            .filter(|&&stat| stat <= 40)
            .count();

        if low_stats >= 3 {
            return PetState::Sad;
        }

        // Default to Happy if pet is in decent condition
        PetState::Happy
    }

    /// Applies stat decay based on elapsed time duration
    ///
    /// Stats decay at different rates over time:
    /// - Happiness: -2 per hour (loneliness and boredom)
    /// - Health: -1 per hour (natural aging, slower decay)
    /// - Hunger: -3 per hour (gets hungry quickly)
    /// - Energy: -1.5 per hour (gradual fatigue)
    /// - Cleanliness: -2.5 per hour (gets dirty over time)
    ///
    /// # Arguments
    /// * `hours_elapsed` - Number of hours that have passed since last update
    #[allow(dead_code)]
    pub fn decay_stats(&mut self, hours_elapsed: f64) {
        if hours_elapsed <= 0.0 {
            return; // No decay for zero or negative time
        }

        // Calculate decay amounts based on hourly rates (rounded down)
        let happiness_decay = (2.0 * hours_elapsed).floor() as i16;
        let health_decay = (1.0 * hours_elapsed).floor() as i16;
        let hunger_decay = (3.0 * hours_elapsed).floor() as i16;
        let energy_decay = (1.5 * hours_elapsed).floor() as i16;
        let cleanliness_decay = (2.5 * hours_elapsed).floor() as i16;

        // Apply decay (negative adjustments)
        self.adjust_happiness(-(happiness_decay));
        self.adjust_health(-(health_decay));
        self.adjust_hunger(-(hunger_decay));
        self.adjust_energy(-(energy_decay));
        self.adjust_cleanliness(-(cleanliness_decay));
    }

    /// Updates the last_updated timestamp to the current time
    #[allow(dead_code)]
    pub fn update_timestamp(&mut self) {
        self.last_updated = Utc::now();
    }

    /// Calculates hours elapsed since the pet was last updated
    #[allow(dead_code)]
    pub fn hours_since_last_update(&self) -> f64 {
        let now = Utc::now();
        let duration = now.signed_duration_since(self.last_updated);
        duration.num_milliseconds() as f64 / (1000.0 * 60.0 * 60.0)
    }

    /// Calculates the current age of the pet in hours from birth_time
    ///
    /// This method computes how long the pet has been alive by measuring
    /// the time elapsed since the pet's birth_time was set.
    ///
    /// # Returns
    /// * `f64` - The age of the pet in hours (can be fractional)
    #[allow(dead_code)]
    pub fn age_in_hours(&self) -> f64 {
        let now = Utc::now();
        let duration = now.signed_duration_since(self.birth_time);
        duration.num_milliseconds() as f64 / (1000.0 * 60.0 * 60.0)
    }

    /// Calculates how long the pet has been sleeping in hours
    /// Returns 0.0 if the pet is not currently sleeping
    #[allow(dead_code)]
    pub fn sleep_duration_hours(&self) -> f64 {
        match (self.is_sleeping, self.sleep_start_time) {
            (true, Some(start_time)) => {
                let now = Utc::now();
                let duration = now.signed_duration_since(start_time);
                duration.num_milliseconds() as f64 / (1000.0 * 60.0 * 60.0)
            },
            _ => 0.0,
        }
    }

    /// Checks if the pet has slept for the minimum duration (1 hour)
    /// Returns false if not sleeping or hasn't slept long enough
    #[allow(dead_code)]
    pub fn has_slept_minimum_duration(&self) -> bool {
        self.sleep_duration_hours() >= 1.0
    }

    /// Checks if the pet should automatically wake up (after 8 hours of sleep)
    #[allow(dead_code)]
    pub fn should_auto_wake(&self) -> bool {
        self.sleep_duration_hours() >= 8.0
    }

    /// Puts the pet to sleep, setting sleep state and start time
    #[allow(dead_code)]
    pub fn start_sleep(&mut self) {
        self.is_sleeping = true;
        self.sleep_start_time = Some(Utc::now());
    }

    /// Wakes the pet up, clearing sleep state and start time
    #[allow(dead_code)]
    pub fn wake_up(&mut self) {
        self.is_sleeping = false;
        self.sleep_start_time = None;
    }

    /// Processes energy restoration during sleep
    /// Restores energy at a rate of 20 points per hour of sleep
    #[allow(dead_code)]
    pub fn restore_energy_during_sleep(&mut self, hours_elapsed: f64) {
        if self.is_sleeping && hours_elapsed > 0.0 {
            let energy_restore_rate = 20.0; // Points per hour
            let energy_to_restore = (hours_elapsed * energy_restore_rate) as i16;
            let new_energy = self.energy as i16 + energy_to_restore;
            self.energy = Self::clamp_stat(new_energy);
        }
    }

    /// Updates the pet with time-based stat decay and handles state transitions
    ///
    /// This is the main update method that should be called regularly to:
    /// 1. Check if pet is already dead - if so, block further updates
    /// 2. Apply stat decay based on elapsed time (if not dead)
    /// 3. Handle any state transitions based on current stat values
    /// 4. Update the last_updated timestamp
    /// 5. Return the current pet state after updates
    ///
    /// # Arguments
    /// * `hours_elapsed` - Number of hours that have passed since last update
    ///
    /// # Returns
    /// * `PetState` - The current state of the pet after applying updates
    #[allow(dead_code)]
    pub fn update(&mut self, hours_elapsed: f64) -> PetState {
        // Check if pet is already dead - if so, block further updates
        if self.health == 0 {
            return PetState::Dead;
        }

        // Handle sleep mechanics if pet is sleeping
        if self.is_sleeping {
            // Restore energy during sleep
            self.restore_energy_during_sleep(hours_elapsed);

            // Check if pet should automatically wake up after 8 hours
            if self.should_auto_wake() {
                self.wake_up();
            }
        }

        // Apply time-based stat decay only if pet is not dead and not sleeping
        // Sleeping pets should not decay stats (except energy restoration)
        if !self.is_sleeping {
            self.decay_stats(hours_elapsed);
        }

        // Update the timestamp to current time
        self.update_timestamp();

        // Calculate and return current state based on updated stats
        self.calculate_state()
    }

    /// Updates the pet based on offline time since last update
    ///
    /// This method automatically calculates the elapsed time since the pet was
    /// last updated and applies appropriate decay. It's useful for handling
    /// offline time when loading a pet from save data.
    #[allow(dead_code)]
    pub fn update_from_offline_time(&mut self) -> PetState {
        let hours_elapsed = self.hours_since_last_update();
        self.update(hours_elapsed)
    }

    /// Executes a player action on the pet using the default cooldown configuration
    ///
    /// This is a convenience method that uses the pet's integrated action cooldown system
    /// to execute actions. It validates the action, checks cooldowns, executes the action
    /// if valid, and updates cooldown timers automatically.
    ///
    /// # Arguments
    /// * `action` - The PlayerAction to execute (Feed, Play, Train, Clean, Sleep)
    ///
    /// # Returns
    /// * `Result<(), String>` - Ok(()) if action executed successfully, Err with message if failed
    #[allow(dead_code)]
    pub fn execute_action(&mut self, action: PlayerAction) -> Result<(), String> {
        // Use a temporary variable to avoid borrowing issues
        let result = match action {
            PlayerAction::Feed => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_feed_action(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Play => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_play_action(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Train => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_train_action(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Clean => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_clean_action(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Sleep => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_sleep_action(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
        };
        result
    }

    /// Executes a player action on the pet with detailed result information
    ///
    /// This method provides detailed feedback about the action execution, including
    /// specific stat changes, success/failure status, and descriptive messages.
    ///
    /// # Arguments
    /// * `action` - The PlayerAction to execute (Feed, Play, Train, Clean, Sleep)
    ///
    /// # Returns
    /// * `DetailedActionResult` - Detailed result with stat changes and status information
    #[allow(dead_code)]
    pub fn execute_action_detailed(&mut self, action: PlayerAction) -> DetailedActionResult {
        // Use std::mem::take to temporarily move cooldowns out of self
        let result = match action {
            PlayerAction::Feed => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_feed_action_detailed(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Play => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_play_action_detailed(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Train => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_train_action_detailed(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Clean => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_clean_action_detailed(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
            PlayerAction::Sleep => {
                let mut cooldowns = std::mem::take(&mut self.action_cooldowns);
                let result = execute_sleep_action_detailed(self, &mut cooldowns);
                self.action_cooldowns = cooldowns;
                result
            },
        };
        result
    }

    /// Validates whether a specific action can be performed on the pet
    ///
    /// Checks if the action is valid based on the pet's current state, stats, and conditions.
    /// Does not check cooldowns - use can_execute_action() to include cooldown validation.
    ///
    /// # Arguments
    /// * `action` - The PlayerAction to validate
    ///
    /// # Returns
    /// * `ActionValidationResult` - Valid or Invalid with error message
    #[allow(dead_code)]
    pub fn validate_action(&self, action: PlayerAction) -> ActionValidationResult {
        validate_action(action, self)
    }

    /// Checks if a specific action can be executed (includes cooldown validation)
    ///
    /// Combines action validation with cooldown checking to determine if an action
    /// can be executed right now.
    ///
    /// # Arguments
    /// * `action` - The PlayerAction to check
    ///
    /// # Returns
    /// * `bool` - true if action can be executed, false otherwise
    #[allow(dead_code)]
    pub fn can_execute_action(&self, action: PlayerAction) -> bool {
        let config = ActionCooldownConfig::default();
        self.validate_action(action).is_valid() &&
        !self.action_cooldowns.is_on_cooldown(action, config.get_cooldown_minutes(action))
    }

    /// Gets comprehensive information about a specific action's availability and status
    ///
    /// Provides detailed information about an action including validation status,
    /// cooldown information, and descriptive text.
    ///
    /// # Arguments
    /// * `action` - The PlayerAction to get information about
    ///
    /// # Returns
    /// * `ActionInfo` - Comprehensive action information structure
    #[allow(dead_code)]
    pub fn get_action_info(&self, action: PlayerAction) -> ActionInfo {
        let config = ActionCooldownConfig::default();
        get_action_info(action, self, &self.action_cooldowns, &config)
    }

    /// Gets comprehensive information about all available actions
    ///
    /// Returns a vector of ActionInfo for all player actions, providing a complete
    /// overview of what actions are available and their current status.
    ///
    /// # Returns
    /// * `Vec<ActionInfo>` - Information about all player actions
    #[allow(dead_code)]
    pub fn get_all_action_info(&self) -> Vec<ActionInfo> {
        let config = ActionCooldownConfig::default();
        get_all_action_info(self, &self.action_cooldowns, &config)
    }

}

/// Represents the different emotional and physical states a pet can be in
/// Based on the pet's current stat values
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PetState {
    /// Pet is content and well-cared for
    Happy,
    /// Pet is unhappy due to neglect or low stats
    Sad,
    /// Pet is ill and needs care
    Sick,
    /// Pet is resting and cannot perform actions
    Sleeping,
    /// Pet has died (health reached 0)
    Dead,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a Pet with fixed timestamp for testing
    fn create_test_pet(happiness: u8, health: u8, hunger: u8, energy: u8, cleanliness: u8) -> Pet {
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        Pet {
            happiness,
            health,
            hunger,
            energy,
            cleanliness,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(), // Egg
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        }
    }

    #[test]
    fn test_pet_new_constructor() {
        let pet = Pet::new();

        // Verify all stats are initialized to 50 (balanced starting values)
        assert_eq!(pet.happiness, 50);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 50);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 50);
    }

    #[test]
    fn test_pet_new_creates_multiple_instances() {
        // Test that Pet::new() can create multiple independent instances
        let pet1 = Pet::new();
        let pet2 = Pet::new();

        // Both pets should have the same default values
        assert_eq!(pet1.happiness, pet2.happiness);
        assert_eq!(pet1.health, pet2.health);
        assert_eq!(pet1.hunger, pet2.hunger);
        assert_eq!(pet1.energy, pet2.energy);
        assert_eq!(pet1.cleanliness, pet2.cleanliness);

        // Verify they both have the expected default values of 50
        assert_eq!(pet1.happiness, 50);
        assert_eq!(pet2.happiness, 50);
    }

    #[test]
    fn test_pet_struct_creation() {
        let pet = create_test_pet(75, 100, 30, 60, 80);

        assert_eq!(pet.happiness, 75);
        assert_eq!(pet.health, 100);
        assert_eq!(pet.hunger, 30);
        assert_eq!(pet.energy, 60);
        assert_eq!(pet.cleanliness, 80);
    }

    #[test]
    fn test_pet_struct_with_boundary_values() {
        let pet_min = create_test_pet(0, 0, 0, 0, 0);
        let pet_max = create_test_pet(100, 100, 100, 100, 100);

        // Test minimum values
        assert_eq!(pet_min.happiness, 0);
        assert_eq!(pet_min.health, 0);
        assert_eq!(pet_min.hunger, 0);
        assert_eq!(pet_min.energy, 0);
        assert_eq!(pet_min.cleanliness, 0);

        // Test maximum values
        assert_eq!(pet_max.happiness, 100);
        assert_eq!(pet_max.health, 100);
        assert_eq!(pet_max.hunger, 100);
        assert_eq!(pet_max.energy, 100);
        assert_eq!(pet_max.cleanliness, 100);
    }

    #[test]
    fn test_pet_state_enum_variants() {
        // Test all PetState variants exist and can be created
        let happy_state = PetState::Happy;
        let sad_state = PetState::Sad;
        let sick_state = PetState::Sick;
        let sleeping_state = PetState::Sleeping;
        let dead_state = PetState::Dead;

        // Verify each variant can be matched
        match happy_state {
            PetState::Happy => assert!(true),
            _ => panic!("Happy state should match Happy variant"),
        }

        match sad_state {
            PetState::Sad => assert!(true),
            _ => panic!("Sad state should match Sad variant"),
        }

        match sick_state {
            PetState::Sick => assert!(true),
            _ => panic!("Sick state should match Sick variant"),
        }

        match sleeping_state {
            PetState::Sleeping => assert!(true),
            _ => panic!("Sleeping state should match Sleeping variant"),
        }

        match dead_state {
            PetState::Dead => assert!(true),
            _ => panic!("Dead state should match Dead variant"),
        }
    }

    #[test]
    fn test_pet_state_equality() {
        assert_eq!(PetState::Happy, PetState::Happy);
        assert_eq!(PetState::Sad, PetState::Sad);
        assert_eq!(PetState::Sick, PetState::Sick);
        assert_eq!(PetState::Sleeping, PetState::Sleeping);
        assert_eq!(PetState::Dead, PetState::Dead);

        // Test inequality
        assert_ne!(PetState::Happy, PetState::Sad);
        assert_ne!(PetState::Sick, PetState::Dead);
    }

    #[test]
    fn test_pet_state_debug_formatting() {
        // Test that PetState can be formatted for debugging
        let states = vec![
            PetState::Happy,
            PetState::Sad,
            PetState::Sick,
            PetState::Sleeping,
            PetState::Dead,
        ];

        for state in states {
            let debug_string = format!("{:?}", state);
            assert!(!debug_string.is_empty(), "Debug format should not be empty");
        }
    }

    #[test]
    fn test_pet_state_clone() {
        let original = PetState::Happy;
        let cloned = original.clone();
        assert_eq!(original, cloned);

        let original_dead = PetState::Dead;
        let cloned_dead = original_dead.clone();
        assert_eq!(original_dead, cloned_dead);
    }

    // Tests for stat bounds validation (Task 4)

    #[test]
    fn test_clamp_stat_within_bounds() {
        // Test values within the valid range (0-100) remain unchanged
        assert_eq!(Pet::clamp_stat(0), 0);
        assert_eq!(Pet::clamp_stat(50), 50);
        assert_eq!(Pet::clamp_stat(100), 100);
    }

    #[test]
    fn test_clamp_stat_below_bounds() {
        // Test values below 0 are clamped to 0
        assert_eq!(Pet::clamp_stat(-1), 0);
        assert_eq!(Pet::clamp_stat(-10), 0);
        assert_eq!(Pet::clamp_stat(-100), 0);
    }

    #[test]
    fn test_clamp_stat_above_bounds() {
        // Test values above 100 are clamped to 100
        assert_eq!(Pet::clamp_stat(101), 100);
        assert_eq!(Pet::clamp_stat(150), 100);
        assert_eq!(Pet::clamp_stat(1000), 100);
    }

    #[test]
    fn test_set_happiness_within_bounds() {
        let mut pet = Pet::new();
        pet.set_happiness(75);
        assert_eq!(pet.happiness, 75);
    }

    #[test]
    fn test_set_happiness_below_bounds() {
        let mut pet = Pet::new();
        pet.set_happiness(-10);
        assert_eq!(pet.happiness, 0);
    }

    #[test]
    fn test_set_happiness_above_bounds() {
        let mut pet = Pet::new();
        pet.set_happiness(150);
        assert_eq!(pet.happiness, 100);
    }

    #[test]
    fn test_set_health_within_bounds() {
        let mut pet = Pet::new();
        pet.set_health(80);
        assert_eq!(pet.health, 80);
    }

    #[test]
    fn test_set_health_below_bounds() {
        let mut pet = Pet::new();
        pet.set_health(-5);
        assert_eq!(pet.health, 0);
    }

    #[test]
    fn test_set_health_above_bounds() {
        let mut pet = Pet::new();
        pet.set_health(120);
        assert_eq!(pet.health, 100);
    }

    #[test]
    fn test_set_hunger_within_bounds() {
        let mut pet = Pet::new();
        pet.set_hunger(25);
        assert_eq!(pet.hunger, 25);
    }

    #[test]
    fn test_set_hunger_below_bounds() {
        let mut pet = Pet::new();
        pet.set_hunger(-20);
        assert_eq!(pet.hunger, 0);
    }

    #[test]
    fn test_set_hunger_above_bounds() {
        let mut pet = Pet::new();
        pet.set_hunger(110);
        assert_eq!(pet.hunger, 100);
    }

    #[test]
    fn test_set_energy_within_bounds() {
        let mut pet = Pet::new();
        pet.set_energy(90);
        assert_eq!(pet.energy, 90);
    }

    #[test]
    fn test_set_energy_below_bounds() {
        let mut pet = Pet::new();
        pet.set_energy(-15);
        assert_eq!(pet.energy, 0);
    }

    #[test]
    fn test_set_energy_above_bounds() {
        let mut pet = Pet::new();
        pet.set_energy(200);
        assert_eq!(pet.energy, 100);
    }

    #[test]
    fn test_set_cleanliness_within_bounds() {
        let mut pet = Pet::new();
        pet.set_cleanliness(60);
        assert_eq!(pet.cleanliness, 60);
    }

    #[test]
    fn test_set_cleanliness_below_bounds() {
        let mut pet = Pet::new();
        pet.set_cleanliness(-30);
        assert_eq!(pet.cleanliness, 0);
    }

    #[test]
    fn test_set_cleanliness_above_bounds() {
        let mut pet = Pet::new();
        pet.set_cleanliness(300);
        assert_eq!(pet.cleanliness, 100);
    }

    #[test]
    fn test_adjust_happiness_positive() {
        let mut pet = Pet::new();  // starts with happiness = 50
        pet.adjust_happiness(25);
        assert_eq!(pet.happiness, 75);
    }

    #[test]
    fn test_adjust_happiness_negative() {
        let mut pet = Pet::new();  // starts with happiness = 50
        pet.adjust_happiness(-20);
        assert_eq!(pet.happiness, 30);
    }

    #[test]
    fn test_adjust_happiness_overflow_positive() {
        let mut pet = Pet::new();  // starts with happiness = 50
        pet.adjust_happiness(60);  // 50 + 60 = 110, should clamp to 100
        assert_eq!(pet.happiness, 100);
    }

    #[test]
    fn test_adjust_happiness_overflow_negative() {
        let mut pet = Pet::new();  // starts with happiness = 50
        pet.adjust_happiness(-60);  // 50 - 60 = -10, should clamp to 0
        assert_eq!(pet.happiness, 0);
    }

    #[test]
    fn test_adjust_health_positive() {
        let mut pet = Pet::new();  // starts with health = 50
        pet.adjust_health(30);
        assert_eq!(pet.health, 80);
    }

    #[test]
    fn test_adjust_health_negative() {
        let mut pet = Pet::new();  // starts with health = 50
        pet.adjust_health(-10);
        assert_eq!(pet.health, 40);
    }

    #[test]
    fn test_adjust_health_overflow_positive() {
        let mut pet = Pet::new();  // starts with health = 50
        pet.adjust_health(70);  // 50 + 70 = 120, should clamp to 100
        assert_eq!(pet.health, 100);
    }

    #[test]
    fn test_adjust_health_overflow_negative() {
        let mut pet = Pet::new();  // starts with health = 50
        pet.adjust_health(-70);  // 50 - 70 = -20, should clamp to 0
        assert_eq!(pet.health, 0);
    }

    #[test]
    fn test_adjust_hunger_positive() {
        let mut pet = Pet::new();  // starts with hunger = 50
        pet.adjust_hunger(40);
        assert_eq!(pet.hunger, 90);
    }

    #[test]
    fn test_adjust_hunger_negative() {
        let mut pet = Pet::new();  // starts with hunger = 50
        pet.adjust_hunger(-25);
        assert_eq!(pet.hunger, 25);
    }

    #[test]
    fn test_adjust_energy_positive() {
        let mut pet = Pet::new();  // starts with energy = 50
        pet.adjust_energy(35);
        assert_eq!(pet.energy, 85);
    }

    #[test]
    fn test_adjust_energy_negative() {
        let mut pet = Pet::new();  // starts with energy = 50
        pet.adjust_energy(-15);
        assert_eq!(pet.energy, 35);
    }

    #[test]
    fn test_adjust_cleanliness_positive() {
        let mut pet = Pet::new();  // starts with cleanliness = 50
        pet.adjust_cleanliness(20);
        assert_eq!(pet.cleanliness, 70);
    }

    #[test]
    fn test_adjust_cleanliness_negative() {
        let mut pet = Pet::new();  // starts with cleanliness = 50
        pet.adjust_cleanliness(-30);
        assert_eq!(pet.cleanliness, 20);
    }

    #[test]
    fn test_all_stats_bounds_validation() {
        let mut pet = Pet::new();

        // Test setting all stats to boundary values
        pet.set_happiness(-50);
        pet.set_health(150);
        pet.set_hunger(-100);
        pet.set_energy(200);
        pet.set_cleanliness(-1);

        assert_eq!(pet.happiness, 0);   // clamped from -50
        assert_eq!(pet.health, 100);    // clamped from 150
        assert_eq!(pet.hunger, 0);      // clamped from -100
        assert_eq!(pet.energy, 100);    // clamped from 200
        assert_eq!(pet.cleanliness, 0); // clamped from -1
    }

    #[test]
    fn test_multiple_adjustments_with_bounds() {
        let mut pet = Pet::new();  // all stats start at 50

        // Make multiple adjustments that would overflow/underflow
        pet.adjust_happiness(30);   // 50 + 30 = 80
        pet.adjust_happiness(30);   // 80 + 30 = 110 -> clamped to 100
        pet.adjust_happiness(-150); // 100 - 150 = -50 -> clamped to 0

        assert_eq!(pet.happiness, 0);

        // Test another stat with similar pattern
        pet.adjust_energy(-30);     // 50 - 30 = 20
        pet.adjust_energy(-30);     // 20 - 30 = -10 -> clamped to 0
        pet.adjust_energy(200);     // 0 + 200 = 200 -> clamped to 100

        assert_eq!(pet.energy, 100);
    }

    // Tests for stat decay calculation logic (Task 5)

    #[test]
    fn test_decay_stats_no_time_elapsed() {
        let mut pet = Pet::new(); // all stats start at 50

        // No decay should occur with zero elapsed time
        pet.decay_stats(0.0);

        assert_eq!(pet.happiness, 50);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 50);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 50);
    }

    #[test]
    fn test_decay_stats_negative_time() {
        let mut pet = Pet::new(); // all stats start at 50

        // No decay should occur with negative elapsed time
        pet.decay_stats(-1.0);

        assert_eq!(pet.happiness, 50);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 50);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 50);
    }

    #[test]
    fn test_decay_stats_one_hour() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply decay for 1 hour
        pet.decay_stats(1.0);

        // Expected values based on decay rates (floor):
        // happiness: 50 - floor(2.0 * 1.0) = 50 - 2 = 48
        // health: 50 - floor(1.0 * 1.0) = 50 - 1 = 49
        // hunger: 50 - floor(3.0 * 1.0) = 50 - 3 = 47
        // energy: 50 - floor(1.5 * 1.0) = 50 - 1 = 49
        // cleanliness: 50 - floor(2.5 * 1.0) = 50 - 2 = 48
        assert_eq!(pet.happiness, 48);
        assert_eq!(pet.health, 49);
        assert_eq!(pet.hunger, 47);
        assert_eq!(pet.energy, 49);
        assert_eq!(pet.cleanliness, 48);
    }

    #[test]
    fn test_decay_stats_multiple_hours() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply decay for 5 hours
        pet.decay_stats(5.0);

        // Expected values based on decay rates (floor):
        // happiness: 50 - floor(2.0 * 5.0) = 50 - 10 = 40
        // health: 50 - floor(1.0 * 5.0) = 50 - 5 = 45
        // hunger: 50 - floor(3.0 * 5.0) = 50 - 15 = 35
        // energy: 50 - floor(1.5 * 5.0) = 50 - 7 = 43
        // cleanliness: 50 - floor(2.5 * 5.0) = 50 - 12 = 38
        assert_eq!(pet.happiness, 40);
        assert_eq!(pet.health, 45);
        assert_eq!(pet.hunger, 35);
        assert_eq!(pet.energy, 43);
        assert_eq!(pet.cleanliness, 38);
    }

    #[test]
    fn test_decay_stats_fractional_hours() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply decay for 0.5 hours (30 minutes)
        pet.decay_stats(0.5);

        // Expected values based on decay rates (floor):
        // happiness: 50 - floor(2.0 * 0.5) = 50 - 1 = 49
        // health: 50 - floor(1.0 * 0.5) = 50 - 0 = 50
        // hunger: 50 - floor(3.0 * 0.5) = 50 - 1 = 49
        // energy: 50 - floor(1.5 * 0.5) = 50 - 0 = 50
        // cleanliness: 50 - floor(2.5 * 0.5) = 50 - 1 = 49
        assert_eq!(pet.happiness, 49);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 49);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 49);
    }

    #[test]
    fn test_decay_stats_bounds_enforcement() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply massive decay that would underflow stats
        pet.decay_stats(100.0); // 100 hours should bring all stats to 0

        // All stats should be clamped to 0 (minimum bound)
        assert_eq!(pet.happiness, 0);
        assert_eq!(pet.health, 0);
        assert_eq!(pet.hunger, 0);
        assert_eq!(pet.energy, 0);
        assert_eq!(pet.cleanliness, 0);
    }

    #[test]
    fn test_decay_stats_from_high_values() {
        // Create pet with high stats
        let mut pet = create_test_pet(100, 100, 100, 100, 100);

        // Apply decay for 10 hours
        pet.decay_stats(10.0);

        // Expected values based on decay rates (floor):
        // happiness: 100 - floor(2.0 * 10.0) = 100 - 20 = 80
        // health: 100 - floor(1.0 * 10.0) = 100 - 10 = 90
        // hunger: 100 - floor(3.0 * 10.0) = 100 - 30 = 70
        // energy: 100 - floor(1.5 * 10.0) = 100 - 15 = 85
        // cleanliness: 100 - floor(2.5 * 10.0) = 100 - 25 = 75
        assert_eq!(pet.happiness, 80);
        assert_eq!(pet.health, 90);
        assert_eq!(pet.hunger, 70);
        assert_eq!(pet.energy, 85);
        assert_eq!(pet.cleanliness, 75);
    }

    #[test]
    fn test_decay_stats_from_low_values() {
        // Create pet with low stats
        let mut pet = create_test_pet(5, 3, 8, 10, 6);

        // Apply decay for 2 hours
        pet.decay_stats(2.0);

        // Expected values (all should hit minimum bound of 0):
        // happiness: 5 - (2 * 2) = 1
        // health: 3 - (1 * 2) = 1
        // hunger: 8 - (3 * 2) = 2
        // energy: 10 - (1.5 * 2) = 7
        // cleanliness: 6 - (2.5 * 2) = 1
        assert_eq!(pet.happiness, 1);
        assert_eq!(pet.health, 1);
        assert_eq!(pet.hunger, 2);
        assert_eq!(pet.energy, 7);
        assert_eq!(pet.cleanliness, 1);
    }

    #[test]
    fn test_decay_stats_multiple_applications() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply decay in multiple steps
        pet.decay_stats(2.0);  // First 2 hours
        pet.decay_stats(3.0);  // Another 3 hours (total 5 hours)

        // Should be equivalent to applying decay for 5 hours total
        // Expected values (floor):
        // happiness: 50 - floor(2.0 * 2.0) - floor(2.0 * 3.0) = 50 - 4 - 6 = 40
        // health: 50 - floor(1.0 * 2.0) - floor(1.0 * 3.0) = 50 - 2 - 3 = 45
        // hunger: 50 - floor(3.0 * 2.0) - floor(3.0 * 3.0) = 50 - 6 - 9 = 35
        // energy: 50 - floor(1.5 * 2.0) - floor(1.5 * 3.0) = 50 - 3 - 4 = 43
        // cleanliness: 50 - floor(2.5 * 2.0) - floor(2.5 * 3.0) = 50 - 5 - 7 = 38
        assert_eq!(pet.happiness, 40);
        assert_eq!(pet.health, 45);
        assert_eq!(pet.hunger, 35);
        assert_eq!(pet.energy, 43);
        assert_eq!(pet.cleanliness, 38);
    }

    #[test]
    fn test_decay_stats_very_small_duration() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply decay for a very small duration
        pet.decay_stats(0.01); // 0.01 hours (36 seconds)

        // With such a small duration, most decay values will round down to 0
        // Only hunger might decay by 1 point: 3 * 0.01 = 0.03 -> 0 when cast to i16
        // All stats should remain at 50 due to rounding
        assert_eq!(pet.happiness, 50);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 50);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 50);
    }

    // Tests for PetState calculation from stats (Task 6)

    #[test]
    fn test_calculate_state_dead() {
        // Pet with health = 0 should be Dead regardless of other stats
        let pet = create_test_pet(100, 0, 100, 100, 100);

        assert_eq!(pet.calculate_state(), PetState::Dead);
    }

    #[test]
    fn test_calculate_state_dead_with_all_zero_stats() {
        // Pet with all stats at 0 should be Dead
        let pet = create_test_pet(0, 0, 0, 0, 0);

        assert_eq!(pet.calculate_state(), PetState::Dead);
    }

    #[test]
    fn test_calculate_state_sick_low_health() {
        // Pet with very low health (≤20) should be Sick
        let pet = create_test_pet(80, 20, 70, 60, 50);

        assert_eq!(pet.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_sick_very_low_health() {
        // Pet with health below 20 should be Sick
        let pet = create_test_pet(90, 15, 80, 70, 60);

        assert_eq!(pet.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_sick_multiple_critical_stats() {
        // Pet with 2+ critically low stats (≤10) should be Sick
        let pet = create_test_pet(5, 30, 8, 40, 50);

        assert_eq!(pet.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_sick_three_critical_stats() {
        // Pet with 3 critically low stats should be Sick
        let pet = create_test_pet(10, 25, 5, 8, 60);

        assert_eq!(pet.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_sad_low_happiness() {
        // Pet with low happiness (≤30) should be Sad
        let pet = create_test_pet(30, 50, 60, 70, 80);

        assert_eq!(pet.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_calculate_state_sad_very_low_happiness() {
        // Pet with happiness below 30 should be Sad
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet = Pet {
            happiness: 25,  // Sad condition - below threshold
            health: 70,
            hunger: 60,
            energy: 50,
            cleanliness: 80,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        assert_eq!(pet.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_calculate_state_sad_multiple_low_stats() {
        // Pet with 3+ low stats (≤40) should be Sad
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet = Pet {
            happiness: 50,  // Not low
            health: 40,     // Low
            hunger: 35,     // Low
            energy: 30,     // Low
            cleanliness: 60, // Not low
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        assert_eq!(pet.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_calculate_state_sad_all_stats_low() {
        // Pet with all stats low should be Sad
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet = Pet {
            happiness: 40,  // Low
            health: 35,     // Low
            hunger: 30,     // Low
            energy: 25,     // Low
            cleanliness: 40, // Low
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        assert_eq!(pet.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_calculate_state_happy_default() {
        // Pet with default balanced stats should be Happy
        let pet = Pet::new(); // All stats at 50

        assert_eq!(pet.calculate_state(), PetState::Happy);
    }

    #[test]
    fn test_calculate_state_happy_good_stats() {
        // Pet with good stats should be Happy
        let pet = create_test_pet(80, 70, 60, 75, 65);

        assert_eq!(pet.calculate_state(), PetState::Happy);
    }

    #[test]
    fn test_calculate_state_happy_perfect_stats() {
        // Pet with perfect stats should be Happy
        let pet = create_test_pet(100, 100, 100, 100, 100);

        assert_eq!(pet.calculate_state(), PetState::Happy);
    }

    #[test]
    fn test_calculate_state_happy_mixed_stats() {
        // Pet with mixed stats that don't trigger other conditions should be Happy
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet = Pet {
            happiness: 45,  // Above sad threshold
            health: 50,     // Above sick threshold
            hunger: 60,     // Good
            energy: 30,     // Low but only 2 low stats total
            cleanliness: 70, // Good
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        assert_eq!(pet.calculate_state(), PetState::Happy);
    }

    #[test]
    fn test_calculate_state_boundary_conditions() {
        // Test boundary conditions for state transitions

        // Health at 21 should not be sick (needs ≤20)
        let pet_not_sick = create_test_pet(50, 21, 50, 50, 50);
        assert_ne!(pet_not_sick.calculate_state(), PetState::Sick);

        // Happiness at 31 should not be sad (needs ≤30)
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_not_sad = Pet {
            happiness: 31,  // Just above sad threshold
            health: 50,
            hunger: 50,
            energy: 50,
            cleanliness: 50,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        assert_ne!(pet_not_sad.calculate_state(), PetState::Sad);

        // Only 1 critical stat should not be sick (needs ≥2)
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_one_critical = Pet {
            happiness: 5,   // Critical
            health: 50,
            hunger: 50,
            energy: 50,
            cleanliness: 50,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        assert_ne!(pet_one_critical.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_priority_order() {
        // Test that Dead has highest priority
        let dead_but_otherwise_good = create_test_pet(100, 0, 100, 100, 100);
        assert_eq!(dead_but_otherwise_good.calculate_state(), PetState::Dead);

        // Test that Sick has priority over Sad
        let sick_and_sad = create_test_pet(25, 15, 50, 50, 50);
        assert_eq!(sick_and_sad.calculate_state(), PetState::Sick);
    }

    #[test]
    fn test_calculate_state_edge_cases() {
        // Test edge cases with stats at exact thresholds

        // Exactly at critical threshold (10) - should count as critical
        let at_critical_threshold = create_test_pet(10, 50, 10, 50, 50);
        assert_eq!(at_critical_threshold.calculate_state(), PetState::Sick);

        // Exactly at low threshold (40) - should count as low
        let at_low_threshold = create_test_pet(50, 40, 40, 40, 50);
        assert_eq!(at_low_threshold.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_update_handles_state_transition_to_sad() {
        let mut pet = create_test_pet(35, 50, 45, 48, 40);

        // Update with enough time to push happiness below sad threshold
        let updated_state = pet.update(3.0); // 3 hours: happiness 35 - 6 = 29

        // Verify happiness dropped below 30 (sad threshold)
        assert_eq!(pet.happiness, 29);

        // Should transition to Sad state
        assert_eq!(updated_state, PetState::Sad);
    }

    #[test]
    fn test_update_handles_state_transition_to_sick() {
        let mut pet = create_test_pet(25, 25, 30, 35, 20);

        // Update with enough time to push health below sick threshold
        let updated_state = pet.update(10.0); // 10 hours: health 25 - 10 = 15

        // Verify health dropped below 20 (sick threshold)
        assert_eq!(pet.health, 15);

        // Should transition to Sick state
        assert_eq!(updated_state, PetState::Sick);
    }

    #[test]
    fn test_update_handles_state_transition_to_dead() {
        let mut pet = create_test_pet(10, 5, 15, 20, 10);

        // Update with enough time to drop health to 0
        let updated_state = pet.update(10.0); // 10 hours: health 5 - 10 = 0 (clamped)

        // Verify health reached 0
        assert_eq!(pet.health, 0);

        // Should transition to Dead state
        assert_eq!(updated_state, PetState::Dead);
    }

    #[test]
    fn test_update_multiple_applications() {
        let mut pet = Pet::new(); // all stats start at 50

        // Apply multiple updates
        let state1 = pet.update(2.0);  // 2 hours
        let state2 = pet.update(3.0);  // another 3 hours (5 total)

        // Should be equivalent to applying 5 hours of decay total
        // happiness: 50 - 4 - 6 = 40
        // health: 50 - 2 - 3 = 45
        // hunger: 50 - 6 - 9 = 35
        // energy: 50 - 3 - 4 = 43
        // cleanliness: 50 - 5 - 7 = 38
        assert_eq!(pet.happiness, 40);
        assert_eq!(pet.health, 45);
        assert_eq!(pet.hunger, 35);
        assert_eq!(pet.energy, 43);
        assert_eq!(pet.cleanliness, 38);

        // First state should be Happy (stats not critically low yet)
        assert_eq!(state1, PetState::Happy);
        // Second state should be Sad (3 stats ≤40: happiness, hunger, cleanliness)
        assert_eq!(state2, PetState::Sad);
    }

    #[test]
    fn test_update_with_fractional_hours() {
        let mut pet = Pet::new(); // all stats start at 50

        // Update with fractional hours
        let updated_state = pet.update(1.5);

        // Expected decay (floored):
        // happiness: 50 - floor(2.0 * 1.5) = 50 - 3 = 47
        // health: 50 - floor(1.0 * 1.5) = 50 - 1 = 49
        // hunger: 50 - floor(3.0 * 1.5) = 50 - 4 = 46
        // energy: 50 - floor(1.5 * 1.5) = 50 - 2 = 48
        // cleanliness: 50 - floor(2.5 * 1.5) = 50 - 3 = 47
        assert_eq!(pet.happiness, 47);
        assert_eq!(pet.health, 49);
        assert_eq!(pet.hunger, 46);
        assert_eq!(pet.energy, 48);
        assert_eq!(pet.cleanliness, 47);

        assert_eq!(updated_state, PetState::Happy);
    }

    #[test]
    fn test_update_state_consistency() {
        let mut pet = Pet::new();

        // Update and verify state matches calculate_state()
        let update_state = pet.update(2.0);
        let calculated_state = pet.calculate_state();

        assert_eq!(update_state, calculated_state);
    }

    #[test]
    fn test_update_bounds_enforcement() {
        let mut pet = create_test_pet(5, 3, 8, 10, 6);

        // Apply massive decay
        let updated_state = pet.update(50.0);

        // All stats should be clamped to 0
        assert_eq!(pet.happiness, 0);
        assert_eq!(pet.health, 0);
        assert_eq!(pet.hunger, 0);
        assert_eq!(pet.energy, 0);
        assert_eq!(pet.cleanliness, 0);

        // Should be Dead (health = 0)
        assert_eq!(updated_state, PetState::Dead);
    }

    #[test]
    fn test_update_state_priority_handling() {
        // Test that update properly handles state priority (Dead > Sick > Sad > Happy)
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let mut pet = Pet {
            happiness: 25,  // Would be sad
            health: 15,     // Would be sick
            hunger: 5,      // Critical
            energy: 5,      // Critical (2 critical stats would be sick)
            cleanliness: 30,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        let updated_state = pet.update(0.5); // Small decay

        // After small decay, health should still be sick level, so should be Sick
        // (Sick has priority over Sad)
        assert_eq!(updated_state, PetState::Sick);

        // Now apply enough decay to kill the pet
        let death_state = pet.update(20.0); // Massive decay

        assert_eq!(pet.health, 0); // Health should hit 0
        assert_eq!(death_state, PetState::Dead); // Dead has highest priority
    }

    #[test]
    fn test_update_preserves_stat_relationships() {
        let mut pet = Pet::new();

        // Apply moderate decay
        let _ = pet.update(4.0);

        // Verify relationships still hold (hunger decays fastest, health slowest)
        // Original: all 50
        // After 4 hours:
        // happiness: 50 - 8 = 42
        // health: 50 - 4 = 46 (slowest decay)
        // hunger: 50 - 12 = 38 (fastest decay)
        // energy: 50 - 6 = 44
        // cleanliness: 50 - 10 = 40

        assert!(pet.hunger < pet.cleanliness); // Hunger decays faster than cleanliness
        assert!(pet.cleanliness < pet.happiness); // Cleanliness decays faster than happiness
        assert!(pet.happiness < pet.energy); // Happiness decays faster than energy
        assert!(pet.energy < pet.health); // Energy decays faster than health
    }

    // Tests for pet death mechanics (Task 8)

    #[test]
    fn test_pet_dies_when_health_reaches_zero() {
        let mut pet = create_test_pet(50, 5, 50, 50, 50);

        // Apply enough decay to kill the pet
        let final_state = pet.update(10.0); // 10 hours should drop health to 0

        // Verify pet is dead
        assert_eq!(pet.health, 0);
        assert_eq!(final_state, PetState::Dead);
        assert_eq!(pet.calculate_state(), PetState::Dead);
    }

    #[test]
    fn test_pet_dead_state_overrides_other_conditions() {
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let mut pet = Pet {
            happiness: 100, // Perfect happiness
            health: 0,      // Dead
            hunger: 100,    // Perfect hunger
            energy: 100,    // Perfect energy
            cleanliness: 100, // Perfect cleanliness
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        // Even with perfect other stats, dead should take priority
        assert_eq!(pet.calculate_state(), PetState::Dead);

        // Update should also return Dead
        let state = pet.update(0.0);
        assert_eq!(state, PetState::Dead);
    }

    #[test]
    fn test_pet_dies_from_extreme_decay() {
        let mut pet = Pet::new(); // All stats start at 50

        // Apply massive decay that will kill the pet
        let final_state = pet.update(100.0); // 100 hours of decay

        // Health should reach 0 and pet should be dead
        assert_eq!(pet.health, 0);
        assert_eq!(final_state, PetState::Dead);
    }

    #[test]
    fn test_pet_at_death_threshold() {
        let mut pet = create_test_pet(50, 1, 50, 50, 50);

        // Pet should not be dead yet
        assert_ne!(pet.calculate_state(), PetState::Dead);

        // Apply minimal decay to reach exactly 0 health
        let final_state = pet.update(1.0); // 1 hour: health 1 - 1 = 0

        // Now pet should be dead
        assert_eq!(pet.health, 0);
        assert_eq!(final_state, PetState::Dead);
    }

    #[test]
    fn test_dead_pet_state_is_permanent() {
        let mut pet = create_test_pet(0, 0, 0, 0, 0);

        // Verify pet is dead
        assert_eq!(pet.calculate_state(), PetState::Dead);

        // Apply updates multiple times
        let state1 = pet.update(1.0);
        let state2 = pet.update(5.0);
        let state3 = pet.update(0.5);

        // Pet should remain dead regardless of updates
        assert_eq!(state1, PetState::Dead);
        assert_eq!(state2, PetState::Dead);
        assert_eq!(state3, PetState::Dead);
        assert_eq!(pet.calculate_state(), PetState::Dead);

        // Health should remain at 0
        assert_eq!(pet.health, 0);
    }

    #[test]
    fn test_dying_process_state_transitions() {
        let mut pet = create_test_pet(30, 25, 30, 30, 30);

        // Initial state should be Sad (happiness ≤30)
        let initial_state = pet.update(0.0);
        assert_eq!(initial_state, PetState::Sad);

        // Apply moderate decay - should become Sick
        let sick_state = pet.update(5.0); // health: 25 - 5 = 20 (sick threshold)
        assert_eq!(sick_state, PetState::Sick);
        assert_eq!(pet.health, 20);

        // Apply more decay - should become Dead
        let dead_state = pet.update(25.0); // health: 20 - 25 = 0 (clamped)
        assert_eq!(dead_state, PetState::Dead);
        assert_eq!(pet.health, 0);
    }

    #[test]
    fn test_multiple_death_scenarios() {
        // Test different ways a pet can die

        // Scenario 1: Death from neglect (long time)
        let mut pet1 = Pet::new();
        let death_state1 = pet1.update(60.0); // 60 hours
        assert_eq!(pet1.health, 0);
        assert_eq!(death_state1, PetState::Dead);

        // Scenario 2: Death from already low health
        let mut pet2 = create_test_pet(80, 3, 80, 80, 80);
        let death_state2 = pet2.update(5.0); // 5 hours: 3 - 5 = 0 (clamped)
        assert_eq!(pet2.health, 0);
        assert_eq!(death_state2, PetState::Dead);

        // Scenario 3: Instant death (health already 0)
        let mut pet3 = create_test_pet(100, 0, 100, 100, 100);
        let death_state3 = pet3.update(0.0);
        assert_eq!(death_state3, PetState::Dead);
    }

    #[test]
    fn test_dead_pet_blocks_further_updates() {
        // Create a dead pet
        let mut pet = create_test_pet(50, 0, 70, 60, 80);

        // Verify pet is dead
        assert_eq!(pet.calculate_state(), PetState::Dead);

        // Store initial stat values (excluding health which is already 0)
        let initial_happiness = pet.happiness;
        let initial_hunger = pet.hunger;
        let initial_energy = pet.energy;
        let initial_cleanliness = pet.cleanliness;

        // Apply updates - these should be blocked since pet is dead
        let state1 = pet.update(5.0);
        let state2 = pet.update(10.0);

        // Verify stats haven't changed (updates were blocked)
        assert_eq!(pet.health, 0);
        assert_eq!(pet.happiness, initial_happiness);
        assert_eq!(pet.hunger, initial_hunger);
        assert_eq!(pet.energy, initial_energy);
        assert_eq!(pet.cleanliness, initial_cleanliness);

        // State should remain Dead
        assert_eq!(state1, PetState::Dead);
        assert_eq!(state2, PetState::Dead);
    }

    #[test]
    fn test_pet_becomes_dead_then_blocks_updates() {
        let mut pet = create_test_pet(40, 2, 30, 35, 25);

        // Apply update that kills the pet
        let death_state = pet.update(5.0); // health: 2 - 5 = 0 (clamped)
        assert_eq!(pet.health, 0);
        assert_eq!(death_state, PetState::Dead);

        // Store stat values after death (excluding health which is 0)
        let death_happiness = pet.happiness;
        let death_hunger = pet.hunger;
        let death_energy = pet.energy;
        let death_cleanliness = pet.cleanliness;

        // Apply more updates - should be blocked now that pet is dead
        let blocked_state1 = pet.update(3.0);
        let blocked_state2 = pet.update(7.0);

        // Stats should remain unchanged after death
        assert_eq!(pet.health, 0);
        assert_eq!(pet.happiness, death_happiness);
        assert_eq!(pet.hunger, death_hunger);
        assert_eq!(pet.energy, death_energy);
        assert_eq!(pet.cleanliness, death_cleanliness);

        // State should remain Dead
        assert_eq!(blocked_state1, PetState::Dead);
        assert_eq!(blocked_state2, PetState::Dead);
    }

    // Additional comprehensive edge case tests

    #[test]
    fn test_stat_adjustment_zero_delta() {
        let mut pet = Pet::new(); // all stats start at 50

        // Test zero adjustments for all stats
        pet.adjust_happiness(0);
        pet.adjust_health(0);
        pet.adjust_hunger(0);
        pet.adjust_energy(0);
        pet.adjust_cleanliness(0);

        // All stats should remain unchanged
        assert_eq!(pet.happiness, 50);
        assert_eq!(pet.health, 50);
        assert_eq!(pet.hunger, 50);
        assert_eq!(pet.energy, 50);
        assert_eq!(pet.cleanliness, 50);
    }

    #[test]
    fn test_clamp_stat_extreme_values() {
        // Test with very large positive and negative values
        assert_eq!(Pet::clamp_stat(i16::MAX), 100);
        assert_eq!(Pet::clamp_stat(i16::MIN), 0);
        assert_eq!(Pet::clamp_stat(32767), 100);
        assert_eq!(Pet::clamp_stat(-32768), 0);
    }

    #[test]
    fn test_stat_setters_extreme_values() {
        let mut pet = Pet::new();

        // Test extreme values for all stat setters
        pet.set_happiness(i16::MAX);
        assert_eq!(pet.happiness, 100);

        pet.set_health(i16::MIN);
        assert_eq!(pet.health, 0);

        pet.set_hunger(5000);
        assert_eq!(pet.hunger, 100);

        pet.set_energy(-5000);
        assert_eq!(pet.energy, 0);

        pet.set_cleanliness(30000);
        assert_eq!(pet.cleanliness, 100);
    }

    #[test]
    fn test_calculate_state_exact_critical_boundaries() {
        // Test pets with exactly 1 critical stat (should not be sick - needs ≥2)
        let pet_one_critical = create_test_pet(10, 50, 50, 50, 50);
        // With happiness ≤30, should be Sad, not Sick (only 1 critical stat)
        assert_eq!(pet_one_critical.calculate_state(), PetState::Sad);

        // Test pets with exactly 2 critical stats (should be sick)
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_two_critical = Pet {
            happiness: 10,  // Critical
            health: 50,
            hunger: 10,     // Critical
            energy: 50,
            cleanliness: 50,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        assert_eq!(pet_two_critical.calculate_state(), PetState::Sick);

        // Test exactly 2 low stats (should not be sad - needs ≥3)
        let pet_two_low = create_test_pet(50, 40, 40, 50, 50);
        assert_eq!(pet_two_low.calculate_state(), PetState::Happy);

        // Test exactly 3 low stats (should be sad)
        let pet_three_low = create_test_pet(50, 40, 40, 40, 50);
        assert_eq!(pet_three_low.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_update_with_already_dead_pet_different_scenarios() {
        // Test various ways a pet can be dead and ensure update always returns Dead

        // Scenario 1: Pet manually set to dead state
        let mut pet1 = create_test_pet(75, 0, 80, 90, 85);

        // Test multiple update calls with different time values
        assert_eq!(pet1.update(0.0), PetState::Dead);
        assert_eq!(pet1.update(1.0), PetState::Dead);
        assert_eq!(pet1.update(-1.0), PetState::Dead);
        assert_eq!(pet1.update(100.0), PetState::Dead);

        // Scenario 2: Pet that died from previous update
        let mut pet2 = create_test_pet(10, 1, 5, 5, 10);

        // Kill the pet
        let death_state = pet2.update(2.0); // Should kill the pet
        assert_eq!(death_state, PetState::Dead);
        assert_eq!(pet2.health, 0);

        // Further updates should all return Dead
        for hours in [0.1, 1.0, 5.0, 10.0] {
            assert_eq!(pet2.update(hours), PetState::Dead);
        }
    }

    #[test]
    fn test_state_transition_comprehensive_coverage() {
        // Test all possible state transitions in sequence

        // Start with a pet that will go through multiple state changes
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let mut pet = Pet {
            happiness: 35,  // Will become sad after some decay
            health: 25,     // Will become sick after more decay
            hunger: 40,
            energy: 45,
            cleanliness: 30,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };

        // Check initial state - let's see what it actually is
        let initial_state = pet.calculate_state();

        // Count low stats (≤40): health=25, hunger=40, energy=45, cleanliness=30
        // Low stats: health(25), hunger(40), cleanliness(30) = 3 stats ≤40
        // This should already be Sad due to 3+ low stats
        assert_eq!(initial_state, PetState::Sad);

        // Apply small decay - should remain Sad or potentially become Sick
        let state1 = pet.update(3.0); // happiness: 35 - 6 = 29 (≤30 = Sad)
        // This should still be Sad (happiness now ≤30 and still has multiple low stats)
        assert_eq!(state1, PetState::Sad);
        assert!(pet.happiness <= 30);

        // Apply more decay - should transition to Sick
        let state2 = pet.update(5.0); // health: 25 - 5 = 20 (≤20 = Sick)
        assert_eq!(state2, PetState::Sick);
        assert!(pet.health <= 20);

        // Apply massive decay - should transition to Dead
        let state3 = pet.update(30.0); // Should kill the pet
        assert_eq!(state3, PetState::Dead);
        assert_eq!(pet.health, 0);

        // Final state should remain Dead
        let state4 = pet.update(1.0);
        assert_eq!(state4, PetState::Dead);
    }

    #[test]
    fn test_decay_rates_accuracy() {
        // Verify exact decay rates match specification
        let mut pet = create_test_pet(100, 100, 100, 100, 100);

        // Apply exactly 1 hour of decay
        pet.decay_stats(1.0);

        // Verify decay rates per hour (from documentation):
        // happiness: -2 per hour
        // health: -1 per hour
        // hunger: -3 per hour
        // energy: -1.5 per hour (floors to -1)
        // cleanliness: -2.5 per hour (floors to -2)
        assert_eq!(pet.happiness, 98);  // 100 - 2
        assert_eq!(pet.health, 99);     // 100 - 1
        assert_eq!(pet.hunger, 97);     // 100 - 3
        assert_eq!(pet.energy, 99);     // 100 - floor(1.5) = 100 - 1
        assert_eq!(pet.cleanliness, 98); // 100 - floor(2.5) = 100 - 2
    }

    #[test]
    fn test_boundary_stat_combinations() {
        // Test specific stat combinations that are at boundaries between states

        // Pet with stats that put it exactly at Sick/Sad boundary
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_sick_sad_boundary = Pet {
            happiness: 30,  // Exactly at sad threshold
            health: 20,     // Exactly at sick threshold
            hunger: 50,
            energy: 50,
            cleanliness: 50,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        // Sick should take priority over Sad
        assert_eq!(pet_sick_sad_boundary.calculate_state(), PetState::Sick);

        // Pet with exactly the minimum stats to avoid being Sad
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_barely_happy = Pet {
            happiness: 31,  // Just above sad threshold
            health: 50,
            hunger: 41,     // Just above low threshold
            energy: 41,     // Just above low threshold (only 2 low stats)
            cleanliness: 50,
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        assert_eq!(pet_barely_happy.calculate_state(), PetState::Happy);

        // Pet that should be Sad due to multiple low stats (not happiness)
        let test_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        let pet_sad_multi_low = Pet {
            happiness: 50,  // Above sad threshold
            health: 40,     // Low
            hunger: 40,     // Low
            energy: 40,     // Low
            cleanliness: 40, // Low (4 low stats ≥3)
            last_updated: test_time,
            evolution_stage: EvolutionStage::default(),
            birth_time: test_time,
            evolution_points: 0,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: ActionCooldowns::default(),
        };
        assert_eq!(pet_sad_multi_low.calculate_state(), PetState::Sad);
    }

    #[test]
    fn test_update_consistency_with_manual_calculations() {
        // Verify update() produces same results as manual decay_stats + calculate_state

        let mut pet1 = Pet::new();
        let mut pet2 = Pet::new();

        let hours = 2.5;

        // Method 1: Use update()
        let state_from_update = pet1.update(hours);

        // Method 2: Manual decay + calculate state
        pet2.decay_stats(hours);
        let state_from_manual = pet2.calculate_state();

        // Results should be identical
        assert_eq!(pet1.happiness, pet2.happiness);
        assert_eq!(pet1.health, pet2.health);
        assert_eq!(pet1.hunger, pet2.hunger);
        assert_eq!(pet1.energy, pet2.energy);
        assert_eq!(pet1.cleanliness, pet2.cleanliness);
        assert_eq!(state_from_update, state_from_manual);
    }

    // Tests for timestamp tracking integration (Task 18)

    #[test]
    fn test_pet_new_sets_current_timestamp() {
        let before = Utc::now();
        let pet = Pet::new();
        let after = Utc::now();

        // Pet's timestamp should be between before and after
        assert!(pet.last_updated >= before);
        assert!(pet.last_updated <= after);
    }

    #[test]
    fn test_update_timestamp_method() {
        let mut pet = Pet::new();
        let original_timestamp = pet.last_updated;

        // Wait a tiny bit (in real implementation this would be more significant)
        std::thread::sleep(std::time::Duration::from_millis(1));

        // Update timestamp
        pet.update_timestamp();

        // Timestamp should be updated
        assert!(pet.last_updated > original_timestamp);
    }

    #[test]
    fn test_hours_since_last_update_calculation() {
        let mut pet = Pet::new();

        // Set timestamp to 2 hours ago
        let two_hours_ago = Utc::now() - chrono::Duration::hours(2);
        pet.last_updated = two_hours_ago;

        // Calculate hours elapsed
        let hours_elapsed = pet.hours_since_last_update();

        // Should be approximately 2 hours (allowing small margin for test execution time)
        assert!(hours_elapsed >= 1.98 && hours_elapsed <= 2.02,
                "Expected approximately 2 hours, got: {}", hours_elapsed);
    }

    #[test]
    fn test_update_from_offline_time_applies_decay() {
        let mut pet = Pet::new();

        // Set timestamp to 3 hours ago
        let three_hours_ago = Utc::now() - chrono::Duration::hours(3);
        pet.last_updated = three_hours_ago;

        // Store initial stats
        let initial_stats = (pet.happiness, pet.health, pet.hunger, pet.energy, pet.cleanliness);

        // Apply offline time update
        let state = pet.update_from_offline_time();

        // Stats should have decayed (for 3 hours)
        // Expected decay: happiness -6, health -3, hunger -9, energy -4, cleanliness -7
        assert!(pet.happiness < initial_stats.0, "Happiness should have decayed");
        assert!(pet.health < initial_stats.1, "Health should have decayed");
        assert!(pet.hunger < initial_stats.2, "Hunger should have decayed");
        assert!(pet.energy < initial_stats.3, "Energy should have decayed");
        assert!(pet.cleanliness < initial_stats.4, "Cleanliness should have decayed");

        // State should still be alive (starting from good stats)
        assert_ne!(state, PetState::Dead);

        // Timestamp should be updated to current time
        let now = Utc::now();
        let time_diff = now.signed_duration_since(pet.last_updated).num_milliseconds().abs();
        assert!(time_diff < 1000, "Timestamp should be updated to current time");
    }

    #[test]
    fn test_update_from_offline_time_death_handling() {
        let mut pet = Pet::new();

        // Set pet to low health
        pet.health = 5;

        // Set timestamp to 10 hours ago (should be enough to kill pet)
        let ten_hours_ago = Utc::now() - chrono::Duration::hours(10);
        pet.last_updated = ten_hours_ago;

        // Apply offline time update
        let state = pet.update_from_offline_time();

        // Pet should be dead
        assert_eq!(pet.health, 0);
        assert_eq!(state, PetState::Dead);
    }

    #[test]
    fn test_update_method_updates_timestamp() {
        let mut pet = Pet::new();
        let original_timestamp = pet.last_updated;

        // Wait a tiny bit to ensure timestamp difference
        std::thread::sleep(std::time::Duration::from_millis(1));

        // Apply update
        let _ = pet.update(1.0);

        // Timestamp should be updated
        assert!(pet.last_updated > original_timestamp);
    }

    #[test]
    fn test_offline_time_integration_consistency() {
        // Test that update_from_offline_time produces same results as manual update with calculated time
        let mut pet1 = Pet::new();
        let mut pet2 = Pet::new();

        // Set both pets to same initial state and timestamp
        let five_hours_ago = Utc::now() - chrono::Duration::hours(5);
        pet1.last_updated = five_hours_ago;
        pet2.last_updated = five_hours_ago;

        // Method 1: Use update_from_offline_time
        let state1 = pet1.update_from_offline_time();

        // Method 2: Manual calculation
        let elapsed_hours = pet2.hours_since_last_update();
        let state2 = pet2.update(elapsed_hours);

        // Results should be identical
        assert_eq!(pet1.happiness, pet2.happiness);
        assert_eq!(pet1.health, pet2.health);
        assert_eq!(pet1.hunger, pet2.hunger);
        assert_eq!(pet1.energy, pet2.energy);
        assert_eq!(pet1.cleanliness, pet2.cleanliness);
        assert_eq!(state1, state2);

        // Both timestamps should be updated to approximately current time
        let now = Utc::now();
        let diff1 = now.signed_duration_since(pet1.last_updated).num_milliseconds().abs();
        let diff2 = now.signed_duration_since(pet2.last_updated).num_milliseconds().abs();
        assert!(diff1 < 1000, "Pet1 timestamp should be current");
        assert!(diff2 < 1000, "Pet2 timestamp should be current");
    }

    #[test]
    fn test_pet_action_integration_execute_action() {
        let mut pet = Pet::new();
        pet.hunger = 60; // Not full, so feed should work

        // Execute a feed action through the pet's integrated interface
        let result = pet.execute_action(PlayerAction::Feed);
        assert!(result.is_ok(), "Feed action should succeed: {:?}", result);

        // Hunger should have decreased
        assert!(pet.hunger < 60, "Hunger should decrease after feeding");

        // Cooldown should be set
        assert!(pet.action_cooldowns.last_feed.is_some(), "Feed cooldown should be set");
    }

    #[test]
    fn test_pet_action_integration_execute_action_detailed() {
        let mut pet = Pet::new();
        pet.hunger = 70; // Not full, so feed should work

        // Execute a feed action through the pet's integrated interface with detailed results
        let result = pet.execute_action_detailed(PlayerAction::Feed);

        match result {
            crate::actions::DetailedActionResult::Success { stat_changes, message } => {
                assert!(stat_changes.hunger_change < 0, "Hunger change should be negative (decreased): {}", stat_changes.hunger_change);
                assert!(message.to_lowercase().contains("fed"), "Message should mention feeding: {}", message);
            },
            crate::actions::DetailedActionResult::Failed { message } => {
                panic!("Feed action should succeed but got failure: {}", message);
            },
        }

        // Cooldown should be set
        assert!(pet.action_cooldowns.last_feed.is_some(), "Feed cooldown should be set");
    }

    #[test]
    fn test_pet_action_integration_validation() {
        let mut pet = Pet::new();

        // Test validation for a valid action
        pet.hunger = 70; // Not full, should be valid
        let validation = pet.validate_action(PlayerAction::Feed);
        assert!(validation.is_valid(), "Feed should be valid when not full");

        // Test validation for invalid action
        pet.hunger = 100; // Full, should be invalid
        let validation = pet.validate_action(PlayerAction::Feed);
        assert!(!validation.is_valid(), "Feed should be invalid when full");
        assert!(validation.error_message().is_some(), "Invalid action should have error message");
    }

    #[test]
    fn test_pet_action_integration_can_execute_action() {
        let mut pet = Pet::new();

        // Test with valid action
        pet.hunger = 70; // Not full
        assert!(pet.can_execute_action(PlayerAction::Feed), "Should be able to execute feed when not full");

        // Execute the action to trigger cooldown
        let _ = pet.execute_action(PlayerAction::Feed);

        // Should not be able to execute again due to cooldown
        assert!(!pet.can_execute_action(PlayerAction::Feed), "Should not be able to execute feed when on cooldown");
    }

    #[test]
    fn test_pet_action_integration_get_action_info() {
        let mut pet = Pet::new();
        pet.hunger = 70; // Not full

        let info = pet.get_action_info(PlayerAction::Feed);
        assert_eq!(info.action, PlayerAction::Feed);
        assert!(info.available, "Feed should be available when not full");
        assert!(!info.on_cooldown, "Feed should not be on cooldown initially");
        assert!(info.cooldown_remaining.is_none() || info.cooldown_remaining == Some(0),
                "Feed should not have significant cooldown initially: {:?}", info.cooldown_remaining);
    }

    #[test]
    fn test_pet_action_integration_get_all_action_info() {
        let pet = Pet::new();

        let all_info = pet.get_all_action_info();
        assert_eq!(all_info.len(), 5, "Should have info for all 5 actions");

        // Verify all actions are represented
        let actions: std::collections::HashSet<_> = all_info.iter().map(|info| info.action).collect();
        let expected_actions = std::collections::HashSet::from([
            PlayerAction::Feed,
            PlayerAction::Play,
            PlayerAction::Train,
            PlayerAction::Clean,
            PlayerAction::Sleep,
        ]);
        assert_eq!(actions, expected_actions, "Should have info for all player actions");
    }

    #[test]
    fn test_pet_action_integration_cooldowns_persist() {
        let mut pet = Pet::new();
        pet.hunger = 70; // Not full

        // Execute action and verify cooldown is set
        let _ = pet.execute_action(PlayerAction::Feed);
        let feed_cooldown = pet.action_cooldowns.last_feed;
        assert!(feed_cooldown.is_some(), "Feed cooldown should be set");

        // Execute different action and verify original cooldown is preserved
        let _ = pet.execute_action(PlayerAction::Play);
        assert_eq!(pet.action_cooldowns.last_feed, feed_cooldown, "Feed cooldown should be preserved");
        assert!(pet.action_cooldowns.last_play.is_some(), "Play cooldown should be set");
    }

    #[test]
    fn test_pet_action_integration_with_dead_pet() {
        let mut pet = Pet::new();
        pet.health = 0; // Dead pet

        // Actions should fail on dead pet
        let result = pet.execute_action(PlayerAction::Feed);
        assert!(result.is_err(), "Actions should fail on dead pet");

        let detailed_result = pet.execute_action_detailed(PlayerAction::Feed);
        match detailed_result {
            crate::actions::DetailedActionResult::Failed { message } => {
                assert!(message.contains("dead"), "Error should mention dead pet: {}", message);
            },
            _ => panic!("Action should fail on dead pet"),
        }

        // Validation should also fail
        assert!(!pet.validate_action(PlayerAction::Feed).is_valid(), "Validation should fail for dead pet");
        assert!(!pet.can_execute_action(PlayerAction::Feed), "Should not be able to execute actions on dead pet");
    }

    #[test]
    fn test_save_load_integration_with_offline_decay() {
        // This test verifies the integration between Pet timestamp tracking and save/load system
        use crate::save::SaveData;
        use std::fs;
        use std::env;

        let temp_dir = env::temp_dir();
        let test_file = temp_dir.join("digipet_test_integration.json");

        // Create a pet and save it
        let mut original_pet = Pet::new();
        original_pet.happiness = 80;
        original_pet.health = 70;
        original_pet.hunger = 60;
        original_pet.energy = 75;
        original_pet.cleanliness = 65;

        let save_data = SaveData::new(original_pet.clone(), original_pet.calculate_state());
        save_data.save_pet(&test_file).expect("Save should succeed");

        // Simulate offline time by modifying the saved file's timestamp
        let mut saved_data = SaveData::load_pet(&test_file).expect("Load should succeed");

        // Modify the saved data to simulate 4 hours ago, then save again
        let four_hours_ago = Utc::now() - chrono::Duration::hours(4);
        saved_data.last_updated = four_hours_ago;
        saved_data.created_at = four_hours_ago; // Also update created_at to maintain consistency
        saved_data.save_pet(&test_file).expect("Re-save should succeed");

        // Load the pet - this should apply offline decay
        let loaded_save_data = SaveData::load_pet(&test_file).expect("Final load should succeed");

        // Verify that offline decay was applied
        assert!(loaded_save_data.pet.happiness < original_pet.happiness, "Happiness should have decayed");
        assert!(loaded_save_data.pet.health < original_pet.health, "Health should have decayed");
        assert!(loaded_save_data.pet.hunger < original_pet.hunger, "Hunger should have decayed");
        assert!(loaded_save_data.pet.energy < original_pet.energy, "Energy should have decayed");
        assert!(loaded_save_data.pet.cleanliness < original_pet.cleanliness, "Cleanliness should have decayed");

        // Verify that Pet's internal timestamp was updated to current time
        let now = Utc::now();
        let time_diff = now.signed_duration_since(loaded_save_data.pet.last_updated).num_milliseconds().abs();
        assert!(time_diff < 1000, "Pet timestamp should be updated to current time");

        // Verify that SaveData timestamp shows the offline time correctly
        let offline_hours = loaded_save_data.hours_since_last_update();
        assert!(offline_hours >= 3.98 && offline_hours <= 4.02,
                "SaveData should show approximately 4 hours of offline time, got: {}", offline_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    // Tests for evolution fields integration (Task 20)

    #[test]
    fn test_pet_new_initializes_evolution_fields() {
        let pet = Pet::new();

        // Verify evolution fields are properly initialized
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
        assert_eq!(pet.evolution_points, 0);

        // Birth time should be close to current time (within 1 second)
        let now = Utc::now();
        let time_diff = now.signed_duration_since(pet.birth_time).num_milliseconds().abs();
        assert!(time_diff < 1000, "Birth time should be close to current time");

        // Birth time and last_updated should be very close
        let update_diff = pet.last_updated.signed_duration_since(pet.birth_time).num_milliseconds().abs();
        assert!(update_diff < 1000, "Birth time and last_updated should be close");
    }

    #[test]
    fn test_pet_evolution_fields_serialization() {
        // Test that evolution fields can be serialized and deserialized
        let mut pet = Pet::new();
        pet.evolution_stage = EvolutionStage::Child;
        pet.evolution_points = 150;

        // Serialize to JSON
        let serialized = serde_json::to_string(&pet).expect("Should serialize");

        // Deserialize from JSON
        let deserialized: Pet = serde_json::from_str(&serialized).expect("Should deserialize");

        // Verify evolution fields are preserved
        assert_eq!(deserialized.evolution_stage, EvolutionStage::Child);
        assert_eq!(deserialized.evolution_points, 150);
        assert_eq!(deserialized.birth_time, pet.birth_time);
    }

    #[test]
    fn test_create_test_pet_helper_evolution_fields() {
        let pet = create_test_pet(75, 80, 60, 85, 70);

        // Verify helper function initializes evolution fields
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
        assert_eq!(pet.evolution_points, 0);

        // Birth time should match the fixed test time
        let expected_time = chrono::DateTime::parse_from_rfc3339("2026-02-16T12:00:00Z").unwrap().with_timezone(&Utc);
        assert_eq!(pet.birth_time, expected_time);
    }

    #[test]
    fn test_pet_evolution_fields_are_public() {
        let mut pet = Pet::new();

        // Test that we can read and modify evolution fields
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
        pet.evolution_stage = EvolutionStage::Adult;
        assert_eq!(pet.evolution_stage, EvolutionStage::Adult);

        assert_eq!(pet.evolution_points, 0);
        pet.evolution_points = 500;
        assert_eq!(pet.evolution_points, 500);

        // Birth time should be modifiable
        let new_birth_time = Utc::now() - chrono::Duration::hours(24);
        pet.birth_time = new_birth_time;
        assert_eq!(pet.birth_time, new_birth_time);
    }

    #[test]
    fn test_pet_evolution_stage_default() {
        let pet = Pet::new();

        // Verify that new pets start at Egg stage (default)
        assert_eq!(pet.evolution_stage, EvolutionStage::default());
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
    }

    // Tests for age calculation system (Task 21)

    #[test]
    fn test_age_in_hours_for_new_pet() {
        let pet = Pet::new();

        // A newly created pet should have an age very close to 0
        let age_hours = pet.age_in_hours();

        // Should be less than 1 second (0.0003 hours) since pet was just created
        assert!(age_hours >= 0.0, "Age should not be negative");
        assert!(age_hours < 0.001, "Age should be very small for newly created pet, got: {}", age_hours);
    }

    #[test]
    fn test_age_in_hours_calculation() {
        let mut pet = Pet::new();

        // Set birth time to 2 hours ago
        let two_hours_ago = Utc::now() - chrono::Duration::hours(2);
        pet.birth_time = two_hours_ago;

        let age_hours = pet.age_in_hours();

        // Should be approximately 2 hours (allowing small margin for test execution time)
        assert!(age_hours >= 1.98 && age_hours <= 2.02,
                "Expected approximately 2 hours, got: {}", age_hours);
    }

    #[test]
    fn test_age_in_hours_with_fractional_time() {
        let mut pet = Pet::new();

        // Set birth time to 1.5 hours ago (90 minutes)
        let ninety_minutes_ago = Utc::now() - chrono::Duration::minutes(90);
        pet.birth_time = ninety_minutes_ago;

        let age_hours = pet.age_in_hours();

        // Should be approximately 1.5 hours
        assert!(age_hours >= 1.48 && age_hours <= 1.52,
                "Expected approximately 1.5 hours, got: {}", age_hours);
    }

    #[test]
    fn test_age_in_hours_with_old_pet() {
        let mut pet = Pet::new();

        // Set birth time to 48 hours ago (2 days)
        let two_days_ago = Utc::now() - chrono::Duration::hours(48);
        pet.birth_time = two_days_ago;

        let age_hours = pet.age_in_hours();

        // Should be approximately 48 hours
        assert!(age_hours >= 47.98 && age_hours <= 48.02,
                "Expected approximately 48 hours, got: {}", age_hours);
    }

    #[test]
    fn test_age_in_hours_with_various_durations() {
        // Test various age scenarios
        let test_cases = vec![
            (chrono::Duration::minutes(30), 0.5),   // 30 minutes = 0.5 hours
            (chrono::Duration::hours(1), 1.0),      // 1 hour
            (chrono::Duration::hours(6), 6.0),      // 6 hours
            (chrono::Duration::hours(24), 24.0),    // 1 day
            (chrono::Duration::hours(168), 168.0),  // 1 week
        ];

        for (duration, expected_hours) in test_cases {
            let mut pet = Pet::new();
            let birth_time = Utc::now() - duration;
            pet.birth_time = birth_time;

            let actual_age = pet.age_in_hours();
            let margin = expected_hours * 0.01; // 1% margin for test timing

            assert!((actual_age - expected_hours).abs() < margin,
                    "Expected {} hours ±{}, got: {}", expected_hours, margin, actual_age);
        }
    }

    #[test]
    fn test_age_in_hours_consistency_over_time() {
        let mut pet = Pet::new();

        // Set a fixed birth time
        let fixed_birth_time = Utc::now() - chrono::Duration::hours(3);
        pet.birth_time = fixed_birth_time;

        // Take multiple age measurements
        let age1 = pet.age_in_hours();

        // Wait a tiny bit
        std::thread::sleep(std::time::Duration::from_millis(10));

        let age2 = pet.age_in_hours();

        // Age should increase (even if very slightly)
        assert!(age2 >= age1, "Age should not decrease over time");

        // Both should be approximately 3 hours
        assert!(age1 >= 2.98 && age1 <= 3.02, "First measurement should be ~3 hours");
        assert!(age2 >= 2.98 && age2 <= 3.02, "Second measurement should be ~3 hours");
    }

    #[test]
    fn test_age_in_hours_matches_helper_function() {
        // Test that age calculation is consistent with our helper time functions
        let pet = create_test_pet(50, 50, 50, 50, 50);

        // Both birth_time and last_updated are set to the same test time in helper
        assert_eq!(pet.birth_time, pet.last_updated);

        // Age and hours since last update should be the same for this pet
        let age_hours = pet.age_in_hours();
        let hours_since_update = pet.hours_since_last_update();

        // Should be very close (within 0.001 hours = 3.6 seconds)
        let diff = (age_hours - hours_since_update).abs();
        assert!(diff < 0.001,
                "Age ({}) and hours since update ({}) should be nearly identical",
                age_hours, hours_since_update);
    }

    #[test]
    fn test_age_calculation_independent_of_updates() {
        let mut pet = Pet::new();

        // Set birth time to 5 hours ago
        let five_hours_ago = Utc::now() - chrono::Duration::hours(5);
        pet.birth_time = five_hours_ago;

        // Record initial age
        let initial_age = pet.age_in_hours();
        assert!(initial_age >= 4.98 && initial_age <= 5.02, "Initial age should be ~5 hours");

        // Apply some updates (which change last_updated but not birth_time)
        pet.update(1.0); // This updates last_updated
        pet.update(2.0); // This also updates last_updated

        // Age should still be based on birth_time, not affected by updates
        let age_after_updates = pet.age_in_hours();

        // Age should still be approximately 5 hours (maybe slightly more due to test execution time)
        assert!(age_after_updates >= initial_age, "Age should not decrease after updates");
        assert!(age_after_updates <= initial_age + 0.01,
                "Age should only increase slightly due to test execution time");

        // Verify that hours_since_last_update is different (should be close to 0)
        let hours_since_update = pet.hours_since_last_update();
        assert!(hours_since_update < 0.01,
                "Hours since update should be very small, got: {}", hours_since_update);

        // They should be significantly different
        assert!(age_after_updates - hours_since_update > 4.9,
                "Age ({}) and hours since update ({}) should be very different",
                age_after_updates, hours_since_update);
    }

    #[test]
    fn test_age_in_hours_with_future_birth_time() {
        let mut pet = Pet::new();

        // Set birth time to future (shouldn't happen in normal usage, but test edge case)
        let one_hour_future = Utc::now() + chrono::Duration::hours(1);
        pet.birth_time = one_hour_future;

        let age_hours = pet.age_in_hours();

        // Should be negative (pet not born yet)
        assert!(age_hours < 0.0, "Age should be negative for future birth time");
        assert!(age_hours >= -1.02 && age_hours <= -0.98,
                "Expected approximately -1 hour, got: {}", age_hours);
    }

    #[test]
    fn test_age_calculation_with_serialization() {
        // Test that age calculation works correctly after serialization/deserialization
        let mut pet = Pet::new();

        // Set specific birth time
        let six_hours_ago = Utc::now() - chrono::Duration::hours(6);
        pet.birth_time = six_hours_ago;

        // Serialize and deserialize
        let serialized = serde_json::to_string(&pet).expect("Should serialize");
        let deserialized: Pet = serde_json::from_str(&serialized).expect("Should deserialize");

        // Age calculation should work the same
        let original_age = pet.age_in_hours();
        let deserialized_age = deserialized.age_in_hours();

        // Should be very close (within milliseconds)
        let diff = (original_age - deserialized_age).abs();
        assert!(diff < 0.001,
                "Age should be preserved after serialization. Original: {}, Deserialized: {}",
                original_age, deserialized_age);

        // Both should be approximately 6 hours
        assert!(original_age >= 5.98 && original_age <= 6.02);
        assert!(deserialized_age >= 5.98 && deserialized_age <= 6.02);
    }
}