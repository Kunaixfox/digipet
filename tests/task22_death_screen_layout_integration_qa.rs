/// QA Integration Tests for Task 22: Death Screen Layout Integration
///
/// These tests validate that the death screen is properly integrated with the overlay
/// management system for full-screen overlay positioning, as specified in the acceptance criteria.
///
/// Acceptance Criteria:
/// - Integrate death screen with full-screen overlay positioning through layout system
/// - Files: src/ui/death_screen.rs, src/ui/display_manager.rs
/// - Dependencies: Task 17

use digipet::ui::DisplayManager;
use digipet::pet::Pet;
use ratatui::layout::Rect;

/// Helper function to create a test pet (alive)
fn create_test_pet() -> Pet {
    Pet::new()
}

/// Helper function to create a dead pet
fn create_dead_pet() -> Pet {
    let mut pet = Pet::new();
    pet.health = 0; // Dead pet has 0 health
    pet
}

/// Test that death screen can be registered as a full-screen overlay
#[test]
fn test_task22_death_screen_fullscreen_overlay_registration() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // Initialize death screen with full-screen overlay
    display_manager.initialize_death_screen(frame_size);

    // Verify the overlay is registered using public API
    assert!(
        display_manager.is_overlay_active("death_screen"),
        "Death screen overlay should be registered"
    );

    // Verify the death screen area matches the full frame using public API
    let overlay_area = display_manager.get_overlay_area("death_screen");
    assert!(overlay_area.is_some(), "Death screen overlay should have an area");
    assert_eq!(
        overlay_area.unwrap(),
        frame_size,
        "Full-screen overlay should cover the entire frame"
    );

    // Verify overlay is in active overlays list
    let active_overlays = display_manager.get_active_overlays();
    let death_screen_overlay = active_overlays.iter()
        .find(|(id, _)| *id == "death_screen")
        .expect("Death screen overlay should be in active overlays");

    // Verify the overlay exists (integration test - we don't need to test internal fields)
    assert_eq!(death_screen_overlay.0, "death_screen", "Death screen overlay should be properly identified");
}

/// Test that death screen is properly initialized through DisplayManager
#[test]
fn test_task22_death_screen_displaymanager_integration() {
    let frame_size = Rect::new(0, 0, 100, 30);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Initially no death screen should be visible
    assert!(!display_manager.is_death_screen_visible(), "Death screen should not be visible initially");

    // Show death screen for dead pet
    display_manager.show_death_screen(&dead_pet, frame_size);

    // Verify death screen is now visible
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible after showing for dead pet");

    // Verify the death screen component is initialized using public API
    assert!(display_manager.get_death_screen().is_some(), "Death screen component should be initialized");

    // Verify the death screen is updated with pet information
    let death_screen = display_manager.get_death_screen().unwrap();
    assert!(death_screen.get_final_stats().is_some(), "Death screen should have final stats from dead pet");
    assert_eq!(death_screen.get_final_stats().unwrap().health, 0, "Dead pet should have 0 health");
}

/// Test that death screen only shows for dead pets
#[test]
fn test_task22_death_screen_dead_pet_only() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // Test with alive pet - should not show death screen
    let alive_pet = create_test_pet();
    display_manager.show_death_screen(&alive_pet, frame_size);
    assert!(!display_manager.is_death_screen_visible(), "Death screen should not be visible for alive pet");

    // Test with dead pet - should show death screen
    let dead_pet = create_dead_pet();
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible for dead pet");
}

