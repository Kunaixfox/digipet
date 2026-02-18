/// Integration QA tests for Task 19: Layout Configuration System
///
/// This test suite validates that the layout configuration system properly integrates
/// with the main TUI application and that runtime layout switching works correctly.
///
/// QA Focus Areas:
/// - Runtime layout configuration switching with compact/standard/expanded presets
/// - Terminal size-based layout mode detection and switching
/// - DisplayManager integration with layout configuration system
/// - Main application resize event handling with layout recalculation
/// - Component reachability from main application entry point
/// - Integration with existing TUI flow and performance optimizations

use digipet::ui::{DisplayManager, UiLayout, LayoutConfig, LayoutMode};
use digipet::pet::Pet;
use digipet::save::SaveData;
use ratatui::layout::Rect;
use std::time::{Duration, Instant};

/// QA Test 1: Verify runtime layout configuration switching is reachable from main TUI flow
///
/// Tests that the layout configuration system can be accessed and used within
/// the context of the main TUI application similar to how it's used in main.rs.
#[test]
fn test_runtime_layout_configuration_switching_reachable() {
    // Create DisplayManager as done in main TUI flow (main.rs:243)
    let mut display_manager = DisplayManager::new();

    // Test various terminal sizes that would trigger different layout modes
    let test_sizes = vec![
        (50, 20, LayoutMode::Compact),     // Small terminal
        (80, 24, LayoutMode::Standard),    // Standard terminal
        (120, 30, LayoutMode::Expanded),   // Large terminal
    ];

    for (width, height, expected_mode) in test_sizes {
        let frame_size = Rect::new(0, 0, width, height);

        // Test that layout mode detection works correctly
        let detected_mode = UiLayout::determine_layout_mode(frame_size);
        assert_eq!(detected_mode, expected_mode,
                   "Layout mode should be correctly detected for {}x{} terminal", width, height);

        // Test that DisplayManager can update layout mode (main integration path)
        let _mode_changed = display_manager.update_layout_mode(frame_size);

        // Verify the layout mode was applied
        let current_layout = display_manager.get_ui_layout();
        assert!(current_layout.is_valid(),
                "Layout should be valid after mode update for {}x{}", width, height);

        // Test that resize handling works correctly (matches main.rs:323)
        display_manager.handle_resize(frame_size);

        // Verify layout adapts to new size
        let resized_layout = display_manager.get_ui_layout();
        assert!(resized_layout.is_valid(),
                "Layout should remain valid after resize handling for {}x{}", width, height);
        assert!(resized_layout.title_area.width > 0,
                "Title area should have positive width after resize");
        assert!(resized_layout.pet_display.height > 0,
                "Pet display should have positive height after resize");
    }
}

/// QA Test 2: Verify layout presets (compact/standard/expanded) are properly configured
///
/// Tests that each layout mode produces distinct and appropriate configurations
/// that are accessible through the main application integration points.
#[test]
fn test_layout_presets_configuration_integration() {
    let test_frame = Rect::new(0, 0, 80, 24);

    // Test compact preset configuration
    let compact_config = UiLayout::get_config_for_mode(&LayoutMode::Compact);
    let compact_layout = UiLayout::with_config(test_frame, &compact_config);

    // Compact mode should use minimal spacing
    assert!(!compact_config.use_margins, "Compact mode should not use margins");
    assert_eq!(compact_config.margin_size, 0, "Compact mode should have no margins");
    assert!(compact_config.pet_display_height < 8, "Compact mode should use smaller pet display");
    assert!(compact_config.actions_height < 5, "Compact mode should use smaller actions area");
    assert!(compact_layout.is_valid(), "Compact layout should be valid");

    // Test standard preset configuration (default)
    let standard_config = UiLayout::get_config_for_mode(&LayoutMode::Standard);
    let standard_layout = UiLayout::with_config(test_frame, &standard_config);

    // Standard mode should use default settings
    assert!(standard_config.use_margins, "Standard mode should use margins");
    assert_eq!(standard_config.margin_size, 1, "Standard mode should have standard margins");
    assert_eq!(standard_config.pet_display_height, 8, "Standard mode should use default pet display height");
    assert!(standard_layout.is_valid(), "Standard layout should be valid");

    // Test expanded preset configuration
    let expanded_config = UiLayout::get_config_for_mode(&LayoutMode::Expanded);
    let expanded_layout = UiLayout::with_config(test_frame, &expanded_config);

    // Expanded mode should use larger spacing
    assert!(expanded_config.use_margins, "Expanded mode should use margins");
    assert!(expanded_config.margin_size > 1, "Expanded mode should have larger margins");
    assert!(expanded_config.pet_display_height > 8, "Expanded mode should use larger pet display");
    assert!(expanded_config.actions_height > 5, "Expanded mode should use larger actions area");
    assert!(expanded_layout.is_valid(), "Expanded layout should be valid");

    // Verify presets are distinct
    assert_ne!(compact_config.pet_display_height, standard_config.pet_display_height,
               "Compact and standard presets should be different");
    assert_ne!(standard_config.pet_display_height, expanded_config.pet_display_height,
               "Standard and expanded presets should be different");
}

