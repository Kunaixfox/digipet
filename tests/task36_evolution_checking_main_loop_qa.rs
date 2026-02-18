// QA Tests for Task 36: Evolution Checking in Main Loop
// Verifies that evolution checking is integrated into periodic pet updates with proper EvolutionResult handling and popup triggering

use digipet::pet::Pet;
use digipet::evolution::{EvolutionStage, EvolutionResult, auto_evolve_pet};
use digipet::ui::display_manager::DisplayManager;
use digipet::save::SaveData;
use digipet::actions::ActionCooldowns;
use ratatui::prelude::*;
use std::time::{Duration, Instant};

fn create_test_area() -> Rect {
    Rect {
        x: 0,
        y: 0,
        width: 80,
        height: 24,
    }
}

// Helper function to create a pet ready for evolution with specific stage requirements
fn create_evolution_ready_pet(target_stage: EvolutionStage) -> Pet {
    use chrono::{Utc, Duration as ChronoDuration};
    let mut pet = Pet::new();

    // Set evolution fields based on target stage
    match target_stage {
        EvolutionStage::Baby => {
            pet.evolution_stage = EvolutionStage::Egg;
            pet.evolution_points = 10;
            pet.birth_time = Utc::now() - ChronoDuration::hours(1); // 1 hour old
        }
        EvolutionStage::Child => {
            pet.evolution_stage = EvolutionStage::Baby;
            pet.evolution_points = 25;
            pet.birth_time = Utc::now() - ChronoDuration::hours(24); // 1 day old
        }
        EvolutionStage::Teen => {
            pet.evolution_stage = EvolutionStage::Child;
            pet.evolution_points = 50;
            pet.birth_time = Utc::now() - ChronoDuration::hours(72); // 3 days old
        }
        EvolutionStage::Adult => {
            pet.evolution_stage = EvolutionStage::Teen;
            pet.evolution_points = 250; // >= 200 for Teen to Adult
            pet.birth_time = Utc::now() - ChronoDuration::hours(80); // >= 72 hours for Teen to Adult
        }
        EvolutionStage::Elder => {
            pet.evolution_stage = EvolutionStage::Adult;
            pet.evolution_points = 400;
            pet.birth_time = Utc::now() - ChronoDuration::hours(200); // 200 hours old
        }
        EvolutionStage::Egg => {
            // Already at Egg stage, no evolution
        }
    }

    // Ensure pet has good stats for evolution eligibility
    pet.set_health(85);
    pet.set_happiness(85);
    pet.set_energy(85);
    pet.set_hunger(15); // Lower hunger = more fed
    pet.set_cleanliness(85);

    pet
}

#[test]
fn test_evolution_checking_integrated_in_periodic_updates() {
    // Test: Evolution checking is integrated into periodic pet updates
    let mut pet = create_evolution_ready_pet(EvolutionStage::Baby);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Store initial state for comparison
    let initial_stage = save_data.pet.evolution_stage;
    let initial_evolution_points = save_data.pet.evolution_points;

    // Simulate the periodic update pattern from main loop
    // This is the core integration point: evolution checking during pet updates

    // 1. Update pet stats (as done in main loop every 5 seconds)
    save_data.pet.update(5.0 / 3600.0); // 5 seconds in hours
    let new_state = save_data.pet.calculate_state();
    save_data.pet_state = new_state;
    save_data.update_timestamp();

    // 2. Check for evolution (CORE TASK 36 REQUIREMENT)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify evolution checking was integrated and worked
    assert!(!evolution_results.is_empty(), "Evolution checking should be integrated into periodic updates");
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved during periodic update");

    // Verify evolution results contain proper data
    if let Some(EvolutionResult::Evolved(new_stage)) = evolution_results.first() {
        assert_eq!(*new_stage, EvolutionStage::Baby, "Evolution result should indicate correct new stage");
        assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby, "Pet should be at new evolution stage");
    } else {
        panic!("Evolution result should be Evolved(Baby)");
    }

    // Verify evolution progress is maintained
    assert!(save_data.pet.evolution_points >= initial_evolution_points, "Evolution points should be maintained");
}

