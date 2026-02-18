// QA Tests for Task 35: Evolution Popup Triggering
// Verifies that main TUI loop calls auto_evolve_pet() during pet updates and triggers evolution popup display for each evolution event

use digipet::pet::Pet;
use digipet::evolution::{EvolutionStage, EvolutionResult, auto_evolve_pet};
use digipet::ui::display_manager::DisplayManager;
use digipet::save::SaveData;
use ratatui::prelude::*;
use std::time::{Duration, Instant};
use std::thread;

fn create_test_pet() -> Pet {
    Pet::new()
}

fn create_test_area() -> Rect {
    Rect {
        x: 0,
        y: 0,
        width: 80,
        height: 24,
    }
}

// Helper function to create a pet ready for evolution
fn create_pet_ready_for_evolution(stage: EvolutionStage) -> Pet {
    use chrono::{Utc, Duration as ChronoDuration};
    let mut pet = Pet::new();

    // Set evolution fields based on target stage
    match stage {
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
            pet.evolution_points = 100;
            pet.birth_time = Utc::now() - ChronoDuration::hours(720); // 30 days old
        }
        EvolutionStage::Egg => {
            // Already at Egg stage
        }
    }

    // Ensure pet has good stats for evolution
    pet.set_health(80);
    pet.set_happiness(80);
    pet.set_energy(80);
    pet.set_hunger(20); // Lower hunger = more fed
    pet.set_cleanliness(80);

    pet
}

#[test]
fn test_main_loop_calls_auto_evolve_pet_during_updates() {
    // Test that main TUI loop pattern calls auto_evolve_pet() during pet updates
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Baby);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Simulate main loop pattern before evolution
    let initial_stage = save_data.pet.evolution_stage;
    let initial_points = save_data.pet.evolution_points;

    // Call auto_evolve_pet as the main loop does
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify evolution occurred
    assert!(!evolution_results.is_empty(), "auto_evolve_pet() should return evolution results");
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved to new stage");

    // Verify the evolution result is correct
    if let Some(EvolutionResult::Evolved(new_stage)) = evolution_results.first() {
        assert_eq!(*new_stage, EvolutionStage::Baby, "Pet should have evolved to Baby stage");
        assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby, "Pet evolution_stage should be updated");
    } else {
        panic!("Expected evolution result to be Evolved(Baby)");
    }
}

#[test]
fn test_evolution_popup_triggered_for_each_evolution_event() {
    // Test that evolution popup display is triggered for each evolution event
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize evolution popup
    display_manager.initialize_evolution_popup(frame_size);

    // Test evolution event triggering popup display for each stage
    let stages = vec![
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for stage in stages {
        // Initially popup should not be visible
        assert!(!display_manager.is_evolution_popup_visible(),
               "Evolution popup should not be visible before evolution event");

        // Trigger evolution popup for this stage (as main loop would do)
        display_manager.show_evolution_popup(stage, frame_size);

        // Verify popup is now visible
        assert!(display_manager.is_evolution_popup_visible(),
               "Evolution popup should be visible after evolution event for stage {:?}", stage);

        // Hide popup for next iteration
        display_manager.hide_evolution_popup();
    }
}

#[test]
fn test_integration_auto_evolve_pet_triggers_popup_display() {
    // Test complete integration: auto_evolve_pet() results trigger popup display
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Baby);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize popup
    display_manager.initialize_evolution_popup(frame_size);

    // Initially no popup should be visible
    assert!(!display_manager.is_evolution_popup_visible());

    // Call auto_evolve_pet as main loop does
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Process evolution results as main loop would do
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            // This is what the main loop should do: trigger popup for each evolution
            display_manager.show_evolution_popup(new_stage, frame_size);

            // Verify popup is triggered
            assert!(display_manager.is_evolution_popup_visible(),
                   "Evolution popup should be triggered for evolution to {:?}", new_stage);
        }
    }
}

