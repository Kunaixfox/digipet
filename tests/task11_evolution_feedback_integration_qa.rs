//! Integration QA tests for Task 11: Evolution Feedback Integration
//!
//! This module tests that evolution events trigger celebration feedback with visual effects
//! showing stage progression and achievement unlocks.
//!
//! **Acceptance Criteria:**
//! - Evolution events trigger celebration feedback with visual effects showing stage progression
//! - Achievement unlocks are communicated through the feedback system
//! - Integration between evolution.rs event detection and main.rs feedback system
//! - DisplayManager integration for visual celebration feedback rendering

use digipet::{
    pet::{Pet, PetState},
    save::SaveData,
    ui::display_manager::DisplayManager,
    actions::ActionCooldowns,
    evolution::{auto_evolve_pet, EvolutionResult, EvolutionStage},
};
use chrono::{Utc, Duration as ChronoDuration};

/// Convert EvolutionStage to display string
fn stage_to_string(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => "Egg",
        EvolutionStage::Baby => "Baby",
        EvolutionStage::Child => "Child",
        EvolutionStage::Teen => "Teen",
        EvolutionStage::Adult => "Adult",
        EvolutionStage::Elder => "Elder",
    }
}

#[test]
fn test_task11_evolution_event_detection_integration() {
    // **Task 11 Integration Test**: Evolution event detection in main application path
    // Tests that evolution events are properly detected and tracked

    // Create a pet ready to evolve from Egg to Baby
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(4); // 4 hours old (> 3 required)
    pet.evolution_points = 3; // > 2 required

    let mut save_data = SaveData::new(pet, PetState::Happy);

    // Verify initial state
    assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Egg, "Pet should start as Egg");

    // Simulate evolution check (what should happen in main loop)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify evolution occurred
    assert!(!evolution_results.is_empty(), "Evolution should have occurred");
    assert_eq!(evolution_results.len(), 1, "Should have one evolution");

    match &evolution_results[0] {
        EvolutionResult::Evolved(stage) => {
            assert_eq!(*stage, EvolutionStage::Baby, "Should have evolved to Baby");
            assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby, "Pet should now be Baby");
        }
        _ => panic!("Expected successful evolution result"),
    }
}

#[test]
fn test_task11_evolution_celebration_feedback_integration() {
    // **Task 11 Integration Test**: Evolution celebration feedback system
    // Tests that evolution events trigger celebration feedback with visual effects

    let mut display_manager = DisplayManager::new();

    // Create evolution event feedback (what should happen when evolution occurs)
    let evolution_stage = EvolutionStage::Baby;
    let celebration_message = format!("🎉 Congratulations! Your pet has evolved to {}! 🎉", stage_to_string(evolution_stage));

    // Add evolution feedback (simulates main.rs integration)
    display_manager.add_evolution_feedback(celebration_message.clone());

    // Verify feedback integration
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have active evolution feedback");

    let active_feedback = feedback_manager.get_active_feedback();
    assert_eq!(active_feedback.len(), 1, "Should have one feedback item");

    // Verify feedback content and visual properties
    if let digipet::ui::feedback::FeedbackType::Evolution { message, .. } = &active_feedback[0] {
        assert_eq!(message, &celebration_message, "Feedback message should match");

        // Test visual celebration properties
        let display_message = active_feedback[0].get_message();
        assert!(display_message.contains("✨"), "Should have sparkle visual effects");
        assert!(display_message.contains(&celebration_message), "Should contain celebration message");

        let color = active_feedback[0].get_color();
        assert_eq!(color, ratatui::style::Color::LightBlue, "Evolution feedback should be light blue");

        // Verify longer display duration for evolution celebration
        let duration = active_feedback[0].display_duration();
        assert_eq!(duration, std::time::Duration::from_secs(5), "Evolution feedback should display for 5 seconds");
    } else {
        panic!("Expected Evolution feedback type");
    }
}

#[test]
fn test_task11_stage_progression_achievement_messages() {
    // **Task 11 Integration Test**: Stage progression achievement messages
    // Tests that each evolution stage has appropriate achievement messages

    let mut display_manager = DisplayManager::new();

    let test_cases = vec![
        (EvolutionStage::Baby, "🎉 Your pet hatched into a Baby! Welcome to the world, little one! 🎉"),
        (EvolutionStage::Child, "🌟 Your pet has grown into a playful Child! Time for new adventures! 🌟"),
        (EvolutionStage::Teen, "🚀 Your pet is now a Teen! They're becoming more independent! 🚀"),
        (EvolutionStage::Adult, "👑 Your pet has reached Adult stage! They're wise and mature! 👑"),
        (EvolutionStage::Elder, "🏆 Your pet has achieved Elder status! A lifetime of wisdom! 🏆"),
    ];

    for (stage, expected_message) in test_cases {
        display_manager.get_feedback_manager_mut().clear_all(); // Clear previous feedback

        // Add stage-specific achievement message
        display_manager.add_evolution_feedback(expected_message.to_string());

        // Verify achievement message integration
        let active_feedback = display_manager.get_feedback_manager().get_active_feedback();
        assert_eq!(active_feedback.len(), 1, "Should have evolution feedback for {:?}", stage);

        if let digipet::ui::feedback::FeedbackType::Evolution { message, .. } = &active_feedback[0] {
            assert_eq!(message, expected_message, "Should have correct achievement message for {:?}", stage);
            assert!(message.contains(stage_to_string(stage)), "Message should reference the evolution stage");
        }
    }
}

