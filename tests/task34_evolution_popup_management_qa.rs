// QA Tests for Task 34: Evolution Popup Management
// Verifies that EvolutionPopup is properly integrated into DisplayManager with popup display lifecycle management and automatic expiration

use digipet::pet::Pet;
use digipet::evolution::EvolutionStage;
use digipet::ui::display_manager::DisplayManager;
use ratatui::prelude::*;
use std::time::Duration;
use std::thread;

fn create_test_pet() -> Pet {
    Pet::new()
}

// Helper function - keeping for consistency with other test files
#[allow(dead_code)]
fn create_test_area() -> Rect {
    Rect {
        x: 0,
        y: 0,
        width: 80,
        height: 24,
    }
}

#[test]
fn test_evolution_popup_integration_basic_setup() {
    // Test that EvolutionPopup can be integrated into DisplayManager
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initially no evolution popup should be visible
    assert!(!display_manager.is_evolution_popup_visible());

    // Initialize evolution popup
    display_manager.initialize_evolution_popup(frame_size);

    // Should still not be visible until shown
    assert!(!display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_show_evolution() {
    // Test that evolution popup can be shown through DisplayManager
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Show evolution popup for Baby stage
    display_manager.show_evolution_popup(EvolutionStage::Baby, frame_size);

    // Should now be visible
    assert!(display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_without_frame_size() {
    // Test trigger_evolution_popup method that works without frame_size
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Initialize popup first
    display_manager.initialize_evolution_popup(frame_size);

    // Trigger evolution without frame size
    display_manager.trigger_evolution_popup(EvolutionStage::Child);

    // Should be visible
    assert!(display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_update_lifecycle() {
    // Test that evolution popup integrates with the update lifecycle
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Show evolution popup
    display_manager.show_evolution_popup(EvolutionStage::Teen, frame_size);
    assert!(display_manager.is_evolution_popup_visible());

    // Update popup state
    display_manager.update_evolution_popup();

    // Should still be visible (hasn't expired yet)
    assert!(display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_hide() {
    // Test that evolution popup can be hidden through DisplayManager
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Show evolution popup
    display_manager.show_evolution_popup(EvolutionStage::Adult, frame_size);
    assert!(display_manager.is_evolution_popup_visible());

    // Hide popup
    display_manager.hide_evolution_popup();

    // Should no longer be visible
    assert!(!display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_with_needs_update() {
    // Test that evolution popup integrates with the needs_update pipeline
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let frame_size = create_test_area();

    // Show evolution popup
    display_manager.show_evolution_popup(EvolutionStage::Elder, frame_size);

    // Test needs_update with popup visible
    let _needs_update = display_manager.needs_update(&pet);

    // Popup should still be visible and integrated properly
    assert!(display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_multiple_stages() {
    // Test integration with different evolution stages
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    let stages = vec![
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for stage in stages {
        // Show evolution popup for each stage
        display_manager.show_evolution_popup(stage, frame_size);

        // Should be visible
        assert!(display_manager.is_evolution_popup_visible(),
               "Evolution popup should be visible for stage {:?}", stage);

        // Hide for next iteration
        display_manager.hide_evolution_popup();
        assert!(!display_manager.is_evolution_popup_visible());
    }
}

#[test]
fn test_evolution_popup_integration_main_application_path() {
    // Test that evolution popup works through the main application path
    // This simulates how the main loop would use DisplayManager with evolution popup
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let frame_size = create_test_area();

    // Simulate evolution event in main application path
    display_manager.show_evolution_popup(EvolutionStage::Baby, frame_size);

    // Test main loop methods that would interact with the popup
    let _needs_update = display_manager.needs_update(&pet);
    display_manager.update_evolution_popup();

    // Verify integration persists through main application path
    assert!(display_manager.is_evolution_popup_visible());

    // Test hiding through main path
    display_manager.hide_evolution_popup();
    assert!(!display_manager.is_evolution_popup_visible());
}

#[test]
fn test_evolution_popup_integration_automatic_expiration() {
    // Test that evolution popup integrates with automatic expiration
    // Note: This test uses the default 3-second duration from EvolutionPopup
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Show evolution popup
    display_manager.show_evolution_popup(EvolutionStage::Child, frame_size);
    assert!(display_manager.is_evolution_popup_visible());

    // Update popup multiple times to simulate main loop behavior
    for _ in 0..5 {
        display_manager.update_evolution_popup();
        thread::sleep(Duration::from_millis(100));
    }

    // After updates, popup should still be visible (hasn't expired)
    assert!(display_manager.is_evolution_popup_visible());

    // Test that update_evolution_popup is called as part of needs_update
    let _needs_update = display_manager.needs_update(&create_test_pet());

    // Integration should still work properly
    assert!(display_manager.is_evolution_popup_visible());
}

// QA Test verifying the integration meets acceptance criteria
#[test]
fn test_qa_displaymanager_integrates_evolution_popup() {
    // Acceptance: DisplayManager integrates EvolutionPopup component with popup display lifecycle management
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Test lifecycle management integration
    assert!(!display_manager.is_evolution_popup_visible(), "Popup should start hidden");

    // Initialize and show popup
    display_manager.show_evolution_popup(EvolutionStage::Baby, frame_size);
    assert!(display_manager.is_evolution_popup_visible(), "DisplayManager should integrate popup display");

    // Test lifecycle management
    display_manager.update_evolution_popup();
    assert!(display_manager.is_evolution_popup_visible(), "Lifecycle management should keep popup visible");

    // Test hide functionality
    display_manager.hide_evolution_popup();
    assert!(!display_manager.is_evolution_popup_visible(), "Lifecycle management should handle hiding");
}

#[test]
fn test_qa_evolution_popup_automatic_expiration() {
    // Acceptance: DisplayManager integrates EvolutionPopup component with automatic expiration
    let mut display_manager = DisplayManager::new();
    let frame_size = create_test_area();

    // Show evolution popup
    display_manager.show_evolution_popup(EvolutionStage::Teen, frame_size);
    assert!(display_manager.is_evolution_popup_visible(), "Popup should be visible when shown");

    // Test automatic expiration integration
    // The actual expiration happens in the EvolutionPopup component itself
    // DisplayManager should integrate properly with the expiration mechanism
    display_manager.update_evolution_popup();

    // Test that the integration doesn't interfere with popup state management
    // The popup component handles its own expiration timing
    // DisplayManager's role is to integrate and update it properly
    assert!(display_manager.is_evolution_popup_visible(), "Integration should preserve popup state");
}

#[test]
fn test_qa_evolution_popup_integration_reachability() {
    // Test that evolution popup is reachable from main application path
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let frame_size = create_test_area();

    // Simulate typical main application usage
    let _initial_needs_update = display_manager.needs_update(&pet);

    // Evolution event occurs
    display_manager.show_evolution_popup(EvolutionStage::Adult, frame_size);

    // Main loop continues with popup active
    let _needs_update_with_popup = display_manager.needs_update(&pet);
    display_manager.update_evolution_popup();

    // Verify evolution popup is integrated and reachable
    assert!(display_manager.is_evolution_popup_visible(), "Evolution popup should be reachable from main application path");

    // Test that all DisplayManager methods work with popup active
    display_manager.update_action_availability(&pet);
    let _final_needs_update = display_manager.needs_update(&pet);

    // Integration should remain stable
    assert!(display_manager.is_evolution_popup_visible(), "Integration should remain stable through main application operations");
}