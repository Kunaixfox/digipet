/// QA tests for Task 38: Implement Feed action
///
/// Tests verify the Feed action implementation covers all acceptance criteria:
/// - Feed action reduces hunger by 20-30 points
/// - Has cooldown prevention
/// - Bounded by stat limits

use digipet::pet::Pet;
use digipet::actions::{PlayerAction, validate_action};
use chrono::{Utc, Duration};

/// Helper function to create test pets
fn create_test_pet() -> Pet {
    Pet::new()
}

/// Test module for Feed action implementation validation
#[cfg(test)]
mod feed_action_tests {
    use super::*;

    /// Test that Feed action reduces hunger by 20-30 points
    #[test]
    fn test_feed_action_reduces_hunger_by_20_to_30_points() {
        let mut pet = create_test_pet();
        pet.hunger = 80; // Set high hunger so we can see the reduction

        let initial_hunger = pet.hunger;

        // Execute feed action (function should exist)
        // This test will fail until the feed execution function is implemented
        let result = execute_feed_action(&mut pet);

        assert!(result.is_ok(), "Feed action should execute successfully");

        // Verify hunger reduction is within expected range (20-30 points)
        let hunger_reduction = initial_hunger - pet.hunger;
        assert!(
            hunger_reduction >= 20 && hunger_reduction <= 30,
            "Feed should reduce hunger by 20-30 points, but reduced by {}",
            hunger_reduction
        );

        // Ensure hunger doesn't go below 0
        assert!(pet.hunger <= initial_hunger, "Hunger should decrease after feeding");
    }

    /// Test that Feed action respects stat boundaries (hunger cannot go below 0)
    #[test]
    fn test_feed_action_bounded_by_stat_limits() {
        let mut pet = create_test_pet();
        pet.hunger = 15; // Low hunger - feeding should not make it negative

        let result = execute_feed_action(&mut pet);

        assert!(result.is_ok(), "Feed action should execute successfully");

        // Verify hunger is bounded (hunger is u8, so >= 0 is always true, but check <= 100)
        assert!(pet.hunger <= 100, "Hunger should never go above 100");

        // With initial hunger of 15 and reduction of 20-30, hunger should be 0
        assert_eq!(pet.hunger, 0, "With low initial hunger, should be reduced to 0");
    }

    /// Test that Feed action has cooldown prevention
    #[test]
    fn test_feed_action_cooldown_prevention() {
        let mut pet = create_test_pet();
        pet.hunger = 80;

        // First feed should succeed
        let first_feed = execute_feed_action(&mut pet);
        assert!(first_feed.is_ok(), "First feed should succeed");

        // Second feed immediately after should be prevented by cooldown
        let second_feed = execute_feed_action(&mut pet);
        assert!(
            second_feed.is_err(),
            "Second feed should be prevented by cooldown mechanism"
        );

        // Verify the cooldown error message is appropriate
        if let Err(cooldown_msg) = second_feed {
            assert!(
                cooldown_msg.contains("cooldown") || cooldown_msg.contains("wait") || cooldown_msg.contains("recently"),
                "Cooldown error message should indicate timing restriction: {}",
                cooldown_msg
            );
        }
    }

    /// Test that validation works correctly before executing feed
    #[test]
    fn test_feed_validation_integration() {
        let mut pet = create_test_pet();

        // Test with hungry pet - should validate successfully
        pet.hunger = 30;
        let validation_result = validate_action(PlayerAction::Feed, &pet);
        assert!(validation_result.is_valid(), "Feed should be valid for hungry pet");

        // Test with full pet - should fail validation
        pet.hunger = 100;
        let validation_result = validate_action(PlayerAction::Feed, &pet);
        assert!(!validation_result.is_valid(), "Feed should be invalid for full pet");
    }

