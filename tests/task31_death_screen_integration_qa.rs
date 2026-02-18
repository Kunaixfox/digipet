//! QA Tests for Task 31: Death Screen Integration
//!
//! These tests validate the comprehensive integration of DeathScreen component with DisplayManager:
//! - DisplayManager integrates DeathScreen component to display when pet dies
//! - Death screen replaces normal UI with full-screen overlay
//! - Provides restart options and proper user interaction
//! - Integration with main application flow and pet state management
//!
//! Task 31 Acceptance Criteria:
//! - DisplayManager integrates DeathScreen component to display when pet dies, replacing normal UI with death screen overlay and restart options
//! - Files: src/ui/display_manager.rs, src/ui/death_screen.rs
//! - Dependencies: Task 17

use digipet::pet::{Pet, PetState};
use digipet::ui::{DisplayManager, DeathScreen, RestartOption};
use digipet::input::{process_key_input, InputAction};
use crossterm::event::KeyCode;
use ratatui::layout::Rect;

#[cfg(test)]
mod task31_death_screen_integration_qa_tests {
    use super::*;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    fn create_dead_pet() -> Pet {
        let mut pet = Pet::new();
        pet.health = 0; // Set health to 0 to make pet dead
        pet
    }

    fn create_dying_pet() -> Pet {
        let mut pet = Pet::new();
        pet.health = 1; // Very low health but not dead yet
        pet.happiness = 10;
        pet.energy = 5;
        pet
    }

    #[test]
    fn test_qa_death_screen_integration_basic_functionality() {
        // QA Integration Test: Verify basic death screen integration with DisplayManager
        // Tests that the death screen is properly integrated and functional

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        // Verify initial state - no death screen visible
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not be visible initially");
        assert!(display_manager.get_death_screen().is_none(),
            "Death screen component should not exist initially");

        // Test integration: Show death screen for dead pet
        display_manager.show_death_screen(&dead_pet, frame_size);

        // Verify death screen integration is active
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible after showing for dead pet");
        assert!(display_manager.get_death_screen().is_some(),
            "Death screen component should be initialized");

        // Verify integration with overlay system
        assert!(display_manager.is_overlay_active("death_screen"),
            "Death screen should be registered as overlay");

        let overlay_area = display_manager.get_overlay_area("death_screen");
        assert!(overlay_area.is_some(), "Death screen overlay should have area");
        assert_eq!(overlay_area.unwrap(), frame_size,
            "Death screen should cover full screen as overlay");

        // Verify death screen component is properly updated
        let death_screen = display_manager.get_death_screen().unwrap();
        assert!(death_screen.get_final_stats().is_some(),
            "Death screen should have final stats from dead pet");
        assert_eq!(death_screen.get_final_stats().unwrap().health, 0,
            "Dead pet should have 0 health in final stats");
    }

    #[test]
    fn test_qa_death_screen_replaces_normal_ui() {
        // QA Integration Test: Verify death screen replaces normal UI
        // Tests that death screen acts as full-screen overlay hiding normal components

        let frame_size = Rect::new(0, 0, 100, 30);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        // Note: DisplayManager components are initialized internally when needed
        // No explicit initialize_components method - this is handled automatically

        // Show death screen - should replace normal UI
        display_manager.show_death_screen(&dead_pet, frame_size);

        // Verify death screen is the active overlay (replaces normal UI)
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible and replacing normal UI");

        let active_overlays = display_manager.get_active_overlays();
        let _death_overlay = active_overlays.iter()
            .find(|(id, _)| *id == "death_screen")
            .expect("Death screen overlay should be found");

        // Verify death screen overlay covers full screen
        let overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(overlay_area, frame_size,
            "Death screen overlay should cover entire screen, replacing normal UI");

        // Verify death screen component has full screen area
        let death_screen = display_manager.get_death_screen().unwrap();
        assert_eq!(death_screen.get_area(), frame_size,
            "Death screen component should use full screen area");

        // Test hiding death screen restores normal UI access
        display_manager.hide_death_screen();
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should be hidden, restoring normal UI");
        assert!(!display_manager.is_overlay_active("death_screen"),
            "Death screen overlay should be removed when hidden");
    }

