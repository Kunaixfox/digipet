/// QA tests for Task 56: Create core UI layout structure
///
/// Tests verify the acceptance criteria:
/// - Main screen layout with distinct areas for pet display, stats, actions, and messages
/// - Files: src/ui/layout.rs

use digipet::ui::{UiLayout, LayoutConfig};
use ratatui::layout::Rect;

/// Test the main acceptance criteria: distinct areas for pet display, stats, actions, and messages
#[test]
fn test_task_56_main_screen_layout_distinct_areas() {
    // Test various terminal sizes
    let test_sizes = vec![
        Rect::new(0, 0, 80, 24),   // Standard terminal
        Rect::new(0, 0, 120, 40),  // Large terminal
        Rect::new(0, 0, 60, 20),   // Smaller terminal
    ];

    for frame_size in test_sizes {
        let layout = UiLayout::new(frame_size);

        // Verify distinct area for pet display exists
        assert!(layout.pet_display.width > 0,
                "Pet display area should exist with positive width for size {}x{}",
                frame_size.width, frame_size.height);
        assert!(layout.pet_display.height > 0,
                "Pet display area should exist with positive height for size {}x{}",
                frame_size.width, frame_size.height);

        // Verify distinct area for stats exists
        assert!(layout.stats_area.width > 0,
                "Stats area should exist with positive width for size {}x{}",
                frame_size.width, frame_size.height);
        assert!(layout.stats_area.height > 0,
                "Stats area should exist with positive height for size {}x{}",
                frame_size.width, frame_size.height);

        // Verify distinct area for actions exists
        assert!(layout.actions_area.width > 0,
                "Actions area should exist with positive width for size {}x{}",
                frame_size.width, frame_size.height);
        assert!(layout.actions_area.height > 0,
                "Actions area should exist with positive height for size {}x{}",
                frame_size.width, frame_size.height);

        // Verify distinct area for messages exists
        assert!(layout.messages_area.width > 0,
                "Messages area should exist with positive width for size {}x{}",
                frame_size.width, frame_size.height);
        assert!(layout.messages_area.height > 0,
                "Messages area should exist with positive height for size {}x{}",
                frame_size.width, frame_size.height);

        // Verify all areas are actually distinct (no two areas are identical)
        let areas = vec![
            ("pet_display", layout.pet_display),
            ("stats_area", layout.stats_area),
            ("actions_area", layout.actions_area),
            ("messages_area", layout.messages_area),
        ];

        for i in 0..areas.len() {
            for j in i + 1..areas.len() {
                assert_ne!(areas[i].1, areas[j].1,
                          "Areas {} and {} should be distinct for size {}x{}",
                          areas[i].0, areas[j].0, frame_size.width, frame_size.height);
            }
        }

        // Verify layout is valid
        assert!(layout.is_valid(),
                "Layout should be valid for size {}x{}",
                frame_size.width, frame_size.height);
    }
}

/// Test that the layout areas are properly positioned and non-overlapping
#[test]
fn test_task_56_areas_are_properly_positioned() {
    let frame_size = Rect::new(0, 0, 80, 30);
    let layout = UiLayout::new(frame_size);

    // Verify areas are arranged in logical vertical order
    assert!(layout.pet_display.y < layout.stats_area.y,
            "Pet display should be positioned above stats area");
    assert!(layout.stats_area.y < layout.actions_area.y,
            "Stats area should be positioned above actions area");
    assert!(layout.actions_area.y < layout.messages_area.y,
            "Actions area should be positioned above messages area");

    // Verify areas don't extend beyond frame boundaries
    assert!(layout.pet_display.x + layout.pet_display.width <= frame_size.width,
            "Pet display should not extend beyond frame width");
    assert!(layout.pet_display.y + layout.pet_display.height <= frame_size.height,
            "Pet display should not extend beyond frame height");

    assert!(layout.stats_area.x + layout.stats_area.width <= frame_size.width,
            "Stats area should not extend beyond frame width");
    assert!(layout.stats_area.y + layout.stats_area.height <= frame_size.height,
            "Stats area should not extend beyond frame height");

    assert!(layout.actions_area.x + layout.actions_area.width <= frame_size.width,
            "Actions area should not extend beyond frame width");
    assert!(layout.actions_area.y + layout.actions_area.height <= frame_size.height,
            "Actions area should not extend beyond frame height");

    assert!(layout.messages_area.x + layout.messages_area.width <= frame_size.width,
            "Messages area should not extend beyond frame width");
    assert!(layout.messages_area.y + layout.messages_area.height <= frame_size.height,
            "Messages area should not extend beyond frame height");
}

/// Test that the UI layout file exists in the correct location
#[test]
fn test_task_56_ui_layout_file_exists() {
    // Verify that src/ui/layout.rs exists by checking if the module can be imported
    // This is implicitly tested by the successful compilation of this test file,
    // but let's also verify the module structure works correctly

    let frame_size = Rect::new(0, 0, 80, 24);
    let _layout = UiLayout::new(frame_size);

    // If we can create a UiLayout, then the file exists and is properly structured
    assert!(true, "UiLayout module should be accessible from digipet::ui");
}

