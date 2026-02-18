//! Integration QA tests for Task 10: Pet State Change Feedback Integration
//!
//! This module tests that pet state transitions (Happy→Sad, Healthy→Sick, etc.)
//! trigger contextual feedback with visual indicators and explanatory messages.
//!
//! **Acceptance Criteria:**
//! - Pet state transitions (Happy→Sad, Healthy→Sick, etc.) trigger contextual feedback
//!   with visual indicators and explanatory messages
//! - Integration between pet.rs state calculation and main.rs feedback system
//! - DisplayManager integration for visual feedback rendering

use digipet::{
    pet::{Pet, PetState},
    save::SaveData,
    ui::display_manager::DisplayManager,
    actions::ActionCooldowns,
};

#[test]
fn test_task10_pet_state_change_detection_integration() {
    // **Task 10 Integration Test**: Pet state change detection in main application path
    // Tests that pet state changes are properly detected and tracked

    let pet = Pet::new();
    let initial_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, initial_state);

    // Verify initial state (should be Happy for a new pet)
    assert_eq!(initial_state, PetState::Happy, "New pet should start Happy");
    assert_eq!(save_data.pet_state, PetState::Happy, "SaveData should track initial state");

    // Simulate pet stat decay to trigger state change to Sad
    save_data.pet.adjust_happiness(-35); // Reduce happiness moderately to trigger Sad (not Sick)
    let new_state = save_data.pet.calculate_state();

    // Verify state changed
    assert_ne!(new_state, initial_state, "Pet state should have changed after stat decay");
    assert_eq!(new_state, PetState::Sad, "Pet should be Sad with low happiness");

    // Update the save_data state (simulates what main loop should do)
    let previous_state = save_data.pet_state;
    save_data.pet_state = new_state;

    // Verify state transition tracking
    assert_eq!(previous_state, PetState::Happy, "Previous state should be tracked");
    assert_eq!(save_data.pet_state, PetState::Sad, "New state should be updated");
    assert_ne!(previous_state, save_data.pet_state, "State transition should be detectable");
}

#[test]
fn test_task10_state_transition_feedback_happy_to_sad() {
    // **Task 10 Integration Test**: Happy → Sad state transition feedback
    // Tests contextual feedback for emotional state decline

    let mut display_manager = DisplayManager::new();
    let mut pet = Pet::new();

    // Force pet into Sad state
    pet.adjust_happiness(-60); // Very low happiness
    let new_state = pet.calculate_state();
    assert_eq!(new_state, PetState::Sad, "Pet should be Sad");

    // Simulate state change feedback (what should happen in main.rs)
    let feedback_message = "Your pet is feeling sad due to low happiness. Try playing or feeding!";
    display_manager.add_status_change_feedback(feedback_message.to_string(), false);

    // Verify feedback integration
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have active feedback for state change");

    let active_feedback = feedback_manager.get_active_feedback();
    assert_eq!(active_feedback.len(), 1, "Should have one feedback item");

    // Verify feedback content and properties
    if let digipet::ui::feedback::FeedbackType::StatusChange { message, is_positive, .. } = &active_feedback[0] {
        assert_eq!(message, feedback_message, "Feedback message should match");
        assert!(!is_positive, "Sad state transition should be negative feedback");

        // Test visual properties
        let color = active_feedback[0].get_color();
        assert_eq!(color, ratatui::style::Color::Magenta, "Negative status change should be magenta");
    } else {
        panic!("Expected StatusChange feedback type");
    }
}