#[test]
fn test_task11_multiple_evolution_celebration_sequence() {
    // **Task 11 Integration Test**: Multiple evolution celebration sequence
    // Tests that multiple consecutive evolutions each trigger celebration feedback

    let mut display_manager = DisplayManager::new();

    // Create pet capable of multiple evolutions
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(200); // Very old
    pet.evolution_points = 400; // High points
    pet.happiness = 80;
    pet.health = 80;
    pet.energy = 80;
    pet.cleanliness = 80;

    // Perform auto-evolution (should evolve through multiple stages)
    let evolution_results = auto_evolve_pet(&mut pet);

    // Verify multiple evolutions occurred
    assert!(evolution_results.len() >= 2, "Should have multiple evolutions");

    // Simulate feedback for each evolution (what should happen in main.rs)
    for result in evolution_results {
        if let EvolutionResult::Evolved(stage) = result {
            let celebration_message = format!("🎉 Amazing! Your pet evolved to {}! 🎉", stage_to_string(stage));
            display_manager.add_evolution_feedback(celebration_message);
        }
    }

    // Note: In real integration, feedback would be added one at a time as evolutions occur
    // Here we're testing the feedback system can handle multiple evolution celebrations
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have active celebration feedback");

    // Verify the feedback system tracks evolution events
    let stats = feedback_manager.get_stats();
    assert!(stats.evolutions > 0, "Should have tracked evolution feedback events");
}

#[test]
fn test_task11_evolution_feedback_visual_effects_integration() {
    // **Task 11 Integration Test**: Evolution feedback visual effects
    // Tests that evolution feedback has special visual styling and effects

    let mut display_manager = DisplayManager::new();
    let celebration_message = "🎉 Congratulations! Your pet has evolved! 🎉";

    display_manager.add_evolution_feedback(celebration_message.to_string());

    let active_feedback = display_manager.get_feedback_manager().get_active_feedback();
    let evolution_feedback = &active_feedback[0];

    // Test visual effects
    let style = evolution_feedback.get_style();
    assert!(style.add_modifier.contains(ratatui::style::Modifier::BOLD),
            "Evolution feedback should be bold");
    assert!(style.add_modifier.contains(ratatui::style::Modifier::SLOW_BLINK),
            "Evolution feedback should have slow blink effect");

    // Test celebration formatting
    let display_message = evolution_feedback.get_message();
    assert!(display_message.contains("✨"), "Should have sparkle effects");
    assert!(display_message.starts_with("✨"), "Should start with sparkle");
    assert!(display_message.ends_with("✨"), "Should end with sparkle");

    // Test color
    assert_eq!(evolution_feedback.get_color(), ratatui::style::Color::LightBlue,
               "Evolution should use special light blue color");
}

#[test]
fn test_task11_evolution_requirements_not_met_no_feedback() {
    // **Task 11 Integration Test**: No feedback when evolution requirements not met
    // Tests that evolution feedback is only triggered when actual evolution occurs

    let mut display_manager = DisplayManager::new();

    // Create pet that cannot evolve (just created, no age, low points)
    let pet = Pet::new();
    let mut save_data = SaveData::new(pet, PetState::Happy);

    // Attempt evolution (should fail)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify no evolution occurred
    assert!(evolution_results.is_empty(), "No evolution should have occurred");
    assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Egg, "Pet should remain Egg");

    // Simulate main loop logic: only add feedback if evolution occurred
    if !evolution_results.is_empty() {
        display_manager.add_evolution_feedback("This should not be added".to_string());
    }

    // Verify no feedback was added
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(!feedback_manager.has_active_feedback(), "Should not have evolution feedback when no evolution occurred");

    let stats = feedback_manager.get_stats();
    assert_eq!(stats.evolutions, 0, "Should not track evolution feedback for failed evolution");
}

