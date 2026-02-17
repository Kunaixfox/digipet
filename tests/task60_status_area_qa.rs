/// QA tests for Task 60: Status Message Area Component
///
/// These tests verify the implementation meets the acceptance criteria:
/// - Area for displaying action results, notifications, and system messages
/// - Files: src/ui/status_area.rs

use digipet::ui::{StatusArea, StatusMessage, MessageType};
use digipet::ui::layout::UiLayout;
use ratatui::layout::Rect;

#[test]
fn test_task_60_acceptance_criteria_action_results_display() {
    // Test that the status area can display action results
    let area = Rect::new(0, 0, 80, 5);
    let mut status_area = StatusArea::new(area, true, "Status".to_string());

    // Test adding action result messages
    status_area.add_action_result("Pet fed successfully!".to_string(), false);
    status_area.add_action_result("Not enough energy to train".to_string(), true);

    let messages = status_area.get_messages();
    assert_eq!(messages.len(), 2, "Should store action result messages");

    // Verify message types and content
    assert_eq!(messages[1].message_type, MessageType::ActionResult, "First message should be ActionResult type");
    assert_eq!(messages[1].content, "Pet fed successfully!");
    assert!(!messages[1].is_error, "Success message should not be marked as error");

    assert_eq!(messages[0].message_type, MessageType::ActionResult, "Second message should be ActionResult type");
    assert_eq!(messages[0].content, "Not enough energy to train");
    assert!(messages[0].is_error, "Error message should be marked as error");

    // Test that the area can display the messages
    assert!(status_area.can_display_messages(), "Status area should be capable of displaying action results");
}

#[test]
fn test_task_60_acceptance_criteria_notifications_display() {
    // Test that the status area can display notifications
    let area = Rect::new(0, 0, 60, 4);
    let mut status_area = StatusArea::new(area, true, "Notifications".to_string());

    // Test adding notification messages
    status_area.add_notification("Pet evolved to Adult stage!".to_string());
    status_area.add_notification("Save file loaded successfully".to_string());
    status_area.add_notification("Game state updated".to_string());

    let messages = status_area.get_messages();
    assert_eq!(messages.len(), 3, "Should store multiple notification messages");

    // Verify all are notification type and not errors
    for message in messages {
        assert_eq!(message.message_type, MessageType::Notification, "All messages should be Notification type");
        assert!(!message.is_error, "Notification messages should not be marked as errors");
    }

    // Test that the component can handle the notifications
    assert!(status_area.can_display_messages(), "Status area should be capable of displaying notifications");

    // Test integration with layout system
    let layout = UiLayout::new(Rect::new(0, 0, 100, 30));
    assert!(layout.messages_area.width >= 20, "Layout should provide adequate space for notifications");
    assert_ne!(layout.messages_area, layout.pet_display, "Status area should be separate from other UI elements");
}

#[test]
fn test_task_60_acceptance_criteria_system_messages_display() {
    // Test that the status area can display system messages
    let area = Rect::new(0, 0, 50, 3);
    let mut status_area = StatusArea::new(area, false, "System".to_string());

    // Test adding system messages (both normal and error)
    status_area.add_system_message("Game saved successfully".to_string(), false);
    status_area.add_system_message("Configuration loaded".to_string(), false);
    status_area.add_system_message("Failed to write save file".to_string(), true);

    let messages = status_area.get_messages();
    assert_eq!(messages.len(), 3, "Should store multiple system messages");

    // Verify system message types and error flags
    assert_eq!(messages[0].message_type, MessageType::System, "Should be System message type");
    assert!(messages[0].is_error, "Error system message should be marked as error");

    assert_eq!(messages[1].message_type, MessageType::System, "Should be System message type");
    assert!(!messages[1].is_error, "Normal system message should not be marked as error");

    assert_eq!(messages[2].message_type, MessageType::System, "Should be System message type");
    assert!(!messages[2].is_error, "Normal system message should not be marked as error");

    // Test that component works even in smaller areas
    assert!(status_area.can_display_messages(), "Status area should handle system messages in smaller areas");

    // Verify layout integration for system messages
    let layout = UiLayout::new(Rect::new(0, 0, 60, 20));
    let area_size = layout.messages_area.width * layout.messages_area.height;
    assert!(area_size >= 30, "Layout should provide sufficient space for system messages");
}

