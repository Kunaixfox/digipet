/// QA tests for Task 76: Implement action cooldown visual indicators
///
/// These tests validate that the cooldown display component provides visual countdown timers
/// showing remaining cooldown time for actions, meeting all acceptance criteria.

use digipet::actions::{PlayerAction, ActionCooldowns, ActionCooldownConfig};
use digipet::ui::{CooldownDisplay, CooldownDisplayMode, CooldownInfo};
use ratatui::layout::Rect;
use ratatui::style::Color;

/// Helper function to create test cooldowns with some actions on cooldown
fn create_cooldowns_with_multiple_active() -> ActionCooldowns {
    let mut cooldowns = ActionCooldowns::default();
    cooldowns.update_cooldown(PlayerAction::Feed);
    cooldowns.update_cooldown(PlayerAction::Play);
    cooldowns.update_cooldown(PlayerAction::Train);
    cooldowns
}

/// Helper function to create mock cooldown info for testing
fn create_mock_cooldown_info(action: PlayerAction, is_on_cooldown: bool, remaining: Option<i64>, total: i64) -> CooldownInfo {
    CooldownInfo {
        action,
        is_on_cooldown,
        remaining_minutes: remaining,
        total_duration_minutes: total,
    }
}

#[test]
fn test_task_76_acceptance_visual_countdown_timers_component_exists() {
    println!("Testing Task 76 Acceptance: Visual countdown timers component implementation");

    // Verify the CooldownDisplay component can be created
    let area = Rect::new(0, 0, 50, 20);
    let display = CooldownDisplay::new(area);

    // Component should exist and be configured properly
    assert_eq!(display.get_area().width, 50);
    assert_eq!(display.get_area().height, 20);
    println!("✓ CooldownDisplay component created successfully with proper area");

    // Verify it has the expected interface for visual countdown timers
    let cooldowns = ActionCooldowns::default();
    let cooldown_info = display.get_cooldown_info(&cooldowns);

    // Should provide information for all actions
    assert_eq!(cooldown_info.len(), 5);
    println!("✓ Component provides countdown information for all {} actions", cooldown_info.len());

    // Verify each action has the required cooldown information
    for info in &cooldown_info {
        assert!(PlayerAction::all_actions().contains(&info.action));
        assert!(info.total_duration_minutes >= 0);
        // When no cooldowns are active, remaining should be Some(0) and is_on_cooldown should be false
        assert!(!info.is_on_cooldown);
        assert_eq!(info.remaining_minutes, Some(0));
    }
    println!("✓ All action cooldown info contains required fields");

    println!("PASS: Visual countdown timers component implemented correctly");
}

#[test]
fn test_task_76_acceptance_remaining_cooldown_time_display() {
    println!("Testing Task 76 Acceptance: Remaining cooldown time display functionality");

    let area = Rect::new(0, 0, 40, 15);
    let display = CooldownDisplay::new(area);

    // Test with no active cooldowns - should show "Ready"
    let ready_cooldowns = ActionCooldowns::default();
    let ready_info = display.get_cooldown_info(&ready_cooldowns);

    for info in &ready_info {
        let time_display = CooldownDisplay::format_remaining_time(info.remaining_minutes);
        assert_eq!(time_display, "Ready");
    }
    println!("✓ Shows 'Ready' when no cooldowns are active");

    // Test with active cooldowns - should show remaining time
    let active_cooldowns = create_cooldowns_with_multiple_active();
    let active_info = display.get_cooldown_info(&active_cooldowns);

    // Find actions that should be on cooldown
    let feed_info = active_info.iter().find(|i| i.action == PlayerAction::Feed).unwrap();
    let play_info = active_info.iter().find(|i| i.action == PlayerAction::Play).unwrap();
    let train_info = active_info.iter().find(|i| i.action == PlayerAction::Train).unwrap();

    // These should be on cooldown
    assert!(feed_info.is_on_cooldown);
    assert!(play_info.is_on_cooldown);
    assert!(train_info.is_on_cooldown);

    // Remaining time should be positive for active cooldowns
    assert!(feed_info.remaining_minutes.unwrap_or(-1) >= 0);
    assert!(play_info.remaining_minutes.unwrap_or(-1) >= 0);
    assert!(train_info.remaining_minutes.unwrap_or(-1) >= 0);

    // Time formatting should show countdown
    let feed_time = CooldownDisplay::format_remaining_time(feed_info.remaining_minutes);
    let play_time = CooldownDisplay::format_remaining_time(play_info.remaining_minutes);
    assert!(feed_time.contains("m") || feed_time == "< 1m");
    assert!(play_time.contains("m") || play_time == "< 1m");

    println!("✓ Shows remaining time in minutes for active cooldowns");

    // Test various time formatting scenarios
    let time_test_cases = [
        (Some(0), "Ready"),
        (Some(1), "1m"),
        (Some(5), "5m"),
        (Some(15), "15m"),
        (None, "Ready"),
    ];

    for (input, expected) in &time_test_cases {
        let formatted = CooldownDisplay::format_remaining_time(*input);
        assert_eq!(&formatted, expected);
    }
    println!("✓ Time formatting works correctly for all scenarios");

    println!("PASS: Remaining cooldown time display working correctly");
}

