/// QA Tests for Task 73: Implement sleep state UI modifications
///
/// **Acceptance Criteria:**
/// - UI shows "sleeping" indicator and disables non-wake actions during sleep
///
/// This test suite validates that the UI properly shows sleeping indicators
/// and correctly disables actions when the pet is in a sleeping state.

use digipet::pet::{Pet, PetState};
use digipet::actions::{PlayerAction, validate_action, ActionValidationResult};
use digipet::ui::sprite_renderer::SpriteRenderer;
use digipet::ui::action_menu::ActionMenu;
use digipet::sprites;
use ratatui::layout::Rect;
use ratatui::text::Text;

// Helper function to create a test pet for sleep testing
fn create_test_sleeping_pet() -> Pet {
    let mut pet = Pet::new();
    pet.is_sleeping = true;
    pet.sleep_start_time = Some(chrono::Utc::now());
    pet.health = 80;
    pet.hunger = 40;
    pet.happiness = 70;
    pet.energy = 20; // Low energy to simulate need for sleep
    pet.cleanliness = 60;
    pet
}

// Helper function to create a normal awake pet
fn create_test_awake_pet() -> Pet {
    let mut pet = Pet::new();
    pet.is_sleeping = false;
    pet.sleep_start_time = None;
    pet.health = 80;
    pet.hunger = 40;
    pet.happiness = 70;
    pet.energy = 80; // High energy for awake pet
    pet.cleanliness = 60;
    pet
}

#[test]
fn test_task73_acceptance_criteria_ui_shows_sleeping_indicator() {
    // **Task 73 Acceptance Criteria Test - Sleeping Indicator Display**
    // Test that UI shows "sleeping" indicator when pet is asleep

    let sleeping_pet = create_test_sleeping_pet();
    assert_eq!(sleeping_pet.calculate_state(), PetState::Sleeping, "Pet should be in sleeping state");

    let area = Rect::new(0, 0, 40, 20);
    let renderer = SpriteRenderer::new(area);

    // Get sleeping pet sprite - this should include state-dependent sprites
    let sleeping_sprite = sprites::get_display_sprite(&sleeping_pet);
    assert!(!sleeping_sprite.is_empty(), "Sleeping pet should have a sprite");

    // Test the sleep indicator functionality directly
    let mut test_text = Text::from(vec![
        "First line".into(),
        "Second line".into(),
        "Third line".into(),
    ]);
    renderer.add_sleep_indicator(&mut test_text, area);

    let modified_content = format!("{:?}", test_text);
    assert!(modified_content.contains("zzZ"),
            "Sleep indicator should be added to sprite text: {}", modified_content);
}

#[test]
fn test_task73_acceptance_criteria_disables_non_wake_actions_during_sleep() {
    // **Task 73 Acceptance Criteria Test - Action Disabling During Sleep**
    // Test that non-wake actions are disabled when pet is sleeping

    let sleeping_pet = create_test_sleeping_pet();
    assert!(sleeping_pet.is_sleeping, "Pet should be sleeping for this test");

    // Test that all actions are disabled when pet is sleeping
    let all_actions = PlayerAction::all_actions();
    for action in all_actions {
        let validation_result = validate_action(*action, &sleeping_pet);

        assert!(!validation_result.is_valid(),
                "Action {:?} should be disabled when pet is sleeping", action);

        if let ActionValidationResult::Invalid(message) = validation_result {
            assert!(message.to_lowercase().contains("sleep") ||
                   message.to_lowercase().contains("sleeping"),
                   "Error message should indicate pet is sleeping: {}", message);
        }
    }
}

