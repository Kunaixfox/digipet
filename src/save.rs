/// Save system for DigiPet application
///
/// This module handles the serialization and deserialization of pet data,
/// including timestamps and version information for save file compatibility.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::pet::{Pet, PetState};

/// Data structure for saving pet state to disk
///
/// Contains all necessary information to restore pet state, including:
/// - Current pet data (stats, state)
/// - Timestamp tracking for offline time calculation
/// - Version field for save file compatibility
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    /// Version of the save file format for compatibility checking
    pub version: String,
    /// The pet's current stats and state
    pub pet: Pet,
    /// Pet's current calculated state
    pub pet_state: PetState,
    /// When the pet was last updated/saved
    pub last_updated: DateTime<Utc>,
    /// When the save file was created
    pub created_at: DateTime<Utc>,
    /// Total time the pet has been alive (in hours)
    pub total_lifetime_hours: f64,
}

impl SaveData {
    /// Creates a new SaveData instance with current timestamp
    #[allow(dead_code)]
    pub fn new(pet: Pet, pet_state: PetState) -> Self {
        let now = Utc::now();
        SaveData {
            version: "1.0.0".to_string(),
            pet,
            pet_state,
            last_updated: now,
            created_at: now,
            total_lifetime_hours: 0.0,
        }
    }

    /// Updates the last_updated timestamp to current time
    #[allow(dead_code)]
    pub fn update_timestamp(&mut self) {
        self.last_updated = Utc::now();
    }

    /// Updates the pet data and timestamp
    #[allow(dead_code)]
    pub fn update_pet(&mut self, pet: Pet, pet_state: PetState) {
        self.pet = pet;
        self.pet_state = pet_state;
        self.update_timestamp();
    }

    /// Calculates hours elapsed since last update
    #[allow(dead_code)]
    pub fn hours_since_last_update(&self) -> f64 {
        let now = Utc::now();
        let duration = now.signed_duration_since(self.last_updated);
        duration.num_milliseconds() as f64 / (1000.0 * 60.0 * 60.0)
    }

    /// Adds time to the total lifetime counter
    #[allow(dead_code)]
    pub fn add_lifetime_hours(&mut self, hours: f64) {
        if hours > 0.0 {
            self.total_lifetime_hours += hours;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, PetState};

    #[test]
    fn test_savedata_new() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet.clone(), state);

        assert_eq!(save_data.version, "1.0.0");
        assert_eq!(save_data.pet, pet);
        assert_eq!(save_data.pet_state, PetState::Happy);
        assert_eq!(save_data.total_lifetime_hours, 0.0);

        // Check timestamps are set and reasonable
        let now = Utc::now();
        let time_diff = now.signed_duration_since(save_data.last_updated);
        assert!(time_diff.num_seconds() < 1); // Should be created very recently

