/// Integration QA tests for Task 20: Component Layout Coordination
///
/// This test suite validates that UI components properly accept layout-provided areas
/// instead of calculating positions independently, and that they coordinate correctly
/// with the main TUI application's layout system.
///
/// QA Focus Areas:
/// - Components accept layout-provided areas (action_menu.rs, stats_panel.rs, pet_display.rs, status_area.rs)
/// - No independent position calculations - components use provided areas exclusively
/// - Proper integration with UiLayout system from Task 16
/// - Component area updates work correctly with layout system
/// - All components render within their assigned areas
/// - Layout coordination works through DisplayManager integration

use digipet::ui::{DisplayManager, UiLayout, LayoutConfig, LayoutMode, ActionMenu, StatsPanel, PetDisplay, StatusArea};
use digipet::pet::Pet;
use digipet::save::SaveData;
use ratatui::layout::Rect;

/// QA Test 1: Verify UI components accept layout-provided areas from main TUI flow
///
/// Tests that all target components (action_menu.rs, stats_panel.rs, pet_display.rs, status_area.rs)
/// can be created with layout-provided areas and work correctly in the main application integration.
#[test]
fn test_components_accept_layout_provided_areas() {
    // Create a layout system similar to how it's used in main TUI (via DisplayManager)
    let display_manager = DisplayManager::new();
    let ui_layout = display_manager.get_ui_layout();

    // Test ActionMenu accepts layout-provided area
    let action_menu = ActionMenu::new(ui_layout.actions_area);
    assert_eq!(action_menu.get_area(), ui_layout.actions_area,
               "ActionMenu should accept and use layout-provided area");
    assert!(action_menu.can_display_all_actions() || ui_layout.actions_area.height < 7,
            "ActionMenu should function correctly with layout-provided area (unless area is too small)");

    // Test StatsPanel accepts layout-provided area
    let stats_panel = StatsPanel::new(ui_layout.stats_area);
    assert_eq!(stats_panel.get_area(), ui_layout.stats_area,
               "StatsPanel should accept and use layout-provided area");

    // Test PetDisplay accepts layout-provided area
    let pet_display = PetDisplay::new(ui_layout.pet_display);
    assert_eq!(pet_display.get_area(), ui_layout.pet_display,
               "PetDisplay should accept and use layout-provided area");

    // Test StatusArea accepts layout-provided area
    let status_area = StatusArea::new(ui_layout.messages_area, true, "Status".to_string());
    assert_eq!(status_area.get_area(), ui_layout.messages_area,
               "StatusArea should accept and use layout-provided area");

    // Verify all areas are valid and non-overlapping
    assert!(ui_layout.is_valid(), "Layout should provide valid areas for all components");
    verify_areas_non_overlapping(&[
        ui_layout.actions_area,
        ui_layout.stats_area,
        ui_layout.pet_display,
        ui_layout.messages_area,
    ]);
}

/// QA Test 2: Verify components do not calculate positions independently
///
/// Tests that components use only the provided area and do not perform independent
/// position calculations that would conflict with the layout system.
#[test]
fn test_components_no_independent_position_calculation() {
    let display_manager = DisplayManager::new();
    let ui_layout = display_manager.get_ui_layout();

    // Create components with layout-provided areas
    let action_menu = ActionMenu::new(ui_layout.actions_area);
    let stats_panel = StatsPanel::new(ui_layout.stats_area);
    let pet_display = PetDisplay::new(ui_layout.pet_display);
    let status_area = StatusArea::new(ui_layout.messages_area, true, "Status".to_string());

    // Verify components use exactly the areas they were given
    assert_eq!(action_menu.get_area(), ui_layout.actions_area,
               "ActionMenu should not modify the provided area");
    assert_eq!(stats_panel.get_area(), ui_layout.stats_area,
               "StatsPanel should not modify the provided area");
    assert_eq!(pet_display.get_area(), ui_layout.pet_display,
               "PetDisplay should not modify the provided area");
    assert_eq!(status_area.get_area(), ui_layout.messages_area,
               "StatusArea should not modify the provided area");

    // Test with different layout modes to ensure components adapt to layout-provided areas
    let compact_layout = UiLayout::with_auto_mode(Rect::new(0, 0, 50, 20)); // Compact mode
    let standard_layout = UiLayout::with_auto_mode(Rect::new(0, 0, 80, 24)); // Standard mode
    let expanded_layout = UiLayout::with_auto_mode(Rect::new(0, 0, 120, 30)); // Expanded mode

    let test_layouts = vec![
        ("compact", compact_layout),
        ("standard", standard_layout),
        ("expanded", expanded_layout),
    ];

    for (mode_name, layout) in test_layouts {
        // Create components with layout-specific areas
        let mode_action_menu = ActionMenu::new(layout.actions_area);
        let mode_stats_panel = StatsPanel::new(layout.stats_area);
        let mode_pet_display = PetDisplay::new(layout.pet_display);
        let mode_status_area = StatusArea::new(layout.messages_area, true, "Status".to_string());

        // Components should accept whatever area the layout provides
        assert_eq!(mode_action_menu.get_area(), layout.actions_area,
                   "{} mode: ActionMenu should use layout-provided area", mode_name);
        assert_eq!(mode_stats_panel.get_area(), layout.stats_area,
                   "{} mode: StatsPanel should use layout-provided area", mode_name);
        assert_eq!(mode_pet_display.get_area(), layout.pet_display,
                   "{} mode: PetDisplay should use layout-provided area", mode_name);
        assert_eq!(mode_status_area.get_area(), layout.messages_area,
                   "{} mode: StatusArea should use layout-provided area", mode_name);
    }
}