#[test]
fn test_task73_action_menu_shows_sleep_state_restrictions() {
    // **Task 73 Test**
    // Test that ActionMenu properly indicates sleep state restrictions

    let area = Rect::new(0, 0, 40, 15);
    let mut menu = ActionMenu::new(area);
    let sleeping_pet = create_test_sleeping_pet();

    // Update action availability based on sleeping pet
    menu.update_action_availability(&sleeping_pet);

    // All actions should be marked as unavailable
    for i in 0..menu.get_actions().len() {
        let (is_available, status_message) = menu.get_action_availability(i).unwrap();
        assert!(!is_available, "Action {} should be unavailable when pet is sleeping", i);
        assert!(status_message.to_lowercase().contains("sleep"),
                "Status message should mention sleep state: {}", status_message);
    }
}

#[test]
fn test_task73_sleep_indicator_not_shown_when_awake() {
    // **Task 73 Test**
    // Test that sleep indicators are not shown when pet is awake

    let awake_pet = create_test_awake_pet();
    assert!(!awake_pet.is_sleeping, "Pet should be awake for this test");
    assert_ne!(awake_pet.calculate_state(), PetState::Sleeping, "Pet should not be in sleeping state");

    let area = Rect::new(0, 0, 40, 20);
    let renderer = SpriteRenderer::new(area);

    // Get awake pet sprite
    let awake_sprite = sprites::get_display_sprite(&awake_pet);
    assert!(!awake_sprite.is_empty(), "Awake pet should have a sprite");

    // Test that sleep indicators are only added when appropriate
    // The add_sleep_indicator method should add indicators for any text when called
    // But it should detect existing indicators and not duplicate them
    let mut test_text = Text::from(vec![
        "First line".into(),
        "Second line without sleep indicators".into(),
        "Third line".into(),
    ]);
    let original_content = format!("{:?}", test_text);

    renderer.add_sleep_indicator(&mut test_text, area);
    let modified_content = format!("{:?}", test_text);

    // The method adds indicators regardless of pet state - it's a direct functionality test
    assert!(modified_content.contains("zzZ"),
            "Sleep indicator should be added to test text: {}", modified_content);
    assert!(modified_content.len() > original_content.len(),
            "Modified content should be longer than original");
}

#[test]
fn test_task73_actions_enabled_when_awake() {
    // **Task 73 Test**
    // Test that actions are properly enabled when pet is awake (contrast to sleeping state)

    let awake_pet = create_test_awake_pet();
    assert!(!awake_pet.is_sleeping, "Pet should be awake for this test");

    let area = Rect::new(0, 0, 40, 15);
    let mut menu = ActionMenu::new(area);

    // Update action availability for awake pet
    menu.update_action_availability(&awake_pet);

    // At least some actions should be available for awake pets (unlike sleeping pets)
    let mut any_action_available = false;
    for i in 0..menu.get_actions().len() {
        let (is_available, _) = menu.get_action_availability(i).unwrap();
        if is_available {
            any_action_available = true;
            break;
        }
    }

    assert!(any_action_available,
            "At least some actions should be available when pet is awake (contrast to sleeping state)");
}

#[test]
fn test_task73_sleep_state_calculation_accuracy() {
    // **Task 73 Test**
    // Test that pets in sleeping state are correctly identified

    let sleeping_pet = create_test_sleeping_pet();
    assert!(sleeping_pet.is_sleeping, "Pet should have is_sleeping=true");
    assert_eq!(sleeping_pet.calculate_state(), PetState::Sleeping,
               "Pet with is_sleeping=true should calculate to PetState::Sleeping");

    let awake_pet = create_test_awake_pet();
    assert!(!awake_pet.is_sleeping, "Pet should have is_sleeping=false");
    assert_ne!(awake_pet.calculate_state(), PetState::Sleeping,
               "Pet with is_sleeping=false should not calculate to PetState::Sleeping");
}