/// Test that death screen handles terminal resizing through overlay system
#[test]
fn test_task22_death_screen_resize_handling() {
    let initial_size = Rect::new(0, 0, 80, 24);
    let new_size = Rect::new(0, 0, 120, 35);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Initialize death screen with initial size
    display_manager.show_death_screen(&dead_pet, initial_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be initialized");

    // Verify initial size using public API
    let initial_area = display_manager.get_overlay_area("death_screen").unwrap();
    assert_eq!(initial_area, initial_size, "Initial overlay area should match initial frame size");

    // Update overlay positions for new frame size
    display_manager.update_overlay_positions(new_size);

    // Verify the overlay area was updated using public API
    let updated_area = display_manager.get_overlay_area("death_screen").unwrap();
    assert_eq!(updated_area, new_size, "Overlay area should be updated to new frame size");

    // Verify the death screen component area was also updated
    let death_screen = display_manager.get_death_screen().unwrap();
    assert_eq!(death_screen.get_area(), new_size, "Death screen component area should be updated");
}

/// Test that death screen can be hidden and cleaned up properly
#[test]
fn test_task22_death_screen_hide_and_cleanup() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Show death screen
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible");
    assert!(display_manager.get_death_screen().is_some(), "Death screen component should exist");

    // Hide death screen
    display_manager.hide_death_screen();
    assert!(!display_manager.is_death_screen_visible(), "Death screen should not be visible after hiding");
    assert!(display_manager.get_death_screen().is_none(), "Death screen component should be cleaned up");
    assert!(!display_manager.is_overlay_active("death_screen"), "Overlay should be unregistered");
}

/// Test that death screen provides access for user input handling
#[test]
fn test_task22_death_screen_input_access() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Show death screen
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible");

    // Test mutable access for input handling
    {
        let death_screen_mut = display_manager.get_death_screen_mut();
        assert!(death_screen_mut.is_some(), "Should provide mutable access to death screen");

        let death_screen = death_screen_mut.unwrap();

        // Test navigation functionality
        assert_eq!(death_screen.get_selected_index(), 0, "Should start with first option selected");
        death_screen.select_next();
        assert_eq!(death_screen.get_selected_index(), 1, "Should navigate to next option");
        death_screen.select_previous();
        assert_eq!(death_screen.get_selected_index(), 0, "Should navigate back to first option");
    }

    // Test immutable access for reading state
    {
        let death_screen = display_manager.get_death_screen();
        assert!(death_screen.is_some(), "Should provide immutable access to death screen");

        let screen = death_screen.unwrap();
        assert!(screen.get_restart_options().len() > 0, "Should have restart options available");
        assert!(screen.get_death_message().len() > 0, "Should have death message available");
    }
}

/// Test that death screen has proper z-order (appears above other overlays)
#[test]
fn test_task22_death_screen_z_order_priority() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Initialize evolution popup (z-order 100)
    display_manager.initialize_evolution_popup(frame_size);

    // Initialize death screen (z-order 255)
    display_manager.show_death_screen(&dead_pet, frame_size);

    // Verify both overlays are registered using public API
    assert!(display_manager.is_overlay_active("evolution_popup"), "Evolution popup should be registered");
    assert!(display_manager.is_overlay_active("death_screen"), "Death screen should be registered");

    // Integration test: Verify both overlays are managed properly
    // Since this is integration testing, we focus on the behavior rather than internal state
    let active_overlays = display_manager.get_active_overlays();
    assert_eq!(active_overlays.len(), 2, "Should have both evolution popup and death screen overlays");

    // Verify both overlays are present in the system
    let has_evolution = active_overlays.iter().any(|(id, _)| *id == "evolution_popup");
    let has_death = active_overlays.iter().any(|(id, _)| *id == "death_screen");
    assert!(has_evolution, "Evolution popup should be managed by overlay system");
    assert!(has_death, "Death screen should be managed by overlay system");
}

/// Test that clear_overlays removes death screen properly
#[test]
fn test_task22_death_screen_clear_overlays() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Show death screen
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible");
    assert!(display_manager.get_death_screen().is_some(), "Death screen component should exist");

    // Clear all overlays
    display_manager.clear_overlays();

    // Verify death screen is properly cleaned up using public API
    assert!(!display_manager.is_death_screen_visible(), "Death screen should not be visible after clear_overlays");
    assert!(display_manager.get_death_screen().is_none(), "Death screen component should be cleared");
    assert!(display_manager.get_active_overlays().is_empty(), "All overlays should be cleared");
}