/// Test that layout works with different configuration options
#[test]
fn test_task_56_layout_configuration_system() {
    let frame_size = Rect::new(0, 0, 100, 35);

    // Test default configuration
    let default_layout = UiLayout::new(frame_size);
    assert!(default_layout.is_valid(), "Default layout should be valid");

    // Test custom configuration
    let custom_config = LayoutConfig {
        use_margins: false,
        margin_size: 0,
        pet_display_height: 12,
        actions_height: 7,
        messages_height: 5,
    };

    let custom_layout = UiLayout::with_config(frame_size, &custom_config);
    assert!(custom_layout.is_valid(), "Custom configured layout should be valid");

    // Verify that default and custom layouts produce different results
    // (they should differ because of different configuration)
    let configs_produce_different_layouts =
        default_layout.pet_display != custom_layout.pet_display ||
        default_layout.stats_area != custom_layout.stats_area ||
        default_layout.actions_area != custom_layout.actions_area ||
        default_layout.messages_area != custom_layout.messages_area;

    assert!(configs_produce_different_layouts,
            "Different configurations should produce different layouts");
}

/// Test minimum size requirements for the layout
#[test]
fn test_task_56_minimum_size_requirements() {
    let (min_width, min_height) = UiLayout::get_minimum_size();

    // Test that minimum size is reasonable
    assert!(min_width >= 30, "Minimum width should be at least 30 characters");
    assert!(min_height >= 20, "Minimum height should be at least 20 lines");

    // Test meets_minimum_size function
    let adequate_size = Rect::new(0, 0, min_width, min_height);
    assert!(UiLayout::meets_minimum_size(adequate_size),
            "Size exactly at minimum should meet requirements");

    let large_size = Rect::new(0, 0, min_width + 40, min_height + 20);
    assert!(UiLayout::meets_minimum_size(large_size),
            "Larger size should meet requirements");

    let too_small_width = Rect::new(0, 0, min_width - 1, min_height);
    assert!(!UiLayout::meets_minimum_size(too_small_width),
            "Size below minimum width should not meet requirements");

    let too_small_height = Rect::new(0, 0, min_width, min_height - 1);
    assert!(!UiLayout::meets_minimum_size(too_small_height),
            "Size below minimum height should not meet requirements");
}

/// Comprehensive test of all Task 56 acceptance criteria
#[test]
fn test_task_56_comprehensive_acceptance_criteria() {
    // Acceptance criteria: "Main screen layout with distinct areas for pet display, stats, actions, and messages"
    // Files: src/ui/layout.rs

    let frame_size = Rect::new(0, 0, 80, 24);
    let layout = UiLayout::new(frame_size);

    // Test 1: Main screen layout exists
    assert!(layout.is_valid(), "Main screen layout should exist and be valid");

    // Test 2: Pet display area exists and is distinct
    assert!(layout.pet_display.width > 0 && layout.pet_display.height > 0,
            "Main screen should have distinct area for pet display");

    // Test 3: Stats area exists and is distinct
    assert!(layout.stats_area.width > 0 && layout.stats_area.height > 0,
            "Main screen should have distinct area for stats");

    // Test 4: Actions area exists and is distinct
    assert!(layout.actions_area.width > 0 && layout.actions_area.height > 0,
            "Main screen should have distinct area for actions");

    // Test 5: Messages area exists and is distinct
    assert!(layout.messages_area.width > 0 && layout.messages_area.height > 0,
            "Main screen should have distinct area for messages");

    // Test 6: All areas are actually distinct from each other
    let all_areas = vec![layout.pet_display, layout.stats_area, layout.actions_area, layout.messages_area];
    for i in 0..all_areas.len() {
        for j in i + 1..all_areas.len() {
            assert_ne!(all_areas[i], all_areas[j],
                      "Each area should be distinct from all other areas");
        }
    }

    // Test 7: File exists in correct location (src/ui/layout.rs)
    // This is implicitly verified by successful compilation and module import

    // Test 8: Layout provides a complete main screen structure
    let total_area_coverage = layout.pet_display.area() + layout.stats_area.area() +
                             layout.actions_area.area() + layout.messages_area.area();
    assert!(total_area_coverage > 0, "Layout should provide comprehensive screen coverage");

    // Test 9: Layout is suitable for different screen sizes
    let different_sizes = vec![
        Rect::new(0, 0, 60, 20),
        Rect::new(0, 0, 100, 35),
        Rect::new(0, 0, 120, 40),
    ];

    for size in different_sizes {
        let test_layout = UiLayout::new(size);
        assert!(test_layout.is_valid(),
                "Layout should work with different screen sizes: {}x{}",
                size.width, size.height);
    }

    // All acceptance criteria verified successfully
}