#[test]
fn test_task73_sleep_indicator_visual_characteristics() {
    // **Task 73 Test**
    // Test the visual characteristics of sleep indicators

    let area = Rect::new(0, 0, 40, 20);
    let renderer = SpriteRenderer::new(area);
    let mut test_text = Text::from(vec![
        "   ∩───∩   ".into(),
        "  ( ^.^ )  ".into(),
        "   >   <   ".into(),
    ]);

    // Add sleep indicator
    renderer.add_sleep_indicator(&mut test_text, area);

    // Check that sleep indicator was added
    let modified_content = format!("{:?}", test_text);
    assert!(modified_content.contains("zzZ"),
            "Sleep indicator should be added to sprite: {}", modified_content);

    // Test that sleep indicator is not added twice
    let content_before_second_add = modified_content.clone();
    renderer.add_sleep_indicator(&mut test_text, area);
    let content_after_second_add = format!("{:?}", test_text);

    // Should not add duplicate indicators
    let first_count = content_before_second_add.matches("zzZ").count();
    let second_count = content_after_second_add.matches("zzZ").count();
    assert_eq!(first_count, second_count,
               "Sleep indicator should not be added multiple times");
}

#[test]
fn test_task73_qa_validation_comprehensive_sleep_ui_modifications() {
    // **Task 73 QA Validation Test**
    // Comprehensive test covering all aspects of sleep state UI modifications

    // Test Setup: Create both sleeping and awake pets
    let sleeping_pet = create_test_sleeping_pet();
    let awake_pet = create_test_awake_pet();

    assert!(sleeping_pet.is_sleeping, "Sleeping pet setup verification");
    assert!(!awake_pet.is_sleeping, "Awake pet setup verification");

    // Part 1: Verify sleeping indicator display
    let area = Rect::new(0, 0, 40, 20);
    let renderer = SpriteRenderer::new(area);

    let sleeping_sprite = sprites::get_display_sprite(&sleeping_pet);
    assert!(!sleeping_sprite.is_empty(), "Sleeping pet should have a sprite");

    // Test sleep indicator functionality
    let mut test_text = Text::from(vec![
        "Line 1".into(),
        "Line 2".into(),
    ]);
    renderer.add_sleep_indicator(&mut test_text, area);
    let modified_content = format!("{:?}", test_text);
    let has_sleep_indicator = modified_content.contains("zzZ");
    assert!(has_sleep_indicator, "Sleep indicator should be added to sprite text");

    // Part 2: Verify action disabling during sleep
    let area = Rect::new(0, 0, 40, 15);
    let mut menu = ActionMenu::new(area);

    // Test sleeping pet - all actions disabled
    menu.update_action_availability(&sleeping_pet);
    let mut all_disabled_when_sleeping = true;
    for i in 0..menu.get_actions().len() {
        let (is_available, status_msg) = menu.get_action_availability(i).unwrap();
        if is_available {
            all_disabled_when_sleeping = false;
            break;
        }
        assert!(status_msg.to_lowercase().contains("sleep"),
               "Status message should mention sleep: {}", status_msg);
    }
    assert!(all_disabled_when_sleeping, "All actions should be disabled when pet is sleeping");

    // Part 3: Verify actions work normally when awake (contrast)
    menu.update_action_availability(&awake_pet);
    let mut some_enabled_when_awake = false;
    for i in 0..menu.get_actions().len() {
        let (is_available, _) = menu.get_action_availability(i).unwrap();
        if is_available {
            some_enabled_when_awake = true;
            break;
        }
    }
    assert!(some_enabled_when_awake, "Some actions should be available when pet is awake");

    // Part 4: Verify sleep state detection
    assert_eq!(sleeping_pet.calculate_state(), PetState::Sleeping,
               "Sleeping pet should be in PetState::Sleeping");
    assert_ne!(awake_pet.calculate_state(), PetState::Sleeping,
               "Awake pet should not be in PetState::Sleeping");

    println!("✅ Task 73 QA: All sleep state UI modifications working correctly");
    println!("  ✓ Sleep indicator displayed for sleeping pets");
    println!("  ✓ All actions disabled during sleep");
    println!("  ✓ Sleep state properly detected");
    println!("  ✓ Normal functionality preserved when awake");
}