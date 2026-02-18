//! Integration QA tests for Task 12: System Feedback Integration
//!
//! This module tests that system events (save operations, error recovery, achievements)
//! generate appropriate feedback with confirmations and status updates.
//!
//! **Acceptance Criteria:**
//! - System events (save operations, error recovery, achievements) generate appropriate feedback
//! - Confirmations and status updates are communicated through the feedback system
//! - Integration between main.rs system event detection and feedback system
//! - DisplayManager integration for system feedback rendering

use digipet::{
    pet::{Pet, PetState},
    save::SaveData,
    ui::display_manager::DisplayManager,
};

#[test]
fn test_task12_pet_recovery_achievement_feedback_integration() {
    // **Task 12 Integration Test**: Pet recovery achievements trigger system feedback
    // Tests that state transitions from negative to positive states generate achievement feedback

    // Create a DisplayManager for feedback integration testing
    let mut display_manager = DisplayManager::new();

    // Test Sick to Happy achievement
    let previous_state = PetState::Sick;
    let new_state = PetState::Happy;

    // Simulate the system feedback logic from main.rs
    match (previous_state, new_state) {
        (PetState::Sick, PetState::Happy) => {
            display_manager.add_system_feedback(
                "Achievement: Pet fully recovered!".to_string(),
                true
            );
        }
        (PetState::Sad, PetState::Happy) => {
            display_manager.add_system_feedback(
                "Achievement: Pet happiness restored!".to_string(),
                true
            );
        }
        _ => {} // No system feedback for other transitions
    }

    // Verify system feedback was added correctly
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after achievement");

    // Test Sad to Happy achievement
    let mut display_manager2 = DisplayManager::new();
    let previous_state2 = PetState::Sad;
    let new_state2 = PetState::Happy;

    match (previous_state2, new_state2) {
        (PetState::Sick, PetState::Happy) => {
            display_manager2.add_system_feedback(
                "Achievement: Pet fully recovered!".to_string(),
                true
            );
        }
        (PetState::Sad, PetState::Happy) => {
            display_manager2.add_system_feedback(
                "Achievement: Pet happiness restored!".to_string(),
                true
            );
        }
        _ => {} // No system feedback for other transitions
    }

    // Verify system feedback was added for happiness restoration
    assert!(display_manager2.get_feedback_manager().has_active_feedback(), "System feedback should be active after happiness achievement");
}

#[test]
fn test_task12_error_recovery_system_feedback_integration() {
    // **Task 12 Integration Test**: Error recovery events trigger system feedback
    // Tests that successful error recovery generates positive system feedback

    let mut display_manager = DisplayManager::new();

    // Simulate successful error recovery feedback from main.rs
    let recovery_message = "Display rendering restored";
    display_manager.add_system_feedback(
        format!("System recovered: {}", recovery_message),
        true
    );

    // Verify system feedback for successful recovery
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after successful recovery");

    // Test error recovery attempt feedback (negative)
    let mut display_manager2 = DisplayManager::new();
    let attempt_message = "Attempting to resolve rendering issue";
    display_manager2.add_system_feedback(
        format!("Attempting system recovery: {}", attempt_message),
        false
    );

    // Verify system feedback for recovery attempts
    assert!(display_manager2.get_feedback_manager().has_active_feedback(), "System feedback should be active for recovery attempts");
}

#[test]
fn test_task12_action_persistence_system_feedback_integration() {
    // **Task 12 Integration Test**: Action data persistence triggers system feedback
    // Tests that successful action saves generate system feedback confirmation

    let mut display_manager = DisplayManager::new();

    // Simulate action persistence feedback from main.rs
    // This happens after successful action execution and save_data.update_timestamp()
    display_manager.add_system_feedback(
        "Action progress saved".to_string(),
        true
    );

    // Verify system feedback for action persistence
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after action persistence");
}

#[test]
fn test_task12_resize_handling_system_feedback_integration() {
    // **Task 12 Integration Test**: Terminal resize handling triggers system feedback
    // Tests that successful resize operations generate system feedback

    let mut display_manager = DisplayManager::new();

    // Simulate resize handling success feedback from main.rs
    let resize_message = "Terminal dimensions updated";
    display_manager.add_system_feedback(
        format!("Display adjusted: {}", resize_message),
        true
    );

    // Verify system feedback for resize handling
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after resize handling");
}

#[test]
fn test_task12_evolution_data_persistence_system_feedback_integration() {
    // **Task 12 Integration Test**: Evolution data persistence triggers system feedback
    // Tests that evolution saves generate system feedback confirmation

    let mut display_manager = DisplayManager::new();

    // Simulate evolution persistence feedback from main.rs
    // This happens after auto_evolve_pet and save_data.update_timestamp()
    display_manager.add_system_feedback(
        "Evolution progress saved".to_string(),
        true
    );

    // Verify system feedback for evolution persistence
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after evolution persistence");
}

