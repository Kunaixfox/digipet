// QA Tests for Task 32: ActionCooldowns Integration
// Verifies that ActionCooldowns is properly integrated into DisplayManager and reachable from main application path

use digipet::actions::{ActionCooldowns, PlayerAction};
use digipet::pet::Pet;
use digipet::ui::display_manager::DisplayManager;
use ratatui::prelude::*;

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
fn test_action_cooldowns_integration_basic_setup() {
    // Test that ActionCooldowns can be integrated into DisplayManager
    let mut display_manager = DisplayManager::new();
    let cooldowns = ActionCooldowns::default();

    // Should be None initially
    assert!(display_manager.get_action_cooldowns().is_none());

    // Set cooldowns and verify integration
    display_manager.set_action_cooldowns(cooldowns);
    assert!(display_manager.get_action_cooldowns().is_some());
}

#[test]
fn test_action_cooldowns_integration_mutable_access() {
    // Test that we can get mutable access to ActionCooldowns through DisplayManager
    let mut display_manager = DisplayManager::new();
    let mut cooldowns = ActionCooldowns::default();

    // Start a cooldown
    cooldowns.update_cooldown(PlayerAction::Feed);
    display_manager.set_action_cooldowns(cooldowns);

    // Verify we can access and check cooldown through DisplayManager
    {
        let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
        assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5)); // Use 5 minute cooldown
    }

    // Test mutable access - we can update cooldowns for other actions
    {
        let cooldowns_mut = display_manager.get_action_cooldowns_mut().unwrap();
        cooldowns_mut.update_cooldown(PlayerAction::Play);
    }

    // Verify both actions now have cooldowns
    let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5));
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Play, 2));
}

#[test]
fn test_action_cooldowns_integration_with_action_menu() {
    // Test that ActionCooldowns integrates with ActionMenu through DisplayManager
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();

    // Put Feed action on cooldown
    cooldowns.update_cooldown(PlayerAction::Feed);
    display_manager.set_action_cooldowns(cooldowns);

    // Update action availability - this should integrate with cooldowns
    display_manager.update_action_availability(&pet);

    // The integration should work without panicking (internal behavior test)
    // ActionMenu should now be aware of cooldown state through the integration
    assert!(display_manager.get_action_cooldowns().is_some());
    assert!(display_manager.get_action_cooldowns().unwrap().is_on_cooldown(PlayerAction::Feed, 5));
}

#[test]
fn test_action_cooldowns_integration_with_needs_update() {
    // Test that ActionCooldowns integration works with the needs_update pipeline
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();

    // Set up cooldowns with some actions on cooldown
    cooldowns.update_cooldown(PlayerAction::Feed);
    cooldowns.update_cooldown(PlayerAction::Play);
    display_manager.set_action_cooldowns(cooldowns);

    // Test the needs_update method which should work with cooldowns
    let _needs_update = display_manager.needs_update(&pet);

    // This should work without panicking and cooldowns should still be accessible
    let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5));
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Play, 2));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Train, 3));
}

#[test]
fn test_action_cooldowns_integration_without_cooldowns() {
    // Test that DisplayManager works correctly when no cooldowns are set
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();

    // Should be None initially
    assert!(display_manager.get_action_cooldowns().is_none());

    // Initialize action menu
    // Test the integration works with the main update pipeline

    // Update availability without cooldowns should work
    display_manager.update_action_availability(&pet);

    // Should still be None
    assert!(display_manager.get_action_cooldowns().is_none());
}

#[test]
fn test_action_cooldowns_integration_fresh_cooldowns() {
    // Test that fresh cooldowns work correctly through the integration
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let cooldowns = ActionCooldowns::default(); // Fresh cooldowns

    display_manager.set_action_cooldowns(cooldowns);

    // Update action availability
    display_manager.update_action_availability(&pet);

    // Fresh cooldowns should have no actions on cooldown
    let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Play, 2));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Train, 3));
}

#[test]
fn test_action_cooldowns_integration_multiple_actions() {
    // Test integration with multiple actions having different cooldown states
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();

    // Set different cooldown states for different actions
    cooldowns.update_cooldown(PlayerAction::Feed);
    cooldowns.update_cooldown(PlayerAction::Train);
    // Leave Play, Clean, Sleep without cooldowns

    display_manager.set_action_cooldowns(cooldowns);
    display_manager.update_action_availability(&pet);

    // Verify the cooldown states are correctly integrated
    let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5));
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Train, 3));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Play, 2));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Clean, 5));
    assert!(!cooldowns_ref.is_on_cooldown(PlayerAction::Sleep, 1));
}

#[test]
fn test_action_cooldowns_integration_main_application_path() {
    // Test that the ActionCooldowns integration works through the main application path
    // This simulates how the main loop would use the DisplayManager with ActionCooldowns
    let mut display_manager = DisplayManager::new();
    let pet = create_test_pet();
    let mut cooldowns = ActionCooldowns::default();

    // Simulate a game action that starts a cooldown
    cooldowns.update_cooldown(PlayerAction::Feed);
    display_manager.set_action_cooldowns(cooldowns);

    // Test main loop methods that would use cooldowns
    let _needs_update = display_manager.needs_update(&pet);
    display_manager.update_action_availability(&pet);

    // Verify the integration persists through main application path
    assert!(display_manager.get_action_cooldowns().is_some());
    assert!(display_manager.get_action_cooldowns().unwrap().is_on_cooldown(PlayerAction::Feed, 5));

    // Test updating cooldowns through the main path
    {
        let cooldowns_mut = display_manager.get_action_cooldowns_mut().unwrap();
        cooldowns_mut.update_cooldown(PlayerAction::Play);
    }

    // Verify the update worked
    let cooldowns_ref = display_manager.get_action_cooldowns().unwrap();
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Feed, 5));
    assert!(cooldowns_ref.is_on_cooldown(PlayerAction::Play, 2));
}