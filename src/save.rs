/// Save system for DigiPet application
///
/// This module handles the serialization and deserialization of pet data,
/// including timestamps and version information for save file compatibility.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::pet::{Pet, PetState};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Errors that can occur during save/load operations
#[derive(Debug, Clone, PartialEq)]
pub enum SaveError {
    /// File I/O error (file not found, read/write failure, etc.)
    Io(String),
    /// JSON serialization/deserialization error
    Serialization(String),
    /// Save file is corrupted or invalid format
    Corruption(String),
    /// Permission denied when accessing save file
    Permission(String),
    /// Invalid save file version
    Version(String),
    /// Invalid pet data in save file
    InvalidData(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Io(msg) => write!(f, "I/O Error: {}", msg),
            SaveError::Serialization(msg) => write!(f, "Serialization Error: {}", msg),
            SaveError::Corruption(msg) => write!(f, "Corruption Error: {}", msg),
            SaveError::Permission(msg) => write!(f, "Permission Error: {}", msg),
            SaveError::Version(msg) => write!(f, "Version Error: {}", msg),
            SaveError::InvalidData(msg) => write!(f, "Invalid Data Error: {}", msg),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<std::io::Error> for SaveError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::NotFound => SaveError::Io(format!("File not found: {}", error)),
            std::io::ErrorKind::PermissionDenied => SaveError::Permission(format!("Permission denied: {}", error)),
            _ => SaveError::Io(format!("I/O error: {}", error)),
        }
    }
}

impl From<serde_json::Error> for SaveError {
    fn from(error: serde_json::Error) -> Self {
        SaveError::Serialization(format!("JSON error: {}", error))
    }
}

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

    /// Validates the SaveData structure for integrity
    #[allow(dead_code)]
    pub fn validate(&self) -> Result<(), SaveError> {
        // Check version format
        if self.version.is_empty() {
            return Err(SaveError::InvalidData("Version field is empty".to_string()));
        }

        // Check if timestamps make sense
        if self.last_updated < self.created_at {
            return Err(SaveError::Corruption("last_updated is before created_at".to_string()));
        }

        // Check for reasonable lifetime hours
        if self.total_lifetime_hours < 0.0 {
            return Err(SaveError::InvalidData("total_lifetime_hours cannot be negative".to_string()));
        }

        // Check pet data validity (stats should be 0-100, u8 type ensures >= 0)
        if self.pet.happiness > 100 ||
           self.pet.health > 100 ||
           self.pet.hunger > 100 ||
           self.pet.energy > 100 ||
           self.pet.cleanliness > 100 {
            return Err(SaveError::InvalidData("Pet stats are outside valid range (0-100)".to_string()));
        }

        Ok(())
    }

    /// Serializes SaveData to JSON string with error handling
    #[allow(dead_code)]
    pub fn to_json(&self) -> Result<String, SaveError> {
        // Validate before serializing
        self.validate()?;

        // Serialize with proper error handling
        serde_json::to_string_pretty(self)
            .map_err(|e| SaveError::Serialization(format!("Failed to serialize SaveData: {}", e)))
    }

    /// Creates SaveData from JSON string with error handling and validation
    #[allow(dead_code)]
    pub fn from_json(json: &str) -> Result<SaveData, SaveError> {
        if json.trim().is_empty() {
            return Err(SaveError::Corruption("JSON string is empty".to_string()));
        }

        // Deserialize
        let save_data: SaveData = serde_json::from_str(json)
            .map_err(|e| SaveError::Serialization(format!("Failed to deserialize SaveData: {}", e)))?;

        // Validate the deserialized data
        save_data.validate()?;

        Ok(save_data)
    }

    /// Simulates loading from file with error handling (for testing purposes)
    #[allow(dead_code)]
    pub fn load_from_file_simulation(file_path: &str) -> Result<SaveData, SaveError> {
        // Simulate different error scenarios based on file path patterns
        match file_path {
            path if path.contains("not_found") => {
                Err(SaveError::Io("File not found".to_string()))
            }
            path if path.contains("permission") => {
                Err(SaveError::Permission("Permission denied".to_string()))
            }
            path if path.contains("corrupted") => {
                Err(SaveError::Corruption("Save file is corrupted".to_string()))
            }
            path if path.contains("invalid_version") => {
                Err(SaveError::Version("Unsupported save file version".to_string()))
            }
            path if path.contains("invalid_data") => {
                Err(SaveError::InvalidData("Pet data is invalid".to_string()))
            }
            path if path.contains("json_error") => {
                Err(SaveError::Serialization("Invalid JSON format".to_string()))
            }
            _ => {
                // Simulate successful load
                let pet = Pet::new();
                Ok(SaveData::new(pet, PetState::Happy))
            }
        }
    }

    /// Simulates saving to file with error handling (for testing purposes)
    #[allow(dead_code)]
    pub fn save_to_file_simulation(&self, file_path: &str) -> Result<(), SaveError> {
        // Validate first
        self.validate()?;

        // Simulate different error scenarios
        match file_path {
            path if path.contains("permission") => {
                Err(SaveError::Permission("Permission denied when writing file".to_string()))
            }
            path if path.contains("disk_full") => {
                Err(SaveError::Io("No space left on device".to_string()))
            }
            path if path.contains("serialize_fail") => {
                Err(SaveError::Serialization("Failed to serialize data".to_string()))
            }
            _ => Ok(()) // Successful save
        }
    }
}