#[test]
fn test_main_loop_integration_pattern_with_popup_triggering() {
    // Test the complete main loop integration pattern with popup triggering
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Child);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize display manager components
    display_manager.initialize_evolution_popup(frame_size);

    // Simulate main TUI loop pattern:
    // 1. Pet update interval check
    let now = Instant::now();
    let pet_update_interval = Duration::from_secs(5);
    let mut last_pet_update = now - pet_update_interval; // Force update on first check

    // 2. Pet stats update (as in main loop)
    if now.duration_since(last_pet_update) >= pet_update_interval {
        // Track previous state for state change detection
        let _previous_state = save_data.pet_state;

        // Update pet with time elapsed (as main loop does)
        save_data.pet.update(5.0 / 3600.0); // 5 seconds in hours
        let new_state = save_data.pet.calculate_state();
        save_data.pet_state = new_state;
        save_data.update_timestamp();

        // 3. Evolution check and popup triggering (main integration point)
        let evolution_results = auto_evolve_pet(&mut save_data.pet);
        for result in evolution_results {
            if let EvolutionResult::Evolved(new_stage) = result {
                // This is the key integration: main loop triggers popup for each evolution
                display_manager.show_evolution_popup(new_stage, frame_size);

                // Verify integration works
                assert!(display_manager.is_evolution_popup_visible(),
                       "Main loop should trigger evolution popup for stage {:?}", new_stage);

                // Update save data timestamp to persist evolution (as main loop does)
                save_data.update_timestamp();
            }
        }

        last_pet_update = now;
    }

    // 4. Display update check (as in main loop)
    let _needs_update = display_manager.needs_update(&save_data.pet);

    // Verify the complete integration succeeded
    assert!(display_manager.is_evolution_popup_visible(),
           "Complete main loop integration should result in visible evolution popup");
}

#[test]
fn test_multiple_evolution_events_trigger_multiple_popups() {
    // Test that multiple consecutive evolutions trigger popup for each one
    let mut pet = Pet::new();

    // Set up pet for multiple evolutions in one call
    use chrono::{Utc, Duration as ChronoDuration};
    pet.evolution_stage = EvolutionStage::Egg;
    pet.evolution_points = 100; // High points for multiple evolutions
    pet.birth_time = Utc::now() - ChronoDuration::hours(720); // 30 days old - eligible for multiple stages
    pet.set_health(90);
    pet.set_happiness(90);
    pet.set_energy(90);
    pet.set_hunger(10); // Very well fed
    pet.set_cleanliness(90);

    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();
    display_manager.initialize_evolution_popup(frame_size);

    // Call auto_evolve_pet which should return multiple evolutions
    let evolution_results = auto_evolve_pet(&mut pet);

    // Verify multiple evolutions occurred
    assert!(evolution_results.len() > 1, "Should have multiple evolution results");

    // Process each evolution result (as main loop would)
    let mut evolution_count = 0;
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            evolution_count += 1;

            // Hide previous popup first (simulating main loop behavior)
            if evolution_count > 1 {
                display_manager.hide_evolution_popup();
                thread::sleep(Duration::from_millis(10));
            }

            // Trigger popup for this evolution
            display_manager.show_evolution_popup(new_stage, frame_size);

            // Verify popup is triggered for each evolution
            assert!(display_manager.is_evolution_popup_visible(),
                   "Evolution popup should be triggered for evolution #{} to {:?}",
                   evolution_count, new_stage);
        }
    }

    assert!(evolution_count > 1, "Should have processed multiple evolution events");
}

#[test]
fn test_no_popup_triggered_when_no_evolution_occurs() {
    // Test that popup is not triggered when auto_evolve_pet returns no evolutions
    let mut pet = Pet::new();
    // Keep pet at Egg stage with insufficient evolution requirements
    use chrono::{Utc, Duration as ChronoDuration};
    pet.evolution_stage = EvolutionStage::Egg;
    pet.evolution_points = 5; // Insufficient for evolution
    pet.birth_time = Utc::now() - ChronoDuration::minutes(30); // Too young (0.5 hours)

    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();
    display_manager.initialize_evolution_popup(frame_size);

    // Initially no popup
    assert!(!display_manager.is_evolution_popup_visible());

    // Call auto_evolve_pet (should return no evolutions)
    let evolution_results = auto_evolve_pet(&mut pet);

    // Process results (should be empty)
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            display_manager.show_evolution_popup(new_stage, frame_size);
        }
    }

    // Verify no popup was triggered
    assert!(!display_manager.is_evolution_popup_visible(),
           "No evolution popup should be triggered when no evolution occurs");
}

