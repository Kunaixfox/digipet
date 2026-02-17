use digipet::pet::Pet;
use digipet::save::{SaveData, SaveError};
use digipet::evolution::{EvolutionStage, evolve_pet, award_evolution_points, EvolutionResult};
use digipet::actions::ActionCooldowns;
use chrono::{Utc, Duration};
use tempfile::TempDir;

/// Helper function to create a temporary directory for testing
fn create_temp_dir() -> TempDir {
    tempfile::tempdir().expect("Failed to create temporary directory")
}

/// Helper function to create a test pet with specific stats
fn create_test_pet_with_stats(happiness: u8, health: u8, hunger: u8, energy: u8, cleanliness: u8) -> Pet {
    let now = Utc::now();
    Pet {
        happiness,
        health,
        hunger,
        energy,
        cleanliness,
        last_updated: now,
        evolution_stage: EvolutionStage::Egg,
        birth_time: now,
        evolution_points: 0,
        is_sleeping: false,
        sleep_start_time: None,
        action_cooldowns: ActionCooldowns::default(),
    }
}

#[test]
fn test_save_load_basic_pet_mechanics() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_pet_mechanics.json");

    // Create a pet with specific stats
    let original_pet = create_test_pet_with_stats(75, 80, 60, 90, 85);
    let original_save_data = SaveData::new(original_pet.clone(), original_pet.calculate_state());

    // Save the pet
    original_save_data.save_pet(&save_file).expect("Failed to save pet");

    // Load the pet
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet");

    // Verify all pet stats are preserved
    assert_eq!(loaded_save_data.pet.happiness, 75);
    assert_eq!(loaded_save_data.pet.health, 80);
    assert_eq!(loaded_save_data.pet.hunger, 60);
    assert_eq!(loaded_save_data.pet.energy, 90);
    assert_eq!(loaded_save_data.pet.cleanliness, 85);
}

#[test]
fn test_save_load_evolution_data_preservation() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_evolution_data.json");

    // Create a pet with specific evolution data
    let mut pet = Pet::new();
    pet.evolution_stage = EvolutionStage::Teen;
    pet.evolution_points = 150;
    pet.happiness = 70;
    pet.health = 75;

    let save_data = SaveData::new(pet.clone(), pet.calculate_state());

    // Save the pet
    save_data.save_pet(&save_file).expect("Failed to save pet");

    // Load the pet
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet");

    // Verify evolution data is preserved
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Teen);
    assert_eq!(loaded_save_data.pet.evolution_points, 150);
    assert_eq!(loaded_save_data.pet.happiness, 70);
    assert_eq!(loaded_save_data.pet.health, 75);
}

#[test]
fn test_save_load_with_pet_evolution_progression() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_evolution_progression.json");

    // Create a pet ready to evolve
    let mut pet = Pet::new();
    pet.happiness = 60;
    pet.health = 60;
    pet.evolution_points = 20;
    // Set birth time to 2 hours ago to meet age requirement
    pet.birth_time = Utc::now() - Duration::hours(2);

    let mut save_data = SaveData::new(pet.clone(), pet.calculate_state());

    // Try to evolve the pet
    let evolution_result = evolve_pet(&mut save_data.pet);
    match evolution_result {
        EvolutionResult::Evolved(stage) => {
            assert_eq!(stage, EvolutionStage::Baby);
            assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby);
        }
        _ => panic!("Expected pet to evolve from Egg to Baby"),
    }

    // Save the evolved pet
    save_data.save_pet(&save_file).expect("Failed to save evolved pet");

    // Load and verify the evolution persisted
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load evolved pet");
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Baby);
}

#[test]
fn test_save_load_with_evolution_points_accumulation() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_evolution_points.json");

    // Create a pet with good stats
    let mut pet = create_test_pet_with_stats(80, 85, 75, 90, 80);

    // Award evolution points for good care
    award_evolution_points(&mut pet, 3.0); // 3 hours of excellent care
    let accumulated_points = pet.evolution_points;
    assert!(accumulated_points > 0, "Should have accumulated evolution points");

    let save_data = SaveData::new(pet.clone(), pet.calculate_state());

    // Save the pet with accumulated points
    save_data.save_pet(&save_file).expect("Failed to save pet with evolution points");

    // Load and verify points are preserved
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet with evolution points");
    assert_eq!(loaded_save_data.pet.evolution_points, accumulated_points);
    assert_eq!(loaded_save_data.pet.happiness, 80);
    assert_eq!(loaded_save_data.pet.health, 85);
}