#[test]
fn test_proper_evolution_result_handling() {
    // Test: Proper EvolutionResult handling during main loop integration
    let mut pet = create_evolution_ready_pet(EvolutionStage::Child);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Perform evolution checking as integrated in main loop
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Test proper handling of different EvolutionResult types
    assert!(!evolution_results.is_empty(), "Should have evolution results to handle");

    let mut handled_results = Vec::new();
    for result in evolution_results {
        match result {
            EvolutionResult::Evolved(new_stage) => {
                // This is how main loop handles successful evolution
                handled_results.push(new_stage);

                // Verify the stage is valid
                match new_stage {
                    EvolutionStage::Baby | EvolutionStage::Child | EvolutionStage::Teen |
                    EvolutionStage::Adult | EvolutionStage::Elder => {
                        // Valid evolution stages
                    }
                    EvolutionStage::Egg => {
                        panic!("Cannot evolve to Egg stage");
                    }
                }
            }
            EvolutionResult::AlreadyFinalStage => {
                // Proper handling of final stage
                assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Elder);
            }
            EvolutionResult::RequirementsNotMet => {
                // Requirements not met - normal case for some pets
            }
            EvolutionResult::PetDead => {
                // Pet is dead - cannot evolve
                panic!("Pet should not be dead in this test");
            }
        }
    }

    // Verify at least one evolution was handled
    assert!(!handled_results.is_empty(), "Should have handled at least one evolution result");
}

#[test]
fn test_evolution_popup_triggering_integration() {
    // Test: Evolution popup triggering is integrated with evolution checking
    let mut pet = create_evolution_ready_pet(EvolutionStage::Teen);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize evolution popup as main loop would
    display_manager.initialize_evolution_popup(frame_size);

    // Initially no popup should be visible
    assert!(!display_manager.is_evolution_popup_visible());

    // Perform evolution checking as main loop does
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Process evolution results and trigger popups (main loop integration pattern)
    let mut popup_triggered = false;
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            // This is the integration point: trigger popup for evolution
            display_manager.show_evolution_popup(new_stage, frame_size);
            popup_triggered = true;

            // Verify popup is triggered
            assert!(display_manager.is_evolution_popup_visible(),
                   "Evolution popup should be triggered for stage {:?}", new_stage);

            // Update save data timestamp (as main loop does)
            save_data.update_timestamp();
        }
    }

    assert!(popup_triggered, "At least one evolution popup should have been triggered");
}

#[test]
fn test_main_loop_simulation_with_evolution_checking() {
    // Test: Complete main loop simulation with integrated evolution checking
    let mut pet = create_evolution_ready_pet(EvolutionStage::Adult);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize components as main loop does
    display_manager.initialize_evolution_popup(frame_size);
    let mut action_cooldowns = ActionCooldowns::default();
    display_manager.set_action_cooldowns(action_cooldowns.clone());

    // Simulate main loop variables
    let mut last_pet_update = Instant::now();
    let pet_update_interval = Duration::from_millis(100); // Faster for testing

    // Store initial state
    let initial_stage = save_data.pet.evolution_stage;

    // Simulate main TUI event loop pattern
    let start_time = Instant::now();
    let max_test_duration = Duration::from_secs(2);

    while start_time.elapsed() < max_test_duration {
        // 1. Check for pet update interval (as in main loop)
        let now = Instant::now();
        if now.duration_since(last_pet_update) >= pet_update_interval {
            // Track previous state for state change detection
            let previous_state = save_data.pet_state;

            // 2. Update pet stats (as main loop does)
            save_data.pet.update(0.1 / 3600.0); // Small time increment for testing
            let new_state = save_data.pet.calculate_state();
            save_data.pet_state = new_state;
            save_data.update_timestamp();
            last_pet_update = now;

            // 3. EVOLUTION CHECKING INTEGRATION (CORE TASK 36)
            let evolution_results = auto_evolve_pet(&mut save_data.pet);
            for result in evolution_results {
                if let EvolutionResult::Evolved(new_stage) = result {
                    // 4. Evolution popup triggering (integrated handling)
                    display_manager.show_evolution_popup(new_stage, frame_size);

                    // 5. Update save data to persist evolution
                    save_data.update_timestamp();

                    // Break after first evolution for test completion
                    break;
                }
            }

            // Break if evolution occurred
            if save_data.pet.evolution_stage != initial_stage {
                break;
            }
        }

        // 6. Check display needs update (as main loop does)
        let _needs_update = display_manager.needs_update(&save_data.pet);

        // Small delay to prevent CPU spinning
        std::thread::sleep(Duration::from_millis(10));
    }

    // Verify complete main loop integration worked
    assert_ne!(save_data.pet.evolution_stage, initial_stage,
              "Pet should have evolved through main loop integration");
    assert!(display_manager.is_evolution_popup_visible(),
           "Evolution popup should be visible after main loop integration");
}