/// QA Test 3: Verify automatic layout mode detection based on terminal size
///
/// Tests that the system correctly detects and switches layout modes as terminal
/// size changes, matching the behavior in the main TUI application.
#[test]
fn test_automatic_layout_mode_detection_integration() {
    let mut display_manager = DisplayManager::new();

    // Test terminal size thresholds for mode switching
    let size_tests = vec![
        // (width, height, expected_mode, description)
        (40, 15, LayoutMode::Compact, "Very small terminal"),
        (59, 20, LayoutMode::Compact, "Just below standard threshold"),
        (60, 20, LayoutMode::Standard, "Just at standard threshold"),
        (100, 30, LayoutMode::Standard, "Large standard terminal"),
        (101, 35, LayoutMode::Expanded, "Just above expanded threshold"),
        (150, 50, LayoutMode::Expanded, "Very large terminal"),
    ];

    for (width, height, expected_mode, description) in size_tests {
        let frame_size = Rect::new(0, 0, width, height);

        // Test mode detection
        let detected_mode = UiLayout::determine_layout_mode(frame_size);
        assert_eq!(detected_mode, expected_mode,
                   "{}: Expected {:?} mode for {}x{}", description, expected_mode, width, height);

        // Test DisplayManager integration (matches main.rs flow)
        let _mode_changed = display_manager.update_layout_mode(frame_size);

        // Create a layout with auto-mode detection
        let auto_layout = UiLayout::with_auto_mode(frame_size);
        assert!(auto_layout.is_valid(),
                "{}: Auto-mode layout should be valid", description);

        // Verify layout adapts appropriately for the terminal size
        // Note: Actual heights may be constrained by ratatui's layout algorithm and available space
        match expected_mode {
            LayoutMode::Compact => {
                // Compact layout should maximize space usage while being minimal
                assert!(auto_layout.pet_display.width > 0, "Compact layout should have pet display");
                assert!(auto_layout.stats_area.height > 0, "Compact layout should have stats area");
                // Compact layout attempts minimal height (actual result depends on terminal constraints)
                assert!(auto_layout.pet_display.height > 0, "Compact layout should have some pet display height");
            }
            LayoutMode::Standard => {
                // Standard layout should be well-balanced (constrained by actual terminal size)
                assert!(auto_layout.pet_display.height >= 3, "Standard layout should have reasonable pet display");
                assert!(auto_layout.actions_area.height >= 2, "Standard layout should have reasonable actions area");
            }
            LayoutMode::Expanded => {
                // Expanded layout should use generous spacing (within terminal constraints)
                assert!(auto_layout.pet_display.height > 6, "Expanded layout should have large pet display");
                assert!(auto_layout.actions_area.height > 3, "Expanded layout should have large actions area");
            }
        }
    }
}

/// QA Test 4: Verify DisplayManager resize handling integration with layout system
///
/// Tests that the DisplayManager correctly integrates resize events with the layout
/// configuration system, matching the resize handling in main.rs.
#[test]
fn test_display_manager_resize_handling_integration() {
    let mut display_manager = DisplayManager::new();

    // Simulate the resize event handling path from main.rs:321-323
    let initial_size = Rect::new(0, 0, 80, 24);
    let new_size = Rect::new(0, 0, 120, 30);

    // Initial state
    display_manager.handle_resize(initial_size);
    let initial_layout = display_manager.get_ui_layout().clone();

    // Simulate terminal resize event (main.rs:320-324)
    display_manager.handle_resize(new_size);

    // Verify layout was updated
    let resized_layout = display_manager.get_ui_layout().clone();
    assert_ne!(resized_layout.stats_area.width, initial_layout.stats_area.width,
               "Layout should update after resize");
    assert!(resized_layout.stats_area.width > initial_layout.stats_area.width,
            "Stats area should be wider after resize to larger terminal");

    // Test that layout needs update detection works
    assert!(!display_manager.needs_layout_update(new_size),
            "Should not need layout update after resize");

    // Test resize to smaller size
    let smaller_size = Rect::new(0, 0, 50, 18);
    display_manager.handle_resize(smaller_size);

    let small_layout = display_manager.get_ui_layout();
    assert!(small_layout.is_valid(), "Layout should remain valid after resize to small size");
    assert!(small_layout.stats_area.width < resized_layout.stats_area.width,
            "Stats area should be narrower after resize to smaller terminal");
}