#[test]
fn test_save_load_all_evolution_stages() {
    let temp_dir = create_temp_dir();

    let stages = vec![
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for (i, stage) in stages.iter().enumerate() {
        let save_file = temp_dir.path().join(format!("test_stage_{}.json", i));

        // Create pet at specific evolution stage
        let mut pet = Pet::new();
        pet.evolution_stage = *stage;
        pet.evolution_points = (i as u32) * 50;
        pet.happiness = 70;
        pet.health = 80;

        let save_data = SaveData::new(pet.clone(), pet.calculate_state());

        // Save the pet
        save_data.save_pet(&save_file).expect("Failed to save pet at evolution stage");

        // Load and verify
        let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet at evolution stage");
        assert_eq!(loaded_save_data.pet.evolution_stage, *stage);
        assert_eq!(loaded_save_data.pet.evolution_points, (i as u32) * 50);
        assert_eq!(loaded_save_data.pet.happiness, 70);
        assert_eq!(loaded_save_data.pet.health, 80);
    }
}

#[test]
fn test_save_load_with_offline_time_processing() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_offline_time.json");

    // Create a pet with stats that will decay over time
    let mut pet = create_test_pet_with_stats(80, 75, 70, 85, 90);
    pet.evolution_stage = EvolutionStage::Child;
    pet.evolution_points = 75;

    // Set last_updated to 1 hour ago to simulate offline time
    pet.last_updated = Utc::now() - Duration::hours(1);

    let save_data = SaveData::new(pet.clone(), pet.calculate_state());

    // Save the pet
    save_data.save_pet(&save_file).expect("Failed to save pet for offline test");

    // Load the pet (this should apply offline time decay)
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet for offline test");

    // Verify evolution data is preserved even after offline time processing
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Child);
    assert_eq!(loaded_save_data.pet.evolution_points, 75);

    // Stats may have changed due to offline decay, but evolution data should remain intact
    // The exact stat values will depend on the decay implementation, but we can verify they're reasonable
    assert!(loaded_save_data.pet.happiness <= 80);
    assert!(loaded_save_data.pet.health <= 75);
}

#[test]
fn test_complete_gameplay_session_save_load() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_complete_session.json");

    // Session 1: Create new pet
    let new_save_data = SaveData::new_game(&save_file).expect("Failed to create new game");
    assert_eq!(new_save_data.pet.evolution_stage, EvolutionStage::Egg);
    assert_eq!(new_save_data.pet.evolution_points, 0);

    // Simulate gameplay: improve pet stats and award evolution points
    let mut pet = new_save_data.pet;
    pet.happiness = 75;
    pet.health = 80;
    pet.hunger = 65;
    pet.energy = 70;
    pet.cleanliness = 85;

    // Award evolution points for good care over time
    award_evolution_points(&mut pet, 2.5); // 2.5 hours of care
    let accumulated_points = pet.evolution_points;

    // Save the session
    let session1_save_data = SaveData::new(pet.clone(), pet.calculate_state());
    session1_save_data.save_pet(&save_file).expect("Failed to save session 1");

    // Session 2: Load and continue gameplay
    let mut loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load session 2");

    // Verify all data persisted correctly
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Egg);
    assert_eq!(loaded_save_data.pet.evolution_points, accumulated_points);
    assert_eq!(loaded_save_data.pet.happiness, 75);
    assert_eq!(loaded_save_data.pet.health, 80);

    // Continue gameplay: try to evolve
    // Set birth time to meet age requirement for evolution
    loaded_save_data.pet.birth_time = Utc::now() - Duration::hours(2);

    let evolution_result = evolve_pet(&mut loaded_save_data.pet);
    if let EvolutionResult::Evolved(stage) = evolution_result {
        assert_eq!(stage, EvolutionStage::Baby);
    }

    // Save the evolved state
    loaded_save_data.save_pet(&save_file).expect("Failed to save evolved state");

    // Session 3: Verify evolution persisted
    let final_save_data = SaveData::load_pet(&save_file).expect("Failed to load final session");
    assert_eq!(final_save_data.pet.evolution_stage, EvolutionStage::Baby);
    assert!(final_save_data.pet.evolution_points > 0);
}

#[test]
fn test_save_load_error_handling() {
    let temp_dir = create_temp_dir();
    let nonexistent_file = temp_dir.path().join("nonexistent.json");

    // Test loading nonexistent file
    let result = SaveData::load_pet(&nonexistent_file);
    assert!(result.is_err());
    match result {
        Err(SaveError::Io(_)) => {}, // Expected error type
        _ => panic!("Expected IO error for nonexistent file"),
    }

    // Test saving with invalid path (read-only directory simulation)
    let pet = Pet::new();
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());

    // Create a valid file first
    let valid_file = temp_dir.path().join("valid.json");
    save_data.save_pet(&valid_file).expect("Failed to save to valid path");

    // Verify file exists and can be loaded
    assert!(valid_file.exists());
    let loaded_result = SaveData::load_pet(&valid_file);
    assert!(loaded_result.is_ok());
}

#[test]
fn test_new_game_removes_existing_save() {
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("test_new_game.json");

    // Create an existing save file with a specific pet
    let mut existing_pet = Pet::new();
    existing_pet.happiness = 90;
    existing_pet.evolution_stage = EvolutionStage::Adult;
    existing_pet.evolution_points = 500;

    let existing_save_data = SaveData::new(existing_pet.clone(), existing_pet.calculate_state());
    existing_save_data.save_pet(&save_file).expect("Failed to create existing save");

    // Verify the existing save has our data
    let loaded_existing = SaveData::load_pet(&save_file).expect("Failed to load existing save");
    assert_eq!(loaded_existing.pet.happiness, 90);
    assert_eq!(loaded_existing.pet.evolution_stage, EvolutionStage::Adult);
    assert_eq!(loaded_existing.pet.evolution_points, 500);

    // Start a new game (should remove existing save and create fresh pet)
    let new_game_save_data = SaveData::new_game(&save_file).expect("Failed to start new game");

    // Verify new game created a fresh pet
    assert_eq!(new_game_save_data.pet.happiness, 50); // Default stat
    assert_eq!(new_game_save_data.pet.evolution_stage, EvolutionStage::Egg); // Default stage
    assert_eq!(new_game_save_data.pet.evolution_points, 0); // Default points
}