#[test]
fn test_task11_dead_pet_no_evolution_feedback() {
    // **Task 11 Integration Test**: Dead pets don't trigger evolution feedback
    // Tests that dead pets don't evolve and don't trigger celebration feedback

    let mut display_manager = DisplayManager::new();

    // Create dead pet
    let mut pet = Pet::new();
    pet.health = 0; // Dead
    let mut save_data = SaveData::new(pet, PetState::Dead);

    // Attempt evolution on dead pet
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Verify no evolution occurred
    assert!(evolution_results.is_empty(), "Dead pets should not evolve");

    // Simulate main loop logic
    for result in evolution_results {
        if let EvolutionResult::Evolved(stage) = result {
            display_manager.add_evolution_feedback(format!("Pet evolved to {}", stage_to_string(stage)));
        }
    }

    // Verify no feedback
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(!feedback_manager.has_active_feedback(), "Dead pets should not trigger evolution feedback");

    let stats = feedback_manager.get_stats();
    assert_eq!(stats.evolutions, 0, "Should not track evolution feedback for dead pets");
}

#[test]
fn test_task11_main_loop_evolution_integration_pattern() {
    // **Task 11 Integration Test**: Main loop evolution integration pattern
    // Tests the complete integration pattern that should be implemented in main.rs

    let mut display_manager = DisplayManager::new();
    let _action_cooldowns = ActionCooldowns::default();

    // Create pet ready to evolve
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(4); // Ready to evolve
    pet.evolution_points = 3;

    let mut save_data = SaveData::new(pet, PetState::Happy);
    let initial_stage = save_data.pet.evolution_stage;

    // Simulate main loop evolution check (what should be added to main.rs)
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    // Process evolution results and trigger feedback
    for result in evolution_results {
        match result {
            EvolutionResult::Evolved(new_stage) => {
                // Create stage-specific celebration message
                let celebration_message = match new_stage {
                    EvolutionStage::Baby => "🎉 Your pet hatched! Welcome to the world! 🎉",
                    EvolutionStage::Child => "🌟 Your pet grew up! Time for adventures! 🌟",
                    EvolutionStage::Teen => "🚀 Your pet is now a teenager! 🚀",
                    EvolutionStage::Adult => "👑 Your pet reached adulthood! 👑",
                    EvolutionStage::Elder => "🏆 Your pet achieved elder wisdom! 🏆",
                    EvolutionStage::Egg => unreachable!("Cannot evolve to Egg"),
                };

                // Add evolution celebration feedback
                display_manager.add_evolution_feedback(celebration_message.to_string());

                // Update save data timestamp (important for persistence)
                save_data.update_timestamp();
            }
            _ => {} // No celebration for failed evolution attempts
        }
    }

    // Verify integration worked
    assert_ne!(save_data.pet.evolution_stage, initial_stage, "Pet should have evolved");
    assert_eq!(save_data.pet.evolution_stage, EvolutionStage::Baby, "Should be Baby now");

    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have celebration feedback");

    // Verify the celebration message
    let active_feedback = feedback_manager.get_active_feedback();
    if let digipet::ui::feedback::FeedbackType::Evolution { message, .. } = &active_feedback[0] {
        assert!(message.contains("hatched"), "Should have stage-appropriate message");
        assert!(message.contains("🎉"), "Should have celebration emoji");
    }
}

#[test]
fn test_task11_evolution_feedback_persistence_integration() {
    // **Task 11 Integration Test**: Evolution feedback with save system integration
    // Tests that evolution events are properly integrated with the save/persistence system

    let mut display_manager = DisplayManager::new();

    // Create pet and save data
    let mut pet = Pet::new();
    pet.birth_time = Utc::now() - ChronoDuration::hours(10); // Ready for multiple evolutions
    pet.evolution_points = 50;
    pet.happiness = 70;
    pet.health = 70;

    let mut save_data = SaveData::new(pet, PetState::Happy);
    let initial_timestamp = save_data.last_updated;

    // Simulate evolution with save integration
    let evolution_results = auto_evolve_pet(&mut save_data.pet);

    if !evolution_results.is_empty() {
        // Update save data timestamp when evolution occurs (important for persistence)
        save_data.update_timestamp();

        // Add celebration feedback
        for result in evolution_results {
            if let EvolutionResult::Evolved(stage) = result {
                let message = format!("🎉 Evolution complete! Your pet is now a {}! 🎉", stage_to_string(stage));
                display_manager.add_evolution_feedback(message);
            }
        }
    }

    // Verify save data integration
    assert_ne!(save_data.last_updated, initial_timestamp, "Save timestamp should be updated after evolution");
    assert_ne!(save_data.pet.evolution_stage, EvolutionStage::Egg, "Pet should have evolved");

    // Verify feedback integration
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have evolution feedback after save update");

    let stats = feedback_manager.get_stats();
    assert!(stats.evolutions > 0, "Should track evolution celebrations");
}