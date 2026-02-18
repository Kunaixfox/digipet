/// QA Integration Tests for Task 21: Evolution Popup Layout Integration
///
/// These tests validate that the evolution popup is properly integrated with the overlay
/// management system for proper centered positioning, as specified in the acceptance criteria.
///
/// Acceptance Criteria:
/// - Integrate evolution popup with overlay management system for proper centered positioning
/// - Files: src/ui/evolution_popup.rs, src/ui/display_manager.rs
/// - Dependencies: Task 17

use digipet::ui::{DisplayManager, EvolutionPopup, OverlayParams, OverlayPositionType};
use digipet::evolution::EvolutionStage;
use ratatui::layout::Rect;
use std::time::Duration;

/// Test that evolution popup can be registered as a centered overlay
#[test]
fn test_task21_evolution_popup_overlay_registration() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // Register evolution popup as a centered overlay
    let overlay_params = OverlayParams {
        width: 40,
        height: 8,
        position_type: OverlayPositionType::Centered,
        z_order: 10, // High priority for evolution notifications
        blocks_input: false, // Evolution popup shouldn't block input
    };

    let popup_area = display_manager.register_overlay("evolution_popup", frame_size, overlay_params);

    // Verify the overlay was registered successfully
    assert!(display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup overlay should be registered and active");

    // Verify the area is properly centered
    assert!(popup_area.x > 0 && popup_area.x < frame_size.width - popup_area.width,
            "Evolution popup should be horizontally centered");
    assert!(popup_area.y > 0 && popup_area.y < frame_size.height - popup_area.height,
            "Evolution popup should be vertically centered");

    // Verify area dimensions match the requested overlay size
    assert_eq!(popup_area.width, 40, "Popup width should match requested width");
    assert_eq!(popup_area.height, 8, "Popup height should match requested height");
}