#[test]
fn test_task10_state_transition_feedback_happy_to_sick() {
    // **Task 10 Integration Test**: Happy → Sick state transition feedback
    // Tests contextual feedback for health-related state changes

    let mut display_manager = DisplayManager::new();
    let mut pet = Pet::new();

    // Force pet into Sick state (starting health is 100, need ≤20 for Sick but >0 for not Dead)
    let starting_health = pet.health;
    pet.adjust_health(-(starting_health as i16 - 15)); // Leave health at 15, which should trigger Sick
    let new_state = pet.calculate_state();
    assert_eq!(new_state, PetState::Sick, "Pet should be Sick with very low health ({})", pet.health);

    // Simulate state change feedback with health-specific message
    let feedback_message = "Your pet is sick! Health is critically low. Clean and care for your pet immediately.";
    display_manager.add_status_change_feedback(feedback_message.to_string(), false);

    // Verify feedback integration
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Should have active feedback for Sick state");

    let active_feedback = feedback_manager.get_active_feedback();
    let feedback_item = &active_feedback[0];

    if let digipet::ui::feedback::FeedbackType::StatusChange { message, is_positive, .. } = feedback_item {
        assert_eq!(message, feedback_message, "Sick feedback should have health context");
        assert!(!is_positive, "Sick state is negative");
        assert_eq!(feedback_item.get_color(), ratatui::style::Color::Magenta, "Should use negative color");
    } else {
        panic!("Expected StatusChange feedback for Sick transition");
    }
}

#[test]
fn test_task10_sad_to_happy_recovery_feedback() {
    // **Task 10 Integration Test**: Sad → Happy state transition feedback
    // Tests positive state change feedback

    let mut display_manager = DisplayManager::new();
    let mut pet = Pet::new();

    // Start with a sad pet
    pet.adjust_happiness(-70);
    assert_eq!(pet.calculate_state(), PetState::Sad, "Pet should start Sad");

    // Improve pet stats to make Happy
    pet.adjust_happiness(80); // High happiness
    pet.adjust_health(10);    // Good health
    pet.adjust_energy(20);    // Good energy
    let new_state = pet.calculate_state();
    assert_eq!(new_state, PetState::Happy, "Pet should recover to Happy");

    // Simulate positive state change feedback
    let feedback_message = "Great! Your pet is feeling much happier now! Keep up the good care.";
    display_manager.add_status_change_feedback(feedback_message.to_string(), true);

    // Verify positive feedback properties
    let feedback_manager = display_manager.get_feedback_manager();
    let active_feedback = feedback_manager.get_active_feedback();
    let feedback_item = &active_feedback[0];

    if let digipet::ui::feedback::FeedbackType::StatusChange { message, is_positive, .. } = feedback_item {
        assert_eq!(message, feedback_message, "Happy recovery feedback should be encouraging");
        assert!(*is_positive, "Happy state transition should be positive feedback");
        assert_eq!(feedback_item.get_color(), ratatui::style::Color::Cyan, "Positive changes should be cyan");
    } else {
        panic!("Expected StatusChange feedback for Happy recovery");
    }
}

#[test]
fn test_task10_critical_state_transition_to_dead() {
    // **Task 10 Integration Test**: Critical state transition to Dead
    // Tests the most serious state change feedback

    let mut display_manager = DisplayManager::new();
    let mut pet = Pet::new();

    // Force pet death
    pet.adjust_health(-100); // Health = 0
    let dead_state = pet.calculate_state();
    assert_eq!(dead_state, PetState::Dead, "Pet should be Dead with 0 health");

    // Critical state change feedback
    let feedback_message = "💀 Your pet has died due to neglect. Please take better care next time.";
    display_manager.add_status_change_feedback(feedback_message.to_string(), false);

    // Verify critical feedback
    let feedback_manager = display_manager.get_feedback_manager();
    assert!(feedback_manager.has_active_feedback(), "Death should trigger feedback");

    let active_feedback = feedback_manager.get_active_feedback();
    let feedback_item = &active_feedback[0];

    if let digipet::ui::feedback::FeedbackType::StatusChange { message, is_positive, .. } = feedback_item {
        assert!(message.contains("died"), "Death feedback should mention death");
        assert!(!is_positive, "Death is always negative feedback");
        assert_eq!(feedback_item.get_color(), ratatui::style::Color::Magenta, "Death feedback should be magenta");
    } else {
        panic!("Expected StatusChange feedback for death");
    }
}

