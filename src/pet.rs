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
}