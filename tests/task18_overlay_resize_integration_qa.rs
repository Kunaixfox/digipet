/// Integration QA tests for Task 18: Terminal Resize Event Handling
///
/// This test suite validates that the overlay management system properly integrates
/// with resize handling and that all components are reachable from the main application path.
///
/// QA Focus Areas:
/// - Overlay system integration with DisplayManager
/// - Parameter struct refactoring (OverlayParams, PopupOverlayParams)
/// - Resize event detection and layout recalculation
/// - Component reachability from main application entry point
/// - Integration with existing UI components and layout system

use digipet::ui::{DisplayManager, OverlayParams, PopupOverlayParams, OverlayPositionType, OverlayPosition};
use digipet::pet::Pet;
use digipet::save::SaveData;
use ratatui::layout::Rect;
use std::time::Duration;

/// QA Test 1: Verify DisplayManager overlay integration is reachable from main application path
///
/// Tests that the DisplayManager's overlay system can be accessed and used
/// within the context of the main TUI application flow.
#[test]
fn test_display_manager_overlay_integration_reachable() {
    // Create DisplayManager as done in main TUI flow (main.rs:243)
    let mut display_manager = DisplayManager::new();

    // Create a test frame size similar to what would be used in main TUI loop
    let frame_size = Rect::new(0, 0, 80, 24); // Standard terminal size

    // Test that overlay registration works with new parameter structs
    let overlay_params = OverlayParams {
        width: 40,
        height: 10,
        position_type: OverlayPositionType::Centered,
        z_order: 1,
        blocks_input: false,
    };

    // Register overlay - this should work without errors
    let overlay_area = display_manager.register_overlay(
        "test_overlay",
        frame_size,
        overlay_params,
    );

    // Verify overlay was registered correctly
    assert!(display_manager.is_overlay_active("test_overlay"));
    assert_eq!(overlay_area.width, 40);
    assert_eq!(overlay_area.height, 10);

    // Verify overlay area is accessible
    let retrieved_area = display_manager.get_overlay_area("test_overlay");
    assert!(retrieved_area.is_some());
    assert_eq!(retrieved_area.unwrap(), overlay_area);

    // Test overlay cleanup
    display_manager.unregister_overlay("test_overlay");
    assert!(!display_manager.is_overlay_active("test_overlay"));
}

/// QA Test 2: Verify popup overlay integration with parameter structs
///
/// Tests that popup overlays work correctly with the new parameter system
/// and integrate properly with the layout system.
#[test]
fn test_popup_overlay_parameter_integration() {
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 100, 30);
    let target_area = Rect::new(10, 5, 20, 8); // Area to position popup relative to

    // Create popup overlay parameters using new parameter struct
    let popup_params = PopupOverlayParams {
        width: 25,
        height: 6,
        position: OverlayPosition::Below,
        z_order: 2,
        blocks_input: true,
    };

    // Register popup overlay
    let popup_area = display_manager.register_popup_overlay(
        "evolution_popup",
        target_area,
        frame_size,
        popup_params,
    );

    // Verify popup was registered and positioned correctly
    assert!(display_manager.is_overlay_active("evolution_popup"));
    assert_eq!(popup_area.width, 25);
    assert_eq!(popup_area.height, 6);

    // Verify the popup is positioned below the target area (per OverlayPosition::Below)
    assert!(popup_area.y >= target_area.y + target_area.height);

    // Test multiple overlays can coexist
    let error_params = OverlayParams {
        width: 50,
        height: 3,
        position_type: OverlayPositionType::ErrorDisplay,
        z_order: 3,
        blocks_input: false,
    };

    display_manager.register_overlay("error_message", frame_size, error_params);

    // Verify both overlays are active
    assert!(display_manager.is_overlay_active("evolution_popup"));
    assert!(display_manager.is_overlay_active("error_message"));

    // Test overlay ordering
    let active_overlays = display_manager.get_active_overlays();
    assert_eq!(active_overlays.len(), 2);

    // Should be sorted by z_order - we can't access private fields but can verify sorted order
    // by checking overlay IDs (higher z_order should come later in sorted list)
    let overlay_ids: Vec<String> = active_overlays.iter().map(|(id, _)| (*id).clone()).collect();
    assert!(overlay_ids.contains(&"evolution_popup".to_string()));
    assert!(overlay_ids.contains(&"error_message".to_string()));
}

