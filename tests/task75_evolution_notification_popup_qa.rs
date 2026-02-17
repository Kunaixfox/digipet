/// QA Tests for Task 75: Evolution notification popup
///
/// These tests validate that the evolution notification popup provides temporary
/// notification display when a pet evolves to a new stage, as specified in the
/// acceptance criteria.

use digipet::ui::evolution_popup::EvolutionPopup;
use digipet::evolution::EvolutionStage;
use ratatui::layout::Rect;
use std::time::Duration;
use std::thread;

/// Test that evolution popup provides temporary notification display when pet evolves
#[test]
fn test_task75_temporary_notification_when_pet_evolves() {
    // Test all evolution stages to ensure comprehensive coverage
    let all_stages = vec![
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    for stage in all_stages {
        let test_area = Rect::new(10, 10, 60, 20);
        let mut popup = EvolutionPopup::new(test_area);

        // Initially popup should not be visible
        assert!(!popup.is_visible(), "Popup should not be visible initially for stage {:?}", stage);

        // Show evolution notification
        popup.show_evolution(stage);

        // Popup should now be visible (temporary display)
        assert!(popup.is_visible(), "Popup should be visible after evolution to {:?}", stage);

        // Verify the correct stage is displayed
        assert_eq!(popup.get_evolved_stage(), stage, "Popup should display the correct stage {:?}", stage);

        // Verify status message is correctly formatted
        let status_message = popup.create_status_message();
        let expected_message = format!("Pet evolved to {:?} stage!", stage);
        assert_eq!(status_message, expected_message, "Status message should be correctly formatted for {:?}", stage);
    }
}

/// Test that evolution popup notification is truly temporary (expires after duration)
#[test]
fn test_task75_notification_is_temporary() {
    let test_area = Rect::new(0, 0, 80, 24);
    let short_duration = Duration::from_millis(50);
    let mut popup = EvolutionPopup::with_duration(test_area, short_duration);

    // Show evolution
    popup.show_evolution(EvolutionStage::Baby);
    assert!(popup.is_visible(), "Popup should be visible immediately after evolution");

    // Wait for duration to expire
    thread::sleep(Duration::from_millis(100));

    // Popup should automatically expire
    assert!(!popup.is_visible(), "Popup should expire after duration passes");
}

/// Test that evolution popup can be manually controlled (shown and hidden)
#[test]
fn test_task75_evolution_popup_manual_control() {
    let mut popup = EvolutionPopup::new(Rect::new(0, 0, 100, 30));

    // Initially hidden
    assert!(!popup.is_visible(), "Popup should be hidden initially");

    // Show evolution
    popup.show_evolution(EvolutionStage::Teen);
    assert!(popup.is_visible(), "Popup should be visible after showing evolution");

    // Can be manually hidden
    popup.hide();
    assert!(!popup.is_visible(), "Popup should be hidden after manual hide");
}

/// Test that evolution popup update mechanism works correctly
#[test]
fn test_task75_evolution_popup_update_mechanism() {
    let short_duration = Duration::from_millis(50);
    let mut popup = EvolutionPopup::with_duration(Rect::new(0, 0, 80, 24), short_duration);

    // Show evolution
    popup.show_evolution(EvolutionStage::Adult);
    assert!(popup.is_visible(), "Popup should be visible after evolution");

    // Update before expiration should keep it visible
    popup.update();
    assert!(popup.is_visible(), "Popup should remain visible before expiration");

    // Wait for expiration
    thread::sleep(Duration::from_millis(100));

    // Update after expiration should hide it
    popup.update();
    assert!(!popup.is_visible(), "Popup should be hidden after expiration and update");
}

/// Comprehensive test covering all Task 75 acceptance criteria
#[test]
fn test_task75_comprehensive_acceptance_criteria() {
    let test_area = Rect::new(5, 5, 70, 20);
    let mut popup = EvolutionPopup::new(test_area);

    // Acceptance: Temporary notification display when pet evolves to new stage

    // 1. Popup provides notification display
    popup.show_evolution(EvolutionStage::Child);
    assert!(popup.is_visible(), "ACCEPTANCE CRITERIA: Popup should provide notification display");

    // 2. Notification occurs when pet evolves to new stage
    let displayed_stage = popup.get_evolved_stage();
    assert_eq!(displayed_stage, EvolutionStage::Child,
              "ACCEPTANCE CRITERIA: Notification should show when pet evolves to new stage");

    // 3. Notification is temporary
    let popup_with_short_duration = EvolutionPopup::with_duration(test_area, Duration::from_millis(30));
    let mut temp_popup = popup_with_short_duration;
    temp_popup.show_evolution(EvolutionStage::Elder);
    assert!(temp_popup.is_visible(), "Temporary notification should be visible initially");

    thread::sleep(Duration::from_millis(50));
    assert!(!temp_popup.is_visible(), "ACCEPTANCE CRITERIA: Notification should be temporary and expire");

    // 4. Integration with UI system (area management, borders, etc.)
    popup.set_area(Rect::new(10, 10, 50, 15));
    assert_eq!(popup.get_area(), Rect::new(10, 10, 50, 15),
              "ACCEPTANCE CRITERIA: Popup should integrate with UI layout system");

    // 5. Status message creation for alternative integration
    let status_msg = popup.create_status_message();
    assert!(!status_msg.is_empty(), "ACCEPTANCE CRITERIA: Popup should provide status message for integration");
    assert!(status_msg.contains("Child stage"), "Status message should contain evolution information");
}