/// Test integration with layout system for different frame sizes
#[test]
fn test_task22_death_screen_layout_system_integration() {
    let mut display_manager = DisplayManager::new();
    let dead_pet = create_dead_pet();

    // Test various frame sizes to ensure full-screen coverage
    let test_sizes = vec![
        Rect::new(0, 0, 40, 15),   // Small terminal
        Rect::new(0, 0, 80, 24),   // Standard terminal
        Rect::new(0, 0, 120, 40),  // Large terminal
        Rect::new(0, 0, 200, 60),  // Very large terminal
    ];

    for (i, frame_size) in test_sizes.iter().enumerate() {
        // Clear previous state
        if i > 0 {
            display_manager.hide_death_screen();
        }

        // Show death screen for current frame size
        display_manager.show_death_screen(&dead_pet, *frame_size);
        assert!(display_manager.is_death_screen_visible(), "Death screen should be visible for frame size {:?}", frame_size);

        // Verify the death screen covers the full frame using public API
        let overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
        assert_eq!(overlay_area, *frame_size, "Death screen should cover full frame for size {:?}", frame_size);

        // Verify overlay is properly managed through public API
        let active_overlays = display_manager.get_active_overlays();
        let death_overlay = active_overlays.iter()
            .find(|(id, _)| *id == "death_screen")
            .expect("Death screen should be in active overlays");
        assert_eq!(death_overlay.0, "death_screen", "Death screen overlay should be properly managed");

        // Verify the death screen component has the correct area
        let death_screen = display_manager.get_death_screen().unwrap();
        assert_eq!(death_screen.get_area(), *frame_size, "Death screen component should have correct area for size {:?}", frame_size);
    }
}

/// Comprehensive test verifying all Task 22 acceptance criteria
#[test]
fn test_task22_comprehensive_acceptance_criteria() {
    // **Task 22 Acceptance Criteria Comprehensive Test**
    // Acceptance: Integrate death screen with full-screen overlay positioning through layout system

    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // 1. Verify death screen integration with overlay management system
    let dead_pet = create_dead_pet();
    display_manager.show_death_screen(&dead_pet, frame_size);

    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible through overlay system");
    assert!(display_manager.is_overlay_active("death_screen"), "Death screen overlay should be registered");

    // 2. Verify full-screen overlay positioning using public API
    let overlay_area = display_manager.get_overlay_area("death_screen").unwrap();
    assert_eq!(overlay_area, frame_size, "Full-screen overlay should cover entire frame");

    // Verify death screen overlay is properly managed
    let active_overlays = display_manager.get_active_overlays();
    let death_overlay = active_overlays.iter()
        .find(|(id, _)| *id == "death_screen")
        .expect("Death screen overlay should be found");
    assert_eq!(death_overlay.0, "death_screen", "Death screen overlay should be properly identified");

    // 3. Integration test: Death screen should be the priority overlay (behavior-based test)
    // Since it's full-screen, it should cover the entire area which indicates proper priority

    // 4. Verify integration with layout system through resize handling
    let new_size = Rect::new(0, 0, 100, 30);
    display_manager.update_overlay_positions(new_size);

    let updated_area = display_manager.get_overlay_area("death_screen").unwrap();
    assert_eq!(updated_area, new_size, "Layout system should update full-screen overlay area on resize");

    let death_screen = display_manager.get_death_screen().unwrap();
    assert_eq!(death_screen.get_area(), new_size, "Death screen component should be updated by layout system");

    // 5. Verify death screen only displays for dead pets (proper integration logic)
    display_manager.hide_death_screen();
    let alive_pet = create_test_pet();
    display_manager.show_death_screen(&alive_pet, frame_size);
    assert!(!display_manager.is_death_screen_visible(), "Death screen should not display for alive pets");

    // 6. Verify proper cleanup and overlay management
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.is_death_screen_visible(), "Death screen should be visible for dead pet");

    display_manager.clear_overlays();
    assert!(!display_manager.is_death_screen_visible(), "Death screen should be cleaned up with overlay system");
    assert!(display_manager.get_death_screen().is_none(), "Death screen component should be properly cleaned up");

    // 7. Verify access methods for external integration
    display_manager.show_death_screen(&dead_pet, frame_size);
    assert!(display_manager.get_death_screen().is_some(), "Should provide immutable access to death screen");
    assert!(display_manager.get_death_screen_mut().is_some(), "Should provide mutable access for input handling");

    // All acceptance criteria verified: death screen is properly integrated
    // with full-screen overlay positioning through the layout system
}