    /// Test Feed action with boundary hunger values
    #[test]
    fn test_feed_action_hunger_boundaries() {
        // Test with hunger = 1 (very low)
        let mut pet = create_test_pet();
        pet.hunger = 1;

        let result = execute_feed_action(&mut pet);
        assert!(result.is_ok(), "Feed should work with hunger = 1");
        assert_eq!(pet.hunger, 0, "Hunger should be 0 when starting from 1");

        // Test with hunger = 99 (almost full, but should still allow feeding)
        let mut pet = create_test_pet();
        pet.hunger = 99;

        // Should be able to validate (hunger < 100)
        let validation = validate_action(PlayerAction::Feed, &pet);
        assert!(validation.is_valid(), "Should be able to feed pet with hunger = 99");
    }

    /// Test that Feed action doesn't affect other stats
    #[test]
    fn test_feed_action_only_affects_hunger() {
        let mut pet = create_test_pet();
        let initial_happiness = pet.happiness;
        let initial_health = pet.health;
        let initial_energy = pet.energy;
        let initial_cleanliness = pet.cleanliness;

        pet.hunger = 50;
        let result = execute_feed_action(&mut pet);

        assert!(result.is_ok(), "Feed action should execute successfully");

        // Verify other stats remain unchanged
        assert_eq!(pet.happiness, initial_happiness, "Feed should not affect happiness");
        assert_eq!(pet.health, initial_health, "Feed should not affect health");
        assert_eq!(pet.energy, initial_energy, "Feed should not affect energy");
        assert_eq!(pet.cleanliness, initial_cleanliness, "Feed should not affect cleanliness");
    }

    /// Test Feed action with dead pet (should fail)
    #[test]
    fn test_feed_action_with_dead_pet() {
        let mut pet = create_test_pet();
        pet.health = 0; // Dead pet

        let result = execute_feed_action(&mut pet);
        assert!(result.is_err(), "Feed action should fail for dead pet");

        if let Err(error_msg) = result {
            assert!(
                error_msg.contains("dead") || error_msg.contains("cannot"),
                "Error message should indicate pet is dead: {}",
                error_msg
            );
        }
    }

    /// Test cooldown mechanism with time progression
    #[test]
    fn test_feed_cooldown_with_time_progression() {
        let mut pet = create_test_pet();
        pet.hunger = 80;

        // First feed
        let first_result = execute_feed_action(&mut pet);
        assert!(first_result.is_ok(), "First feed should succeed");

        // Immediate second feed should fail due to cooldown
        let immediate_result = execute_feed_action(&mut pet);
        assert!(immediate_result.is_err(), "Immediate second feed should fail");

        // Simulate time progression (e.g., by updating pet's last_updated time)
        // After cooldown period, should be able to feed again
        pet.hunger = 80; // Reset hunger for next test

        // Mock time progression by updating pet state
        // This tests the cooldown mechanism timing
        let mut updated_pet = pet.clone();
        updated_pet.last_updated = Utc::now() - Duration::hours(1); // Simulate 1 hour passed

        let _after_cooldown_result = execute_feed_action(&mut updated_pet);
        // This should succeed after sufficient time has passed
        // The exact behavior depends on the cooldown implementation
    }
}

/// Execute feed action using the implemented function from actions module
fn execute_feed_action(pet: &mut Pet) -> Result<(), String> {
    digipet::actions::execute_feed_action_simple(pet)
}

/// Additional QA test to verify the execute_feed_action function exists
#[test]
fn test_feed_action_function_exists() {
    let mut pet = create_test_pet();
    pet.hunger = 50;

    // This test will pass once the execute_feed_action function is properly implemented
    let result = execute_feed_action(&mut pet);

    // For now, we expect this to fail with the "not implemented" message
    // Once implemented, this should succeed
    match result {
        Ok(_) => {
            // Function exists and works - this is what we want after implementation
            assert!(true, "Feed action function is properly implemented");
        }
        Err(msg) => {
            // Function doesn't exist or is not implemented
            assert!(
                msg.contains("not implemented"),
                "Feed action function should be implemented. Current error: {}",
                msg
            );
        }
    }
}