/// Test that evolution popup integrates properly with the overlay management system lifecycle
#[test]
fn test_task21_evolution_popup_overlay_lifecycle() {
    let frame_size = Rect::new(0, 0, 100, 30);
    let mut display_manager = DisplayManager::new();

    // Initially no overlays should be active
    assert!(!display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup overlay should not be active initially");

    // Register the evolution popup overlay
    let overlay_params = OverlayParams {
        width: 35,
        height: 10,
        position_type: OverlayPositionType::Centered,
        z_order: 15,
        blocks_input: false,
    };

    let popup_area = display_manager.register_overlay("evolution_popup", frame_size, overlay_params);

    // Verify registration was successful
    assert!(display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup overlay should be active after registration");

    // Verify we can retrieve the overlay area
    let retrieved_area = display_manager.get_overlay_area("evolution_popup");
    assert!(retrieved_area.is_some(), "Should be able to retrieve overlay area");
    assert_eq!(retrieved_area.unwrap(), popup_area, "Retrieved area should match registered area");

    // Test unregistering the overlay
    display_manager.unregister_overlay("evolution_popup");
    assert!(!display_manager.is_overlay_active("evolution_popup"),
            "Evolution popup overlay should not be active after unregistration");
}

/// Test that evolution popup area updates properly when terminal is resized
#[test]
fn test_task21_evolution_popup_overlay_resize_handling() {
    let initial_frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // Register evolution popup overlay
    let overlay_params = OverlayParams {
        width: 30,
        height: 6,
        position_type: OverlayPositionType::Centered,
        z_order: 20,
        blocks_input: false,
    };

    let initial_area = display_manager.register_overlay("evolution_popup", initial_frame_size, overlay_params);

    // Calculate initial center position
    let initial_center_x = initial_area.x + initial_area.width / 2;
    let initial_center_y = initial_area.y + initial_area.height / 2;

    // Resize the terminal to a larger size
    let new_frame_size = Rect::new(0, 0, 120, 36);
    display_manager.update_overlay_positions(new_frame_size);

    // Get the updated area
    let updated_area = display_manager.get_overlay_area("evolution_popup").unwrap();
    let updated_center_x = updated_area.x + updated_area.width / 2;
    let updated_center_y = updated_area.y + updated_area.height / 2;

    // Verify the popup is still centered in the new frame size
    assert!(updated_center_x > initial_center_x,
            "Popup should be recentered horizontally after resize");
    assert!(updated_center_y > initial_center_y,
            "Popup should be recentered vertically after resize");

    // Verify dimensions are preserved
    assert_eq!(updated_area.width, 30, "Popup width should be preserved after resize");
    assert_eq!(updated_area.height, 6, "Popup height should be preserved after resize");
}

/// Test that evolution popup can be properly integrated with display manager for evolution events
#[test]
fn test_task21_evolution_popup_display_manager_integration() {
    let frame_size = Rect::new(0, 0, 90, 25);
    let mut display_manager = DisplayManager::new();

    // Test integration with multiple evolution stages
    let evolution_stages = vec![
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for stage in evolution_stages {
        // Register overlay for this evolution event
        let overlay_params = OverlayParams {
            width: 45,
            height: 9,
            position_type: OverlayPositionType::Centered,
            z_order: 25,
            blocks_input: false,
        };

        let overlay_id = format!("evolution_popup_{:?}", stage);
        let popup_area = display_manager.register_overlay(&overlay_id, frame_size, overlay_params);

        // Create evolution popup with the overlay area
        let mut evolution_popup = EvolutionPopup::new(popup_area);
        evolution_popup.show_evolution(stage);

        // Verify the popup is configured correctly
        assert!(evolution_popup.is_visible(), "Evolution popup should be visible for stage {:?}", stage);
        assert_eq!(evolution_popup.get_evolved_stage(), stage, "Popup should show correct stage");
        assert_eq!(evolution_popup.get_area(), popup_area, "Popup should use overlay area");

        // Verify overlay is properly registered
        assert!(display_manager.is_overlay_active(&overlay_id),
                "Overlay should be active for stage {:?}", stage);

        // Clean up for next iteration
        display_manager.unregister_overlay(&overlay_id);
    }
}

/// Test that evolution popup overlay has proper z-ordering and priority
#[test]
fn test_task21_evolution_popup_overlay_z_ordering() {
    let frame_size = Rect::new(0, 0, 100, 30);
    let mut display_manager = DisplayManager::new();

    // Register multiple overlays with different z-orders
    let status_overlay_params = OverlayParams {
        width: 50,
        height: 3,
        position_type: OverlayPositionType::StatusDisplay,
        z_order: 5,
        blocks_input: false,
    };

    let evolution_overlay_params = OverlayParams {
        width: 40,
        height: 8,
        position_type: OverlayPositionType::Centered,
        z_order: 20, // Higher than status overlay
        blocks_input: false,
    };

    let error_overlay_params = OverlayParams {
        width: 60,
        height: 4,
        position_type: OverlayPositionType::ErrorDisplay,
        z_order: 30, // Highest priority
        blocks_input: true,
    };

    // Register overlays
    display_manager.register_overlay("status_message", frame_size, status_overlay_params);
    display_manager.register_overlay("evolution_popup", frame_size, evolution_overlay_params);
    display_manager.register_overlay("error_display", frame_size, error_overlay_params);

    // Get overlays sorted by z-order
    let active_overlays = display_manager.get_active_overlays();

    // Verify we have all three overlays
    assert_eq!(active_overlays.len(), 3, "Should have three active overlays");

    // Verify z-ordering is correct (sorted from lowest to highest)
    let overlay_names: Vec<_> = active_overlays.iter().map(|(name, _)| name.as_str()).collect();
    let expected_order = vec!["status_message", "evolution_popup", "error_display"];
    assert_eq!(overlay_names, expected_order, "Overlays should be ordered by z-order");

    // Verify evolution popup is properly included in the ordered list
    let evolution_found = active_overlays.iter()
        .any(|(name, _)| name.as_str() == "evolution_popup");
    assert!(evolution_found, "Evolution popup should be found in active overlays");
}

/// Test evolution popup overlay integration with frame size constraints
#[test]
fn test_task21_evolution_popup_overlay_size_constraints() {
    let mut display_manager = DisplayManager::new();

    // Test with very small frame size
    let small_frame = Rect::new(0, 0, 20, 8);
    let small_overlay_params = OverlayParams {
        width: 30, // Larger than frame
        height: 10, // Larger than frame
        position_type: OverlayPositionType::Centered,
        z_order: 10,
        blocks_input: false,
    };

    let small_popup_area = display_manager.register_overlay("evolution_popup_small", small_frame, small_overlay_params);

    // Verify the overlay area doesn't exceed frame boundaries
    assert!(small_popup_area.x + small_popup_area.width <= small_frame.width,
            "Popup should not exceed frame width");
    assert!(small_popup_area.y + small_popup_area.height <= small_frame.height,
            "Popup should not exceed frame height");

    // Test with large frame size
    let large_frame = Rect::new(0, 0, 200, 50);
    let large_overlay_params = OverlayParams {
        width: 50,
        height: 12,
        position_type: OverlayPositionType::Centered,
        z_order: 10,
        blocks_input: false,
    };

    let large_popup_area = display_manager.register_overlay("evolution_popup_large", large_frame, large_overlay_params);

    // Verify centering in large frame
    let expected_x = (large_frame.width - 50) / 2;
    let expected_y = (large_frame.height - 12) / 2;
    assert_eq!(large_popup_area.x, expected_x, "Popup should be horizontally centered in large frame");
    assert_eq!(large_popup_area.y, expected_y, "Popup should be vertically centered in large frame");

    // Clean up
    display_manager.clear_overlays();
    assert!(!display_manager.is_overlay_active("evolution_popup_small"),
            "All overlays should be cleared");
    assert!(!display_manager.is_overlay_active("evolution_popup_large"),
            "All overlays should be cleared");
}

/// Test evolution popup overlay with realistic evolution timing scenarios
#[test]
fn test_task21_evolution_popup_overlay_realistic_scenarios() {
    let frame_size = Rect::new(0, 0, 80, 24);
    let mut display_manager = DisplayManager::new();

    // Scenario 1: Pet evolves during normal gameplay
    let overlay_params = OverlayParams {
        width: 42,
        height: 8,
        position_type: OverlayPositionType::Centered,
        z_order: 15,
        blocks_input: false,
    };

    let popup_area = display_manager.register_overlay("evolution_notification", frame_size, overlay_params);
    let mut evolution_popup = EvolutionPopup::with_duration(popup_area, Duration::from_secs(3));

    // Simulate evolution event
    evolution_popup.show_evolution(EvolutionStage::Baby);
    assert!(evolution_popup.is_visible(), "Evolution popup should be visible during evolution event");

    // Verify integration with overlay system
    assert!(display_manager.is_overlay_active("evolution_notification"),
            "Evolution overlay should be active during notification");

    // Scenario 2: Multiple rapid evolutions (edge case)
    evolution_popup.show_evolution(EvolutionStage::Child);
    assert_eq!(evolution_popup.get_evolved_stage(), EvolutionStage::Child,
              "Popup should update to show new evolution stage");

    evolution_popup.show_evolution(EvolutionStage::Teen);
    assert_eq!(evolution_popup.get_evolved_stage(), EvolutionStage::Teen,
              "Popup should handle rapid evolution changes");

    // Scenario 3: Evolution popup during terminal resize
    evolution_popup.show_evolution(EvolutionStage::Adult);
    let initial_area = evolution_popup.get_area();

    // Simulate terminal resize
    let new_frame_size = Rect::new(0, 0, 120, 30);
    display_manager.update_overlay_positions(new_frame_size);

    // Update popup area to match new overlay positioning
    let new_overlay_area = display_manager.get_overlay_area("evolution_notification").unwrap();
    evolution_popup.set_area(new_overlay_area);

    assert_ne!(evolution_popup.get_area(), initial_area,
              "Popup area should update after resize");
    assert!(evolution_popup.is_visible(),
            "Popup should remain visible after resize");

    // Scenario 4: Clean shutdown - popup should be unregistered
    display_manager.unregister_overlay("evolution_notification");
    assert!(!display_manager.is_overlay_active("evolution_notification"),
            "Evolution overlay should be unregistered during cleanup");
}

/// Comprehensive acceptance criteria test for Task 21
#[test]
fn test_task21_comprehensive_acceptance_criteria() {
    // ACCEPTANCE CRITERIA: Integrate evolution popup with overlay management system for proper centered positioning

    let frame_size = Rect::new(0, 0, 100, 30);
    let mut display_manager = DisplayManager::new();

    // 1. Evolution popup integration with overlay management system
    let overlay_params = OverlayParams {
        width: 40,
        height: 8,
        position_type: OverlayPositionType::Centered, // CENTERED POSITIONING
        z_order: 20,
        blocks_input: false,
    };

    let popup_area = display_manager.register_overlay("evolution_popup", frame_size, overlay_params);

    // Verify overlay system integration
    assert!(display_manager.is_overlay_active("evolution_popup"),
            "ACCEPTANCE: Evolution popup should integrate with overlay management system");

    // 2. Proper centered positioning
    let center_x = popup_area.x + popup_area.width / 2;
    let center_y = popup_area.y + popup_area.height / 2;
    let frame_center_x = frame_size.width / 2;
    let frame_center_y = frame_size.height / 2;

    assert_eq!(center_x, frame_center_x,
              "ACCEPTANCE: Evolution popup should have proper horizontal centered positioning");
    assert_eq!(center_y, frame_center_y,
              "ACCEPTANCE: Evolution popup should have proper vertical centered positioning");

    // 3. Evolution popup component integration
    let mut evolution_popup = EvolutionPopup::new(popup_area);
    evolution_popup.show_evolution(EvolutionStage::Child);

    // Verify popup uses overlay area correctly
    assert_eq!(evolution_popup.get_area(), popup_area,
              "ACCEPTANCE: Evolution popup should use area provided by overlay system");
    assert!(evolution_popup.is_visible(),
            "ACCEPTANCE: Evolution popup should function correctly with overlay integration");

    // 4. Integration maintains all overlay management features

    // Test resize handling
    let new_frame_size = Rect::new(0, 0, 150, 40);
    display_manager.update_overlay_positions(new_frame_size);
    let updated_area = display_manager.get_overlay_area("evolution_popup").unwrap();

    // Verify centering is maintained after resize
    let new_center_x = updated_area.x + updated_area.width / 2;
    let new_center_y = updated_area.y + updated_area.height / 2;
    let new_frame_center_x = new_frame_size.width / 2;
    let new_frame_center_y = new_frame_size.height / 2;

    assert_eq!(new_center_x, new_frame_center_x,
              "ACCEPTANCE: Centered positioning should be maintained after resize");
    assert_eq!(new_center_y, new_frame_center_y,
              "ACCEPTANCE: Centered positioning should be maintained after resize");

    // 5. Test z-order management works correctly
    let active_overlays = display_manager.get_active_overlays();
    assert!(!active_overlays.is_empty(),
            "ACCEPTANCE: Overlay management system should track evolution popup");

    let evolution_overlay_found = active_overlays.iter()
        .any(|(name, _)| name.as_str() == "evolution_popup");
    assert!(evolution_overlay_found,
            "ACCEPTANCE: Overlay system should track evolution popup correctly");

    // 6. Lifecycle management
    display_manager.unregister_overlay("evolution_popup");
    assert!(!display_manager.is_overlay_active("evolution_popup"),
            "ACCEPTANCE: Overlay system should support proper lifecycle management");

    println!("✅ TASK 21 ACCEPTANCE CRITERIA: All integration requirements met");
    println!("   - Evolution popup integrated with overlay management system");
    println!("   - Proper centered positioning implemented and maintained");
    println!("   - Full lifecycle management supported");
    println!("   - Resize handling preserves centered positioning");
}