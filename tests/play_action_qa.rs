/// QA Tests for Task 39: Implement Play action
///
/// Acceptance Criteria:
/// - Play action increases happiness by 15-25
/// - Play action decreases energy by 10-15
/// - Has bounds checking for both stats

use digipet::actions::{execute_play_action_simple};
use digipet::pet::Pet;

fn create_test_pet() -> Pet {
    Pet::new()
}

#[test]
fn test_play_action_increases_happiness_by_15_to_25_points() {
    let mut pet = create_test_pet();
    pet.happiness = 30; // Low happiness to see increase clearly
    pet.energy = 50; // Enough energy to play

    let initial_happiness = pet.happiness;

    // Execute play action
    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_ok(), "Play action should succeed with sufficient energy");

    let happiness_increase = pet.happiness - initial_happiness;
    assert!(happiness_increase >= 15 && happiness_increase <= 25,
            "Happiness should increase by 15-25 points, got: {}", happiness_increase);
}

#[test]
fn test_play_action_decreases_energy_by_10_to_15_points() {
    let mut pet = create_test_pet();
    pet.happiness = 30; // Room to increase happiness
    pet.energy = 50; // Sufficient energy

    let initial_energy = pet.energy;

    // Execute play action
    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_ok(), "Play action should succeed with sufficient energy");

    let energy_decrease = initial_energy - pet.energy;
    assert!(energy_decrease >= 10 && energy_decrease <= 15,
            "Energy should decrease by 10-15 points, got: {}", energy_decrease);
}

#[test]
fn test_play_action_happiness_bounds_checking() {
    let mut pet = create_test_pet();
    pet.happiness = 90; // High happiness - should be bounded at 100
    pet.energy = 50; // Sufficient energy

    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_ok(), "Play action should succeed");

    // Happiness should not exceed 100
    assert!(pet.happiness <= 100, "Happiness should be bounded at 100, got: {}", pet.happiness);
    assert_eq!(pet.happiness, 100, "Happiness should be capped at 100");
}

#[test]
fn test_play_action_energy_bounds_checking() {
    let mut pet = create_test_pet();
    pet.happiness = 30; // Room for happiness increase
    pet.energy = 15; // Minimum energy for play

    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_ok(), "Play action should succeed with minimal energy");

    // Energy should be bounded properly (15 energy - 10-15 decrease = 0-5)
    assert!(pet.energy <= 5, "Energy should be at most 5 after play action, got: {}", pet.energy);
}

#[test]
fn test_play_validation_integration() {
    let mut pet = create_test_pet();
    pet.energy = 10; // Below minimum threshold for play (15)

    // Play action should fail validation
    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_err(), "Play action should fail with insufficient energy");

    let error_msg = result.unwrap_err();
    assert!(error_msg.contains("tired") || error_msg.contains("energy"),
            "Error should mention energy/tiredness: {}", error_msg);
}

#[test]
fn test_play_action_only_affects_happiness_and_energy() {
    let mut pet = create_test_pet();
    pet.happiness = 30;
    pet.energy = 50;

    // Store initial values of other stats
    let initial_hunger = pet.hunger;
    let initial_health = pet.health;
    let initial_cleanliness = pet.cleanliness;
    let initial_evolution_points = pet.evolution_points;

    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_ok(), "Play action should succeed");

    // Other stats should remain unchanged
    assert_eq!(pet.hunger, initial_hunger, "Hunger should not change during play");
    assert_eq!(pet.health, initial_health, "Health should not change during play");
    assert_eq!(pet.cleanliness, initial_cleanliness, "Cleanliness should not change during play");
    assert_eq!(pet.evolution_points, initial_evolution_points, "Evolution points should not change during play");
}

#[test]
fn test_play_action_with_dead_pet() {
    let mut pet = create_test_pet();
    pet.health = 0; // Dead pet
    pet.energy = 50; // Sufficient energy if alive

    let result = execute_play_action_simple(&mut pet);
    assert!(result.is_err(), "Cannot play with a dead pet");

    let error_msg = result.unwrap_err();
    assert!(error_msg.contains("dead"), "Error should mention dead pet: {}", error_msg);
}

#[test]
fn test_play_action_function_exists() {
    // This test ensures the function exists and has the correct signature
    let mut pet = create_test_pet();
    pet.energy = 50;
    let _result: Result<(), String> = execute_play_action_simple(&mut pet);
    // Test passes if this compiles successfully
}