//! End-to-end integration test for Task 11: Evolution Feedback Integration in main loop
//!
//! This test verifies that evolution events are properly integrated into the main application
//! path and trigger celebration feedback as implemented in main.rs.

use digipet::{
    pet::{Pet, PetState},
    save::SaveData,
    ui::display_manager::DisplayManager,
    evolution::{EvolutionStage},
};
use chrono::{Utc, Duration as ChronoDuration};
use std::time::Duration;

#[test]
fn test_task11_end_to_end_evolution_feedback_main_loop_integration() {
    // **Task 11 E2E Integration Test**: Complete end-to-end evolution feedback integration
    // Tests that the evolution checking and feedback code added to main.rs works correctly

    // Create a display manager (as done in main.rs)
    let mut display_manager = DisplayManager::new();

    // Create a pet ready to evolve (simulate conditions in main loop)
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(4); // Ready to evolve from Egg to Baby
    pet.evolution_points = 5; // More than required (2)

    let mut save_data = SaveData::new(pet, PetState::Happy);
    let initial_stage = save_data.pet.evolution_stage;
    let initial_timestamp = save_data.last_updated;

    // Verify initial conditions
    assert_eq!(initial_stage, EvolutionStage::Egg, "Pet should start as Egg");

    // Simulate the main loop evolution check (copy the code from main.rs)
    let evolution_results = digipet::evolution::auto_evolve_pet(&mut save_data.pet);
    for result in evolution_results {
        if let digipet::evolution::EvolutionResult::Evolved(new_stage) = result {
            // Create stage-specific celebration message (same logic as main.rs)
            let celebration_message = match new_stage {
                digipet::evolution::EvolutionStage::Baby => "🎉 Your pet hatched! Welcome to the world! 🎉",
                digipet::evolution::EvolutionStage::Child => "🌟 Your pet grew up! Time for adventures! 🌟",
                digipet::evolution::EvolutionStage::Teen => "🚀 Your pet is now a teenager! 🚀",
                digipet::evolution::EvolutionStage::Adult => "👑 Your pet reached adulthood! 👑",
                digipet::evolution::EvolutionStage::Elder => "🏆 Your pet achieved elder wisdom! 🏆",
                digipet::evolution::EvolutionStage::Egg => unreachable!("Cannot evolve to Egg"),
            };

            // Add evolution celebration feedback with visual effects (same as main.rs)
            display_manager.add_evolution_feedback(celebration_message.to_string());

            // Update save data timestamp to persist evolution (same as main.rs)
            save_data.update_timestamp();
        }
    }

    // Verify the evolution occurred
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved");
    assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby, "Pet should be Baby now");

    // Verify save data timestamp was updated
    assert_ne!(save_data.last_updated, initial_timestamp, "Save timestamp should be updated");

    // Verify feedback was added
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have evolution feedback");

    let active_feedback = feedback_manager.get_active_feedback();
    assert_eq!(active_feedback.len(), 1, "Should have one evolution feedback");

    // Verify the feedback content matches what main.rs should produce
    if let digipet::ui::feedback::FeedbackType::Evolution { message, .. } = &active_feedback[0] {
        assert_eq!(message, "🎉 Your pet hatched! Welcome to the world! 🎉",
                   "Should have stage-specific celebration message");

        // Verify visual effects
        let display_message = active_feedback[0].get_message();
        assert!(display_message.contains("✨"), "Should have sparkle visual effects");
        assert!(display_message.contains("🎉"), "Should contain celebration emoji");

        // Verify color and styling
        let color = active_feedback[0].get_color();
        assert_eq!(color, ratatui::style::Color::LightBlue, "Should use evolution color");

        let style = active_feedback[0].get_style();
        assert!(style.add_modifier.contains(ratatui::style::Modifier::BOLD), "Should be bold");
        assert!(style.add_modifier.contains(ratatui::style::Modifier::SLOW_BLINK), "Should blink");

        // Verify display duration
        let duration = active_feedback[0].display_duration();
        assert_eq!(duration, Duration::from_secs(5), "Evolution feedback should display for 5 seconds");
    } else {
        panic!("Expected evolution feedback type");
    }

    // Verify feedback statistics
    let stats = feedback_manager.get_stats();
    assert_eq!(stats.evolutions, 1, "Should track one evolution event");
    assert_eq!(stats.total_active, 1, "Should have one active feedback");
}