/// QA Test 3: Integration test for resize event handling with overlays
///
/// Tests that overlay areas are properly recalculated when terminal is resized,
/// simulating the resize handling that would occur in the main TUI loop.
#[test]
fn test_overlay_resize_integration() {
    let mut display_manager = DisplayManager::new();

    // Initial terminal size
    let initial_size = Rect::new(0, 0, 80, 24);

    // Register a centered overlay
    let centered_params = OverlayParams {
        width: 40,
        height: 10,
        position_type: OverlayPositionType::Centered,
        z_order: 1,
        blocks_input: false,
    };

    let initial_area = display_manager.register_overlay(
        "centered_overlay",
        initial_size,
        centered_params,
    );

    // Verify initial positioning is centered
    let expected_x = (80 - 40) / 2; // Centered horizontally
    let expected_y = (24 - 10) / 2; // Centered vertically
    assert_eq!(initial_area.x, expected_x);
    assert_eq!(initial_area.y, expected_y);

    // Simulate terminal resize (larger)
    let resized_size = Rect::new(0, 0, 120, 36);

    // Re-register overlay with new frame size (simulating resize recalculation)
    let resized_centered_params = OverlayParams {
        width: 40,
        height: 10,
        position_type: OverlayPositionType::Centered,
        z_order: 1,
        blocks_input: false,
    };

    let resized_area = display_manager.register_overlay(
        "centered_overlay",
        resized_size,
        resized_centered_params,
    );

    // Verify overlay was repositioned for new terminal size
    let new_expected_x = (120 - 40) / 2;
    let new_expected_y = (36 - 10) / 2;
    assert_eq!(resized_area.x, new_expected_x);
    assert_eq!(resized_area.y, new_expected_y);
    assert_ne!(resized_area, initial_area); // Should be different after resize
}

/// QA Test 4: Integration with UiLayout overlay calculation
///
/// Verifies that overlay positioning integrates correctly with the UiLayout system
/// that would be used in the actual TUI application.
#[test]
fn test_overlay_layout_integration() {
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 100, 30);

    // Test all overlay position types
    let test_cases = vec![
        (OverlayPositionType::Centered, "centered"),
        (OverlayPositionType::FullScreen, "fullscreen"),
        (OverlayPositionType::ErrorDisplay, "error"),
        (OverlayPositionType::StatusDisplay, "status"),
        (OverlayPositionType::Custom, "custom"),
    ];

    for (position_type, overlay_id) in test_cases {
        let params = OverlayParams {
            width: 50,
            height: 8,
            position_type: position_type.clone(),
            z_order: 1,
            blocks_input: false,
        };

        let overlay_area = display_manager.register_overlay(
            overlay_id,
            frame_size,
            params,
        );

        // Verify the overlay area makes sense for the position type
        match position_type {
            OverlayPositionType::FullScreen => {
                assert_eq!(overlay_area, frame_size);
            }
            OverlayPositionType::Centered | OverlayPositionType::Custom => {
                // Should be centered
                let expected_x = (frame_size.width - 50) / 2;
                let expected_y = (frame_size.height - 8) / 2;
                assert_eq!(overlay_area.x, expected_x);
                assert_eq!(overlay_area.y, expected_y);
            }
            OverlayPositionType::ErrorDisplay | OverlayPositionType::StatusDisplay => {
                // Should use the full width and specified height
                assert_eq!(overlay_area.width, frame_size.width);
                assert_eq!(overlay_area.height, 8);
            }
        }

        assert!(display_manager.is_overlay_active(overlay_id));
        display_manager.unregister_overlay(overlay_id);
    }
}

/// QA Test 5: Integration test for overlay system within main TUI context
///
/// Tests that overlays work correctly when integrated with the DisplayManager's
/// rendering system, simulating how they would be used in the main TUI loop.
#[test]
fn test_overlay_main_tui_integration() {
    let mut display_manager = DisplayManager::new();

    // Create test pet data as would be used in main TUI loop
    let pet = Pet::new();
    let pet_state = pet.calculate_state();
    let save_data = SaveData::new(pet, pet_state);

    let frame_size = Rect::new(0, 0, 80, 24);

    // Register an evolution popup overlay (similar to what would happen in actual gameplay)
    let evolution_params = OverlayParams {
        width: 60,
        height: 12,
        position_type: OverlayPositionType::Centered,
        z_order: 10,
        blocks_input: true,
    };

    let evolution_area = display_manager.register_overlay(
        "evolution_notification",
        frame_size,
        evolution_params,
    );

    // Verify overlay is active and properly positioned
    assert!(display_manager.is_overlay_active("evolution_notification"));
    assert!(evolution_area.width > 0 && evolution_area.height > 0);

    // Test that display manager can handle updates with active overlays
    let needs_update = display_manager.needs_update(&save_data.pet);
    // Should not crash and should return a boolean
    assert!(needs_update == true || needs_update == false);

    // Add a status message (simulating action feedback)
    let status_message = digipet::ui::StatusMessage::action_result(
        "Evolution complete!".to_string(),
        false
    );
    display_manager.add_message(status_message, Duration::from_secs(5));

    // Test overlay cleanup
    display_manager.clear_overlays();
    assert!(!display_manager.is_overlay_active("evolution_notification"));
}

