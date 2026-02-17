use digipet::pet::Pet;
use digipet::save::SaveData;
use digipet::evolution::{
    EvolutionStage, evolve_pet, auto_evolve_pet, award_evolution_points,
    can_evolve, assess_care_quality, CareQuality, EvolutionResult
};
use digipet::actions::ActionCooldowns;
use chrono::{Utc, Duration};
use tempfile::TempDir;

/// Helper function to create a temporary directory for testing
fn create_temp_dir() -> TempDir {
    tempfile::tempdir().expect("Failed to create temporary directory")
}

/// Helper function to create a pet with specific evolution stage and age
fn create_test_pet_with_evolution(stage: EvolutionStage, age_hours: i64, evolution_points: u32,
                                 happiness: u8, health: u8, hunger: u8, energy: u8, cleanliness: u8) -> Pet {
    let birth_time = Utc::now() - Duration::hours(age_hours);
    Pet {
        happiness,
        health,
        hunger,
        energy,
        cleanliness,
        last_updated: Utc::now(),
        evolution_stage: stage,
        birth_time,
        evolution_points,
        is_sleeping: false,
        sleep_start_time: None,
        action_cooldowns: ActionCooldowns::default(),
    }
}

#[test]
fn test_evolution_with_pet_stat_mechanics() {
    // Test evolution system integration with pet stat mechanics
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("evolution_pet_stats.json");

    // Create a pet with high stats that can evolve from Egg to Baby
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Egg, 2, 5, // Age 2 hours, some evolution points
        80, 85, 70, 75, 90 // High happiness and health to meet requirements
    );

    // Verify initial state
    assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
    assert!(pet.happiness >= 20); // Should meet minimum happiness requirement
    assert!(pet.health >= 20); // Should meet minimum health requirement

    // Check if pet can evolve based on stats
    assert!(can_evolve(&pet), "Pet should be able to evolve with good stats and age");

    // Evolve the pet
    let evolution_result = evolve_pet(&mut pet);
    assert_eq!(evolution_result, EvolutionResult::Evolved(EvolutionStage::Baby));
    assert_eq!(pet.evolution_stage, EvolutionStage::Baby);

    // Verify other stats remain unchanged
    assert_eq!(pet.happiness, 80);
    assert_eq!(pet.health, 85);
    assert_eq!(pet.hunger, 70);
    assert_eq!(pet.energy, 75);
    assert_eq!(pet.cleanliness, 90);

    // Save the evolved pet
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save evolved pet");

    // Load and verify evolution state persists
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load evolved pet");
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Baby);
    assert_eq!(loaded_save_data.pet.happiness, 80);
    assert_eq!(loaded_save_data.pet.health, 85);
}

#[test]
fn test_evolution_blocked_by_poor_pet_stats() {
    // Test that evolution is correctly blocked when pet stats are too low
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Egg, 2, 10, // Age and points are sufficient
        15, 10, 30, 40, 50 // Very low happiness and health - below evolution requirements
    );

    // Verify pet cannot evolve due to poor stats
    assert!(!can_evolve(&pet), "Pet should not be able to evolve with poor stats");

    // Attempt evolution
    let evolution_result = evolve_pet(&mut pet);
    assert_eq!(evolution_result, EvolutionResult::RequirementsNotMet);
    assert_eq!(pet.evolution_stage, EvolutionStage::Egg); // Should remain unchanged

    // Improve stats to meet requirements
    pet.happiness = 80;
    pet.health = 85;

    // Now pet should be able to evolve
    assert!(can_evolve(&pet), "Pet should be able to evolve with improved stats");
    let evolution_result = evolve_pet(&mut pet);
    assert_eq!(evolution_result, EvolutionResult::Evolved(EvolutionStage::Baby));
}

