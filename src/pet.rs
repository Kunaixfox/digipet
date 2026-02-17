/// Pet struct representing a virtual pet with basic stats
///
/// Each stat is represented as a u8 value in the range 0-100:
/// - happiness: How happy the pet is (affects overall mood)
/// - health: Physical wellness (death occurs when this reaches 0)
/// - hunger: How hungry the pet is (lower values mean hungrier)
/// - energy: Energy level (affects ability to perform actions)
/// - cleanliness: How clean the pet is (affects health and happiness)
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
}

impl Pet {
    /// Creates a new Pet with balanced default starting stats
    /// All stats are initialized to 50, representing a healthy, balanced state
    #[allow(dead_code)]
    pub fn new() -> Self {
        Pet {
            happiness: 50,
            health: 50,
            hunger: 50,
            energy: 50,
            cleanliness: 50,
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
}

/// Represents the different emotional and physical states a pet can be in
/// Based on the pet's current stat values
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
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
        let pet = Pet {
            happiness: 75,
            health: 100,
            hunger: 30,
            energy: 60,
            cleanliness: 80,
        };

        assert_eq!(pet.happiness, 75);
        assert_eq!(pet.health, 100);
        assert_eq!(pet.hunger, 30);
        assert_eq!(pet.energy, 60);
        assert_eq!(pet.cleanliness, 80);
    }

    #[test]
    fn test_pet_struct_with_boundary_values() {
        let pet_min = Pet {
            happiness: 0,
            health: 0,
            hunger: 0,
            energy: 0,
            cleanliness: 0,
        };

        let pet_max = Pet {
            happiness: 100,
            health: 100,
            hunger: 100,
            energy: 100,
            cleanliness: 100,
        };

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
        let mut pet = Pet {
            happiness: 100,
            health: 100,
            hunger: 100,
            energy: 100,
            cleanliness: 100,
        };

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
        let mut pet = Pet {
            happiness: 5,
            health: 3,
            hunger: 8,
            energy: 10,
            cleanliness: 6,
        };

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
}