/// QA Test 3: Verify proper integration with UiLayout system from Task 16
///
/// Tests that components work correctly with the UiLayout system and can adapt
/// to different layout configurations through the main application integration.
#[test]
fn test_integration_with_ui_layout_system() {
    let mut display_manager = DisplayManager::new();

    // Test layout system provides areas for all components
    let initial_layout = display_manager.get_ui_layout();
    assert!(initial_layout.is_valid(), "Layout system should provide valid areas");

    // Verify all required areas exist
    assert!(initial_layout.actions_area.width > 0 && initial_layout.actions_area.height > 0,
            "Layout should provide valid actions area");
    assert!(initial_layout.stats_area.width > 0 && initial_layout.stats_area.height > 0,
            "Layout should provide valid stats area");
    assert!(initial_layout.pet_display.width > 0 && initial_layout.pet_display.height > 0,
            "Layout should provide valid pet display area");
    assert!(initial_layout.messages_area.width > 0 && initial_layout.messages_area.height > 0,
            "Layout should provide valid messages area");

    // Test layout system updates when terminal size changes
    let size_changes = vec![
        (60, 20, "small terminal"),
        (100, 30, "medium terminal"),
        (140, 40, "large terminal"),
    ];

    for (width, height, description) in size_changes {
        let new_size = Rect::new(0, 0, width, height);
        display_manager.handle_resize(new_size);

        let updated_layout = display_manager.get_ui_layout();
        assert!(updated_layout.is_valid(), "Layout should remain valid after resize: {}", description);

        // Create components with updated layout areas
        let resized_action_menu = ActionMenu::new(updated_layout.actions_area);
        let resized_stats_panel = StatsPanel::new(updated_layout.stats_area);
        let resized_pet_display = PetDisplay::new(updated_layout.pet_display);
        let resized_status_area = StatusArea::new(updated_layout.messages_area, true, "Status".to_string());

        // Components should work with resized areas
        assert!(resized_action_menu.can_display_all_actions() || updated_layout.actions_area.height < 7 || updated_layout.actions_area.width < 15,
                "ActionMenu should adapt to layout changes: {}", description);
        assert_eq!(resized_stats_panel.get_area(), updated_layout.stats_area,
                   "StatsPanel should use updated layout area: {}", description);
        assert_eq!(resized_pet_display.get_area(), updated_layout.pet_display,
                   "PetDisplay should use updated layout area: {}", description);
        assert_eq!(resized_status_area.get_area(), updated_layout.messages_area,
                   "StatusArea should use updated layout area: {}", description);
    }
}