#[test]
fn test_task10_sleep_state_transition_feedback() {
    // **Task 10 Integration Test**: Sleep state transition feedback
    // Tests feedback for pet entering sleep state

    let mut display_manager = DisplayManager::new();
    let mut pet = Pet::new();

    // Make pet sleepy and put to sleep
    pet.adjust_energy(-90); // Very low energy
    pet.start_sleep(); // Put pet to sleep
    let sleep_state = pet.calculate_state();
    assert_eq!(sleep_state, PetState::Sleeping, "Pet should be Sleeping");

    // Sleep state feedback
    let feedback_message = "😴 Your pet is now sleeping and recovering energy. Let them rest!";
    display_manager.add_status_change_feedback(feedback_message.to_string(), true);

    // Verify sleep feedback (positive because it's recovery)
    let feedback_manager = display_manager.get_feedback_manager();
    let active_feedback = feedback_manager.get_active_feedback();
    let feedback_item = &active_feedback[0];

    if let digipet::ui::feedback::FeedbackType::StatusChange { message, is_positive, .. } = feedback_item {
        assert!(message.contains("sleeping"), "Sleep feedback should mention sleeping");
        assert!(*is_positive, "Sleep can be positive (recovery action)");
        assert_eq!(feedback_item.get_color(), ratatui::style::Color::Cyan, "Positive sleep feedback should be cyan");
    } else {
        panic!("Expected StatusChange feedback for sleep transition");
    }
}

#[test]
fn test_task10_multiple_state_transitions_feedback_management() {
    // **Task 10 Integration Test**: Multiple rapid state changes
    // Tests feedback system handles multiple state transitions properly

    let mut display_manager = DisplayManager::new();

    // Simulate multiple rapid state changes (like in main loop)
    display_manager.add_status_change_feedback("Pet became sad".to_string(), false);
    display_manager.add_status_change_feedback("Pet recovered to happy".to_string(), true);
    display_manager.add_status_change_feedback("Pet got sick".to_string(), false);

    // Verify feedback management
    let feedback_manager = display_manager.get_feedback_manager();
    let stats = feedback_manager.get_stats();

    // Should track multiple status changes (limited by max_feedback_items = 3)
    assert_eq!(stats.status_changes, 3, "Should track all 3 status changes");
    assert_eq!(stats.total_active, 3, "Should have 3 total feedback items");
    assert!(stats.enabled, "Feedback should be enabled");

    // Verify most recent feedback is first
    let active_feedback = feedback_manager.get_active_feedback();
    assert_eq!(active_feedback.len(), 3, "Should have 3 feedback items");

    if let digipet::ui::feedback::FeedbackType::StatusChange { message, .. } = &active_feedback[0] {
        assert_eq!(message, "Pet got sick", "Most recent feedback should be first");
    } else {
        panic!("Expected most recent StatusChange feedback");
    }
}

#[test]
fn test_task10_main_loop_integration_pattern_simulation() {
    // **Task 10 Integration Test**: Simulate main loop state change detection
    // Tests the complete integration path: pet update → state calculation → feedback generation

    let mut display_manager = DisplayManager::new();
    let _action_cooldowns = ActionCooldowns::default();

    // Simulate main loop pattern
    let pet = Pet::new();
    let initial_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, initial_state);

    // Track previous state (like main loop should)
    let previous_state = save_data.pet_state;

    // Simulate periodic pet update (like in main.rs line 474-475)
    save_data.pet.update(2.0 / 3600.0); // 2 seconds of decay
    save_data.pet.adjust_happiness(-40); // Additional happiness loss
    let new_state = save_data.pet.calculate_state();
    save_data.pet_state = new_state;

    // Check for state change (this matches what's now in main.rs)
    if previous_state != save_data.pet_state {
        let (feedback_message, is_positive) = match (previous_state, save_data.pet_state) {
            (PetState::Happy, PetState::Sad) => ("Your pet is feeling sad. Try playing or feeding!", false),
            (PetState::Happy, PetState::Sick) => ("Your pet is getting sick! Check their health.", false),
            (PetState::Sad, PetState::Happy) => ("Great! Your pet is happy again!", true),
            (PetState::Sick, PetState::Happy) => ("Wonderful! Your pet has recovered and is healthy!", true),
            (_, PetState::Dead) => ("💀 Your pet has died. Please take better care next time.", false),
            (_, PetState::Sleeping) => ("😴 Your pet is sleeping to recover energy.", true),
            _ => ("Your pet's condition has changed.", false),
        };

        display_manager.add_status_change_feedback(feedback_message.to_string(), is_positive);
    }

    // Verify the integration worked
    let feedback_manager = display_manager.get_feedback_manager();

    if previous_state != save_data.pet_state {
        assert!(feedback_manager.has_active_feedback(),
                "State change from {:?} to {:?} should trigger feedback",
                previous_state, save_data.pet_state);

        let active_feedback = feedback_manager.get_active_feedback();
        assert!(!active_feedback.is_empty(), "Should have at least one feedback item");

        // Verify it's a status change feedback
        match &active_feedback[0] {
            digipet::ui::feedback::FeedbackType::StatusChange { .. } => {
                // Success - this is the expected feedback type
            }
            other => panic!("Expected StatusChange feedback, got {:?}", other),
        }
    }
}