    #[test]
    fn test_qa_death_screen_restart_options_integration() {
        // QA Integration Test: Verify restart options are properly integrated
        // Tests user interaction with restart options through DisplayManager

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible for restart option testing");

        // Test restart options through mutable access integration
        {
            let death_screen = display_manager.get_death_screen_mut().unwrap();

            // Verify initial state
            assert_eq!(death_screen.get_selected_option(), Some(RestartOption::NewGame),
                "Should initially select New Game option");

            // Test navigation integration
            death_screen.select_next();
            assert_eq!(death_screen.get_selected_option(), Some(RestartOption::Quit),
                "Should navigate to Quit option");

            death_screen.select_previous();
            assert_eq!(death_screen.get_selected_option(), Some(RestartOption::NewGame),
                "Should navigate back to New Game option");
        }

        // Test immutable access for reading restart options
        {
            let death_screen = display_manager.get_death_screen().unwrap();
            let restart_options = death_screen.get_restart_options();

            assert_eq!(restart_options.len(), 2,
                "Should have exactly 2 restart options");
            assert!(restart_options.contains(&RestartOption::NewGame),
                "Should include New Game option");
            assert!(restart_options.contains(&RestartOption::Quit),
                "Should include Quit option");

            assert!(!death_screen.get_death_message().is_empty(),
                "Should provide death message for user");
        }
    }

    #[test]
    fn test_qa_death_screen_pet_state_integration() {
        // QA Integration Test: Verify death screen only shows for dead pets
        // Tests integration logic for when death screen should be displayed

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();

        // Test with alive pet - death screen should not show
        let alive_pet = create_test_pet();
        assert_eq!(alive_pet.calculate_state(), PetState::Happy,
            "Test pet should be alive and happy");

        display_manager.show_death_screen(&alive_pet, frame_size);
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not be visible for alive pet");
        assert!(display_manager.get_death_screen().is_none(),
            "Death screen component should not be created for alive pet");

        // Test with dying but not dead pet
        let dying_pet = create_dying_pet();
        assert_ne!(dying_pet.calculate_state(), PetState::Dead,
            "Dying pet should not be dead yet");

        display_manager.show_death_screen(&dying_pet, frame_size);
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not be visible for dying but not dead pet");

        // Test with dead pet - death screen should show
        let dead_pet = create_dead_pet();
        assert_eq!(dead_pet.calculate_state(), PetState::Dead,
            "Dead pet should have Dead state");

        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible for dead pet");

        // Verify death screen is properly initialized with pet data
        let death_screen = display_manager.get_death_screen().unwrap();
        assert!(DeathScreen::should_display(&dead_pet),
            "DeathScreen component should recognize dead pet");
        assert!(death_screen.get_final_stats().is_some(),
            "Death screen should capture final stats from dead pet");
    }