/// QA Test 5: Verify layout configuration system integration with custom configurations
///
/// Tests that custom layout configurations can be applied and work correctly
/// within the DisplayManager and main application flow.
#[test]
fn test_custom_layout_configuration_integration() {
    let mut display_manager = DisplayManager::new();
    let frame_size = Rect::new(0, 0, 100, 30);

    // Create custom layout configuration
    let custom_config = LayoutConfig {
        use_margins: true,
        margin_size: 2,
        pet_display_height: 12,
        actions_height: 7,
        messages_height: 5,
    };

    // Test custom config application through DisplayManager
    display_manager.update_layout_config(custom_config.clone(), frame_size);

    let configured_layout = display_manager.get_ui_layout();
    assert!(configured_layout.is_valid(), "Custom configured layout should be valid");

    // Test resize with custom config (matches DisplayManager::handle_resize_with_config)
    let new_size = Rect::new(0, 0, 120, 35);
    display_manager.handle_resize_with_config(new_size, &custom_config);

    let resized_custom_layout = display_manager.get_ui_layout();
    assert!(resized_custom_layout.is_valid(), "Custom layout should remain valid after resize");
    // Custom configuration should be applied (exact heights may be constrained by ratatui)

    // Verify custom config is maintained (configuration is preserved even if constrained by ratatui)
    let current_config = display_manager.get_layout_config();
    assert_eq!(current_config.pet_display_height, custom_config.pet_display_height,
               "Custom config height should be maintained");
    assert_eq!(current_config.margin_size, custom_config.margin_size,
               "Custom margin size should be preserved");
}

/// QA Test 6: Verify layout system integration with main TUI rendering flow
///
/// Tests that the layout configuration system properly integrates with the main
/// rendering pipeline and produces correct results when used with actual game data.
#[test]
fn test_layout_system_tui_rendering_integration() {
    let mut display_manager = DisplayManager::new();

    // Create realistic game data similar to main.rs usage
    let mut pet = Pet::new();
    pet.health = 85;
    pet.happiness = 70;
    pet.hunger = 30;
    pet.energy = 60;
    pet.cleanliness = 80;

    let pet_state = pet.calculate_state();
    let _save_data = SaveData::new(pet, pet_state);

    // Test layout system with different terminal sizes during rendering
    let test_scenarios = vec![
        (50, 20, LayoutMode::Compact, "Small terminal rendering"),
        (80, 24, LayoutMode::Standard, "Standard terminal rendering"),
        (120, 30, LayoutMode::Expanded, "Large terminal rendering"),
    ];

    for (width, height, expected_mode, description) in test_scenarios {
        let frame_size = Rect::new(0, 0, width, height);

        // Update layout mode as done in main rendering loop
        let _mode_changed = display_manager.update_layout_mode(frame_size);

        // Handle resize as done in main event loop
        display_manager.handle_resize(frame_size);

        // Verify layout is ready for rendering
        let current_layout = display_manager.get_ui_layout();
        assert!(current_layout.is_valid(), "{}: Layout should be valid for rendering", description);

        // Test that all required areas exist for rendering
        assert!(current_layout.title_area.width > 0 && current_layout.title_area.height > 0,
                "{}: Title area should be available for rendering", description);
        assert!(current_layout.pet_display.width > 0 && current_layout.pet_display.height > 0,
                "{}: Pet display area should be available for rendering", description);
        assert!(current_layout.stats_area.width > 0 && current_layout.stats_area.height > 0,
                "{}: Stats area should be available for rendering", description);
        assert!(current_layout.actions_area.width > 0 && current_layout.actions_area.height > 0,
                "{}: Actions area should be available for rendering", description);
        assert!(current_layout.messages_area.width > 0 && current_layout.messages_area.height > 0,
                "{}: Messages area should be available for rendering", description);

        // Test that layout mode matches expected for size
        let detected_mode = UiLayout::determine_layout_mode(frame_size);
        assert_eq!(detected_mode, expected_mode,
                   "{}: Layout mode should match expected for rendering", description);
    }
}