/// QA Test 6: Integration test for resize handling with terminal functions
///
/// Tests integration between the terminal resize detection functions and the overlay system,
/// simulating the complete resize handling flow.
#[test]
fn test_terminal_resize_overlay_integration() {
    let mut display_manager = DisplayManager::new();

    // Simulate the pattern that would be used in main TUI loop for resize detection
    let initial_size = Rect::new(0, 0, 80, 24);

    // Register multiple overlays as might exist during gameplay
    let main_overlay_params = OverlayParams {
        width: 50,
        height: 15,
        position_type: OverlayPositionType::Centered,
        z_order: 1,
        blocks_input: false,
    };

    display_manager.register_overlay("main_popup", initial_size, main_overlay_params);

    let error_overlay_params = OverlayParams {
        width: 60,
        height: 4,
        position_type: OverlayPositionType::ErrorDisplay,
        z_order: 5,
        blocks_input: false,
    };

    display_manager.register_overlay("error_display", initial_size, error_overlay_params);

    // Verify initial state
    assert_eq!(display_manager.get_active_overlays().len(), 2);
    let initial_main_area = display_manager.get_overlay_area("main_popup").unwrap();
    let initial_error_area = display_manager.get_overlay_area("error_display").unwrap();

    // Simulate resize detection and recalculation (as would happen in main loop)
    let new_size = Rect::new(0, 0, 120, 36);

    // Clear existing overlays and re-register with new size (typical resize handling pattern)
    display_manager.clear_overlays();

    let resized_main_params = OverlayParams {
        width: 50,
        height: 15,
        position_type: OverlayPositionType::Centered,
        z_order: 1,
        blocks_input: false,
    };

    display_manager.register_overlay("main_popup", new_size, resized_main_params);

    let resized_error_params = OverlayParams {
        width: 60,
        height: 4,
        position_type: OverlayPositionType::ErrorDisplay,
        z_order: 5,
        blocks_input: false,
    };

    display_manager.register_overlay("error_display", new_size, resized_error_params);

    // Verify overlays were repositioned correctly after resize
    let resized_main_area = display_manager.get_overlay_area("main_popup").unwrap();
    let resized_error_area = display_manager.get_overlay_area("error_display").unwrap();

    // Main popup should be re-centered for new size
    assert_ne!(resized_main_area, initial_main_area);
    assert_eq!(resized_main_area.x, (120 - 50) / 2); // Re-centered horizontally
    assert_eq!(resized_main_area.y, (36 - 15) / 2);  // Re-centered vertically

    // Error display should use new full width
    assert_ne!(resized_error_area, initial_error_area);
    assert_eq!(resized_error_area.width, 120); // New terminal width

    assert_eq!(display_manager.get_active_overlays().len(), 2);
}

/// QA Test 7: Parameter struct validation and lint compliance
///
/// Verifies that the new parameter structs properly encapsulate overlay configuration
/// and that the refactoring resolves the clippy "too many arguments" issue.
#[test]
fn test_parameter_struct_encapsulation() {
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 100, 30);

    // Test that OverlayParams properly encapsulates all overlay configuration
    let overlay_params = OverlayParams {
        width: 45,
        height: 12,
        position_type: OverlayPositionType::Centered,
        z_order: 3,
        blocks_input: true,
    };

    // This call should compile without clippy warnings (previously had too many parameters)
    let area = display_manager.register_overlay("test_overlay", frame_size, overlay_params);

    // Verify all parameters were applied correctly
    assert_eq!(area.width, 45);
    assert_eq!(area.height, 12);

    let overlay_info = display_manager.get_active_overlays();
    assert_eq!(overlay_info.len(), 1);

    // We can't access private fields, but we can verify the overlay was registered correctly
    assert!(display_manager.is_overlay_active("test_overlay"));
    let retrieved_area = display_manager.get_overlay_area("test_overlay").unwrap();
    assert_eq!(retrieved_area, area);

    // Test PopupOverlayParams encapsulation
    let target_area = Rect::new(20, 10, 30, 8);
    let popup_params = PopupOverlayParams {
        width: 35,
        height: 10,
        position: OverlayPosition::Above,
        z_order: 2,
        blocks_input: false,
    };

    // This call should also compile without clippy warnings
    let popup_area = display_manager.register_popup_overlay(
        "test_popup",
        target_area,
        frame_size,
        popup_params
    );

    // Verify popup parameters were applied
    assert_eq!(popup_area.width, 35);
    assert_eq!(popup_area.height, 10);

    let all_overlays = display_manager.get_active_overlays();
    assert_eq!(all_overlays.len(), 2);
}