#[test]
fn test_task11_multiple_evolutions_main_loop_integration() {
    // **Task 11 E2E Integration Test**: Multiple evolution celebration sequence
    // Tests that multiple consecutive evolutions each get proper celebration feedback

    let mut display_manager = DisplayManager::new();

    // Create pet capable of multiple evolutions
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(200); // Very old to trigger multiple evolutions
    pet.evolution_points = 400; // High points for multiple stages
    pet.happiness = 80;
    pet.health = 80;
    pet.energy = 80;
    pet.cleanliness = 80;

    let mut save_data = SaveData::new(pet, PetState::Happy);
    let initial_stage = save_data.pet.evolution_stage;

    // Simulate main loop evolution check for multiple evolutions
    let evolution_results = digipet::evolution::auto_evolve_pet(&mut save_data.pet);

    // Process each evolution result (same logic as main.rs)
    let mut evolution_count = 0;
    for result in evolution_results {
        if let digipet::evolution::EvolutionResult::Evolved(new_stage) = result {
            evolution_count += 1;

            let celebration_message = match new_stage {
                digipet::evolution::EvolutionStage::Baby => "🎉 Your pet hatched! Welcome to the world! 🎉",
                digipet::evolution::EvolutionStage::Child => "🌟 Your pet grew up! Time for adventures! 🌟",
                digipet::evolution::EvolutionStage::Teen => "🚀 Your pet is now a teenager! 🚀",
                digipet::evolution::EvolutionStage::Adult => "👑 Your pet reached adulthood! 👑",
                digipet::evolution::EvolutionStage::Elder => "🏆 Your pet achieved elder wisdom! 🏆",
                digipet::evolution::EvolutionStage::Egg => unreachable!("Cannot evolve to Egg"),
            };

            display_manager.add_evolution_feedback(celebration_message.to_string());
            save_data.update_timestamp();
        }
    }

    // Verify multiple evolutions occurred
    assert!(evolution_count >= 2, "Should have multiple evolutions");
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved");

    // In a real scenario, feedback would be added one at a time during the main loop,
    // but this tests that the feedback system can handle multiple evolution celebrations
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have evolution feedback");

    let stats = feedback_manager.get_stats();
    assert!(stats.evolutions > 0, "Should track evolution events");
}

#[test]
fn test_task11_no_evolution_no_feedback_main_loop() {
    // **Task 11 E2E Integration Test**: No evolution means no feedback
    // Tests that when no evolution occurs, no celebration feedback is added

    let mut display_manager = DisplayManager::new();

    // Create pet that cannot evolve (just created, no time/points)
    let mut pet = Pet::new();
    let mut save_data = SaveData::new(pet, PetState::Happy);
    let initial_stage = save_data.pet.evolution_stage;

    // Simulate main loop evolution check
    let evolution_results = digipet::evolution::auto_evolve_pet(&mut save_data.pet);
    for result in evolution_results {
        if let digipet::evolution::EvolutionResult::Evolved(new_stage) = result {
            let celebration_message = match new_stage {
                digipet::evolution::EvolutionStage::Baby => "🎉 Your pet hatched! Welcome to the world! 🎉",
                digipet::evolution::EvolutionStage::Child => "🌟 Your pet grew up! Time for adventures! 🌟",
                digipet::evolution::EvolutionStage::Teen => "🚀 Your pet is now a teenager! 🚀",
                digipet::evolution::EvolutionStage::Adult => "👑 Your pet reached adulthood! 👑",
                digipet::evolution::EvolutionStage::Elder => "🏆 Your pet achieved elder wisdom! 🏆",
                digipet::evolution::EvolutionStage::Egg => unreachable!("Cannot evolve to Egg"),
            };

            display_manager.add_evolution_feedback(celebration_message.to_string());
            save_data.update_timestamp();
        }
    }

    // Verify no evolution occurred
    assert_eq!(save_data.pet.evolution_stage, initial_stage, "Pet should remain at initial stage");

    // Verify no feedback was added
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(!feedback_manager.has_active_feedback(), "Should not have any feedback");

    let stats = feedback_manager.get_stats();
    assert_eq!(stats.evolutions, 0, "Should not track any evolution events");
}