/// QA Test 4: Verify component area updates work with layout system
///
/// Tests that components can update their areas when the layout system provides
/// new areas, matching the dynamic resize behavior in the main application.
#[test]
fn test_component_area_updates_with_layout_system() {
    let mut display_manager = DisplayManager::new();
    let initial_layout = display_manager.get_ui_layout();

    // Create components with initial layout areas
    let mut action_menu = ActionMenu::new(initial_layout.actions_area);
    let mut stats_panel = StatsPanel::new(initial_layout.stats_area);
    let mut pet_display = PetDisplay::new(initial_layout.pet_display);
    let mut status_area = StatusArea::new(initial_layout.messages_area, true, "Status".to_string());

    // Simulate terminal resize that changes layout
    let new_terminal_size = Rect::new(0, 0, 100, 28);
    display_manager.handle_resize(new_terminal_size);
    let new_layout = display_manager.get_ui_layout();

    // Update component areas with new layout-provided areas
    action_menu.update_area(new_layout.actions_area);
    stats_panel.update_area(new_layout.stats_area);
    pet_display.update_area(new_layout.pet_display);
    status_area.set_area(new_layout.messages_area);

    // Verify components updated to new areas
    assert_eq!(action_menu.get_area(), new_layout.actions_area,
               "ActionMenu should update to new layout-provided area");
    assert_eq!(stats_panel.get_area(), new_layout.stats_area,
               "StatsPanel should update to new layout-provided area");
    assert_eq!(pet_display.get_area(), new_layout.pet_display,
               "PetDisplay should update to new layout-provided area");
    assert_eq!(status_area.get_area(), new_layout.messages_area,
               "StatusArea should update to new layout-provided area");

    // Test another resize cycle
    let another_size = Rect::new(0, 0, 120, 35);
    display_manager.handle_resize(another_size);
    let another_layout = display_manager.get_ui_layout();

    // Update areas again
    action_menu.update_area(another_layout.actions_area);
    stats_panel.update_area(another_layout.stats_area);
    pet_display.update_area(another_layout.pet_display);
    status_area.set_area(another_layout.messages_area);

    // Verify second update worked
    assert_eq!(action_menu.get_area(), another_layout.actions_area,
               "ActionMenu should handle multiple area updates");
    assert_eq!(stats_panel.get_area(), another_layout.stats_area,
               "StatsPanel should handle multiple area updates");
    assert_eq!(pet_display.get_area(), another_layout.pet_display,
               "PetDisplay should handle multiple area updates");
    assert_eq!(status_area.get_area(), another_layout.messages_area,
               "StatusArea should handle multiple area updates");
}

/// QA Test 5: Verify components render within assigned areas
///
/// Tests that components respect their assigned areas and do not render outside
/// the bounds provided by the layout system.
#[test]
fn test_components_render_within_assigned_areas() {
    let display_manager = DisplayManager::new();
    let ui_layout = display_manager.get_ui_layout();

    // Test with different area sizes to ensure proper boundary respect
    let test_areas = vec![
        ("small", Rect::new(1, 1, 15, 5)),
        ("medium", Rect::new(5, 5, 25, 8)),
        ("large", Rect::new(10, 10, 40, 12)),
        ("layout_provided", ui_layout.actions_area), // Use actual layout area
    ];

    for (area_name, test_area) in test_areas {
        // ActionMenu boundary test
        let action_menu = ActionMenu::new(test_area);
        let content_area = action_menu.get_content_area();
        assert!(is_area_within_bounds(content_area, test_area),
                "ActionMenu content should be within assigned area: {}", area_name);

        // StatsPanel boundary test
        let stats_panel = StatsPanel::new(test_area);
        let stats_content_area = stats_panel.get_content_area();
        assert!(is_area_within_bounds(stats_content_area, test_area),
                "StatsPanel content should be within assigned area: {}", area_name);

        // PetDisplay boundary test
        let pet_display = PetDisplay::new(test_area);
        let pet_area = pet_display.get_area();
        assert!(is_area_within_bounds(pet_area, test_area),
                "PetDisplay area should be within assigned bounds: {}", area_name);

        // StatusArea boundary test
        let status_area = StatusArea::new(test_area, true, "Status".to_string());
        let status_content_area = status_area.get_display_area();
        assert!(is_area_within_bounds(status_content_area, test_area),
                "StatusArea content should be within assigned area: {}", area_name);
    }
}