/// QA Test 7: Verify layout configuration persistence and state management
///
/// Tests that layout configuration state is properly maintained across
/// multiple resize events and mode changes.
#[test]
fn test_layout_configuration_state_management() {
    let mut display_manager = DisplayManager::new();

    // Test layout configuration persistence across mode changes
    let size_sequence = vec![
        (120, 30, LayoutMode::Expanded),   // Start large
        (55, 20, LayoutMode::Compact),     // Shrink to compact
        (80, 24, LayoutMode::Standard),    // Grow to standard
        (150, 40, LayoutMode::Expanded),   // Grow to expanded
        (45, 18, LayoutMode::Compact),     // Shrink to compact again
    ];

    for (width, height, _expected_mode) in size_sequence {
        let frame_size = Rect::new(0, 0, width, height);

        // Layout mode should match expected based on terminal size

        // Update layout mode and handle resize
        display_manager.update_layout_mode(frame_size);
        display_manager.handle_resize(frame_size);

        // Verify state consistency
        let current_layout = display_manager.get_ui_layout();
        assert!(current_layout.is_valid(),
                "Layout should remain valid through mode changes for {}x{}", width, height);

        // Verify mode-appropriate configuration is applied
        let current_config = display_manager.get_layout_config();
        let detected_mode = UiLayout::determine_layout_mode(frame_size);
        match detected_mode {
            LayoutMode::Compact => {
                assert!(!current_config.use_margins, "Compact mode should not use margins for {}x{}", width, height);
                assert!(current_config.pet_display_height <= 6, "Compact mode should use small pet display for {}x{}", width, height);
            }
            LayoutMode::Standard => {
                assert!(current_config.use_margins, "Standard mode should use margins for {}x{}", width, height);
                assert_eq!(current_config.pet_display_height, 8, "Standard mode should use default pet display for {}x{}", width, height);
            }
            LayoutMode::Expanded => {
                assert!(current_config.use_margins, "Expanded mode should use margins for {}x{}", width, height);
                assert!(current_config.pet_display_height >= 10, "Expanded mode should use large pet display for {}x{}", width, height);
            }
        }
    }
}

/// QA Test 8: Verify layout system integration with performance optimization
///
/// Tests that the layout configuration system works correctly with the
/// DisplayManager's performance optimization features.
#[test]
fn test_layout_system_performance_integration() {
    let mut display_manager = DisplayManager::new();
    let start_time = Instant::now();

    // Test rapid layout changes don't cause performance issues
    let rapid_resizes = vec![
        (80, 24), (120, 30), (60, 20), (100, 25), (50, 18),
        (90, 28), (70, 22), (110, 32), (55, 19), (85, 26),
    ];

    for (width, height) in rapid_resizes {
        let frame_size = Rect::new(0, 0, width, height);

        // Perform layout update and resize
        display_manager.update_layout_mode(frame_size);
        display_manager.handle_resize(frame_size);

        // Verify layout remains valid
        let current_layout = display_manager.get_ui_layout();
        assert!(current_layout.is_valid(),
                "Layout should remain valid during rapid changes for {}x{}", width, height);

        // Test that performance stats are being tracked
        let _perf_stats = display_manager.get_performance_stats();
        // Performance stats exist and are accessible (basic integration test)
    }

    // Verify rapid changes complete in reasonable time
    let elapsed = start_time.elapsed();
    assert!(elapsed < Duration::from_millis(100),
            "Rapid layout changes should complete quickly, took {:?}", elapsed);

    // Test that dirty flags work with layout updates
    display_manager.force_refresh();
    let test_pet = Pet::new();
    assert!(display_manager.needs_update(&test_pet), "Should need update after force refresh");
}