#[test]
fn test_evolution_points_accumulation_with_pet_care() {
    // Test that evolution points accumulate correctly based on pet care quality
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("evolution_points_care.json");

    // Create pet with excellent stats
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Baby, 10, 0, // Age 10 hours, no evolution points initially
        90, 95, 85, 90, 95 // Excellent stats
    );

    // Assess care quality
    let care_quality = assess_care_quality(&pet);
    assert_eq!(care_quality, CareQuality::Excellent);

    // Award evolution points for 5 hours of excellent care
    let points_awarded = award_evolution_points(&mut pet, 5.0);
    assert_eq!(points_awarded, 15); // 3 points per hour * 5 hours
    assert_eq!(pet.evolution_points, 15);

    // Save and reload to verify persistence
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save pet with evolution points");

    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet");
    assert_eq!(loaded_save_data.pet.evolution_points, 15);
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Baby);

    // Continue accumulating points with the loaded pet
    let mut loaded_pet = loaded_save_data.pet;
    let additional_points = award_evolution_points(&mut loaded_pet, 2.0);
    assert_eq!(additional_points, 6); // 3 points per hour * 2 hours
    assert_eq!(loaded_pet.evolution_points, 21); // 15 + 6
}

#[test]
fn test_auto_evolution_with_persistence() {
    // Test auto evolution system working with save/load persistence
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("auto_evolution_persistence.json");

    // Create a pet that can evolve multiple stages
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Egg, 200, 400, // Very old with lots of evolution points
        85, 90, 75, 80, 85 // Good stats to meet all requirements
    );

    // Use auto evolution to evolve through multiple stages
    let evolution_results = auto_evolve_pet(&mut pet);
    assert!(!evolution_results.is_empty(), "Pet should have evolved at least once");

    // Pet should have evolved past Egg stage
    assert_ne!(pet.evolution_stage, EvolutionStage::Egg);

    // Save the evolved pet
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save auto-evolved pet");

    // Load and verify the evolution state persists
    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load auto-evolved pet");
    assert_eq!(loaded_save_data.pet.evolution_stage, pet.evolution_stage);
    assert_eq!(loaded_save_data.pet.evolution_points, pet.evolution_points);

    // Verify all evolution results were successful evolutions
    for result in evolution_results {
        match result {
            EvolutionResult::Evolved(_) => (), // Good
            other => panic!("Unexpected evolution result: {:?}", other),
        }
    }
}

#[test]
fn test_evolution_with_offline_time_processing() {
    // Test evolution system integration with offline time processing
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("evolution_offline_time.json");

    // Create a pet and save it
    let birth_time = Utc::now() - Duration::hours(1); // 1 hour old
    let last_update = Utc::now() - Duration::hours(12); // Offline for 12 hours
    let pet = Pet {
        happiness: 70,
        health: 80,
        hunger: 60,
        energy: 70,
        cleanliness: 75,
        last_updated: last_update,
        evolution_stage: EvolutionStage::Egg,
        birth_time,
        evolution_points: 0,
        is_sleeping: false,
        sleep_start_time: None,
        action_cooldowns: ActionCooldowns::default(),
    };

    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save pet before offline time");

    // Load pet (this should process offline time)
    let mut loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load pet after offline time");

    // Pet should have aged and possibly gained evolution points during offline time
    assert!(loaded_save_data.pet.age_in_hours() > 1.0, "Pet should have aged during offline time");

    // Award evolution points for the offline time period
    let offline_hours = loaded_save_data.hours_since_last_update();
    assert!(offline_hours > 0.0, "Should have offline time to process");

    // Award points based on care quality during offline time
    let points_before = loaded_save_data.pet.evolution_points;
    award_evolution_points(&mut loaded_save_data.pet, offline_hours);

    // Evolution points should have increased (unless pet was in poor condition)
    if loaded_save_data.pet.health > 0 {
        assert!(loaded_save_data.pet.evolution_points >= points_before,
                "Evolution points should not decrease for living pet");
    }
}

#[test]
fn test_dead_pet_evolution_mechanics_integration() {
    // Test that dead pets cannot evolve and integration with persistence
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("dead_pet_evolution.json");

    // Create a dead pet (health = 0)
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Baby, 25, 100, // Has age and evolution points
        50, 0, 30, 40, 50 // Dead (health = 0)
    );

    // Verify pet is dead and cannot evolve
    assert_eq!(pet.health, 0);
    assert!(!can_evolve(&pet), "Dead pet should not be able to evolve");

    // Attempt evolution
    let evolution_result = evolve_pet(&mut pet);
    assert_eq!(evolution_result, EvolutionResult::PetDead);
    assert_eq!(pet.evolution_stage, EvolutionStage::Baby); // Should remain unchanged

    // Verify care quality assessment for dead pet
    let care_quality = assess_care_quality(&pet);
    assert_eq!(care_quality, CareQuality::Poor);

    // Award evolution points to dead pet should give 0
    let points_awarded = award_evolution_points(&mut pet, 5.0);
    assert_eq!(points_awarded, 0, "Dead pet should not gain evolution points");

    // Save and load dead pet
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save dead pet");

    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load dead pet");
    assert_eq!(loaded_save_data.pet.health, 0);
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Baby);
    assert!(!can_evolve(&loaded_save_data.pet), "Loaded dead pet should not be able to evolve");
}