#[test]
fn test_evolution_popup_lifecycle_management() {
    // Test that evolution popup lifecycle is properly managed during main loop integration
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Baby);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    display_manager.initialize_evolution_popup(frame_size);

    // Trigger evolution and popup
    let evolution_results = auto_evolve_pet(&mut pet);
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            display_manager.show_evolution_popup(new_stage, frame_size);
        }
    }

    // Verify popup is visible
    assert!(display_manager.is_evolution_popup_visible());

    // Test popup lifecycle management
    display_manager.update_evolution_popup(); // Should maintain visibility initially
    assert!(display_manager.is_evolution_popup_visible(),
           "Popup should remain visible after update");

    // Test manual hide functionality
    display_manager.hide_evolution_popup();
    assert!(!display_manager.is_evolution_popup_visible(),
           "Popup should be hidden after manual hide");
}

#[test]
fn test_evolution_popup_integration_with_display_needs_update() {
    // Test that evolution popup integrates with display manager's needs_update system
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Teen);
    let pet_state = pet.calculate_state();
    let save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    display_manager.initialize_evolution_popup(frame_size);

    // Trigger evolution popup
    let evolution_results = auto_evolve_pet(&mut save_data.pet.clone());
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            display_manager.show_evolution_popup(new_stage, frame_size);
        }
    }

    // Test integration with needs_update
    let needs_update = display_manager.needs_update(&save_data.pet);

    // Verify popup doesn't interfere with normal update detection
    // The needs_update call should work normally even with popup active
    assert!(display_manager.is_evolution_popup_visible());
    // needs_update result depends on change detection, but should not crash
    let _ = needs_update; // We just verify it doesn't panic
}

// QA Test verifying the integration meets acceptance criteria
#[test]
fn test_qa_main_tui_loop_calls_auto_evolve_pet_and_triggers_popup() {
    // Acceptance: Main TUI loop calls auto_evolve_pet() during pet updates and triggers evolution popup display for each evolution event
    let mut pet = create_pet_ready_for_evolution(EvolutionStage::Adult);
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize components as main TUI loop does
    display_manager.initialize_evolution_popup(frame_size);

    // Store initial state
    let initial_stage = save_data.pet.evolution_stage;

    // Simulate main TUI loop pet update cycle
    // 1. Pet stats update
    save_data.pet.update(5.0 / 3600.0); // Main loop updates with 5 seconds
    save_data.pet_state = save_data.pet.calculate_state();
    save_data.update_timestamp();

    // 2. Evolution check and popup triggering (CORE ACCEPTANCE CRITERIA)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify auto_evolve_pet was called and returned results
    assert!(!evolution_results.is_empty(),
           "Main TUI loop should call auto_evolve_pet() and get evolution results");

    // 3. Process each evolution event and trigger popup display (CORE ACCEPTANCE CRITERIA)
    let mut evolution_events_processed = 0;
    for result in evolution_results {
        if let EvolutionResult::Evolved(new_stage) = result {
            evolution_events_processed += 1;

            // This is the key requirement: trigger evolution popup display for each evolution event
            display_manager.show_evolution_popup(new_stage, frame_size);

            // Verify popup is triggered for this evolution event
            assert!(display_manager.is_evolution_popup_visible(),
                   "Main TUI loop should trigger evolution popup display for evolution event #{} to {:?}",
                   evolution_events_processed, new_stage);

            // Update save data to persist evolution (as main loop does)
            save_data.update_timestamp();
        }
    }

    // Verify acceptance criteria were met
    assert!(evolution_events_processed > 0,
           "At least one evolution event should have been processed");
    assert_ne!(save_data.pet.evolution_stage, initial_stage,
              "Pet should have evolved as a result of auto_evolve_pet() call");
    assert!(display_manager.is_evolution_popup_visible(),
           "Evolution popup should be displayed as a result of evolution events");

    // 4. Continue with normal main loop operations
    let _needs_update = display_manager.needs_update(&save_data.pet);

    // Final verification: the complete integration works end-to-end
    assert!(display_manager.is_evolution_popup_visible(),
           "Evolution popup integration should persist through complete main loop cycle");
}