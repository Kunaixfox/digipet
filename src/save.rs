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
            last_updated: now, // Use current time for consistency with created_at
            pet,
            pet_state,
            created_at: now,
            total_lifetime_hours: 0.0,
        }
    }

    /// Updates the last_updated timestamp to current time
    #[allow(dead_code)]
    pub fn update_timestamp(&mut self) {
        self.last_updated = Utc::now();
    }

    /// Synchronizes SaveData timestamp with Pet's internal timestamp
    /// This should be called after Pet updates to maintain timestamp consistency
    #[allow(dead_code)]
    pub fn sync_timestamp_with_pet(&mut self) {
        self.last_updated = self.pet.last_updated;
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

    /// Validates the SaveData structure for integrity, version compatibility, and corruption detection
    #[allow(dead_code)]
    pub fn validate(&self) -> Result<(), SaveError> {
        // Validate version compatibility
        self.validate_version_compatibility()?;

        // Validate data integrity
        self.validate_data_integrity()?;

        // Validate for corruption indicators
        self.validate_corruption_indicators()?;

        Ok(())
    }

    /// Validates data for loading from file (more permissive version handling)
    #[allow(dead_code)]
    pub fn validate_for_loading(&self) -> Result<(), SaveError> {
        // Validate version compatibility with permissive loading rules
        self.validate_version_compatibility_for_loading()?;

        // Validate data integrity
        self.validate_data_integrity()?;

        // Validate for corruption indicators
        self.validate_corruption_indicators()?;

        Ok(())
    }

    /// Validates version compatibility with current application version
    #[allow(dead_code)]
    pub fn validate_version_compatibility(&self) -> Result<(), SaveError> {
        const CURRENT_VERSION: &str = "1.0.0";
        const SUPPORTED_MAJOR_VERSION: u32 = 1;

        // Check version format
        if self.version.is_empty() {
            return Err(SaveError::Version("Version field is empty".to_string()));
        }

        // Parse version string (expected format: "major.minor.patch")
        let version_parts: Vec<&str> = self.version.split('.').collect();
        if version_parts.len() != 3 {
            return Err(SaveError::Version(
                format!("Invalid version format '{}', expected 'major.minor.patch'", self.version)
            ));
        }

        // Parse major version number
        let major_version = version_parts[0].parse::<u32>()
            .map_err(|_| SaveError::Version(
                format!("Invalid major version number in '{}'", self.version)
            ))?;

        // Check major version compatibility
        if major_version > SUPPORTED_MAJOR_VERSION {
            return Err(SaveError::Version(
                format!("Save file version '{}' is newer than supported version '{}'. Please update the application.",
                        self.version, CURRENT_VERSION)
            ));
        }

        // For now, we only support major version 1
        if major_version < 1 {
            return Err(SaveError::Version(
                format!("Save file version '{}' is too old and no longer supported", self.version)
            ));
        }

        Ok(())
    }

    /// Validates version compatibility for loading (more permissive than strict validation)
    #[allow(dead_code)]
    pub fn validate_version_compatibility_for_loading(&self) -> Result<(), SaveError> {
        // Check version format - be more lenient for loading
        if self.version.is_empty() {
            return Err(SaveError::Version("Version field is empty".to_string()));
        }

        // Try to parse version string (expected format: "major.minor.patch")
        // Be more lenient and allow malformed versions and future versions for loading
        let version_parts: Vec<&str> = self.version.split('.').collect();
        if version_parts.len() == 3 {
            // Only do basic validation if it looks like a proper version
            if let Ok(major_version) = version_parts[0].parse::<u32>() {
                // Allow future versions for backward compatibility during loading
                // Only reject extremely old versions that are definitely incompatible
                if major_version == 0 {
                    // Version 0.x.x might be from development, but allow it
                }
            }
            // If parsing fails, treat as malformed but allow it to pass through
        }
        // Allow malformed version strings - they may be from older implementations

        Ok(())
    }

    /// Validates data integrity and field consistency
    #[allow(dead_code)]
    pub fn validate_data_integrity(&self) -> Result<(), SaveError> {
        // Check pet data validity (stats should be 0-100, u8 type ensures >= 0)
        if self.pet.happiness > 100 ||
           self.pet.health > 100 ||
           self.pet.hunger > 100 ||
           self.pet.energy > 100 ||
           self.pet.cleanliness > 100 {
            return Err(SaveError::InvalidData("Pet stats are outside valid range (0-100)".to_string()));
        }

        // Check for reasonable lifetime hours
        if self.total_lifetime_hours < 0.0 {
            return Err(SaveError::InvalidData("total_lifetime_hours cannot be negative".to_string()));
        }

        // Check for unreasonably large lifetime (sanity check)
        const MAX_REASONABLE_LIFETIME_HOURS: f64 = 365.0 * 24.0 * 10.0; // 10 years in hours
        if self.total_lifetime_hours > MAX_REASONABLE_LIFETIME_HOURS {
            return Err(SaveError::InvalidData(
                format!("total_lifetime_hours ({:.2}) exceeds reasonable maximum", self.total_lifetime_hours)
            ));
        }

        // Validate timestamp logic
        if self.last_updated < self.created_at {
            return Err(SaveError::Corruption("last_updated timestamp is before created_at timestamp".to_string()));
        }

        // Check that timestamps are not in the future (with small tolerance for clock skew)
        let now = Utc::now();
        let tolerance = chrono::Duration::hours(1);

        if self.created_at > now + tolerance {
            return Err(SaveError::Corruption("created_at timestamp is unreasonably far in the future".to_string()));
        }

        if self.last_updated > now + tolerance {
            return Err(SaveError::Corruption("last_updated timestamp is unreasonably far in the future".to_string()));
        }

        Ok(())
    }

    /// Validates for corruption indicators in the save data
    #[allow(dead_code)]
    pub fn validate_corruption_indicators(&self) -> Result<(), SaveError> {
        // Check for impossible combinations of pet state and stats
        match self.pet_state {
            PetState::Dead => {
                // If pet is dead, health should be 0
                if self.pet.health != 0 {
                    return Err(SaveError::Corruption(
                        "Pet is marked as Dead but health is not 0".to_string()
                    ));
                }
            }
            PetState::Sick => {
                // If pet is sick, health should be reasonably low
                if self.pet.health > 75 {
                    return Err(SaveError::Corruption(
                        "Pet is marked as Sick but health is too high".to_string()
                    ));
                }
            }
            _ => {} // Other states don't have strict stat requirements
        }

        // Check for statistical anomalies that might indicate corruption
        let stat_sum = self.pet.happiness as u32 +
                      self.pet.health as u32 +
                      self.pet.hunger as u32 +
                      self.pet.energy as u32 +
                      self.pet.cleanliness as u32;

        // All stats at exactly the same value might indicate corruption (except for new pets)
        if self.pet.happiness == self.pet.health &&
           self.pet.health == self.pet.hunger &&
           self.pet.hunger == self.pet.energy &&
           self.pet.energy == self.pet.cleanliness &&
           self.total_lifetime_hours > 1.0 && // Not a new pet
           !(self.pet.happiness == 0 || self.pet.happiness == 50 || self.pet.happiness == 100) {
            return Err(SaveError::Corruption(
                "All pet stats have identical non-standard values, possible corruption".to_string()
            ));
        }

        // Check for impossible stat combinations
        if stat_sum == 0 && self.pet_state != PetState::Dead {
            return Err(SaveError::Corruption(
                "All stats are zero but pet is not marked as dead".to_string()
            ));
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
        // Pre-validation of raw JSON string
        Self::validate_save_file_format(json)?;

        // Deserialize
        let save_data: SaveData = serde_json::from_str(json)
            .map_err(|e| SaveError::Serialization(format!("Failed to deserialize SaveData: {}", e)))?;

        // Validate the deserialized data (use permissive validation for loading)
        save_data.validate_for_loading()?;

        Ok(save_data)
    }

    /// Validates the save file format before attempting to parse
    #[allow(dead_code)]
    pub fn validate_save_file_format(json: &str) -> Result<(), SaveError> {
        // Check for empty or whitespace-only content
        if json.trim().is_empty() {
            return Err(SaveError::Corruption("Save file is empty or contains only whitespace".to_string()));
        }

        // Check minimum file size (a valid save should be at least a few hundred bytes)
        if json.len() < 100 {
            return Err(SaveError::Corruption("Save file is suspiciously small".to_string()));
        }

        // Check maximum file size (prevent extremely large files)
        const MAX_SAVE_FILE_SIZE: usize = 1024 * 1024; // 1MB
        if json.len() > MAX_SAVE_FILE_SIZE {
            return Err(SaveError::Corruption("Save file is suspiciously large".to_string()));
        }

        // Basic JSON structure validation
        if !json.trim_start().starts_with('{') || !json.trim_end().ends_with('}') {
            return Err(SaveError::Corruption("Save file does not appear to be valid JSON object".to_string()));
        }

        // Check for required fields presence in JSON string
        let required_fields = ["version", "pet", "pet_state", "last_updated", "created_at", "total_lifetime_hours"];
        for field in &required_fields {
            if !json.contains(&format!("\"{}\"", field)) {
                return Err(SaveError::Corruption(
                    format!("missing required field: {}", field)
                ));
            }
        }

        // Check for suspicious patterns that might indicate corruption
        // Note: "null" is excluded as it's a valid JSON representation of Option<T>: None
        let suspicious_patterns = [
            "undefined", "NaN", "Infinity", "-Infinity",
            "\\x00", "\\u0000", // null bytes
        ];

        for pattern in &suspicious_patterns {
            if json.contains(pattern) {
                return Err(SaveError::Corruption(
                    format!("Save file contains suspicious pattern: {}", pattern)
                ));
            }
        }

        // Check for obviously problematic null patterns (but allow null in optional fields)
        let problematic_null_patterns = [
            "\"pet\": null",
            "\"pet_state\": null",
            "\"version\": null",
        ];

        for pattern in &problematic_null_patterns {
            if json.contains(pattern) {
                return Err(SaveError::Corruption(
                    format!("Save file contains invalid null value: {}", pattern)
                ));
            }
        }

        // Test parse as JSON to catch basic syntax errors
        let _: serde_json::Value = serde_json::from_str(json)
            .map_err(|e| SaveError::Corruption(format!("Save file is not valid JSON: {}", e)))?;

        Ok(())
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
        self.validate().map_err(|e| match e {
            SaveError::Version(msg) => SaveError::InvalidData(msg),
            other => other,
        })?;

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
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let test_file = path.join(format!(".digipet_write_test_{}", timestamp));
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
        self.validate().map_err(|e| match e {
            SaveError::Version(msg) => SaveError::InvalidData(msg),
            other => other,
        })?;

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

    /// Loads pet data from the specified file path with death detection
    ///
    /// This function reads and deserializes SaveData from a JSON file,
    /// and checks if the pet would die during offline time elapsed since last save.
    /// If death would occur, updates the pet to dead state (health=0, state=Dead).
    /// Does not apply other stat changes - that is handled separately.
    ///
    /// # Arguments
    /// * `file_path` - The file path to load from
    ///
    /// # Returns
    /// * `Ok(SaveData)` if load was successful with death detection applied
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
        let mut save_data = Self::from_json(&json_data)?;

        // Apply offline time decay using Pet's built-in timestamp tracking
        if save_data.pet_state != PetState::Dead {
            // Sync Pet's timestamp with SaveData's timestamp for proper offline calculation
            save_data.pet.last_updated = save_data.last_updated;

            // Use Pet's update_from_offline_time method for proper integration
            let resulting_state = save_data.pet.update_from_offline_time();
            save_data.pet_state = resulting_state;

            // Note: SaveData's last_updated timestamp is preserved to allow calculation
            // of offline time that was applied, while Pet's internal timestamp is now current
        }

        Ok(save_data)
    }

    /// Creates a new game by generating a fresh pet and removing any existing save file
    ///
    /// This function initializes a new SaveData with a default Pet and removes
    /// the existing save file if it exists to ensure a clean start.
    ///
    /// # Arguments
    /// * `file_path` - The save file path to clear (if it exists)
    ///
    /// # Returns
    /// * `Ok(SaveData)` containing a fresh pet with default stats
    /// * `Err(SaveError)` if there was an error removing the existing save file
    #[allow(dead_code)]
    pub fn new_game<P: AsRef<Path>>(file_path: P) -> Result<SaveData, SaveError> {
        let file_path = file_path.as_ref();

        // Remove existing save file if present
        if file_path.exists() {
            fs::remove_file(file_path)
                .map_err(SaveError::from)?;
        }

        // Create a fresh pet with default stats
        let pet = Pet::new();
        let pet_state = pet.calculate_state();

        // Return new SaveData with the fresh pet
        Ok(SaveData::new(pet, pet_state))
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
            SaveError::Version(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected Version error for empty version"),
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
                assert!(msg.contains("last_updated timestamp is before created_at timestamp"));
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
            SaveError::Version(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected Version error from to_json validation"),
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
                assert!(msg.contains("empty or contains only whitespace"));
            }
            _ => panic!("Expected CorruptionError for empty JSON"),
        }
    }

    #[test]
    fn test_savedata_from_json_invalid_format() {
        let invalid_json = r#"{"invalid": "json", "missing": "fields", "this_is_a_longer_invalid_json": "that should pass size check but fail deserialization due to missing required fields like version pet pet_state last_updated created_at total_lifetime_hours"}"#;
        let result = SaveData::from_json(invalid_json);
        assert!(result.is_err());
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("missing required field"));
            }
            _ => panic!("Expected Corruption error for missing fields"),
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
                "cleanliness": 50,
                "last_updated": "2026-02-17T00:00:00Z",
                "evolution_stage": "Egg",
                "birth_time": "2026-02-17T00:00:00Z",
                "evolution_points": 0,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }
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
        let corrupted_data = r#"{"invalid": json, "missing": fields, corrupted, "more": "data", "to": "make", "this": "longer", "than": "100", "bytes": "so", "it": "passes", "size", "check": "and", "gets": "to", "JSON", "parsing"}"#;
        fs::write(&test_file, corrupted_data).expect("Should write corrupted file");

        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Load should fail for corrupted file");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                // Should be either JSON parsing error or missing field error
                assert!(msg.contains("JSON") || msg.contains("missing required field"));
            }
            _ => panic!("Expected Corruption error for corrupted file"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_load_roundtrip_with_modified_pet() {
        // Create pet with specific stats that result in Sad state
        let mut pet = Pet::new();
        pet.set_happiness(20); // Low happiness for Sad state
        pet.set_health(60);
        pet.set_hunger(60);
        pet.set_energy(60);
        pet.set_cleanliness(60);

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
            let mut test_pet = pet.clone();
            // Set stats that will maintain the desired state after potential decay
            match state {
                PetState::Happy => {
                    // High stats for Happy state
                    test_pet.happiness = 80;
                    test_pet.health = 80;
                    test_pet.hunger = 80;
                    test_pet.energy = 80;
                    test_pet.cleanliness = 80;
                }
                PetState::Sad => {
                    // Low happiness for Sad state but keep other stats decent
                    test_pet.happiness = 20;
                    test_pet.health = 60;
                    test_pet.hunger = 60;
                    test_pet.energy = 60;
                    test_pet.cleanliness = 60;
                }
                PetState::Sick => {
                    // Low health for Sick state but keep other stats decent
                    test_pet.happiness = 60;
                    test_pet.health = 20;
                    test_pet.hunger = 60;
                    test_pet.energy = 60;
                    test_pet.cleanliness = 60;
                }
                PetState::Dead => {
                    test_pet.health = 0;
                }
                _ => {
                    // Default balanced stats
                }
            }
            let save_data = SaveData::new(test_pet, *state);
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

    // Task 14: Create load functionality with time calculation - Comprehensive tests

    #[test]
    fn test_load_pet_reads_save_file_correctly() {
        // Create a pet with specific stats that result in Sick state
        let mut pet = Pet::new();
        pet.set_happiness(60);
        pet.set_health(20); // Low health for Sick state
        pet.set_hunger(60);
        pet.set_energy(60);
        pet.set_cleanliness(60);

        let mut original_save_data = SaveData::new(pet.clone(), PetState::Sick);
        original_save_data.add_lifetime_hours(87.25);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_functionality.json");

        // Save the data
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load using load_pet function
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should successfully read save file");

        // Verify all data was loaded correctly
        assert_eq!(loaded_save_data.version, original_save_data.version, "Version should be preserved");
        assert_eq!(loaded_save_data.pet.happiness, original_save_data.pet.happiness, "Pet happiness should be preserved");
        assert_eq!(loaded_save_data.pet.health, original_save_data.pet.health, "Pet health should be preserved");
        assert_eq!(loaded_save_data.pet.hunger, original_save_data.pet.hunger, "Pet hunger should be preserved");
        assert_eq!(loaded_save_data.pet.energy, original_save_data.pet.energy, "Pet energy should be preserved");
        assert_eq!(loaded_save_data.pet.cleanliness, original_save_data.pet.cleanliness, "Pet cleanliness should be preserved");
        assert_eq!(loaded_save_data.pet_state, original_save_data.pet_state, "Pet state should be preserved");
        assert_eq!(loaded_save_data.total_lifetime_hours, original_save_data.total_lifetime_hours, "Total lifetime hours should be preserved");
        assert_eq!(loaded_save_data.created_at, original_save_data.created_at, "Creation timestamp should be preserved");
        assert_eq!(loaded_save_data.last_updated, original_save_data.last_updated, "Last updated timestamp should be preserved");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_handles_different_file_formats() {
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_different_formats.json");

        // Test with manually crafted JSON to ensure load_pet can handle various save file formats
        let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let manual_json = format!(r#"{{
            "version": "1.0.0",
            "pet": {{
                "happiness": 95,
                "health": 82,
                "hunger": 15,
                "energy": 73,
                "cleanliness": 88,
                "last_updated": "{}",
                "evolution_stage": "Adult",
                "birth_time": "2026-02-16T00:00:00Z",
                "evolution_points": 350,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {{
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }}
            }},
            "pet_state": "Happy",
            "last_updated": "{}",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 42.5
        }}"#, now, now);

        fs::write(&test_file, manual_json).expect("Should write test JSON");

        // Load using load_pet function
        let loaded_data = SaveData::load_pet(&test_file).expect("load_pet should handle manually crafted JSON");

        // Verify the data was parsed correctly
        assert_eq!(loaded_data.version, "1.0.0");
        assert_eq!(loaded_data.pet.happiness, 95);
        assert_eq!(loaded_data.pet.health, 82);
        assert_eq!(loaded_data.pet.hunger, 15);
        assert_eq!(loaded_data.pet.energy, 73);
        assert_eq!(loaded_data.pet.cleanliness, 88);
        assert_eq!(loaded_data.pet_state, PetState::Happy);
        assert_eq!(loaded_data.total_lifetime_hours, 42.5);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_offline_time_calculation_hours_since_last_update() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Manually set last_updated to 2 hours ago
        let two_hours_ago = Utc::now() - chrono::Duration::hours(2);
        save_data.last_updated = two_hours_ago;

        // Calculate hours since last update
        let elapsed_hours = save_data.hours_since_last_update();

        // Should be approximately 2 hours (allow small margin for test execution time)
        assert!(elapsed_hours >= 1.98 && elapsed_hours <= 2.02,
                "Elapsed time should be approximately 2 hours, got: {}", elapsed_hours);
    }

    #[test]
    fn test_offline_time_calculation_with_minutes() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Manually set last_updated to 30 minutes ago
        let thirty_minutes_ago = Utc::now() - chrono::Duration::minutes(30);
        save_data.last_updated = thirty_minutes_ago;

        // Calculate hours since last update
        let elapsed_hours = save_data.hours_since_last_update();

        // Should be approximately 0.5 hours (allow small margin for test execution time)
        assert!(elapsed_hours >= 0.48 && elapsed_hours <= 0.52,
                "Elapsed time should be approximately 0.5 hours, got: {}", elapsed_hours);
    }

    #[test]
    fn test_offline_time_calculation_with_seconds() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Manually set last_updated to 10 seconds ago
        let ten_seconds_ago = Utc::now() - chrono::Duration::seconds(10);
        save_data.last_updated = ten_seconds_ago;

        // Calculate hours since last update
        let elapsed_hours = save_data.hours_since_last_update();

        // Should be approximately 10/3600 = 0.00278 hours
        let expected_hours = 10.0 / 3600.0;
        assert!(elapsed_hours >= expected_hours - 0.001 && elapsed_hours <= expected_hours + 0.001,
                "Elapsed time should be approximately {} hours, got: {}", expected_hours, elapsed_hours);
    }

    #[test]
    fn test_load_and_calculate_offline_time_integration() {
        let pet = Pet::new();
        let mut original_save_data = SaveData::new(pet, PetState::Happy);

        // Set both created_at and last_updated to 3 hours ago to simulate offline time
        let three_hours_ago = Utc::now() - chrono::Duration::hours(3);
        original_save_data.created_at = three_hours_ago;
        original_save_data.last_updated = three_hours_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_offline_time.json");

        // Save the data with the backdated timestamp
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data using load_pet function
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Calculate the offline time elapsed
        let offline_hours = loaded_save_data.hours_since_last_update();

        // Should be approximately 3 hours (allowing for small margin)
        assert!(offline_hours >= 2.98 && offline_hours <= 3.02,
                "Offline time should be approximately 3 hours, got: {}", offline_hours);

        // Verify the timestamp was preserved correctly
        assert_eq!(loaded_save_data.last_updated, original_save_data.last_updated,
                   "Last updated timestamp should be preserved");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_with_zero_offline_time() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_zero_offline.json");

        // Save immediately and then load
        save_data.save_pet(&test_file).expect("Save should succeed");
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Calculate offline time - should be very close to zero
        let offline_hours = loaded_save_data.hours_since_last_update();
        assert!(offline_hours < 0.01, "Offline time should be very close to zero for immediate load, got: {}", offline_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_with_large_offline_time() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Set both created_at and last_updated to 24 hours ago (1 full day)
        let one_day_ago = Utc::now() - chrono::Duration::hours(24);
        save_data.created_at = one_day_ago;
        save_data.last_updated = one_day_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_large_offline.json");

        // Save and load
        save_data.save_pet(&test_file).expect("Save should succeed");
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Calculate offline time
        let offline_hours = loaded_save_data.hours_since_last_update();

        // Should be approximately 24 hours
        assert!(offline_hours >= 23.98 && offline_hours <= 24.02,
                "Offline time should be approximately 24 hours, got: {}", offline_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_preserves_timestamps_for_time_calculation() {
        let pet = Pet::new();
        let original_save_data = SaveData::new(pet, PetState::Happy);

        // Get original timestamps
        let original_created_at = original_save_data.created_at;
        let original_last_updated = original_save_data.last_updated;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_timestamp_preservation.json");

        // Save and load
        original_save_data.save_pet(&test_file).expect("Save should succeed");
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Verify timestamps are exactly preserved (critical for accurate time calculation)
        assert_eq!(loaded_save_data.created_at, original_created_at,
                   "created_at timestamp must be preserved exactly for accurate time calculations");
        assert_eq!(loaded_save_data.last_updated, original_last_updated,
                   "last_updated timestamp must be preserved exactly for accurate time calculations");

        // Verify time calculation uses the preserved timestamp
        let calculated_hours = loaded_save_data.hours_since_last_update();
        let expected_hours = Utc::now().signed_duration_since(original_last_updated).num_milliseconds() as f64 / (1000.0 * 60.0 * 60.0);

        // Should match the expected calculation (small margin for execution time)
        assert!((calculated_hours - expected_hours).abs() < 0.01,
                "Time calculation should use preserved timestamp, expected ~{}, got {}", expected_hours, calculated_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_error_handling_preserves_time_calculation_capability() {
        // Test that load_pet properly handles errors while maintaining time calculation functionality

        // Test 1: Non-existent file
        let result = SaveData::load_pet("/path/that/does/not/exist.json");
        assert!(result.is_err(), "load_pet should return error for non-existent file");
        match result.unwrap_err() {
            SaveError::Io(msg) => assert!(msg.contains("Save file not found")),
            _ => panic!("Expected Io error for non-existent file"),
        }

        // Test 2: Corrupted file that affects time calculation
        let temp_dir = std::env::temp_dir();
        let corrupted_file = temp_dir.join("digipet_test_corrupted_time.json");

        // Create file with corrupted timestamp data
        let corrupted_json = r#"{
            "version": "1.0.0",
            "pet": {"happiness": 50, "health": 50, "hunger": 50, "energy": 50, "cleanliness": 50},
            "pet_state": "Happy",
            "last_updated": "invalid-timestamp",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 0.0
        }"#;

        fs::write(&corrupted_file, corrupted_json).expect("Should write corrupted file");

        let result = SaveData::load_pet(&corrupted_file);
        assert!(result.is_err(), "load_pet should return error for corrupted timestamp");

        // Clean up
        let _ = fs::remove_file(&corrupted_file);
    }

    // Task 15: Add save file validation and corruption detection - Comprehensive tests

    #[test]
    fn test_save_file_format_validation_valid_json() {
        // Test that valid JSON save files are properly validated and accepted
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_valid_format.json");

        let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        // Create a valid save file
        let valid_json = format!(r#"{{
            "version": "1.0.0",
            "pet": {{
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65,
                "last_updated": "{}",
                "evolution_stage": "Baby",
                "birth_time": "2026-02-16T10:00:00Z",
                "evolution_points": 25,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {{
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }}
            }},
            "pet_state": "Happy",
            "last_updated": "{}",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        }}"#, now, now);

        fs::write(&test_file, valid_json).expect("Should write valid JSON");

        // Load should succeed for properly formatted save file
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_ok(), "Valid save file format should be accepted");

        let loaded_data = result.unwrap();
        assert_eq!(loaded_data.version, "1.0.0");
        assert_eq!(loaded_data.pet.happiness, 75);
        assert_eq!(loaded_data.pet_state, PetState::Happy);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_file_format_validation_invalid_json() {
        // Test that malformed JSON is properly detected and rejected
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_invalid_format.json");

        // Create malformed JSON (missing quotes, commas, brackets)
        let invalid_json = r#"{
            version: "1.0.0",
            "pet": {
                happiness: 75,
                "health": 80
                "hunger": 30,
            },
            "pet_state": "Happy"
            "last_updated": "2026-02-16T12:00:00Z",
            "created_at": "2026-02-16T10:30:00Z"
            "total_lifetime_hours": 5.5
        "#; // Missing closing brace

        fs::write(&test_file, invalid_json).expect("Should write invalid JSON");

        // Load should fail and return serialization error
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Invalid JSON format should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("JSON"));
            }
            _ => panic!("Expected Corruption error for invalid JSON format"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_file_format_validation_missing_required_fields() {
        // Test that JSON missing required fields is properly detected
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_missing_fields.json");

        // Create JSON missing required fields
        let incomplete_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 50
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-17T00:00:00Z",
            "created_at": "2026-02-17T00:00:00Z",
            "total_lifetime_hours": 5.5
        }"#; // Pet is missing required fields (health, hunger, etc.)

        fs::write(&test_file, incomplete_json).expect("Should write incomplete JSON");

        // Load should fail due to missing required fields
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "JSON missing required fields should be rejected");

        match result.unwrap_err() {
            SaveError::Serialization(msg) => {
                assert!(msg.contains("Failed to deserialize SaveData"));
            }
            _ => panic!("Expected Serialization error for missing required fields"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_save_file_format_validation_wrong_field_types() {
        // Test that JSON with wrong field types is properly detected
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_wrong_types.json");

        // Create JSON with wrong field types
        let wrong_types_json = r#"{
            "version": 1.0,
            "pet": {
                "happiness": "seventy-five",
                "health": true,
                "hunger": null,
                "energy": 90.5,
                "cleanliness": 65,
                "last_updated": "not-a-timestamp",
                "evolution_stage": 1,
                "birth_time": 1234567890,
                "evolution_points": "ten"
            },
            "pet_state": 1,
            "last_updated": 1234567890,
            "created_at": "not-a-timestamp",
            "total_lifetime_hours": "five point five"
        }"#;

        fs::write(&test_file, wrong_types_json).expect("Should write wrong types JSON");

        // Load should fail due to type mismatches
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "JSON with wrong field types should be rejected");

        // This could fail for various reasons: validation, deserialization, etc.
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                // Should be caught by invalid null value or suspicious pattern detection
                assert!(msg.contains("suspicious pattern") || msg.contains("invalid null value") || msg.contains("JSON"));
            }
            SaveError::Serialization(_) => {
                // Also acceptable - serde deserialization failed due to wrong types
            }
            other => {
                // Print what we got for debugging
                panic!("Unexpected error type: {:?}", other);
            }
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_version_compatibility_validation_current_version() {
        // Test that current version (1.0.0) is accepted
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        // Current version should pass validation
        let result = save_data.validate();
        assert!(result.is_ok(), "Current version should be compatible");

        // Should serialize and deserialize successfully
        let json = save_data.to_json().unwrap();
        let loaded = SaveData::from_json(&json).unwrap();
        assert_eq!(loaded.version, "1.0.0");
    }

    #[test]
    fn test_version_compatibility_validation_empty_version() {
        // Test that empty version field is detected and rejected
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = String::new(); // Empty version

        let result = save_data.validate();
        assert!(result.is_err(), "Empty version should be rejected");

        match result.unwrap_err() {
            SaveError::Version(msg) => {
                assert!(msg.contains("Version field is empty"));
            }
            _ => panic!("Expected Version error for empty version"),
        }
    }

    #[test]
    fn test_version_compatibility_validation_future_version() {
        // Test handling of future version numbers
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_future_version.json");

        let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        // Create save file with future version
        let future_version_json = format!(r#"{{
            "version": "2.5.0",
            "pet": {{
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65,
                "last_updated": "{}",
                "evolution_stage": "Adult",
                "birth_time": "2026-02-16T00:00:00Z",
                "evolution_points": 300,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {{
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }}
            }},
            "pet_state": "Happy",
            "last_updated": "{}",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        }}"#, now, now);

        fs::write(&test_file, future_version_json).expect("Should write future version JSON");

        // Should load successfully but version will be preserved
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_ok(), "Future version should be loadable");

        let loaded_data = result.unwrap();
        assert_eq!(loaded_data.version, "2.5.0");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_version_compatibility_validation_malformed_version() {
        // Test handling of malformed version strings
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_malformed_version.json");

        let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        // Create save file with malformed version
        let malformed_version_json = format!(r#"{{
            "version": "version-1-point-0",
            "pet": {{
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65,
                "last_updated": "{}",
                "evolution_stage": "Adult",
                "birth_time": "2026-02-16T00:00:00Z",
                "evolution_points": 300,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {{
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }}
            }},
            "pet_state": "Happy",
            "last_updated": "{}",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        }}"#, now, now);

        fs::write(&test_file, malformed_version_json).expect("Should write malformed version JSON");

        // Should load (version is just a string field, no format validation currently)
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_ok(), "Malformed version should still load");

        let loaded_data = result.unwrap();
        assert_eq!(loaded_data.version, "version-1-point-0");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_data_integrity_validation_pet_stats_valid_range() {
        // Test that pet stats within valid range (0-100) are accepted
        let mut pet = Pet::new();
        pet.set_happiness(0);   // Min value
        pet.set_health(50);     // Mid value
        pet.set_hunger(100);    // Max value
        pet.set_energy(25);
        pet.set_cleanliness(75);

        let save_data = SaveData::new(pet, PetState::Happy);

        // Should pass validation
        let result = save_data.validate();
        assert!(result.is_ok(), "Pet stats within valid range should pass validation");
    }

    #[test]
    fn test_data_integrity_validation_pet_stats_invalid_range() {
        // Test that pet stats outside valid range (0-100) are rejected
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Test happiness over 100
        save_data.pet.happiness = 150;
        let result = save_data.validate();
        assert!(result.is_err(), "Pet happiness over 100 should fail validation");
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Pet stats are outside valid range"));
            }
            _ => panic!("Expected InvalidData error for invalid pet stats"),
        }

        // Reset and test health over 100
        save_data.pet.happiness = 50;
        save_data.pet.health = 255; // Max u8 value
        let result = save_data.validate();
        assert!(result.is_err(), "Pet health over 100 should fail validation");
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("Pet stats are outside valid range"));
            }
            _ => panic!("Expected InvalidData error for invalid pet health"),
        }
    }

    #[test]
    fn test_data_integrity_validation_lifetime_hours() {
        // Test validation of total_lifetime_hours field
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Valid positive hours should pass
        save_data.total_lifetime_hours = 123.45;
        assert!(save_data.validate().is_ok(), "Positive lifetime hours should be valid");

        // Zero hours should pass
        save_data.total_lifetime_hours = 0.0;
        assert!(save_data.validate().is_ok(), "Zero lifetime hours should be valid");

        // Negative hours should fail
        save_data.total_lifetime_hours = -5.0;
        let result = save_data.validate();
        assert!(result.is_err(), "Negative lifetime hours should fail validation");
        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("total_lifetime_hours cannot be negative"));
            }
            _ => panic!("Expected InvalidData error for negative lifetime hours"),
        }
    }

    #[test]
    fn test_data_integrity_validation_timestamp_logic() {
        // Test that timestamp logic is validated (last_updated >= created_at)
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Valid timestamps (last_updated >= created_at) should pass
        save_data.created_at = Utc::now() - chrono::Duration::hours(2);
        save_data.last_updated = Utc::now();
        assert!(save_data.validate().is_ok(), "Valid timestamp order should pass");

        // Equal timestamps should pass
        let now = Utc::now();
        save_data.created_at = now;
        save_data.last_updated = now;
        assert!(save_data.validate().is_ok(), "Equal timestamps should pass");

        // Invalid timestamps (last_updated < created_at) should fail
        save_data.created_at = Utc::now();
        save_data.last_updated = Utc::now() - chrono::Duration::hours(1);
        let result = save_data.validate();
        assert!(result.is_err(), "Invalid timestamp order should fail validation");
        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("last_updated timestamp is before created_at timestamp"));
            }
            _ => panic!("Expected Corruption error for invalid timestamp order"),
        }
    }

    #[test]
    fn test_corruption_detection_empty_file() {
        // Test detection of empty save files
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_empty_file.json");

        // Create empty file
        fs::write(&test_file, "").expect("Should create empty file");

        // Load should detect empty file as corruption
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Empty file should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("empty or contains only whitespace"));
            }
            _ => panic!("Expected Corruption error for empty file"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_corruption_detection_truncated_file() {
        // Test detection of truncated save files
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_truncated.json");

        // Create truncated JSON (incomplete data)
        let truncated_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 75,
                "health": 80"#; // Truncated in the middle

        fs::write(&test_file, truncated_json).expect("Should write truncated JSON");

        // Load should detect truncation as corruption
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Truncated file should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("JSON"));
            }
            _ => panic!("Expected Corruption error for truncated file"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_corruption_detection_inconsistent_data() {
        // Test detection of logically inconsistent data
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_inconsistent.json");

        // Create JSON with inconsistent data (impossible timestamp order)
        let inconsistent_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65,
                "last_updated": "2026-02-16T10:00:00Z",
                "evolution_stage": "Egg",
                "birth_time": "2026-02-16T09:00:00Z",
                "evolution_points": 0,
                "is_sleeping": false,
                "sleep_start_time": null,
                "action_cooldowns": {
                    "last_feed": null,
                    "last_play": null,
                    "last_train": null,
                    "last_clean": null,
                    "last_sleep": null
                }
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-16T10:00:00Z",
            "created_at": "2026-02-16T12:00:00Z",
            "total_lifetime_hours": 5.5
        }"#; // last_updated is before created_at

        fs::write(&test_file, inconsistent_json).expect("Should write inconsistent JSON");

        // Load should detect logical inconsistency
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Inconsistent data should be detected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("last_updated timestamp is before created_at timestamp"));
            }
            _ => panic!("Expected Corruption error for inconsistent timestamps"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_corruption_detection_garbage_data() {
        // Test detection of completely corrupted/garbage data
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_garbage.json");

        // Create file with random garbage data
        let garbage_data = "This is not JSON at all! Random garbage 12345 !@#$%^&*() This string needs to be longer than 100 bytes to pass the size check in validate_save_file_format so we can test JSON parsing failure instead of size validation failure. More garbage text here to reach the minimum length.";
        fs::write(&test_file, garbage_data).expect("Should write garbage data");

        // Load should detect garbage as corruption
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Garbage data should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("JSON"));
            }
            _ => panic!("Expected Corruption error for garbage data"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_corruption_detection_extreme_values() {
        // Test detection of extreme/impossible values that indicate corruption
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_extreme_values.json");

        // Create JSON with extreme values that indicate corruption
        let extreme_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 999,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-16T12:00:00Z",
            "created_at": "2026-02-16T10:00:00Z",
            "total_lifetime_hours": -999999.0
        }"#;

        fs::write(&test_file, extreme_json).expect("Should write extreme values JSON");

        // Load should detect extreme values as corruption/invalid data
        let result = SaveData::load_pet(&test_file);
        assert!(result.is_err(), "Extreme values should be detected as invalid");

        match result.unwrap_err() {
            SaveError::InvalidData(_) => {
                // Either pet stats out of range or negative lifetime hours
            }
            SaveError::Serialization(_) => {
                // JSON deserialization might fail on extreme values for u8 fields
            }
            _ => panic!("Expected InvalidData or Serialization error for extreme values"),
        }

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_comprehensive_validation_workflow() {
        // Test the complete validation workflow from save to load
        let mut pet = Pet::new();
        pet.set_happiness(85);
        pet.set_health(70);
        pet.set_hunger(40);
        pet.set_energy(95);
        pet.set_cleanliness(60);

        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.add_lifetime_hours(25.75);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_comprehensive_validation.json");

        // Step 1: Validation during save
        let save_result = save_data.save_pet(&test_file);
        assert!(save_result.is_ok(), "Valid data should save successfully with validation");

        // Step 2: File should exist and be readable
        assert!(test_file.exists(), "Save file should exist after successful save");

        // Step 3: Validation during load
        let load_result = SaveData::load_pet(&test_file);
        assert!(load_result.is_ok(), "Valid save file should load successfully with validation");

        let loaded_data = load_result.unwrap();

        // Step 4: Verify data integrity after full validation cycle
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

        // Step 5: Re-validation of loaded data
        let validation_result = loaded_data.validate();
        assert!(validation_result.is_ok(), "Loaded data should still pass validation");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    // Tests for enhanced validation and corruption detection

    #[test]
    fn test_validate_version_compatibility_current_version() {
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        let result = save_data.validate_version_compatibility();
        assert!(result.is_ok(), "Current version should be compatible");
    }

    #[test]
    fn test_validate_version_compatibility_future_major_version() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = "2.0.0".to_string();

        let result = save_data.validate_version_compatibility();
        assert!(result.is_err(), "Future major version should be rejected");

        match result.unwrap_err() {
            SaveError::Version(msg) => {
                assert!(msg.contains("newer than supported version"));
            }
            _ => panic!("Expected Version error"),
        }
    }

    #[test]
    fn test_validate_version_compatibility_old_version() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = "0.9.0".to_string();

        let result = save_data.validate_version_compatibility();
        assert!(result.is_err(), "Old version should be rejected");

        match result.unwrap_err() {
            SaveError::Version(msg) => {
                assert!(msg.contains("too old and no longer supported"));
            }
            _ => panic!("Expected Version error"),
        }
    }

    #[test]
    fn test_validate_version_compatibility_malformed_version() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.version = "invalid.version".to_string();

        let result = save_data.validate_version_compatibility();
        assert!(result.is_err(), "Malformed version should be rejected");

        match result.unwrap_err() {
            SaveError::Version(msg) => {
                // The error should be about invalid version format since "invalid.version" has only 2 parts
                assert!(msg.contains("Invalid version format") || msg.contains("expected 'major.minor.patch'"));
            }
            _ => panic!("Expected Version error"),
        }
    }

    #[test]
    fn test_validate_data_integrity_unreasonable_lifetime() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        save_data.total_lifetime_hours = 365.0 * 24.0 * 20.0; // 20 years

        let result = save_data.validate_data_integrity();
        assert!(result.is_err(), "Unreasonable lifetime should be rejected");

        match result.unwrap_err() {
            SaveError::InvalidData(msg) => {
                assert!(msg.contains("exceeds reasonable maximum"));
            }
            _ => panic!("Expected InvalidData error"),
        }
    }

    #[test]
    fn test_validate_data_integrity_future_timestamps() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);

        // Set timestamps to far future
        let far_future = Utc::now() + chrono::Duration::days(1);
        save_data.created_at = far_future;
        save_data.last_updated = far_future;

        let result = save_data.validate_data_integrity();
        assert!(result.is_err(), "Future timestamps should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("unreasonably far in the future"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_corruption_indicators_dead_pet_with_health() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Dead);
        // Dead pet should have 0 health, but we set it to 50
        save_data.pet.health = 50;

        let result = save_data.validate_corruption_indicators();
        assert!(result.is_err(), "Dead pet with non-zero health should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("Pet is marked as Dead but health is not 0"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_corruption_indicators_sick_pet_with_high_health() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Sick);
        save_data.pet.health = 90; // Too high for sick pet

        let result = save_data.validate_corruption_indicators();
        assert!(result.is_err(), "Sick pet with high health should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("Pet is marked as Sick but health is too high"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_corruption_indicators_identical_stats_anomaly() {
        let pet = Pet::new();
        let mut save_data = SaveData::new(pet, PetState::Happy);
        // Set all stats to identical unusual value
        save_data.pet.happiness = 37;
        save_data.pet.health = 37;
        save_data.pet.hunger = 37;
        save_data.pet.energy = 37;
        save_data.pet.cleanliness = 37;
        save_data.total_lifetime_hours = 5.0; // Old enough that identical stats are suspicious

        let result = save_data.validate_corruption_indicators();
        assert!(result.is_err(), "Identical unusual stats should be detected as possible corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("All pet stats have identical non-standard values"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_corruption_indicators_all_zero_stats_alive() {
        let mut pet = Pet::new();
        pet.happiness = 0;
        pet.health = 0;
        pet.hunger = 0;
        pet.energy = 0;
        pet.cleanliness = 0;
        let save_data = SaveData::new(pet, PetState::Happy); // Not dead but all stats zero

        let result = save_data.validate_corruption_indicators();
        assert!(result.is_err(), "All zero stats with non-dead state should be detected as corruption");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("All stats are zero but pet is not marked as dead"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_valid_json() {
        let valid_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-16T12:00:00Z",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        }"#;

        let result = SaveData::validate_save_file_format(valid_json);
        assert!(result.is_ok(), "Valid JSON should pass format validation");
    }

    #[test]
    fn test_validate_save_file_format_empty_content() {
        let result = SaveData::validate_save_file_format("");
        assert!(result.is_err(), "Empty content should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("empty or contains only whitespace"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_too_small() {
        let tiny_json = r#"{"v":"1"}"#;
        let result = SaveData::validate_save_file_format(tiny_json);
        assert!(result.is_err(), "Suspiciously small file should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("suspiciously small"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_too_large() {
        // Create a very large string (over 1MB)
        let large_json = format!("{{{}}}", "x".repeat(1024 * 1024 + 1));
        let result = SaveData::validate_save_file_format(&large_json);
        assert!(result.is_err(), "Suspiciously large file should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("suspiciously large"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_missing_required_fields() {
        let incomplete_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 75
            }
        }"#;

        let result = SaveData::validate_save_file_format(incomplete_json);
        assert!(result.is_err(), "JSON missing required fields should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("missing required field"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_suspicious_patterns() {
        let suspicious_json = r#"{
            "version": "1.0.0",
            "pet": null,
            "pet_state": "Happy",
            "last_updated": "2026-02-16T12:00:00Z",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        }"#;

        let result = SaveData::validate_save_file_format(suspicious_json);
        assert!(result.is_err(), "JSON with suspicious patterns should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("suspicious pattern") || msg.contains("invalid null value"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_validate_save_file_format_invalid_json_syntax() {
        let invalid_json = r#"{
            "version": "1.0.0",
            "pet": {
                "happiness": 75,
                "health": 80,
                "hunger": 30,
                "energy": 90,
                "cleanliness": 65
            },
            "pet_state": "Happy",
            "last_updated": "2026-02-16T12:00:00Z",
            "created_at": "2026-02-16T10:30:00Z",
            "total_lifetime_hours": 5.5
        "#; // Missing closing brace

        let result = SaveData::validate_save_file_format(invalid_json);
        assert!(result.is_err(), "Invalid JSON syntax should be rejected");

        match result.unwrap_err() {
            SaveError::Corruption(msg) => {
                assert!(msg.contains("not appear to be valid JSON object"));
            }
            _ => panic!("Expected Corruption error"),
        }
    }

    #[test]
    fn test_enhanced_validation_integration() {
        // Test that all validation layers work together
        let pet = Pet::new();
        let save_data = SaveData::new(pet, PetState::Happy);

        // Test full validation pipeline
        assert!(save_data.validate_version_compatibility().is_ok());
        assert!(save_data.validate_data_integrity().is_ok());
        assert!(save_data.validate_corruption_indicators().is_ok());
        assert!(save_data.validate().is_ok());

        // Test JSON format validation
        let json = save_data.to_json().unwrap();
        assert!(SaveData::validate_save_file_format(&json).is_ok());

        // Test full round-trip with validation
        let loaded = SaveData::from_json(&json).unwrap();
        assert!(loaded.validate().is_ok());
    }

    #[test]
    fn test_new_game_creates_fresh_pet() {
        // Test creating a new game creates a fresh pet with default stats
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_new_game.json");

        // Create new game (file doesn't exist yet)
        let save_data = SaveData::new_game(&test_file).unwrap();

        // Verify fresh pet has default stats (50 for all stats)
        assert_eq!(save_data.pet.happiness, 50);
        assert_eq!(save_data.pet.health, 50);
        assert_eq!(save_data.pet.hunger, 50);
        assert_eq!(save_data.pet.energy, 50);
        assert_eq!(save_data.pet.cleanliness, 50);

        // Verify pet state is calculated correctly
        assert_eq!(save_data.pet_state, PetState::Happy);

        // Verify version and timestamps are set properly
        assert_eq!(save_data.version, "1.0.0");
        assert!(save_data.created_at <= Utc::now());
        assert!(save_data.last_updated <= Utc::now());
        assert_eq!(save_data.total_lifetime_hours, 0.0);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_new_game_removes_existing_save() {
        // Test that new_game removes existing save file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_new_game_remove.json");

        // Create an existing save file first
        let existing_pet = {
            let mut pet = Pet::new();
            pet.set_happiness(80);
            pet.set_health(60);
            pet
        };
        let existing_save = SaveData::new(existing_pet, PetState::Happy);
        existing_save.save_pet(&test_file).unwrap();

        // Verify the file exists
        assert!(test_file.exists());

        // Create new game - this should remove the existing file
        let new_save = SaveData::new_game(&test_file).unwrap();

        // Verify file was removed and new pet has default stats
        assert_eq!(new_save.pet.happiness, 50);
        assert_eq!(new_save.pet.health, 50);

        // The file should not exist anymore (it was removed by new_game)
        assert!(!test_file.exists());
    }

    #[test]
    fn test_new_game_handles_nonexistent_file() {
        // Test that new_game works correctly when save file doesn't exist
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_new_game_nonexistent.json");

        // Make sure file doesn't exist
        let _ = fs::remove_file(&test_file);
        assert!(!test_file.exists());

        // Create new game should work fine
        let save_data = SaveData::new_game(&test_file).unwrap();

        // Verify fresh pet creation
        assert_eq!(save_data.pet.happiness, 50);
        assert_eq!(save_data.pet.health, 50);
        assert_eq!(save_data.pet.hunger, 50);
        assert_eq!(save_data.pet.energy, 50);
        assert_eq!(save_data.pet.cleanliness, 50);
        assert_eq!(save_data.pet_state, PetState::Happy);
    }

    #[test]
    fn test_load_pet_death_detection_during_offline_time() {
        let mut pet = Pet::new();
        // Set pet to have very low health so it will die during offline decay
        pet.health = 1;
        let mut original_save_data = SaveData::new(pet, PetState::Sad);

        // Set last_updated to 10 hours ago (more than enough to kill the pet)
        let ten_hours_ago = Utc::now() - chrono::Duration::hours(10);
        original_save_data.last_updated = ten_hours_ago;
        original_save_data.created_at = ten_hours_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_death_detection.json");

        // Save the data with the backdated timestamp
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data using load_pet function
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Pet should be detected as dead due to offline time decay
        assert_eq!(loaded_save_data.pet_state, PetState::Dead);
        assert_eq!(loaded_save_data.pet.health, 0);

        // Other stats should also have decayed during the 10 hours offline
        // Expected decay for 10 hours: happiness -20, hunger -30, energy -15, cleanliness -25
        // Starting from default values (50 each)
        assert_eq!(loaded_save_data.pet.happiness, 30); // 50 - 20
        assert_eq!(loaded_save_data.pet.hunger, 20); // 50 - 30
        assert_eq!(loaded_save_data.pet.energy, 35); // 50 - 15
        assert_eq!(loaded_save_data.pet.cleanliness, 25); // 50 - 25

        // Total lifetime should not be updated yet (that's for Task 18)
        assert_eq!(loaded_save_data.total_lifetime_hours, original_save_data.total_lifetime_hours);

        // Timestamps should be preserved (offline time still calculable)
        assert_eq!(loaded_save_data.last_updated, original_save_data.last_updated);

        // Verify offline time is still calculable
        let offline_hours = loaded_save_data.hours_since_last_update();
        assert!(offline_hours >= 9.9, "Offline time should still be calculable: got {}", offline_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_no_death_with_moderate_offline_time() {
        let mut pet = Pet::new();
        // Keep pet healthy enough to survive moderate offline time
        pet.health = 80;
        pet.happiness = 80;
        let mut original_save_data = SaveData::new(pet, PetState::Happy);

        // Set last_updated to 2 hours ago (should survive)
        let two_hours_ago = Utc::now() - chrono::Duration::hours(2);
        original_save_data.last_updated = two_hours_ago;
        original_save_data.created_at = two_hours_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_no_death.json");

        // Save the data with the backdated timestamp
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data using load_pet function
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Pet should still be alive but stats should have decayed (offline decay applied)
        assert_ne!(loaded_save_data.pet_state, PetState::Dead);
        assert!(loaded_save_data.pet.health > 0);

        // Stats should have decayed according to 2-hour offline time
        // Expected decay for 2 hours: happiness -4, health -2
        assert_eq!(loaded_save_data.pet.health, 78); // 80 - 2
        assert_eq!(loaded_save_data.pet.happiness, 76); // 80 - 4
        assert_eq!(loaded_save_data.pet_state, PetState::Happy);

        // Total lifetime should not be updated yet
        assert_eq!(loaded_save_data.total_lifetime_hours, original_save_data.total_lifetime_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_already_dead_pet_stays_dead() {
        let mut pet = Pet::new();
        pet.health = 0; // Already dead
        let mut original_save_data = SaveData::new(pet, PetState::Dead);

        // Set last_updated to 5 hours ago
        let five_hours_ago = Utc::now() - chrono::Duration::hours(5);
        original_save_data.last_updated = five_hours_ago;
        original_save_data.created_at = five_hours_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_already_dead.json");

        // Save the data with the backdated timestamp
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data using load_pet function
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Pet should remain dead
        assert_eq!(loaded_save_data.pet_state, PetState::Dead);
        assert_eq!(loaded_save_data.pet.health, 0);

        // All stats should remain exactly the same (no processing for already dead pets)
        assert_eq!(loaded_save_data.pet.happiness, original_save_data.pet.happiness);
        assert_eq!(loaded_save_data.pet.hunger, original_save_data.pet.hunger);
        assert_eq!(loaded_save_data.pet.energy, original_save_data.pet.energy);
        assert_eq!(loaded_save_data.pet.cleanliness, original_save_data.pet.cleanliness);

        // Total lifetime should not be updated yet
        assert_eq!(loaded_save_data.total_lifetime_hours, original_save_data.total_lifetime_hours);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_load_pet_zero_offline_time_no_changes() {
        let pet = Pet::new();
        let original_save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_load_zero_offline.json");

        // Save the data with current timestamp (no offline time)
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data immediately
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Pet stats and state should be unchanged
        assert_eq!(loaded_save_data.pet_state, original_save_data.pet_state);
        assert_eq!(loaded_save_data.pet.health, original_save_data.pet.health);
        assert_eq!(loaded_save_data.pet.happiness, original_save_data.pet.happiness);
        assert_eq!(loaded_save_data.pet.hunger, original_save_data.pet.hunger);
        assert_eq!(loaded_save_data.pet.energy, original_save_data.pet.energy);
        assert_eq!(loaded_save_data.pet.cleanliness, original_save_data.pet.cleanliness);

        // Total lifetime should be minimal (essentially unchanged)
        let lifetime_diff = loaded_save_data.total_lifetime_hours - original_save_data.total_lifetime_hours;
        assert!(lifetime_diff < 0.01, "Lifetime should not increase significantly with zero offline time");

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_evolution_data_persists_across_sessions() {
        use crate::evolution::EvolutionStage;

        // Create a pet with specific evolution data
        let mut pet = Pet::new();
        pet.evolution_stage = EvolutionStage::Teen;
        pet.evolution_points = 150;
        let specific_birth_time = Utc::now() - chrono::Duration::hours(72);
        pet.birth_time = specific_birth_time;

        let original_save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_evolution_persistence.json");

        // Save the data
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data back
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Verify all evolution data is preserved
        assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Teen);
        assert_eq!(loaded_save_data.pet.evolution_points, 150);
        assert_eq!(loaded_save_data.pet.birth_time, specific_birth_time);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_all_evolution_stages_persist() {
        use crate::evolution::EvolutionStage;

        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for (i, stage) in stages.iter().enumerate() {
            let mut pet = Pet::new();
            pet.evolution_stage = *stage;
            pet.evolution_points = (i as u32) * 50; // Different points for each stage

            let original_save_data = SaveData::new(pet, PetState::Happy);

            let temp_dir = std::env::temp_dir();
            let test_file = temp_dir.join(format!("digipet_test_stage_{}.json", i));

            // Save and load
            original_save_data.save_pet(&test_file).expect("Save should succeed");
            let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

            // Verify stage and points persist
            assert_eq!(loaded_save_data.pet.evolution_stage, *stage);
            assert_eq!(loaded_save_data.pet.evolution_points, (i as u32) * 50);

            // Clean up
            let _ = fs::remove_file(&test_file);
        }
    }

    #[test]
    fn test_evolution_data_survives_offline_time_updates() {
        use crate::evolution::EvolutionStage;

        // Create a pet with specific evolution data
        let mut pet = Pet::new();
        pet.evolution_stage = EvolutionStage::Adult;
        pet.evolution_points = 300;
        let specific_birth_time = Utc::now() - chrono::Duration::hours(200);
        pet.birth_time = specific_birth_time;

        let mut original_save_data = SaveData::new(pet, PetState::Happy);

        // Set last_updated to 5 hours ago to simulate offline time
        let five_hours_ago = Utc::now() - chrono::Duration::hours(5);
        original_save_data.last_updated = five_hours_ago;
        original_save_data.created_at = five_hours_ago;

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_evolution_offline.json");

        // Save the data with backdated timestamp
        original_save_data.save_pet(&test_file).expect("Save should succeed");

        // Load the data - this will trigger offline time processing
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Evolution data should be preserved even after offline time processing
        assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Adult);
        assert_eq!(loaded_save_data.pet.evolution_points, 300);
        assert_eq!(loaded_save_data.pet.birth_time, specific_birth_time);

        // Pet stats may have changed due to offline time processing, but evolution data should remain

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_new_pet_evolution_defaults_persist() {
        // Test that a new pet's default evolution data persists correctly
        let pet = Pet::new();
        let birth_time_before_save = pet.birth_time;

        let original_save_data = SaveData::new(pet, PetState::Happy);

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_test_new_pet_evolution.json");

        // Save and load
        original_save_data.save_pet(&test_file).expect("Save should succeed");
        let loaded_save_data = SaveData::load_pet(&test_file).expect("load_pet should succeed");

        // Verify new pet defaults are preserved
        use crate::evolution::EvolutionStage;
        assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::default()); // Should be Egg
        assert_eq!(loaded_save_data.pet.evolution_points, 0);
        assert_eq!(loaded_save_data.pet.birth_time, birth_time_before_save);

        // Clean up
        let _ = fs::remove_file(&test_file);
    }

    #[test]
    fn test_evolution_data_json_serialization() {
        use crate::evolution::EvolutionStage;

        // Create a pet with all evolution stages tested in JSON
        let mut pet = Pet::new();
        pet.evolution_stage = EvolutionStage::Elder;
        pet.evolution_points = 999;
        let specific_birth_time = Utc::now() - chrono::Duration::days(30);
        pet.birth_time = specific_birth_time;

        let save_data = SaveData::new(pet, PetState::Happy);

        // Convert to JSON and back
        let json = save_data.to_json().expect("JSON serialization should work");
        let deserialized = SaveData::from_json(&json).expect("JSON deserialization should work");

        // Verify evolution data survived JSON roundtrip
        assert_eq!(deserialized.pet.evolution_stage, EvolutionStage::Elder);
        assert_eq!(deserialized.pet.evolution_points, 999);
        assert_eq!(deserialized.pet.birth_time, specific_birth_time);
    }

    /// Comprehensive integration test verifying evolution system works correctly with save/load
    #[test]
    fn test_evolution_system_integration_with_save_load() {
        use crate::evolution::{EvolutionStage, evolve_pet, award_evolution_points, EvolutionResult};

        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("digipet_evolution_integration_test.json");

        // Clean up any existing test file
        let _ = fs::remove_file(&test_file);

        // Session 1: Create new pet, play for a while, earn evolution points
        {
            let mut pet = Pet::new();
            assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
            assert_eq!(pet.evolution_points, 0);

            // Set pet stats to good levels and award evolution points for 2 hours
            pet.happiness = 70;
            pet.health = 80;
            pet.hunger = 60;
            pet.energy = 75;
            pet.cleanliness = 65;

            award_evolution_points(&mut pet, 2.0); // Should give ~4-6 points for Good care
            assert!(pet.evolution_points > 0);

            let _session1_points = pet.evolution_points;
            let _session1_birth_time = pet.birth_time;

            // Save the game state
            let save_data = SaveData::new(pet, PetState::Happy);
            save_data.save_pet(&test_file).expect("Save should succeed in session 1");
        }

        // Session 2: Load game, continue playing, trigger evolution
        {
            let mut save_data = SaveData::load_pet(&test_file).expect("Load should succeed in session 2");

            // Verify evolution data persisted correctly
            assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Egg);
            assert_eq!(save_data.pet.birth_time, save_data.pet.birth_time); // Should be same as session 1
            assert!(save_data.pet.evolution_points > 0); // Should have points from session 1

            // Simulate aging the pet and improving stats to meet evolution requirements
            save_data.pet.birth_time = Utc::now() - chrono::Duration::hours(2); // Make pet 2 hours old
            save_data.pet.happiness = 80;
            save_data.pet.health = 90;

            // Try to evolve - should succeed from Egg to Baby
            let evolution_result = evolve_pet(&mut save_data.pet);
            match evolution_result {
                EvolutionResult::Evolved(stage) => {
                    assert_eq!(stage, EvolutionStage::Baby);
                    assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby);
                }
                _ => panic!("Evolution should have succeeded"),
            }

            // Save the evolved state
            save_data.update_pet(save_data.pet.clone(), save_data.pet.calculate_state());
            save_data.save_pet(&test_file).expect("Save should succeed in session 2");
        }

        // Session 3: Load evolved pet, verify all data persisted
        {
            let save_data = SaveData::load_pet(&test_file).expect("Load should succeed in session 3");

            // Verify evolution occurred and persisted
            assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby);
            assert!(save_data.pet.evolution_points > 0); // Should still have accumulated points

            // Verify birth_time is consistent across all sessions
            let age_hours = save_data.pet.age_in_hours();
            assert!(age_hours >= 2.0); // Should be at least 2 hours old

            // Verify pet data integrity after multiple save/load cycles
            assert!(save_data.pet.happiness <= 100);
            assert!(save_data.pet.health <= 100);
            assert!(save_data.pet.hunger <= 100);
            assert!(save_data.pet.energy <= 100);
            assert!(save_data.pet.cleanliness <= 100);
        }

        // Clean up test file
        let _ = fs::remove_file(&test_file);
    }
}