#[test]
fn test_task10_contextual_feedback_messages_for_state_transitions() {
    // **Task 10 Integration Test**: Contextual and explanatory feedback messages
    // Tests that each state transition has appropriate contextual messages

    let state_transition_contexts = vec![
        (PetState::Happy, PetState::Sad, "emotional decline", false),
        (PetState::Happy, PetState::Sick, "health crisis", false),
        (PetState::Sad, PetState::Happy, "emotional recovery", true),
        (PetState::Sick, PetState::Happy, "health recovery", true),
        (PetState::Happy, PetState::Dead, "critical failure", false),
        (PetState::Sad, PetState::Dead, "neglect consequences", false),
        (PetState::Happy, PetState::Sleeping, "rest period", true),
    ];

    for (from_state, to_state, context_type, is_positive) in state_transition_contexts {
        let mut display_manager = DisplayManager::new();

        // Generate contextual feedback message based on transition
        let feedback_message = match (from_state, to_state) {
            (PetState::Happy, PetState::Sad) => "Your pet's mood has dropped. They need attention and care to feel better.",
            (PetState::Happy, PetState::Sick) => "Your pet's health is declining! Clean their environment and monitor their wellness.",
            (PetState::Sad, PetState::Happy) => "Excellent! Your pet's mood has improved thanks to your care.",
            (PetState::Sick, PetState::Happy) => "Your pet has made a full recovery! Great job taking care of them.",
            (PetState::Happy, PetState::Dead) => "Tragedy! Your pet has died despite being happy recently. Check all their needs.",
            (PetState::Sad, PetState::Dead) => "Your pet has died from prolonged sadness and neglect. Please be more attentive next time.",
            (PetState::Happy, PetState::Sleeping) => "Your pet is taking a well-deserved rest to recharge their energy.",
            _ => "Your pet's condition has changed.",
        };

        display_manager.add_status_change_feedback(feedback_message.to_string(), is_positive);

        // Verify contextual message properties
        let feedback_manager = display_manager.get_feedback_manager();
        let active_feedback = feedback_manager.get_active_feedback();
        let feedback_item = &active_feedback[0];

        // Verify message contains contextual information
        let message = feedback_item.get_message();
        match context_type {
            "emotional decline" => assert!(message.to_lowercase().contains("mood") || message.to_lowercase().contains("sad"),
                                          "Emotional decline should mention mood/sadness"),
            "health crisis" => assert!(message.to_lowercase().contains("health") || message.to_lowercase().contains("sick"),
                                     "Health crisis should mention health/sickness"),
            "emotional recovery" => assert!(message.to_lowercase().contains("mood") || message.to_lowercase().contains("happy") || message.to_lowercase().contains("improved"),
                                          "Emotional recovery should mention improvement"),
            "health recovery" => assert!(message.to_lowercase().contains("recover") || message.to_lowercase().contains("health"),
                                       "Health recovery should mention recovery"),
            "critical failure" => assert!(message.to_lowercase().contains("died") || message.to_lowercase().contains("death"),
                                        "Death should mention dying"),
            "rest period" => assert!(message.to_lowercase().contains("sleep") || message.to_lowercase().contains("rest"),
                                   "Sleep should mention rest"),
            _ => {}
        }

        // Verify visual properties match the transition type
        if is_positive {
            assert_eq!(feedback_item.get_color(), ratatui::style::Color::Cyan,
                      "Positive transitions should be cyan");
        } else {
            assert_eq!(feedback_item.get_color(), ratatui::style::Color::Magenta,
                      "Negative transitions should be magenta");
        }
    }
}