/// Directory utility functions for save file management
impl SaveData {
    /// Gets the default save directory path (~/.digipet/)
    #[allow(dead_code)]
    pub fn get_save_directory_path() -> Result<PathBuf, SaveError> {
        #[cfg(target_os = "windows")]
        {
            if let Some(app_data) = std::env::var_os("APPDATA") {
                return Ok(PathBuf::from(app_data).join("digipet"));
            }
        }

        // For Unix-like systems (Linux, macOS) or Windows fallback
        if let Some(home) = std::env::var_os("HOME") {
            Ok(PathBuf::from(home).join(".digipet"))
        } else if let Some(user_profile) = std::env::var_os("USERPROFILE") {
            // Windows fallback
            Ok(PathBuf::from(user_profile).join(".digipet"))
        } else {
            Err(SaveError::Io("Cannot determine home directory".to_string()))
        }
    }

    /// Creates the save directory if it doesn't exist
    #[allow(dead_code)]
    pub fn create_save_directory() -> Result<PathBuf, SaveError> {
        let save_dir = Self::get_save_directory_path()?;

        if !save_dir.exists() {
            fs::create_dir_all(&save_dir)
                .map_err(SaveError::from)?;
        }

        Ok(save_dir)
    }

    /// Validates that the save directory path is accessible and writable
    #[allow(dead_code)]
    pub fn validate_save_path(path: &Path) -> Result<(), SaveError> {
        // Check if path exists
        if !path.exists() {
            return Err(SaveError::Io(format!("Save directory does not exist: {}", path.display())));
        }

        // Check if path is a directory
        if !path.is_dir() {
            return Err(SaveError::Io(format!("Save path is not a directory: {}", path.display())));
        }

        // Test write permissions by attempting to create a temporary file
        let test_file = path.join(".digipet_write_test");
        match fs::write(&test_file, b"test") {
            Ok(()) => {
                // Clean up test file
                if fs::remove_file(&test_file).is_err() {
                    // Non-critical error, just continue
                }
                Ok(())
            }
            Err(e) => Err(SaveError::from(e))
        }
    }

    /// Gets the full path for the default save file (digipet.json)
    #[allow(dead_code)]
    pub fn get_default_save_file_path() -> Result<PathBuf, SaveError> {
        let save_dir = Self::create_save_directory()?;
        Ok(save_dir.join("digipet.json"))
    }

    /// Ensures save directory exists and is valid, returns the directory path
    #[allow(dead_code)]
    pub fn ensure_save_directory() -> Result<PathBuf, SaveError> {
        let save_dir = Self::create_save_directory()?;
        Self::validate_save_path(&save_dir)?;
        Ok(save_dir)
    }
}