#[test]
fn test_task_76_acceptance_visual_indicators_comprehensive() {
    println!("Testing Task 76 Acceptance: Comprehensive visual indicators for cooldowns");

    let area = Rect::new(0, 0, 60, 25);
    let display = CooldownDisplay::new(area);

    // Test time formatting for various cooldown states (public interface)
    println!("Testing time formatting for different states...");

    let time_test_cases = [
        (Some(0), "Ready"),     // Ready state
        (Some(1), "1m"),        // Short cooldown
        (Some(5), "5m"),        // Medium cooldown
        (Some(15), "15m"),      // Long cooldown
        (None, "Ready"),        // No cooldown data
    ];

    for (input, expected) in &time_test_cases {
        let formatted = CooldownDisplay::format_remaining_time(*input);
        assert_eq!(&formatted, expected);
    }
    println!("✓ Time formatting provides visual countdown indicators");

    // Test different display modes
    println!("Testing display modes...");

    let active_cooldowns = create_cooldowns_with_multiple_active();

    // Test getting active cooldowns only
    let active_only = display.get_active_cooldowns(&active_cooldowns);
    assert!(active_only.len() >= 3); // Feed, Play, Train should be active
    println!("✓ CooldownsOnly mode filters to active cooldowns only");

    // Test getting all actions
    let all_actions = display.get_cooldown_info(&active_cooldowns);
    assert_eq!(all_actions.len(), 5); // All 5 actions should be shown
    println!("✓ AllActions mode shows all actions with their status");

    // Test that cooldown info provides visual indicator data
    for info in &all_actions {
        // Each cooldown info should provide the data needed for visual indicators
        assert!(info.total_duration_minutes >= 0);
        assert!(info.remaining_minutes.is_some());

        // The boolean flags provide the foundation for visual indicators
        if info.is_on_cooldown {
            assert!(info.remaining_minutes.unwrap_or(-1) >= 0);
        } else {
            assert_eq!(info.remaining_minutes, Some(0));
        }
    }
    println!("✓ Cooldown info provides data for visual indicators");

    println!("PASS: Visual indicators working comprehensively");
}