#[test]
fn test_task_60_status_area_file_exists() {
    // Test that the required file exists and is accessible
    // This test verifies that src/ui/status_area.rs exists and provides the expected functionality

    // If this compiles and runs, the file exists and exports the correct types
    let area = Rect::new(0, 0, 40, 4);
    let status_area = StatusArea::new(area, true, "Test".to_string());

    // Verify we can access the StatusArea type and its methods
    assert_eq!(status_area.get_area(), area, "StatusArea should be accessible from src/ui/status_area.rs");

    // Verify we can access the associated types
    let _message = StatusMessage::notification("Test".to_string());
    let _message_type = MessageType::ActionResult;

    // Verify integration with layout system
    let layout = UiLayout::new(Rect::new(0, 0, 80, 24));
    assert!(layout.messages_area.width > 0, "Layout should provide area for StatusArea component");
}

#[test]
fn test_task_60_status_area_component_boundaries() {
    // Test that the status area respects proper boundaries

    let layout = UiLayout::new(Rect::new(0, 0, 80, 24));

    // Status area should fit within terminal bounds
    assert!(layout.messages_area.x + layout.messages_area.width <= 80,
            "Status area should not exceed terminal width");
    assert!(layout.messages_area.y + layout.messages_area.height <= 24,
            "Status area should not exceed terminal height");

    // Should not overlap with other areas
    let pet_bounds = (layout.pet_display.x, layout.pet_display.y,
                     layout.pet_display.x + layout.pet_display.width,
                     layout.pet_display.y + layout.pet_display.height);
    let status_bounds = (layout.messages_area.x, layout.messages_area.y,
                        layout.messages_area.x + layout.messages_area.width,
                        layout.messages_area.y + layout.messages_area.height);

    // Simple overlap check: areas don't overlap if one is completely to the left, right, above, or below the other
    let no_overlap = status_bounds.2 <= pet_bounds.0 || // status area right edge <= pet left edge
                     status_bounds.0 >= pet_bounds.2 || // status area left edge >= pet right edge
                     status_bounds.3 <= pet_bounds.1 || // status area bottom edge <= pet top edge
                     status_bounds.1 >= pet_bounds.3;   // status area top edge >= pet bottom edge

    assert!(no_overlap, "Status area should not overlap with pet display area");
}

#[test]
fn test_task_60_status_area_multiple_message_types() {
    // Test that the status area can handle different types of messages

    let layout = UiLayout::new(Rect::new(0, 0, 100, 35));

    // Should have adequate dimensions for various message types
    assert!(layout.messages_area.width >= 30, "Status area should accommodate action result messages");
    assert!(layout.messages_area.height >= 3, "Status area should handle multiple lines of different message types");

    // Test with different terminal sizes to ensure consistency
    let small_layout = UiLayout::new(Rect::new(0, 0, 60, 20));
    assert!(small_layout.messages_area.width > 0, "Status area should work in small terminals");
    assert!(small_layout.messages_area.height > 0, "Status area should maintain functionality in small terminals");

    let large_layout = UiLayout::new(Rect::new(0, 0, 120, 40));
    assert!(large_layout.messages_area.width > small_layout.messages_area.width,
            "Status area should scale with terminal size");
}

#[test]
fn test_task_60_comprehensive_acceptance_criteria() {
    // Comprehensive test of all acceptance criteria for Task 60

    let layout = UiLayout::new(Rect::new(0, 0, 80, 24));

    // 1. Area for displaying action results
    assert!(layout.messages_area.width >= 20, "Should accommodate action result messages");
    assert!(layout.messages_area.height >= 2, "Should allow for action result display");

    // 2. Area for displaying notifications
    assert!(layout.messages_area.width * layout.messages_area.height >= 60,
            "Should provide sufficient space for notification messages");

    // 3. Area for displaying system messages
    assert!(layout.messages_area.x < 80 && layout.messages_area.y < 24,
            "Should be positioned within terminal for system message display");

    // 4. Proper integration with overall UI layout
    assert!(layout.messages_area.y > layout.actions_area.y,
            "Status area should be positioned below actions area");

    // 5. Consistent positioning and sizing
    let layout2 = UiLayout::new(Rect::new(0, 0, 80, 24));
    assert_eq!(layout.messages_area, layout2.messages_area,
               "Status area positioning should be consistent");
}

// Integration test to verify the component works with the overall UI system
#[test]
fn test_task_60_ui_integration() {
    // Test integration with the UI layout system

    let layout = UiLayout::new(Rect::new(0, 0, 80, 24));

    // Verify the status area (messages_area) is properly integrated
    assert!(layout.messages_area.width > 0, "Status area should be allocated space");
    assert!(layout.messages_area.height > 0, "Status area should have allocated height");

    // Should be accessible through the UI layout
    let _ = layout.messages_area; // Should not panic

    // Should maintain consistent behavior with layout validation
    assert!(layout.is_valid(), "Layout with status area should be valid");
}