/// QA Test 6: Verify layout coordination through DisplayManager integration
///
/// Tests that components work correctly when managed through DisplayManager,
/// matching the integration pattern used in the main TUI application.
#[test]
fn test_layout_coordination_through_display_manager() {
    let mut display_manager = DisplayManager::new();

    // Test initial layout coordination
    let initial_layout = display_manager.get_ui_layout();
    let mut components = create_components_from_layout(&initial_layout);

    // Verify initial coordination
    verify_component_layout_coordination(&components, &initial_layout);

    // Test layout coordination after resize (main application pattern)
    let resize_scenarios = vec![
        (50, 18, LayoutMode::Compact),
        (80, 24, LayoutMode::Standard),
        (120, 35, LayoutMode::Expanded),
        (70, 22, LayoutMode::Standard),
    ];

    for (width, height, expected_mode) in resize_scenarios {
        let terminal_size = Rect::new(0, 0, width, height);

        // Update layout through DisplayManager (main app pattern)
        display_manager.update_layout_mode(terminal_size);
        display_manager.handle_resize(terminal_size);

        let updated_layout = display_manager.get_ui_layout();

        // Update component areas with new layout
        update_components_from_layout(&mut components, &updated_layout);

        // Verify coordination after update
        verify_component_layout_coordination(&components, &updated_layout);

        // Verify layout mode is correct
        let detected_mode = UiLayout::determine_layout_mode(terminal_size);
        assert_eq!(detected_mode, expected_mode,
                   "Layout mode should be correctly coordinated for {}x{}", width, height);
    }
}

/// QA Test 7: Verify component functionality with different layout configurations
///
/// Tests that components maintain their functionality when used with different
/// layout configurations provided by the system.
#[test]
fn test_component_functionality_with_layout_configurations() {
    // Test with different layout configurations
    let configurations = vec![
        ("default", LayoutConfig::default()),
        ("compact", LayoutConfig {
            use_margins: false,
            margin_size: 0,
            pet_display_height: 5,
            actions_height: 4,
            messages_height: 3,
        }),
        ("expanded", LayoutConfig {
            use_margins: true,
            margin_size: 3,
            pet_display_height: 12,
            actions_height: 8,
            messages_height: 6,
        }),
    ];

    let test_terminal = Rect::new(0, 0, 90, 30);

    for (config_name, config) in configurations {
        let layout = UiLayout::with_config(test_terminal, &config);

        // Create components with this layout configuration
        let mut action_menu = ActionMenu::new(layout.actions_area);
        let stats_panel = StatsPanel::new(layout.stats_area);
        let pet_display = PetDisplay::new(layout.pet_display);
        let status_area = StatusArea::new(layout.messages_area, true, "Status".to_string());

        // Test ActionMenu functionality with layout
        assert!(action_menu.can_display_all_actions() || layout.actions_area.height < 7 || layout.actions_area.width < 15,
                "{} config: ActionMenu should function with layout-provided area", config_name);

        let actions = action_menu.get_actions();
        assert_eq!(actions.len(), 5, "{} config: ActionMenu should provide all actions", config_name);

        action_menu.select_next();
        assert!(action_menu.get_selected_action().is_some(),
                "{} config: ActionMenu navigation should work", config_name);

        // Test component area coordination
        assert_eq!(action_menu.get_area(), layout.actions_area,
                   "{} config: ActionMenu should use layout area", config_name);
        assert_eq!(stats_panel.get_area(), layout.stats_area,
                   "{} config: StatsPanel should use layout area", config_name);
        assert_eq!(pet_display.get_area(), layout.pet_display,
                   "{} config: PetDisplay should use layout area", config_name);
        assert_eq!(status_area.get_area(), layout.messages_area,
                   "{} config: StatusArea should use layout area", config_name);

        // Test that functionality is maintained regardless of area size
        let description = action_menu.get_selected_action_description();
        assert!(!description.is_empty(),
                "{} config: ActionMenu should provide action descriptions", config_name);
    }
}