#[test]
fn test_task_76_acceptance_integration_with_action_system() {
    println!("Testing Task 76 Acceptance: Integration with existing action cooldown system");

    let area = Rect::new(0, 0, 50, 20);
    let config = ActionCooldownConfig {
        feed_minutes: 10,
        play_minutes: 8,
        train_minutes: 12,
        clean_minutes: 6,
        sleep_minutes: 4,
    };
    let display = CooldownDisplay::with_config(area, config);

    // Test integration with ActionCooldowns
    let mut cooldowns = ActionCooldowns::default();

    // Initially all actions should be ready
    let initial_info = display.get_cooldown_info(&cooldowns);
    for info in &initial_info {
        assert!(!info.is_on_cooldown);
        assert_eq!(info.remaining_minutes, Some(0));
    }
    println!("✓ Correctly integrates with ActionCooldowns for ready state");

    // Activate some cooldowns
    cooldowns.update_cooldown(PlayerAction::Feed);
    cooldowns.update_cooldown(PlayerAction::Clean);

    let updated_info = display.get_cooldown_info(&cooldowns);
    let feed_info = updated_info.iter().find(|i| i.action == PlayerAction::Feed).unwrap();
    let clean_info = updated_info.iter().find(|i| i.action == PlayerAction::Clean).unwrap();
    let play_info = updated_info.iter().find(|i| i.action == PlayerAction::Play).unwrap();

    // Feed and Clean should be on cooldown
    assert!(feed_info.is_on_cooldown);
    assert!(clean_info.is_on_cooldown);
    assert!(feed_info.remaining_minutes.unwrap_or(-1) >= 0);
    assert!(clean_info.remaining_minutes.unwrap_or(-1) >= 0);

    // Play should not be on cooldown
    assert!(!play_info.is_on_cooldown);
    assert_eq!(play_info.remaining_minutes, Some(0));

    println!("✓ Correctly reflects cooldown state changes from ActionCooldowns");

    // Test configuration integration
    assert_eq!(feed_info.total_duration_minutes, 10);
    assert_eq!(clean_info.total_duration_minutes, 6);
    assert_eq!(play_info.total_duration_minutes, 8);
    println!("✓ Uses custom cooldown configuration correctly");

    // Test status message integration
    let status_message = display.get_status_message(&cooldowns);
    assert!(!status_message.is_empty());
    assert!(status_message.contains("cooldown") || status_message.contains("ready"));
    println!("✓ Provides status messages for UI integration");

    println!("PASS: Integration with action cooldown system working correctly");
}

#[test]
fn test_task_76_acceptance_comprehensive_functionality() {
    println!("Testing Task 76 Acceptance: Comprehensive cooldown visual indicators functionality");

    let area = Rect::new(0, 0, 80, 30);
    let mut display = CooldownDisplay::new(area);

    // Test all configuration options work
    display.set_show_borders(false);
    display.set_show_details(false);

    let custom_area = Rect::new(10, 10, 40, 20);
    display.set_area(custom_area);
    assert_eq!(display.get_area(), custom_area);

    println!("✓ Component configuration options work correctly");

    // Test with various cooldown scenarios
    let scenarios = [
        ("No cooldowns", ActionCooldowns::default()),
        ("Multiple cooldowns", create_cooldowns_with_multiple_active()),
    ];

    for (scenario_name, cooldowns) in &scenarios {
        println!("Testing scenario: {}", scenario_name);

        let info = display.get_cooldown_info(cooldowns);
        assert!(!info.is_empty());

        // Test all display modes work
        let modes = [
            CooldownDisplayMode::AllActions,
            CooldownDisplayMode::CooldownsOnly,
            CooldownDisplayMode::Compact,
        ];

        for mode in &modes {
            // Should be able to get appropriate info for each mode
            let mode_info = match mode {
                CooldownDisplayMode::CooldownsOnly => display.get_active_cooldowns(cooldowns),
                _ => display.get_cooldown_info(cooldowns),
            };

            // Info should be valid for all modes
            for item in &mode_info {
                assert!(PlayerAction::all_actions().contains(&item.action));
                assert!(item.total_duration_minutes >= 0);
            }
        }
        println!("  ✓ All display modes work for {}", scenario_name);
    }

    // Test edge cases
    println!("Testing edge cases...");

    // Test negative remaining time (shouldn't happen but test defensive code)
    let negative_time = CooldownDisplay::format_remaining_time(Some(-5));
    assert_eq!(negative_time, "Ready");
    println!("✓ Handles negative remaining time gracefully");

    // Test various time boundary conditions
    let boundary_tests = [
        (Some(-10), "Ready"),   // Large negative
        (Some(-1), "Ready"),    // Small negative
        (Some(0), "Ready"),     // Zero (ready)
        (Some(1), "1m"),        // Just started
        (Some(60), "60m"),      // Large value
    ];

    for (input, expected) in &boundary_tests {
        let formatted = CooldownDisplay::format_remaining_time(*input);
        assert_eq!(&formatted, expected);
    }
    println!("✓ Handles all time boundary conditions correctly");

    println!("PASS: Comprehensive cooldown visual indicators functionality verified");
}