        assert_eq!(save_data.created_at, save_data.last_updated);
    }

    #[test]
    fn test_savedata_update_timestamp() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let mut save_data = SaveData::new(pet, state);

        let original_timestamp = save_data.last_updated;

        // Wait a tiny bit to ensure timestamp difference
        std::thread::sleep(std::time::Duration::from_millis(1));
        save_data.update_timestamp();

        assert!(save_data.last_updated > original_timestamp);
        // created_at should remain unchanged
        assert_eq!(save_data.created_at, original_timestamp);
    }

    #[test]
    fn test_savedata_update_pet() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let mut save_data = SaveData::new(pet, state);

        let original_timestamp = save_data.last_updated;

        // Create a modified pet with different stats
        let mut new_pet = Pet::new();
        new_pet.set_happiness(75);
        new_pet.set_health(80);
        let new_state = PetState::Sad;

        std::thread::sleep(std::time::Duration::from_millis(1));
        save_data.update_pet(new_pet.clone(), new_state);

        assert_eq!(save_data.pet, new_pet);
        assert_eq!(save_data.pet_state, PetState::Sad);
        assert!(save_data.last_updated > original_timestamp);
    }

    #[test]
    fn test_savedata_hours_since_last_update() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet, state);

        // Should be very close to 0 since just created
        let hours_elapsed = save_data.hours_since_last_update();
        assert!(hours_elapsed >= 0.0 && hours_elapsed < 0.001); // Less than ~3.6 seconds
    }

    #[test]
    fn test_savedata_add_lifetime_hours() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let mut save_data = SaveData::new(pet, state);

        assert_eq!(save_data.total_lifetime_hours, 0.0);

        save_data.add_lifetime_hours(5.5);
        assert_eq!(save_data.total_lifetime_hours, 5.5);

        save_data.add_lifetime_hours(2.25);
        assert_eq!(save_data.total_lifetime_hours, 7.75);

        // Negative hours should not be added
        save_data.add_lifetime_hours(-1.0);
        assert_eq!(save_data.total_lifetime_hours, 7.75);

        // Zero hours should not change total
        save_data.add_lifetime_hours(0.0);
        assert_eq!(save_data.total_lifetime_hours, 7.75);
    }

    #[test]
    fn test_savedata_serialization_roundtrip() {
        let mut pet = Pet::new();
        pet.set_happiness(85);
        pet.set_health(70);
        pet.set_hunger(60);
        pet.set_energy(90);
        pet.set_cleanliness(45);

        let state = PetState::Sad;
        let mut save_data = SaveData::new(pet.clone(), state);
        save_data.add_lifetime_hours(10.5);

        // Serialize to JSON
        let json = serde_json::to_string(&save_data).expect("Failed to serialize SaveData");
        assert!(!json.is_empty());

        // Deserialize back
        let deserialized: SaveData = serde_json::from_str(&json).expect("Failed to deserialize SaveData");

        // Verify all fields match
        assert_eq!(deserialized.version, save_data.version);
        assert_eq!(deserialized.pet, save_data.pet);
        assert_eq!(deserialized.pet_state, save_data.pet_state);
        assert_eq!(deserialized.last_updated, save_data.last_updated);
        assert_eq!(deserialized.created_at, save_data.created_at);
        assert_eq!(deserialized.total_lifetime_hours, save_data.total_lifetime_hours);
    }

    #[test]
    fn test_savedata_json_format() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet, state);

        let json = serde_json::to_string_pretty(&save_data).expect("Failed to serialize SaveData");

        // Verify JSON contains expected keys
        assert!(json.contains("\"version\""));
        assert!(json.contains("\"pet\""));
        assert!(json.contains("\"pet_state\""));
        assert!(json.contains("\"last_updated\""));
        assert!(json.contains("\"created_at\""));
        assert!(json.contains("\"total_lifetime_hours\""));

        // Verify specific values
        assert!(json.contains("\"version\": \"1.0.0\""));
        assert!(json.contains("\"total_lifetime_hours\": 0.0"));
    }

    #[test]
    fn test_savedata_pet_states_serialization() {
        let pet = Pet::new();

        // Test all pet states can be serialized/deserialized
        let states = vec![PetState::Happy, PetState::Sad, PetState::Sick, PetState::Dead];

        for state in states {
            let save_data = SaveData::new(pet.clone(), state);
            let json = serde_json::to_string(&save_data).expect("Failed to serialize");
            let deserialized: SaveData = serde_json::from_str(&json).expect("Failed to deserialize");
            assert_eq!(deserialized.pet_state, save_data.pet_state);
        }
    }

    #[test]
    fn test_savedata_version_field() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet, state);

        // Version should be a valid semver string
        assert_eq!(save_data.version, "1.0.0");

        // Should be serializable
        let json = serde_json::to_string(&save_data).unwrap();
        assert!(json.contains("\"1.0.0\""));
    }

    #[test]
    fn test_savedata_timestamps_serialization() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet, state);

        // Serialize and deserialize
        let json = serde_json::to_string(&save_data).unwrap();
        let deserialized: SaveData = serde_json::from_str(&json).unwrap();

        // Timestamps should be preserved exactly
        assert_eq!(deserialized.last_updated, save_data.last_updated);
        assert_eq!(deserialized.created_at, save_data.created_at);

        // Should be valid ISO 8601 format in JSON
        assert!(json.contains("T") && json.contains("Z")); // ISO 8601 format markers
    }

    #[test]
    fn test_savedata_with_extreme_values() {
        let mut pet = Pet::new();
        // Set extreme but valid values
        pet.set_happiness(0);
        pet.set_health(100);
        pet.set_hunger(1);
        pet.set_energy(99);
        pet.set_cleanliness(50);

        let mut save_data = SaveData::new(pet.clone(), PetState::Dead);
        save_data.add_lifetime_hours(999999.99); // Very large lifetime

        // Should serialize/deserialize correctly
        let json = serde_json::to_string(&save_data).unwrap();
        let deserialized: SaveData = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.pet.happiness, 0);
        assert_eq!(deserialized.pet.health, 100);
        assert_eq!(deserialized.total_lifetime_hours, 999999.99);
        assert_eq!(deserialized.pet_state, PetState::Dead);
    }

    #[test]
    fn test_savedata_clone_and_partialeq() {
        let pet = Pet::new();
        let state = PetState::Happy;
        let save_data = SaveData::new(pet, state);

        // Test Clone
        let cloned = save_data.clone();
        assert_eq!(save_data, cloned);

        // Test PartialEq with different data
        let different_pet = {
            let mut p = Pet::new();
            p.set_happiness(99);
            p
        };
        let different_save_data = SaveData::new(different_pet, PetState::Sad);
        assert_ne!(save_data, different_save_data);
    }
}