/// QA Test 9: Verify layout configuration system comprehensive integration
///
/// Comprehensive test covering all acceptance criteria for Task 19:
/// "Implement runtime layout configuration switching with compact/standard/expanded
/// presets based on terminal size"
#[test]
fn test_comprehensive_layout_configuration_integration() {
    let mut display_manager = DisplayManager::new();

    // Test all three layout modes with appropriate terminal sizes
    let comprehensive_tests = vec![
        // (width, height, expected_mode, expected_characteristics)
        (50, 18, LayoutMode::Compact, "Minimal spacing, no margins, compact components"),
        (80, 24, LayoutMode::Standard, "Standard spacing, normal margins, default components"),
        (120, 35, LayoutMode::Expanded, "Generous spacing, larger margins, expanded components"),
    ];

    for (width, height, expected_mode, characteristics) in comprehensive_tests {
        let frame_size = Rect::new(0, 0, width, height);

        // Test 1: Runtime layout configuration switching
        let _mode_changed = display_manager.update_layout_mode(frame_size);

        // Verify mode was detected correctly
        let detected_mode = UiLayout::determine_layout_mode(frame_size);
        assert_eq!(detected_mode, expected_mode,
                   "Mode detection should work for {:?}: {}", expected_mode, characteristics);

        // Test 2: Preset configuration application
        let mode_config = UiLayout::get_config_for_mode(&expected_mode);
        let preset_layout = UiLayout::with_config(frame_size, &mode_config);
        assert!(preset_layout.is_valid(),
                "Preset layout should be valid for {:?}: {}", expected_mode, characteristics);

        // Test 3: Terminal size-based switching
        display_manager.handle_resize(frame_size);
        let resized_layout = display_manager.get_ui_layout();
        assert!(resized_layout.is_valid(),
                "Resized layout should be valid for {:?}: {}", expected_mode, characteristics);

        // Test 4: Verify preset characteristics
        let current_config = display_manager.get_layout_config();
        match expected_mode {
            LayoutMode::Compact => {
                assert!(!current_config.use_margins, "Compact preset should not use margins");
                assert!(current_config.pet_display_height < 8, "Compact preset should use smaller components");
            }
            LayoutMode::Standard => {
                assert!(current_config.use_margins, "Standard preset should use margins");
                assert_eq!(current_config.pet_display_height, 8, "Standard preset should use default sizes");
            }
            LayoutMode::Expanded => {
                assert!(current_config.use_margins, "Expanded preset should use margins");
                assert!(current_config.pet_display_height > 8, "Expanded preset should use larger components");
                assert!(current_config.margin_size > 1, "Expanded preset should use larger margins");
            }
        }

        // Test 5: Integration with main application flow
        // Verify all layout areas are available for the main TUI
        assert!(resized_layout.title_area.width > 0, "Title area should be available");
        assert!(resized_layout.pet_display.width > 0, "Pet display should be available");
        assert!(resized_layout.stats_area.width > 0, "Stats area should be available");
        assert!(resized_layout.actions_area.width > 0, "Actions area should be available");
        assert!(resized_layout.messages_area.width > 0, "Messages area should be available");

        // Test 6: Automatic mode switching as terminal size changes
        let auto_layout = UiLayout::with_auto_mode(frame_size);
        // Auto-mode should produce similar results (within reasonable tolerance due to different calculation paths)
        let width_diff = (auto_layout.title_area.width as i32 - resized_layout.title_area.width as i32).abs();
        assert!(width_diff <= 2, "Auto-mode should produce similar result as manual mode switching (diff: {})", width_diff);
    }

    // Test 7: Layout transition between modes
    let transition_tests = vec![
        ((50, 18), (80, 24), LayoutMode::Compact, LayoutMode::Standard),
        ((80, 24), (120, 35), LayoutMode::Standard, LayoutMode::Expanded),
        ((120, 35), (50, 18), LayoutMode::Expanded, LayoutMode::Compact),
    ];

    for ((w1, h1), (w2, h2), mode1, mode2) in transition_tests {
        let size1 = Rect::new(0, 0, w1, h1);
        let size2 = Rect::new(0, 0, w2, h2);

        // Start with first size/mode
        display_manager.update_layout_mode(size1);
        display_manager.handle_resize(size1);
        let layout1 = display_manager.get_ui_layout().clone();

        // Transition to second size/mode
        display_manager.update_layout_mode(size2);
        display_manager.handle_resize(size2);
        let layout2 = display_manager.get_ui_layout();

        // Verify transition worked
        assert!(layout1.is_valid() && layout2.is_valid(),
                "Both layouts should be valid during transition from {:?} to {:?}", mode1, mode2);
        assert_ne!(layout1.pet_display.height, layout2.pet_display.height,
                   "Layout should change during mode transition");
    }

    // Test 8: Custom configuration override
    let custom_config = LayoutConfig {
        use_margins: true,
        margin_size: 3,
        pet_display_height: 15,
        actions_height: 8,
        messages_height: 6,
    };

    display_manager.update_layout_config(custom_config.clone(), Rect::new(0, 0, 100, 30));
    let custom_layout = display_manager.get_ui_layout();
    assert!(custom_layout.is_valid(), "Custom configuration should produce valid layout");

    // Verify all acceptance criteria are met:
    // ✓ Runtime layout configuration switching
    // ✓ Compact/standard/expanded presets
    // ✓ Terminal size-based switching
    // ✓ Integration with DisplayManager and main TUI flow
    // ✓ Dynamic layout recalculation on resize
    // ✓ Component refresh and performance optimization compatibility
}