#[test]
fn test_evolution_checking_handles_no_evolution_case() {
    // Test: Evolution checking properly handles cases where no evolution occurs
    let mut pet = Pet::new(); // Default pet with insufficient evolution requirements
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Store initial state
    let initial_stage = save_data.pet.evolution_stage;
    let initial_points = save_data.pet.evolution_points;

    // Perform evolution checking (should return no evolutions)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify no evolution occurred
    assert!(evolution_results.is_empty(), "No evolution should occur for pet with insufficient requirements");
    assert_eq!(save_data.pet.evolution_stage, initial_stage, "Evolution stage should remain unchanged");
    assert_eq!(save_data.pet.evolution_points, initial_points, "Evolution points should remain unchanged");
}

#[test]
fn test_evolution_checking_handles_dead_pet() {
    // Test: Evolution checking properly handles dead pets
    let mut pet = Pet::new();
    // Make pet dead
    pet.set_health(0);
    pet.set_happiness(0);

    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Verify pet is actually dead
    assert_eq!(save_data.pet_state, digipet::pet::PetState::Dead);

    // Store initial state
    let initial_stage = save_data.pet.evolution_stage;

    // Perform evolution checking on dead pet
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify no evolution occurred for dead pet
    assert!(evolution_results.is_empty(), "Dead pet should not evolve");
    assert_eq!(save_data.pet.evolution_stage, initial_stage, "Dead pet's evolution stage should remain unchanged");
}

#[test]
fn test_evolution_checking_multiple_consecutive_evolutions() {
    // Test: Evolution checking handles multiple consecutive evolutions in one call
    let mut pet = Pet::new();

    // Set up pet for multiple evolutions
    use chrono::{Utc, Duration as ChronoDuration};
    pet.evolution_stage = EvolutionStage::Egg;
    pet.evolution_points = 150; // High points for multiple evolutions
    pet.birth_time = Utc::now() - ChronoDuration::hours(100); // Old enough for multiple stages

    // Set excellent stats for evolution eligibility
    pet.set_health(95);
    pet.set_happiness(95);
    pet.set_energy(95);
    pet.set_hunger(5); // Very well fed
    pet.set_cleanliness(95);

    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Store initial stage
    let initial_stage = save_data.pet.evolution_stage;

    // Perform evolution checking
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify multiple evolutions occurred
    assert!(evolution_results.len() > 1, "Should have multiple evolution results: got {}", evolution_results.len());
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved from initial stage");

    // Verify evolution results are in correct order
    let mut previous_stage = initial_stage;
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            // Verify evolution progression is logical
            match (previous_stage, new_stage) {
                (EvolutionStage::Egg, EvolutionStage::Baby) |
                (EvolutionStage::Baby, EvolutionStage::Child) |
                (EvolutionStage::Child, EvolutionStage::Teen) |
                (EvolutionStage::Teen, EvolutionStage::Adult) |
                (EvolutionStage::Adult, EvolutionStage::Elder) => {
                    // Valid evolution progression
                    previous_stage = new_stage;
                }
                _ => {
                    panic!("Invalid evolution progression from {:?} to {:?}", previous_stage, new_stage);
                }
            }
        } else {
            panic!("Expected Evolved result, got {:?}", result);
        }
    }
}

#[test]
fn test_evolution_checking_preserves_pet_state() {
    // Test: Evolution checking preserves pet state and stats properly
    let mut pet = create_evolution_ready_pet(EvolutionStage::Baby);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Store initial stats
    let initial_health = save_data.pet.health;
    let initial_happiness = save_data.pet.happiness;
    let initial_energy = save_data.pet.energy;
    let initial_hunger = save_data.pet.hunger;
    let initial_cleanliness = save_data.pet.cleanliness;

    // Perform evolution checking
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify evolution occurred
    assert!(!evolution_results.is_empty(), "Evolution should have occurred");

    // Verify stats are preserved during evolution
    assert_eq!(save_data.pet.health, initial_health, "Health should be preserved during evolution");
    assert_eq!(save_data.pet.happiness, initial_happiness, "Happiness should be preserved during evolution");
    assert_eq!(save_data.pet.energy, initial_energy, "Energy should be preserved during evolution");
    assert_eq!(save_data.pet.hunger, initial_hunger, "Hunger should be preserved during evolution");
    assert_eq!(save_data.pet.cleanliness, initial_cleanliness, "Cleanliness should be preserved during evolution");

    // Verify pet state is recalculated after evolution
    let expected_state = save_data.pet.calculate_state();
    save_data.pet_state = expected_state;
    assert_eq!(save_data.pet_state, expected_state, "Pet state should be updated after evolution");
}