    #[test]
    fn test_qa_death_screen_overlay_priority_integration() {
        // QA Integration Test: Verify death screen has highest priority overlay
        // Tests that death screen appears above other overlays when active

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        // Initialize evolution popup first (lower priority overlay)
        display_manager.initialize_evolution_popup(frame_size);
        assert!(display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup should be active");

        // Show death screen (higher priority overlay)
        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible");

        // Both overlays should be registered but death screen should have priority
        assert!(display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup should still be registered");
        assert!(display_manager.is_overlay_active("death_screen"),
            "Death screen should be registered with higher priority");

        // Verify both overlays are managed by the system
        let active_overlays = display_manager.get_active_overlays();
        assert_eq!(active_overlays.len(), 2,
            "Should have both evolution popup and death screen overlays");

        let has_evolution = active_overlays.iter().any(|(id, _)| *id == "evolution_popup");
        let has_death = active_overlays.iter().any(|(id, _)| *id == "death_screen");
        assert!(has_evolution, "Should have evolution popup in overlay system");
        assert!(has_death, "Should have death screen in overlay system");

        // Death screen should cover full screen indicating it replaces other UI
        let death_overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(death_overlay_area, frame_size,
            "Death screen should have full-screen coverage with highest priority");
    }

    #[test]
    fn test_qa_death_screen_cleanup_integration() {
        // QA Integration Test: Verify proper cleanup when death screen is hidden
        // Tests that hiding death screen properly cleans up resources

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        // Show death screen
        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible before cleanup test");
        assert!(display_manager.get_death_screen().is_some(),
            "Death screen component should exist before cleanup");
        assert!(display_manager.is_overlay_active("death_screen"),
            "Death screen overlay should be active before cleanup");

        // Test individual cleanup through hide_death_screen
        display_manager.hide_death_screen();
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not be visible after hiding");
        assert!(display_manager.get_death_screen().is_none(),
            "Death screen component should be cleaned up");
        assert!(!display_manager.is_overlay_active("death_screen"),
            "Death screen overlay should be unregistered");

        // Test cleanup through clear_overlays
        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible again");

        display_manager.clear_overlays();
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should be cleaned up by clear_overlays");
        assert!(display_manager.get_death_screen().is_none(),
            "Death screen component should be cleaned up by clear_overlays");
        assert!(display_manager.get_active_overlays().is_empty(),
            "All overlays should be cleared");
    }

    #[test]
    fn test_qa_death_screen_resize_integration() {
        // QA Integration Test: Verify death screen adapts to terminal resize
        // Tests that death screen maintains full-screen coverage during resize

        let initial_size = Rect::new(0, 0, 80, 24);
        let new_size = Rect::new(0, 0, 120, 35);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        // Initialize with initial size
        display_manager.show_death_screen(&dead_pet, initial_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible initially");

        // Verify initial size
        let initial_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(initial_area, initial_size,
            "Death screen should initially match initial frame size");

        let initial_death_screen = display_manager.get_death_screen().unwrap();
        assert_eq!(initial_death_screen.get_area(), initial_size,
            "Death screen component should have initial size");

        // Simulate terminal resize
        display_manager.update_overlay_positions(new_size);

        // Verify death screen adapts to new size
        let updated_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(updated_area, new_size,
            "Death screen overlay should adapt to new frame size");

        let updated_death_screen = display_manager.get_death_screen().unwrap();
        assert_eq!(updated_death_screen.get_area(), new_size,
            "Death screen component should adapt to new frame size");

        // Death screen should still be visible and functional after resize
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should remain visible after resize");
        assert!(updated_death_screen.get_final_stats().is_some(),
            "Death screen should maintain functionality after resize");
    }

    #[test]
    fn test_qa_death_screen_keyboard_integration() {
        // QA Integration Test: Verify death screen integrates with keyboard input processing
        // Tests that death screen can handle navigation keys properly

        let frame_size = Rect::new(0, 0, 80, 24);
        let mut display_manager = DisplayManager::new();
        let dead_pet = create_dead_pet();

        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should be visible for keyboard testing");

        // Test keyboard input processing for death screen navigation
        let up_action = process_key_input(KeyCode::Up);
        let down_action = process_key_input(KeyCode::Down);
        let enter_action = process_key_input(KeyCode::Enter);
        let esc_action = process_key_input(KeyCode::Esc);

        // Verify input actions are recognized (these would be handled by main loop)
        assert_eq!(up_action, InputAction::NavigateUp,
            "Up key should be recognized as up navigation");
        assert_eq!(down_action, InputAction::NavigateDown,
            "Down key should be recognized as down navigation");
        assert_eq!(enter_action, InputAction::Select,
            "Enter key should be recognized as select");
        assert_eq!(esc_action, InputAction::Quit,
            "Esc key should be recognized as quit");

        // Test death screen navigation through mutable access
        {
            let death_screen = display_manager.get_death_screen_mut().unwrap();

            let initial_index = death_screen.get_selected_index();
            death_screen.select_next(); // Simulate down arrow processing
            let next_index = death_screen.get_selected_index();
            assert_ne!(initial_index, next_index,
                "Death screen should respond to navigation input");

            death_screen.select_previous(); // Simulate up arrow processing
            let prev_index = death_screen.get_selected_index();
            assert_eq!(initial_index, prev_index,
                "Death screen should respond to reverse navigation");
        }

        // Verify death screen maintains state and provides selection information
        let death_screen = display_manager.get_death_screen().unwrap();
        let selected_option = death_screen.get_selected_option();
        assert!(selected_option.is_some(),
            "Death screen should always have a selected option for input handling");
    }

    #[test]
    fn test_qa_comprehensive_death_screen_integration() {
        // QA Integration Test: Comprehensive test of all death screen integration aspects
        // Tests the complete integration flow from pet death to user interaction

        let frame_size = Rect::new(0, 0, 100, 30);
        let mut display_manager = DisplayManager::new();

        // 1. Test initial state (no death screen)
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not be visible initially");

        // 2. Test with alive pet (death screen should not activate)
        let alive_pet = create_test_pet();
        display_manager.show_death_screen(&alive_pet, frame_size);
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should not activate for alive pet");

        // 3. Test with dead pet (death screen should activate)
        let dead_pet = create_dead_pet();
        assert_eq!(dead_pet.calculate_state(), PetState::Dead,
            "Pet should be in dead state");

        display_manager.show_death_screen(&dead_pet, frame_size);
        assert!(display_manager.is_death_screen_visible(),
            "Death screen should activate for dead pet");

        // 4. Verify full integration with overlay system
        assert!(display_manager.is_overlay_active("death_screen"),
            "Death screen should be registered in overlay system");

        let overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(overlay_area, frame_size,
            "Death screen should cover full screen");

        // 5. Verify death screen component integration
        let death_screen = display_manager.get_death_screen().unwrap();
        assert!(death_screen.get_final_stats().is_some(),
            "Death screen should have captured final pet stats");
        assert_eq!(death_screen.get_final_stats().unwrap().health, 0,
            "Final stats should show 0 health for dead pet");
        assert!(!death_screen.get_death_message().is_empty(),
            "Death screen should display death message");

        // 6. Verify restart options integration
        let restart_options = death_screen.get_restart_options();
        assert_eq!(restart_options.len(), 2,
            "Should have New Game and Quit options");
        assert_eq!(death_screen.get_selected_option(), Some(RestartOption::NewGame),
            "Should initially select New Game");

        // 7. Test user interaction integration
        {
            let death_screen_mut = display_manager.get_death_screen_mut().unwrap();
            death_screen_mut.select_next();
            assert_eq!(death_screen_mut.get_selected_option(), Some(RestartOption::Quit),
                "Should be able to navigate to Quit option");
        }

        // 8. Test resize integration
        let new_size = Rect::new(0, 0, 120, 40);
        display_manager.update_overlay_positions(new_size);

        let updated_overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(updated_overlay_area, new_size,
            "Death screen should adapt to terminal resize");

        let updated_death_screen = display_manager.get_death_screen().unwrap();
        assert_eq!(updated_death_screen.get_area(), new_size,
            "Death screen component should update area on resize");

        // 9. Test cleanup integration
        display_manager.hide_death_screen();
        assert!(!display_manager.is_death_screen_visible(),
            "Death screen should be properly cleaned up");
        assert!(display_manager.get_death_screen().is_none(),
            "Death screen component should be removed");
        assert!(!display_manager.is_overlay_active("death_screen"),
            "Death screen overlay should be unregistered");

        // 10. Verify system returns to normal state
        assert!(display_manager.get_active_overlays().is_empty(),
            "All overlays should be cleared after death screen cleanup");

        // All integration aspects verified - death screen is fully integrated with DisplayManager
    }
}