#[test]
fn test_elder_stage_evolution_mechanics_integration() {
    // Test that Elder pets cannot evolve further and integration with persistence
    let temp_dir = create_temp_dir();
    let save_file = temp_dir.path().join("elder_pet_evolution.json");

    // Create an Elder pet
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Elder, 200, 1000, // Very old with many evolution points
        80, 85, 70, 75, 80 // Good stats
    );

    // Verify pet cannot evolve further
    assert!(!can_evolve(&pet), "Elder pet should not be able to evolve further");

    // Attempt evolution
    let evolution_result = evolve_pet(&mut pet);
    assert_eq!(evolution_result, EvolutionResult::AlreadyFinalStage);
    assert_eq!(pet.evolution_stage, EvolutionStage::Elder); // Should remain unchanged

    // Verify auto evolution doesn't change Elder pets (returns empty vec since no evolutions occurred)
    let auto_evolution_results = auto_evolve_pet(&mut pet);
    assert!(auto_evolution_results.is_empty(), "Auto evolution should return empty results for Elder pets");
    assert_eq!(pet.evolution_stage, EvolutionStage::Elder);

    // Elder pets should still be able to accumulate evolution points
    let points_before = pet.evolution_points;
    let points_awarded = award_evolution_points(&mut pet, 3.0);
    assert!(points_awarded > 0, "Elder pet should still be able to gain evolution points");
    assert!(pet.evolution_points > points_before, "Evolution points should increase");

    // Save and load Elder pet
    let save_data = SaveData::new(pet.clone(), pet.calculate_state());
    save_data.save_pet(&save_file).expect("Failed to save Elder pet");

    let loaded_save_data = SaveData::load_pet(&save_file).expect("Failed to load Elder pet");
    assert_eq!(loaded_save_data.pet.evolution_stage, EvolutionStage::Elder);
    assert!(!can_evolve(&loaded_save_data.pet), "Loaded Elder pet should not be able to evolve");
}

#[test]
fn test_complete_evolution_lifecycle_with_persistence() {
    // Test complete evolution lifecycle from Egg to Elder with save/load at each stage
    let temp_dir = create_temp_dir();

    // Start with an Egg that can evolve through all stages
    let mut pet = create_test_pet_with_evolution(
        EvolutionStage::Egg, 200, 1000, // Very old with many evolution points
        90, 95, 85, 90, 95 // Excellent stats to meet all requirements
    );

    let stages_to_test = [
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for (i, &current_stage) in stages_to_test.iter().enumerate() {
        // Verify current stage
        assert_eq!(pet.evolution_stage, current_stage);

        // Save pet at current stage
        let save_file = temp_dir.path().join(format!("pet_stage_{}.json", i));
        let save_data = SaveData::new(pet.clone(), pet.calculate_state());
        save_data.save_pet(&save_file).expect(&format!("Failed to save pet at stage {}", i));

        // Load and verify persistence
        let loaded_save_data = SaveData::load_pet(&save_file).expect(&format!("Failed to load pet at stage {}", i));
        assert_eq!(loaded_save_data.pet.evolution_stage, current_stage);

        // Try to evolve to next stage (if not Elder)
        if current_stage != EvolutionStage::Elder {
            let evolution_result = evolve_pet(&mut pet);
            match evolution_result {
                EvolutionResult::Evolved(next_stage) => {
                    // Verify evolution to expected next stage
                    assert_eq!(pet.evolution_stage, next_stage);
                    assert_ne!(next_stage, current_stage);
                }
                other => panic!("Unexpected evolution result at stage {:?}: {:?}", current_stage, other),
            }
        } else {
            // Elder should not be able to evolve
            let evolution_result = evolve_pet(&mut pet);
            assert_eq!(evolution_result, EvolutionResult::AlreadyFinalStage);
            break;
        }
    }

    // Final verification - pet should be Elder
    assert_eq!(pet.evolution_stage, EvolutionStage::Elder);
}