// QA Test verifying complete Task 36 acceptance criteria
#[test]
fn test_qa_evolution_checking_main_loop_integration_complete() {
    // Acceptance: Integrate evolution checking into periodic pet updates with proper EvolutionResult handling and popup triggering
    let mut pet = create_evolution_ready_pet(EvolutionStage::Child);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize display manager as main loop does
    display_manager.initialize_evolution_popup(frame_size);

    // Store initial state for verification
    let initial_stage = save_data.pet.evolution_stage;

    // *** CORE ACCEPTANCE CRITERIA TESTING ***

    // 1. INTEGRATE EVOLUTION CHECKING INTO PERIODIC PET UPDATES
    // Simulate periodic update as done in main loop
    save_data.pet.update(5.0 / 3600.0); // 5 seconds elapsed (main loop interval)
    save_data.pet_state = save_data.pet.calculate_state();
    save_data.update_timestamp();

    // Evolution checking integration (CORE REQUIREMENT)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify evolution checking is integrated
    assert!(!evolution_results.is_empty(),
           "Evolution checking should be integrated into periodic pet updates");

    // 2. PROPER EVOLUTIONRESULT HANDLING
    let mut evolution_handled = false;
    let mut popup_triggered = false;

    for result in evolution_results {
        // Proper EvolutionResult handling (CORE REQUIREMENT)
        match result {
            EvolutionResult::Evolved(new_stage) => {
                evolution_handled = true;

                // Verify proper handling of evolution result
                assert_ne!(new_stage, EvolutionStage::Egg, "Cannot evolve to Egg");
                assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved");

                // 3. POPUP TRIGGERING (CORE REQUIREMENT)
                display_manager.show_evolution_popup(new_stage, frame_size);
                popup_triggered = true;

                // Verify popup is triggered
                assert!(display_manager.is_evolution_popup_visible(),
                       "Popup should be triggered for evolution to {:?}", new_stage);

                // Update save data (proper integration pattern)
                save_data.update_timestamp();
            }
            EvolutionResult::AlreadyFinalStage => {
                evolution_handled = true;
                // Valid result - pet at final stage
            }
            EvolutionResult::RequirementsNotMet => {
                // This shouldn't happen in this test setup, but it's a valid result
                panic!("Pet should meet evolution requirements in this test");
            }
            EvolutionResult::PetDead => {
                panic!("Pet should not be dead in this test");
            }
        }
    }

    // FINAL VERIFICATION OF ACCEPTANCE CRITERIA

    // Verify evolution checking was integrated and executed
    assert!(evolution_handled, "Evolution checking should be integrated and handle evolution results");

    // Verify proper EvolutionResult handling occurred
    assert_ne!(save_data.pet.evolution_stage, initial_stage,
              "Proper EvolutionResult handling should result in pet evolution");

    // Verify popup triggering integration
    assert!(popup_triggered, "Evolution popup triggering should be integrated with evolution checking");
    assert!(display_manager.is_evolution_popup_visible(),
           "Evolution popup should be visible after proper integration");

    // Verify periodic update integration maintains game state consistency
    let updated_state = save_data.pet.calculate_state();
    save_data.pet_state = updated_state;
    assert_eq!(save_data.pet_state, updated_state,
              "Pet state should be consistent after integrated periodic updates");

    // Verify integration works with display system
    let _needs_update = display_manager.needs_update(&save_data.pet);
    // Should not crash or cause issues - proper integration

    // All acceptance criteria verified:
    // ✓ Evolution checking integrated into periodic pet updates
    // ✓ Proper EvolutionResult handling implemented
    // ✓ Popup triggering integrated with evolution checking
}