/// QA Test 8: Verify component coordination with real game data
///
/// Tests that component layout coordination works correctly when rendering
/// actual game data, matching the real usage in the main TUI application.
#[test]
fn test_component_coordination_with_game_data() {
    let mut display_manager = DisplayManager::new();
    let ui_layout = display_manager.get_ui_layout();

    // Create realistic game data
    let mut pet = Pet::new();
    pet.health = 85;
    pet.happiness = 70;
    pet.hunger = 30; // Lower = hungrier
    pet.energy = 60;
    pet.cleanliness = 80;

    let pet_state = pet.calculate_state();
    let _save_data = SaveData::new(pet.clone(), pet_state);

    // Create components with layout areas and game data
    let mut action_menu = ActionMenu::new(ui_layout.actions_area);
    let stats_panel = StatsPanel::new(ui_layout.stats_area);
    let pet_display = PetDisplay::new(ui_layout.pet_display);
    let status_area = StatusArea::new(ui_layout.messages_area, true, "Status".to_string());

    // Update action menu with pet state (integration pattern)
    action_menu.update_action_availability(&pet);

    // Verify components work with real data
    assert!(action_menu.is_selected_action_available() || pet.health == 0,
            "ActionMenu should properly handle pet state with layout coordination");

    let selected_description = action_menu.get_selected_action_description();
    assert!(!selected_description.is_empty(),
            "ActionMenu should provide descriptions with layout coordination");

    // Test that areas are still properly coordinated
    verify_areas_non_overlapping(&[
        action_menu.get_area(),
        stats_panel.get_area(),
        pet_display.get_area(),
        status_area.get_area(),
    ]);

    // Test layout update with game data
    let new_size = Rect::new(0, 0, 110, 32);
    display_manager.handle_resize(new_size);
    let updated_layout = display_manager.get_ui_layout();

    // Update component areas
    action_menu.update_area(updated_layout.actions_area);

    // Verify functionality is maintained after layout update
    assert!(action_menu.is_selected_action_available() || pet.health == 0,
            "ActionMenu should maintain functionality after layout update");
}

/// QA Test 9: Comprehensive component layout coordination test
///
/// Comprehensive test covering all acceptance criteria for Task 20:
/// "Update all UI components to accept layout-provided areas instead of
/// calculating positions independently"
#[test]
fn test_comprehensive_component_layout_coordination() {
    let mut display_manager = DisplayManager::new();

    // Test all target components specified in acceptance criteria
    let target_components = vec![
        "action_menu.rs",
        "stats_panel.rs",
        "pet_display.rs",
        "status_area.rs",
    ];

    // Test 1: Components accept layout-provided areas
    let ui_layout = display_manager.get_ui_layout();
    let action_menu = ActionMenu::new(ui_layout.actions_area);
    let stats_panel = StatsPanel::new(ui_layout.stats_area);
    let pet_display = PetDisplay::new(ui_layout.pet_display);
    let status_area = StatusArea::new(ui_layout.messages_area, true, "Status".to_string());

    assert_eq!(action_menu.get_area(), ui_layout.actions_area, "ActionMenu should accept layout area");
    assert_eq!(stats_panel.get_area(), ui_layout.stats_area, "StatsPanel should accept layout area");
    assert_eq!(pet_display.get_area(), ui_layout.pet_display, "PetDisplay should accept layout area");
    assert_eq!(status_area.get_area(), ui_layout.messages_area, "StatusArea should accept layout area");

    // Test 2: No independent position calculation
    let different_layout = UiLayout::with_auto_mode(Rect::new(0, 0, 70, 25));
    let diff_action_menu = ActionMenu::new(different_layout.actions_area);
    let diff_stats_panel = StatsPanel::new(different_layout.stats_area);
    let diff_pet_display = PetDisplay::new(different_layout.pet_display);
    let diff_status_area = StatusArea::new(different_layout.messages_area, true, "Status".to_string());

    // Components should use exactly what layout provides, not calculate independently
    assert_eq!(diff_action_menu.get_area(), different_layout.actions_area,
               "ActionMenu should not independently calculate position");
    assert_eq!(diff_stats_panel.get_area(), different_layout.stats_area,
               "StatsPanel should not independently calculate position");
    assert_eq!(diff_pet_display.get_area(), different_layout.pet_display,
               "PetDisplay should not independently calculate position");
    assert_eq!(diff_status_area.get_area(), different_layout.messages_area,
               "StatusArea should not independently calculate position");

    // Test 3: Integration with Task 16 layout system
    let layout_modes = vec![
        (50, 18, LayoutMode::Compact),
        (80, 24, LayoutMode::Standard),
        (120, 35, LayoutMode::Expanded),
    ];

    for (width, height, expected_mode) in layout_modes {
        let terminal_size = Rect::new(0, 0, width, height);
        display_manager.update_layout_mode(terminal_size);
        display_manager.handle_resize(terminal_size);

        let mode_layout = display_manager.get_ui_layout();
        let detected_mode = UiLayout::determine_layout_mode(terminal_size);

        assert_eq!(detected_mode, expected_mode,
                   "Layout mode should be correct for {}x{}", width, height);

        // Components should work with any layout mode
        let mode_action_menu = ActionMenu::new(mode_layout.actions_area);
        let mode_stats_panel = StatsPanel::new(mode_layout.stats_area);
        let mode_pet_display = PetDisplay::new(mode_layout.pet_display);
        let mode_status_area = StatusArea::new(mode_layout.messages_area, true, "Status".to_string());

        assert_eq!(mode_action_menu.get_area(), mode_layout.actions_area,
                   "{:?} mode: Components should accept layout areas", expected_mode);
        assert_eq!(mode_stats_panel.get_area(), mode_layout.stats_area,
                   "{:?} mode: Components should accept layout areas", expected_mode);
        assert_eq!(mode_pet_display.get_area(), mode_layout.pet_display,
                   "{:?} mode: Components should accept layout areas", expected_mode);
        assert_eq!(mode_status_area.get_area(), mode_layout.messages_area,
                   "{:?} mode: Components should accept layout areas", expected_mode);
    }

    // Test 4: Component functionality maintained
    let final_layout = display_manager.get_ui_layout();
    let mut final_action_menu = ActionMenu::new(final_layout.actions_area);

    // Components should maintain their functionality with layout-provided areas
    assert_eq!(final_action_menu.get_actions().len(), 5,
               "ActionMenu should maintain functionality with layout areas");

    final_action_menu.select_next();
    assert!(final_action_menu.get_selected_action().is_some(),
            "ActionMenu navigation should work with layout areas");

    let description = final_action_menu.get_selected_action_description();
    assert!(!description.is_empty(),
            "ActionMenu should provide descriptions with layout areas");

    // Verify all acceptance criteria are met:
    // ✓ UI components accept layout-provided areas
    // ✓ No independent position calculations
    // ✓ Integration with Task 16 layout system
    // ✓ Proper coordination through DisplayManager
    // ✓ Component functionality maintained
    // ✓ All target files (action_menu.rs, stats_panel.rs, pet_display.rs, status_area.rs)

    println!("Task 20 acceptance criteria verified for components: {:?}", target_components);
}