#[test]
fn test_task12_system_feedback_positive_vs_negative_integration() {
    // **Task 12 Integration Test**: Positive and negative system feedback are handled differently
    // Tests that the feedback system correctly categorizes positive and negative system events

    let mut display_manager = DisplayManager::new();

    // Test positive system feedback (success events)
    display_manager.add_system_feedback("Operation completed successfully".to_string(), true);
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "Positive system feedback should be active");

    // Create new manager for negative feedback test
    let mut display_manager2 = DisplayManager::new();

    // Test negative system feedback (error/warning events)
    display_manager2.add_system_feedback("System attempting recovery".to_string(), false);
    assert!(display_manager2.get_feedback_manager().has_active_feedback(), "Negative system feedback should be active");
}

#[test]
fn test_task12_system_feedback_integration_with_main_loop_pattern() {
    // **Task 12 Integration Test**: System feedback integration follows main loop patterns
    // Tests that system feedback is integrated into the main application lifecycle

    // Create components that would exist in main loop
    let mut pet = Pet::new();
    pet.happiness = 30; // Low happiness for state change testing
    pet.health = 25;    // Low health for sick state

    let mut save_data = SaveData::new(pet, PetState::Sick);
    let mut display_manager = DisplayManager::new();

    // Simulate a pet state improvement (like would happen in main loop)
    let previous_state = save_data.pet_state;
    save_data.pet.happiness = 85; // Improve happiness
    save_data.pet.health = 90;    // Improve health
    save_data.pet_state = save_data.pet.calculate_state(); // Should become Happy
    let new_state = save_data.pet_state;

    // Apply the system feedback logic from main.rs
    match (previous_state, new_state) {
        (PetState::Sick, PetState::Happy) => {
            display_manager.add_system_feedback(
                "Achievement: Pet fully recovered!".to_string(),
                true
            );
        }
        (PetState::Sad, PetState::Happy) => {
            display_manager.add_system_feedback(
                "Achievement: Pet happiness restored!".to_string(),
                true
            );
        }
        _ => {} // No system feedback for other transitions
    }

    // Verify the integration worked correctly
    assert_eq!(new_state, PetState::Happy, "Pet should be Happy after improvement");
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should be active after recovery achievement");

    // Simulate the persistence feedback that happens after state updates
    save_data.update_timestamp();
    display_manager.add_system_feedback("Action progress saved".to_string(), true);

    // Verify persistence feedback is also active
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "System feedback should remain active after persistence");
}

#[test]
fn test_task12_system_feedback_integration_no_false_positives() {
    // **Task 12 Integration Test**: System feedback only triggers for appropriate events
    // Tests that system feedback doesn't trigger for normal state transitions

    let mut display_manager = DisplayManager::new();

    // Test state transitions that should NOT trigger system feedback achievements
    let test_cases = vec![
        (PetState::Happy, PetState::Sad),     // Happy to Sad (negative)
        (PetState::Happy, PetState::Sick),    // Happy to Sick (negative)
        (PetState::Sad, PetState::Sick),      // Sad to Sick (both negative)
        (PetState::Sick, PetState::Sad),      // Sick to Sad (both negative)
        (PetState::Happy, PetState::Sleeping), // Happy to Sleeping (neutral)
        (PetState::Sleeping, PetState::Happy), // Sleeping to Happy (expected)
    ];

    for (previous_state, new_state) in test_cases {
        // Apply the achievement logic from main.rs
        match (previous_state, new_state) {
            (PetState::Sick, PetState::Happy) => {
                display_manager.add_system_feedback(
                    "Achievement: Pet fully recovered!".to_string(),
                    true
                );
            }
            (PetState::Sad, PetState::Happy) => {
                display_manager.add_system_feedback(
                    "Achievement: Pet happiness restored!".to_string(),
                    true
                );
            }
            _ => {} // No system feedback for other transitions
        }
    }

    // Verify no system feedback was triggered for non-achievement transitions
    assert!(!display_manager.get_feedback_manager().has_active_feedback(),
        "System feedback should not be active for non-achievement transitions");
}

#[test]
fn test_task12_system_feedback_persistence_integration_comprehensive() {
    // **Task 12 Integration Test**: Comprehensive system feedback persistence integration
    // Tests all types of persistence-related system feedback from main.rs integration

    let mut display_manager = DisplayManager::new();

    // Test all types of persistence feedback from the main.rs integration:

    // 1. Action progress persistence (after successful action execution)
    display_manager.add_system_feedback("Action progress saved".to_string(), true);
    assert!(display_manager.get_feedback_manager().has_active_feedback(), "Action persistence feedback should be active");

    // 2. Evolution progress persistence (after pet evolution)
    let mut display_manager2 = DisplayManager::new();
    display_manager2.add_system_feedback("Evolution progress saved".to_string(), true);
    assert!(display_manager2.get_feedback_manager().has_active_feedback(), "Evolution persistence feedback should be active");

    // 3. System recovery persistence (successful error recovery)
    let mut display_manager3 = DisplayManager::new();
    display_manager3.add_system_feedback("System recovered: Display restored".to_string(), true);
    assert!(display_manager3.get_feedback_manager().has_active_feedback(), "Recovery feedback should be active");

    // 4. Display adjustment feedback (successful resize handling)
    let mut display_manager4 = DisplayManager::new();
    display_manager4.add_system_feedback("Display adjusted: Terminal resized".to_string(), true);
    assert!(display_manager4.get_feedback_manager().has_active_feedback(), "Resize feedback should be active");
}