/// Atomic save functionality for DigiPet
impl SaveData {
    /// Atomically saves pet data to the specified file path
    ///
    /// This function implements atomic save by writing to a temporary file first,
    /// then renaming it to the target file to prevent corruption during save.
    ///
    /// # Arguments
    /// * `file_path` - The target file path to save to
    ///
    /// # Returns
    /// * `Ok(())` if save was successful
    /// * `Err(SaveError)` if any error occurred during the save process
    #[allow(dead_code)]
    pub fn save_pet<P: AsRef<Path>>(&self, file_path: P) -> Result<(), SaveError> {
        let file_path = file_path.as_ref();

        // Validate the save data before attempting to save
        self.validate()?;

        // Ensure the parent directory exists
        if let Some(parent) = file_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).map_err(SaveError::from)?;
            }
        }

        // Create temporary file path by appending .tmp to the original path
        let temp_file_path = {
            let mut temp_path = file_path.to_path_buf();
            let current_name = temp_path.file_name()
                .ok_or_else(|| SaveError::Io("Invalid file path".to_string()))?;
            let temp_name = format!("{}.tmp", current_name.to_string_lossy());
            temp_path.set_file_name(temp_name);
            temp_path
        };

        // Serialize the data to JSON
        let json_data = self.to_json()?;

        // Write to temporary file first
        fs::write(&temp_file_path, json_data.as_bytes())
            .map_err(SaveError::from)?;

        // Atomically rename temp file to target file
        // This operation is atomic on most file systems and prevents corruption
        fs::rename(&temp_file_path, file_path)
            .map_err(SaveError::from)?;

        Ok(())
    }

    /// Loads pet data from the specified file path
    ///
    /// This function reads and deserializes SaveData from a JSON file,
    /// with comprehensive error handling.
    ///
    /// # Arguments
    /// * `file_path` - The file path to load from
    ///
    /// # Returns
    /// * `Ok(SaveData)` if load was successful
    /// * `Err(SaveError)` if any error occurred during the load process
    #[allow(dead_code)]
    pub fn load_pet<P: AsRef<Path>>(file_path: P) -> Result<SaveData, SaveError> {
        let file_path = file_path.as_ref();

        // Check if file exists
        if !file_path.exists() {
            return Err(SaveError::Io(format!("Save file not found: {}", file_path.display())));
        }

        // Read the file contents
        let json_data = fs::read_to_string(file_path)
            .map_err(SaveError::from)?;

        // Deserialize and validate the data
        Self::from_json(&json_data)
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

    // SaveError enum tests

    #[test]
    fn test_saveerror_display() {
        let io_error = SaveError::Io("File not found".to_string());
        assert_eq!(format!("{}", io_error), "I/O Error: File not found");

        let serialization_error = SaveError::Serialization("Invalid JSON".to_string());
        assert_eq!(format!("{}", serialization_error), "Serialization Error: Invalid JSON");

        let corruption_error = SaveError::Corruption("Data corrupted".to_string());
        assert_eq!(format!("{}", corruption_error), "Corruption Error: Data corrupted");

        let permission_error = SaveError::Permission("Access denied".to_string());
        assert_eq!(format!("{}", permission_error), "Permission Error: Access denied");

        let version_error = SaveError::Version("Unsupported version".to_string());
        assert_eq!(format!("{}", version_error), "Version Error: Unsupported version");

        let invalid_data_error = SaveError::InvalidData("Bad data".to_string());
        assert_eq!(format!("{}", invalid_data_error), "Invalid Data Error: Bad data");
    }

    #[test]
    fn test_saveerror_debug() {
        let error = SaveError::Io("Test error".to_string());
        let debug_str = format!("{:?}", error);
        assert!(debug_str.contains("Io"));
        assert!(debug_str.contains("Test error"));
    }

    #[test]
    fn test_saveerror_clone_and_partialeq() {
        let error1 = SaveError::Io("Same message".to_string());
        let error2 = SaveError::Io("Same message".to_string());
        let error3 = SaveError::Io("Different message".to_string());
        let error4 = SaveError::Permission("Same message".to_string());

        // Test Clone
        let cloned = error1.clone();
        assert_eq!(error1, cloned);

        // Test PartialEq
        assert_eq!(error1, error2);      // Same variant, same message
        assert_ne!(error1, error3);      // Same variant, different message
        assert_ne!(error1, error4);      // Different variant, same message
    }

    #[test]
    fn test_saveerror_from_io_error() {
        // Test file not found conversion
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "test file not found");
        let save_error = SaveError::from(io_error);
        match save_error {
            SaveError::Io(msg) => {
                assert!(msg.contains("File not found"));
                assert!(msg.contains("test file not found"));
            }
            _ => panic!("Expected IoError for NotFound"),
        }

        // Test permission denied conversion
        let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let save_error = SaveError::from(io_error);
        match save_error {
            SaveError::Permission(msg) => {
                assert!(msg.contains("Permission denied"));
                assert!(msg.contains("access denied"));
            }
            _ => panic!("Expected PermissionError for PermissionDenied"),
        }

        // Test other I/O error conversion
        let io_error = std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "unexpected end");
        let save_error = SaveError::from(io_error);
        match save_error {
            SaveError::Io(msg) => {
                assert!(msg.contains("I/O error"));
                assert!(msg.contains("unexpected end"));
            }
            _ => panic!("Expected IoError for other I/O errors"),
        }
    }

    #[test]
    fn test_saveerror_from_serde_json_error() {
        // Create an invalid JSON to trigger serde_json error
        let invalid_json = r#"{"invalid": json, syntax}"#;
        let json_error = serde_json::from_str::<SaveData>(invalid_json).unwrap_err();
        let save_error = SaveError::from(json_error);

        match save_error {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("JSON error"));
            }
            _ => panic!("Expected SerializationError from serde_json::Error"),
        }
    }

    #[test]
    fn test_saveerror_std_error_trait() {
        let error = SaveError::Io("test error".to_string());

        // Test that it implements std::error::Error
        let error_trait: &dyn std::error::Error = &error;
        assert!(error_trait.to_string().contains("I/O Error: test error"));

        // Test source (should be None for our custom errors)
        assert!(error_trait.source().is_none());
    }

    #[test]
    fn test_savedata_validate_success() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        assert!(save_data.validate().is_ok());
    }

    #[test]
    fn test_savedata_validate_empty_version() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = String::new(); // Empty version

        let result = save_data.validate();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected InvalidDataError for empty version"),
        }
    }

    #[test]
    fn test_savedata_validate_invalid_timestamps() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Make last_updated earlier than created_at
        save_data.last_updated = save_data.created_at - chrono::Duration::hours(1);

        let result = save_data.validate();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("last_updated is before created_at"));
            }
            _ => panic!("Expected CorruptionError for invalid timestamps"),
        }
    }

    #[test]
    fn test_savedata_validate_negative_lifetime() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.total_lifetime_hours = -1.0;

        let result = save_data.validate();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("total_lifetime_hours cannot be negative"));
            }
            _ => panic!("Expected InvalidDataError for negative lifetime"),
        }
    }

    #[test]
    fn test_savedata_validate_invalid_pet_stats() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Test invalid happiness (over 100)
        save_data.pet.happiness = 150;
        let result = save_data.validate();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Pet stats are outside valid range"));
            }
            _ => panic!("Expected InvalidDataError for invalid stats"),
        }

        // Reset and test invalid energy (over 100)
        save_data.pet.happiness = 50;
        save_data.pet.energy = 255; // Max u8 value, which is invalid for our 0-100 range
        let result = save_data.validate();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Pet stats are outside valid range"));
            }
            _ => panic!("Expected InvalidDataError for invalid energy"),
        }
    }

    #[test]
    fn test_savedata_to_json_success() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.to_json();
        assert!(result.is_ok());

        let json = result.unwrap();
        assert!(!json.is_empty());
        assert!(json.contains("version"));
        assert!(json.contains("pet"));
    }

    #[test]
    fn test_savedata_to_json_validation_failure() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = String::new(); // Invalid empty version

        let result = save_data.to_json();
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected InvalidDataError from to_json validation"),
        }
    }

    #[test]
    fn test_savedata_from_json_success() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);
        let json = save_data.to_json().unwrap();

        let result = SaveData::from_json(&json);
        assert!(result.is_ok());

        let loaded = result.unwrap();
        assert_eq!(loaded.version, save_data.version);
        assert_eq!(loaded.pet.happiness, save_data.pet.happiness);
    }

    #[test]
    fn test_savedata_from_json_empty_string() {
        let result = SaveData::from_json("");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("JSON string is empty"));
            }
            _ => panic!("Expected CorruptionError for empty JSON"),
        }
    }

    #[test]
    fn test_savedata_from_json_invalid_format() {
        let invalid_json = r#"{"invalid": "json", "missing": "fields"}"#;
        let result = SaveData::from_json(invalid_json);
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("Failed to deserialize SaveData"));
            }
            _ => panic!("Expected SerializationError for invalid JSON format"),
        }
    }

    #[test]
    fn test_savedata_from_json_validation_failure() {
        // Create JSON with invalid data (negative lifetime)
        let invalid_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 50,
                "health": 50,
                "hunger": 50,
                "energy": 50,
                "cleanliness": 50
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-17T00:00:00Z",
            "created_at": "2026-02-17T00:00:00Z",
            "total_lifetime_hours": -5.0
        }"#;

        let result = SaveData::from_json(invalid_json);
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("total_lifetime_hours cannot be negative"));
            }
            _ => panic!("Expected InvalidDataError from validation"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_success() {
        let result = SaveData::load_from_file_simulation("valid_file.json");
        assert!(result.is_ok());

        let save_data = result.unwrap();
        assert_eq!(save_data.version, "1.0.0");
    }

    #[test]
    fn test_load_from_file_simulation_not_found() {
        let result = SaveData::load_from_file_simulation("not_found.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("File not found"));
            }
            _ => panic!("Expected IoError for not found file"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_permission_error() {
        let result = SaveData::load_from_file_simulation("permission_denied.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Permission(msg) => {
                assert!(msg.contains("Permission denied"));
            }
            _ => panic!("Expected PermissionError"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_corruption() {
        let result = SaveData::load_from_file_simulation("corrupted_file.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("Save file is corrupted"));
            }
            _ => panic!("Expected CorruptionError"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_version_error() {
        let result = SaveData::load_from_file_simulation("invalid_version.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Version(msg) => {
                assert!(msg.contains("Unsupported save file version"));
            }
            _ => panic!("Expected VersionError"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_invalid_data() {
        let result = SaveData::load_from_file_simulation("invalid_data.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Pet data is invalid"));
            }
            _ => panic!("Expected InvalidDataError"),
        }
    }

    #[test]
    fn test_load_from_file_simulation_json_error() {
        let result = SaveData::load_from_file_simulation("json_error.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("Invalid JSON format"));
            }
            _ => panic!("Expected SerializationError"),
        }
    }

    #[test]
    fn test_save_to_file_simulation_success() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.save_to_file_simulation("valid_path.json");
        assert!(result.is_ok());
    }

    #[test]
    fn test_save_to_file_simulation_permission_error() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.save_to_file_simulation("permission_denied.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Permission(msg) => {
                assert!(msg.contains("Permission denied when writing file"));
            }
            _ => panic!("Expected PermissionError"),
        }
    }

    #[test]
    fn test_save_to_file_simulation_disk_full() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.save_to_file_simulation("disk_full.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("No space left on device"));
            }
            _ => panic!("Expected IoError for disk full"),
        }
    }

    #[test]
    fn test_save_to_file_simulation_serialize_fail() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.save_to_file_simulation("serialize_fail.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("Failed to serialize data"));
            }
            _ => panic!("Expected SerializationError"),
        }
    }

    #[test]
    fn test_save_to_file_simulation_invalid_data() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = String::new(); // Invalid data

        let result = save_data.save_to_file_simulation("valid_path.json");
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected InvalidDataError from validation"),
        }
    }

    #[test]
    fn test_saveerror_comprehensive_coverage() {
        // Test all SaveError variants are created and handled
        let errors = vec![
            SaveError::Io("test".to_string()),
            SaveError::Serialization("test".to_string()),
            SaveError::Corruption("test".to_string()),
            SaveError::Permission("test".to_string()),
            SaveError::Version("test".to_string()),
            SaveError::InvalidData("test".to_string()),
        ];

        for error in errors {
            // Test Display trait
            let display_str = format!("{}", error);
            assert!(!display_str.is_empty());
            assert!(display_str.contains("test"));

            // Test Debug trait
            let debug_str = format!("{:?}", error);
            assert!(!debug_str.is_empty());

            // Test Error trait
            let error_trait: &dyn std::error::Error = &error;
            assert!(!error_trait.to_string().is_empty());

            // Test Clone
            let _cloned = error.clone();
        }
    }

    // Directory utility tests

    #[test]
    fn test_get_save_directory_path() {
        let result = SaveData::get_save_directory_path();
        assert!(result.is_ok());

        let path = result.unwrap();

        // Path should end with digipet or .digipet
        let path_str = path.to_string_lossy();
        assert!(path_str.contains("digipet"));

        // Should be an absolute path
        assert!(path.is_absolute());
    }

    #[test]
    fn test_create_save_directory_success() {
        // This test creates a directory in the actual file system
        // We'll use a temporary directory to avoid polluting the user's system
        let temp_dir = std::env::temp_dir();
        let test_save_dir = temp_dir.join("digipet_test_create");

        // Clean up any existing test directory
        if test_save_dir.exists() {
            let _ = fs::remove_dir_all(&test_save_dir);
        }

        // Mock the save directory path by creating it directly
        let result = fs::create_dir_all(&test_save_dir);
        assert!(result.is_ok());

        // Verify directory was created
        assert!(test_save_dir.exists());
        assert!(test_save_dir.is_dir());

        // Clean up
        let _ = fs::remove_dir_all(&test_save_dir);
    }

    #[test]
    fn test_validate_save_path_success() {
        // Use system temp directory as a known valid directory
        let temp_dir = std::env::temp_dir();
        let result = SaveData::validate_save_path(&temp_dir);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_save_path_not_exists() {
        let non_existent = PathBuf::from("/this/path/should/not/exist/digipet_test");
        let result = SaveData::validate_save_path(&non_existent);
        assert!(result.is_err());

        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("Save directory does not exist"));
            }
            _ => panic!("Expected IoError for non-existent directory"),
        }
    }

    #[test]
    fn test_validate_save_path_not_directory() {
        // Create a temporary file to test with
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_file.txt");

        // Create the file
        fs::write(&test_file, "test content").expect("Failed to create test file");

        let result = SaveData::validate_save_path(&test_file);
        assert!(result.is_err());

        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("Save path is not a directory"));
            }
            _ => panic!("Expected IoError for file instead of directory"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_get_default_save_file_path() {
        let result = SaveData::get_default_save_file_path();
        assert!(result.is_ok());

        let file_path = result.unwrap();

        // Should end with digipet.json
        assert!(file_path.to_string_lossy().ends_with("digipet.json"));

        // Should be an absolute path
        assert!(file_path.is_absolute());

        // Parent directory should contain "digipet"
        if let Some(parent) = file_path.parent() {
            assert!(parent.to_string_lossy().contains("digipet"));
        }
    }

    #[test]
    fn test_ensure_save_directory() {
        let result = SaveData::ensure_save_directory();
        assert!(result.is_ok());

        let save_dir = result.unwrap();

        // Directory should exist after calling ensure_save_directory
        assert!(save_dir.exists());
        assert!(save_dir.is_dir());

        // Should contain "digipet" in the path
        assert!(save_dir.to_string_lossy().contains("digipet"));
    }

    #[test]
    fn test_directory_utilities_integration() {
        // Test the full flow: get path -> create directory -> validate -> get file path

        // Step 1: Get save directory path
        let dir_path = SaveData::get_save_directory_path();
        assert!(dir_path.is_ok());

        // Step 2: Create save directory (this might already exist)
        let created_dir = SaveData::create_save_directory();
        assert!(created_dir.is_ok());

        let save_dir = created_dir.unwrap();

        // Step 3: Validate the directory
        let validation = SaveData::validate_save_path(&save_dir);
        assert!(validation.is_ok());

        // Step 4: Get default save file path
        let file_path = SaveData::get_default_save_file_path();
        assert!(file_path.is_ok());

        let save_file = file_path.unwrap();
        assert!(save_file.parent().unwrap() == save_dir);
    }

    #[test]
    fn test_directory_path_structure() {
        let save_dir = SaveData::get_save_directory_path().unwrap();
        let file_path = SaveData::get_default_save_file_path().unwrap();

        // File path should be inside the save directory
        assert_eq!(file_path.parent().unwrap(), save_dir);

        // File should be named digipet.json
        assert_eq!(file_path.file_name().unwrap(), "digipet.json");
    }

    #[test]
    fn test_cross_platform_save_directory() {
        let save_dir = SaveData::get_save_directory_path().unwrap();
        let path_str = save_dir.to_string_lossy();

        // Should handle different platform conventions
        #[cfg(target_os = "windows")]
        {
            // On Windows, should be in AppData or user profile
            assert!(path_str.contains("AppData") || path_str.contains("Users"));
        }

        #[cfg(not(target_os = "windows"))]
        {
            // On Unix-like systems, should be in home directory with dot prefix
            assert!(path_str.contains("/.digipet"));
        }

        // Common checks for all platforms
        assert!(path_str.contains("digipet"));
        assert!(save_dir.is_absolute());
    }

    // Atomic save functionality tests

    #[test]
    fn test_save_pet_atomic_success() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        // Create temporary test directory and file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_atomic_save.json");

        // Clean up any existing test file
        if test_file.exists() {
            let _ = fs::remove_file(&test_file);
        }

        // Test atomic save
        let result = save_data.save_pet(&test_file);
        assert!(result.is_ok(), "Save should succeed");

        // Verify file was created and contains valid data
        assert!(test_file.exists(), "Save file should exist after save");

        let contents = fs::read_to_string(&test_file).expect("Should be able to read saved file");
        assert!(!contents.is_empty(), "Save file should not be empty");
        assert!(contents.contains("version"), "Save file should contain version");
        assert!(contents.contains("1.0.0"), "Save file should contain correct version");

        // Verify we can load the saved data back
        let loaded_data = SaveData::load_pet(&test_file).expect("Should be able to load saved data");
        assert_eq!(loaded_data.version, save_data.version);
        assert_eq!(loaded_data.pet.happiness, save_data.pet.happiness);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_pet_creates_temp_file_then_renames() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_temp_rename.json");
        let temp_file = temp_dir.join("digipet_test_temp_rename.json.tmp");

        // Clean up any existing files
        let _ = fs::remove_file(&test_file);
        let _ = fs::remove_file(&temp_file);

        // Save should succeed
        let result = save_data.save_pet(&test_file);
        assert!(result.is_ok(), "Save should succeed");

        // After save, main file should exist and temp file should not
        assert!(test_file.exists(), "Main save file should exist");
        assert!(!temp_file.exists(), "Temp file should not exist after successful save");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_pet_creates_parent_directory() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let nested_dir = temp_dir.join("digipet_test_nested").join("subdir");
        let test_file = nested_dir.join("digipet_save.json");

        // Clean up any existing directory
        if nested_dir.exists() {
            let _ = fs::remove_dir_all(&nested_dir);
        }

        // Parent directory should not exist initially
        assert!(!nested_dir.exists(), "Parent directory should not exist initially");

        // Save should succeed and create parent directory
        let result = save_data.save_pet(&test_file);
        assert!(result.is_ok(), "Save should succeed and create parent directories");

        // Verify directory and file were created
        assert!(nested_dir.exists(), "Parent directory should be created");
        assert!(test_file.exists(), "Save file should exist");

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir.join("digipet_test_nested"));
    }

    #[test]
    fn test_save_pet_invalid_data_fails() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = String::new(); // Invalid empty version

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_invalid.json");

        // Save should fail due to invalid data
        let result = save_data.save_pet(&test_file);
        assert!(result.is_err(), "Save should fail with invalid data");

        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected InvalidData error for empty version"),
        }

        // File should not be created when save fails
        assert!(!test_file.exists(), "File should not exist after failed save");
    }

    #[test]
    fn test_save_pet_permission_denied() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        // Try to save to an invalid/restricted path that should cause permission error
        // Use a path that's guaranteed to fail on most systems
        let invalid_path = if cfg!(windows) {
            PathBuf::from("C:\\Windows\\System32\\digipet_permission_test.json")
        } else {
            PathBuf::from("/root/digipet_permission_test.json")
        };

        let result = save_data.save_pet(&invalid_path);
        assert!(result.is_err(), "Save should fail with permission error");

        // Should get either Permission or Io error depending on the system
        match result.unwrap_err() {
            SaveError::Permission(_) | SaveError::Io(_) => {
                // Either error type is acceptable for permission issues
            }
            _ => panic!("Expected Permission or Io error for invalid path"),
        }
    }

    #[test]
    fn test_save_pet_invalid_file_path() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        // Use an empty path which should be invalid
        let result = save_data.save_pet("");
        assert!(result.is_err(), "Save should fail with invalid file path");

        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("Invalid file path") || msg.contains("No such file") || msg.contains("cannot be created"));
            }
            _ => panic!("Expected Io error for invalid file path"),
        }
    }

    #[test]
    fn test_load_pet_success() {
        let pet = Pet::new();
        let original_save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load.json");

        // First save the data
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Now load it back
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_ok(), "Load should succeed");

        let loaded_data = result.unwrap();
        assert_eq!(loaded_data.version, original_save_data.version);
        assert_eq!(loaded_data.pet.happiness, original_save_data.pet.happiness);
        assert_eq!(loaded_data.pet_state, original_save_data.pet_state);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_file_not_found() {
        let non_existent_file = PathBuf::from("/this/file/should/not/exist/digipet.json");

        let result = SaveData::load_pet(&non_existent_file);
        assert!(result.is_err(), "Load should fail for non-existent file");

        match result.unwrap_err() {
            SaveError::Io(msg) => {
                assert!(msg.contains("Save file not found"));
            }
            _ => panic!("Expected Io error for file not found"),
        }
    }

    #[test]
    fn test_load_pet_corrupted_file() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_corrupted.json");

        // Create a corrupted file (invalid JSON)
        let corrupted_data = r#"{"invalid": json, "missing": fields, corrupted}"#;
        fs::write(&test_file, corrupted_data).expect("Should write corrupted file");

        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Load should fail for corrupted file");

        match result.unwrap_err() {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("Failed to deserialize SaveData"));
            }
            _ => panic!("Expected Serialization error for corrupted file"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_load_roundtrip_with_modified_pet() {
        // Create pet with specific stats
        let mut pet = Pet::new();
        pet.set_happiness(75);
        pet.set_health(85);
        pet.set_hunger(40);
        pet.set_energy(90);
        pet.set_cleanliness(30);

        let mut save_data = SaveData::new(pet, PetState::Sad);
        save_data.add_lifetime_hours(123.45);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_roundtrip.json");

        // Save the data
        save_data.save_pet(&test_file).expect("Save should succeed");

        // Load it back
        let loaded_data = SaveData::load_pet(&test_file).expect("Load should succeed");

        // Verify all data matches exactly
        assert_eq!(loaded_data.version, save_data.version);
        assert_eq!(loaded_data.pet.happiness, save_data.pet.happiness);
        assert_eq!(loaded_data.pet.health, save_data.pet.health);
        assert_eq!(loaded_data.pet.hunger, save_data.pet.hunger);
        assert_eq!(loaded_data.pet.energy, save_data.pet.energy);
        assert_eq!(loaded_data.pet.cleanliness, save_data.pet.cleanliness);
        assert_eq!(loaded_data.pet_state, save_data.pet_state);
        assert_eq!(loaded_data.total_lifetime_hours, save_data.total_lifetime_hours);
        assert_eq!(loaded_data.created_at, save_data.created_at);
        assert_eq!(loaded_data.last_updated, save_data.last_updated);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_atomic_save_prevents_corruption() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_atomic.json");

        // Clean up any existing file
        let _ = fs::remove_file(&test_file);

        // Save data multiple times to ensure atomic operation works
        for i in 0..5 {
            let mut test_data = save_data.clone();
            test_data.pet.happiness = (i * 20) as u8; // Modify data for each iteration

            let result = test_data.save_pet(&test_file);
            assert!(result.is_ok(), "Save iteration {} should succeed", i);

            // Verify file exists and can be loaded after each save
            assert!(test_file.exists(), "File should exist after save {}", i);

            let loaded = SaveData::load_pet(&test_file).expect(&format!("Load should succeed after save {}", i));
            assert_eq!(loaded.pet.happiness, (i * 20) as u8, "Data should match for iteration {}", i);
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_pet_with_different_pet_states() {
        let pet = Pet::new();
        let temp_dir = std::env::temp_dir();

        let states = vec![PetState::Happy, PetState::Sad, PetState::Sick, PetState::Dead];

        for (i, state) in states.iter().enumerate() {
            let save_data = SaveData::new(pet.clone(), *state);
            let test_file = temp_dir.join(format!("digipet_test_state_{}.json", i));

            // Save should succeed for all states
            let result = save_data.save_pet(&test_file);
            assert!(result.is_ok(), "Save should succeed for state {:?}", state);

            // Load back and verify state is preserved
            let loaded = SaveData::load_pet(&test_file).expect("Load should succeed");
            assert_eq!(loaded.pet_state, *state, "Pet state should be preserved");

            // Clean up
            let _ = fs::remove_file(&test_file);
        }
    }
}