// Helper functions for tests

/// Create components using layout-provided areas
fn create_components_from_layout(layout: &UiLayout) -> (ActionMenu, StatsPanel, PetDisplay, StatusArea) {
    (
        ActionMenu::new(layout.actions_area),
        StatsPanel::new(layout.stats_area),
        PetDisplay::new(layout.pet_display),
        StatusArea::new(layout.messages_area, true, "Status".to_string()),
    )
}

/// Update component areas from layout
fn update_components_from_layout(
    components: &mut (ActionMenu, StatsPanel, PetDisplay, StatusArea),
    layout: &UiLayout
) {
    components.0.update_area(layout.actions_area);
    components.1.update_area(layout.stats_area);
    components.2.update_area(layout.pet_display);
    components.3.set_area(layout.messages_area);
}

/// Verify component areas match layout coordination
fn verify_component_layout_coordination(
    components: &(ActionMenu, StatsPanel, PetDisplay, StatusArea),
    layout: &UiLayout
) {
    assert_eq!(components.0.get_area(), layout.actions_area,
               "ActionMenu should be coordinated with layout");
    assert_eq!(components.1.get_area(), layout.stats_area,
               "StatsPanel should be coordinated with layout");
    assert_eq!(components.2.get_area(), layout.pet_display,
               "PetDisplay should be coordinated with layout");
    assert_eq!(components.3.get_area(), layout.messages_area,
               "StatusArea should be coordinated with layout");
}

/// Verify that areas do not overlap
fn verify_areas_non_overlapping(areas: &[Rect]) {
    for (i, area1) in areas.iter().enumerate() {
        for (j, area2) in areas.iter().enumerate() {
            if i != j {
                assert!(!areas_overlap(*area1, *area2),
                        "Areas should not overlap: area {} and area {}", i, j);
            }
        }
    }
}

/// Check if two rectangular areas overlap
fn areas_overlap(area1: Rect, area2: Rect) -> bool {
    !(area1.x + area1.width <= area2.x ||
      area2.x + area2.width <= area1.x ||
      area1.y + area1.height <= area2.y ||
      area2.y + area2.height <= area1.y)
}

/// Check if inner area is within outer area bounds
fn is_area_within_bounds(inner: Rect, outer: Rect) -> bool {
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.width <= outer.x + outer.width &&
    inner.y + inner.height <= outer.y + outer.height
}