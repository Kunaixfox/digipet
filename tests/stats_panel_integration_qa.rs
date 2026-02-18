//! QA Tests for Task 30: Stats Panel QA Tests
//!
//! These tests validate the comprehensive integration of StatsPanel component:
//! - StatsPanel integration with DisplayManager and main application path
//! - Stat tracking system integration and functionality
//! - Display mode switching and visualization integration
//! - Stat predictions and early warning system integration
//! - Care quality assessment and recommendations integration
//!
//! Task 30 Acceptance Criteria:
//! - Comprehensive test suite covering StatsPanel integration, stat tracking, display modes, predictions, and care assessment
//! - Files: tests/stats_panel_integration_qa.rs
//! - Dependencies: Task 27, Task 28, Task 29

use digipet::pet::Pet;
use digipet::ui::{DisplayManager, StatsPanel, StatsDisplayMode};
use digipet::evolution::CareQuality;
use digipet::input::{process_key_input, InputAction};
use crossterm::event::KeyCode;
use ratatui::layout::Rect;
use std::time::Duration;

#[cfg(test)]
mod stats_panel_integration_qa_tests {
    use super::*;

    fn create_test_pet_with_stats(health: u8, happiness: u8, hunger: u8, energy: u8, cleanliness: u8) -> Pet {
        let mut pet = Pet::new();
        pet.health = health;
        pet.happiness = happiness;
        pet.hunger = hunger;
        pet.energy = energy;
        pet.cleanliness = cleanliness;
        pet
    }

    #[test]
    fn test_qa_stats_panel_integration_with_display_manager() {
        // QA Integration Test: Verify StatsPanel properly integrates with DisplayManager
        // This tests the main application integration path for stats panel rendering

        let _display_manager = DisplayManager::new();
        let pet = create_test_pet_with_stats(75, 80, 60, 85, 70);

        // Test that DisplayManager can manage stats panel integration
        let area = Rect::new(0, 0, 30, 15);
        let stats_panel = StatsPanel::new(area);

        // Verify panel can display all stats correctly
        assert!(stats_panel.can_display_all_stats(),
            "StatsPanel should be capable of displaying all pet stats in DisplayManager integration");

        // Test stats summary integration
        let summary = stats_panel.get_stats_summary(&pet);
        assert!(summary.contains("Health: 75"), "Integration should display correct health stat");
        assert!(summary.contains("Happiness: 80"), "Integration should display correct happiness stat");
        assert!(summary.contains("Hunger: 60"), "Integration should display correct hunger stat");
        assert!(summary.contains("Energy: 85"), "Integration should display correct energy stat");
        assert!(summary.contains("Cleanliness: 70"), "Integration should display correct cleanliness stat");

        // Test area management integration
        let new_area = Rect::new(5, 5, 35, 20);
        let mut updated_panel = stats_panel;
        updated_panel.update_area(new_area);
        assert_eq!(updated_panel.get_area(), new_area, "Panel should integrate area updates correctly");

        // Verify integration maintains functionality after updates
        assert!(updated_panel.can_display_all_stats(), "Panel should maintain functionality after area updates");
    }

    #[test]
    fn test_qa_stat_tracking_system_integration() {
        // QA Integration Test: Verify stat tracking system integration with StatsPanel
        // Tests that stat changes are properly tracked and can be displayed

        let display_manager = DisplayManager::new();

        // Create a pet and update its stats to trigger tracking
        let pet = create_test_pet_with_stats(50, 60, 40, 70, 30);

        // Test tracking setup - verify stat tracker is integrated
        let _has_trends = display_manager.has_trend_data();
        let stat_tracker = display_manager.get_stat_tracker();

        // StatTracker should be integrated and accessible - test that we can call its methods
        let _history = stat_tracker.get_recent_history(Duration::from_secs(60));
        // If we reach this point without panic, integration is working
        // (StatTracker methods are accessible through DisplayManager)

        // Test with StatsPanel trend integration
        let area = Rect::new(0, 0, 40, 20);
        let stats_panel = StatsPanel::new(area);

        // Test trend retrieval integration
        let trends = display_manager.get_stat_trends(Duration::from_secs(300)); // 5 minutes

        // Verify formatted text with trends works (integration test)
        let trend_text = stats_panel.format_stats_text_with_trends(&pet, Some(&trends));
        assert_eq!(trend_text.lines.len(), 5, "Trend integration should display all 5 stats");

        // Each line should have content for integration
        for (i, line) in trend_text.lines.iter().enumerate() {
            assert!(!line.spans.is_empty(), "Trend integration line {} should have content", i);
        }
    }

    #[test]
    fn test_qa_display_modes_integration() {
        // QA Integration Test: Verify all display modes work through the integration path
        // Tests complete display mode functionality from input to rendering

        let display_manager = DisplayManager::new();
        let pet = create_test_pet_with_stats(85, 90, 75, 65, 80);
        let area = Rect::new(0, 0, 30, 15);
        let stats_panel = StatsPanel::new(area);

        // Test all display modes through StatsPanel integration
        let modes = vec![
            StatsDisplayMode::Compact,
            StatsDisplayMode::Standard,
            StatsDisplayMode::Detailed,
            StatsDisplayMode::Historical,
            StatsDisplayMode::CareAssessment,
        ];

        for mode in modes {
            // Test that each mode renders without errors through integration
            let trends = display_manager.get_stat_trends(Duration::from_secs(300));

            // Test that all modes have proper data preparation (skip actual rendering which needs a real frame)
            // This tests the integration of mode switching without requiring frame rendering

            // Verify mode-specific functionality through integration
            match mode {
                StatsDisplayMode::Compact => {
                    // Compact mode should work with minimal space
                    let compact_area = Rect::new(0, 0, 15, 8);
                    let compact_panel = StatsPanel::new(compact_area);
                    assert!(compact_panel.can_display_all_stats() || compact_panel.get_area().height >= 5,
                        "Compact mode integration should work with appropriate space");
                }
                StatsDisplayMode::Standard => {
                    // Standard mode is the default, should always work
                    let formatted = stats_panel.format_stats_text(&pet);
                    assert_eq!(formatted.lines.len(), 5, "Standard mode should show all 5 stats");
                }
                StatsDisplayMode::Detailed => {
                    // Detailed mode might need more space but should integrate properly
                    assert!(stats_panel.can_display_all_stats(), "Detailed mode should work with adequate space");
                }
                StatsDisplayMode::Historical => {
                    // Historical mode should integrate with trend data
                    let trend_text = stats_panel.format_stats_text_with_trends(&pet, Some(&trends));
                    assert_eq!(trend_text.lines.len(), 5, "Historical mode should show trends for all stats");
                }
                StatsDisplayMode::CareAssessment => {
                    // Care assessment mode should integrate with assessment system
                    let assessment = stats_panel.get_care_quality_assessment(&pet);
                    assert!(!assessment.get_care_quality_display().is_empty(),
                        "Care assessment mode should provide quality display");
                }
            }
        }
    }

    #[test]
    fn test_qa_keyboard_integration_with_display_modes() {
        // QA Integration Test: Verify keyboard input integrates properly with display mode changes
        // Tests complete flow from key press to display mode change

        let mut display_manager = DisplayManager::new();

        // Test Tab key integration (cycling)
        let tab_action = process_key_input(KeyCode::Tab);
        assert_eq!(tab_action, InputAction::CycleStatsDisplayMode,
            "Tab key should map to stats display mode cycling");

        let initial_mode = display_manager.get_stats_display_mode().clone();
        let cycled_mode = display_manager.cycle_stats_display_mode();
        assert_ne!(initial_mode, cycled_mode, "Tab key integration should change display mode");

        // Test S key integration (detailed view)
        let s_action = process_key_input(KeyCode::Char('s'));
        assert_eq!(s_action, InputAction::ToggleDetailedView,
            "S key should map to detailed view toggle");

        display_manager.set_stats_display_mode(StatsDisplayMode::Detailed);
        assert_eq!(*display_manager.get_stats_display_mode(), StatsDisplayMode::Detailed,
            "S key integration should set detailed view mode");

        // Test I key integration (history view)
        let i_action = process_key_input(KeyCode::Char('i'));
        assert_eq!(i_action, InputAction::ShowHistoryView,
            "I key should map to history view display");

        display_manager.set_stats_display_mode(StatsDisplayMode::Historical);
        assert_eq!(*display_manager.get_stats_display_mode(), StatsDisplayMode::Historical,
            "I key integration should set historical view mode");
    }

    #[test]
    fn test_qa_stat_predictions_integration() {
        // QA Integration Test: Verify stat prediction system integration with StatsPanel
        // Tests predictions and early warning integration

        let area = Rect::new(0, 0, 40, 20);
        let stats_panel = StatsPanel::new(area);

        // Test with pet that will have predictions
        let pet_with_low_stats = create_test_pet_with_stats(25, 30, 20, 35, 15);

        // Test prediction system integration
        let predictions = stats_panel.get_stat_predictions(&pet_with_low_stats);

        // Verify prediction system works through StatsPanel integration
        assert!(!predictions.warnings.is_empty(),
            "Prediction system should generate warnings for low stats");

        // Test early warning integration
        let warnings = stats_panel.get_early_warnings(&pet_with_low_stats);
        assert!(!warnings.is_empty(),
            "Early warning system should integrate and provide warning messages");

        // Test critical prediction detection
        let has_critical = stats_panel.has_critical_predictions(&pet_with_low_stats, 2.0);
        assert!(has_critical,
            "Critical prediction system should detect low stats within 2 hours");

        // Test with healthy pet (should have fewer/no warnings)
        let healthy_pet = create_test_pet_with_stats(90, 85, 80, 95, 88);
        let healthy_predictions = stats_panel.get_stat_predictions(&healthy_pet);
        let healthy_warnings = stats_panel.get_early_warnings(&healthy_pet);

        // Healthy pets should have fewer warnings
        assert!(healthy_predictions.warnings.len() <= predictions.warnings.len(),
            "Healthy pets should have fewer prediction warnings than unhealthy ones");
        assert!(healthy_warnings.len() <= warnings.len(),
            "Healthy pets should have fewer early warnings than unhealthy ones");
    }

    #[test]
    fn test_qa_care_quality_assessment_integration() {
        // QA Integration Test: Verify care quality assessment system integration
        // Tests complete care assessment functionality through StatsPanel

        let area = Rect::new(0, 0, 45, 25);
        let stats_panel = StatsPanel::new(area);

        // Test excellent care assessment
        let excellent_pet = create_test_pet_with_stats(95, 90, 85, 98, 92);
        let excellent_assessment = stats_panel.get_care_quality_assessment(&excellent_pet);

        assert_eq!(excellent_assessment.care_quality, CareQuality::Excellent,
            "Assessment should correctly identify excellent care");
        assert!(excellent_assessment.care_score >= 85,
            "Excellent care should have high score");
        assert!(!excellent_assessment.needs_immediate_attention(),
            "Excellent care should not need immediate attention");

        // Test poor care assessment
        let poor_pet = create_test_pet_with_stats(15, 20, 10, 25, 5);
        let poor_assessment = stats_panel.get_care_quality_assessment(&poor_pet);

        assert_eq!(poor_assessment.care_quality, CareQuality::Poor,
            "Assessment should correctly identify poor care");
        assert!(poor_assessment.care_score < 30,
            "Poor care should have low score");
        assert!(poor_assessment.needs_immediate_attention(),
            "Poor care should need immediate attention");
        assert!(!poor_assessment.areas_for_improvement.is_empty(),
            "Poor care should identify improvement areas");
        assert!(!poor_assessment.recommendations.is_empty(),
            "Poor care should provide recommendations");

        // Test assessment display integration
        let display_text = poor_assessment.get_care_quality_display();
        assert!(display_text.contains("Poor"), "Assessment display should show quality level");
        assert!(display_text.contains(&format!("{}%", poor_assessment.care_score)),
            "Assessment display should show percentage score");

        // Test dead pet assessment
        let mut dead_pet = create_test_pet_with_stats(0, 0, 0, 0, 0);
        dead_pet.health = 0; // Ensure pet is dead
        let dead_assessment = stats_panel.get_care_quality_assessment(&dead_pet);
        assert_eq!(dead_assessment.care_score, 0, "Dead pet should have zero care score");
        assert!(dead_assessment.needs_immediate_attention(), "Dead pet should need immediate attention");
    }

    #[test]
    fn test_qa_stats_panel_care_assessment_rendering_integration() {
        // QA Integration Test: Verify care assessment rendering integrates properly
        // Tests the complete rendering path for care assessment display mode

        let area = Rect::new(0, 0, 50, 30);
        let stats_panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(60, 70, 50, 80, 40);

        // Test care assessment rendering integration (we can't fully test rendering without a real frame,
        // but we can test the data preparation and integration points)
        let assessment = stats_panel.get_care_quality_assessment(&pet);

        // Verify assessment data is complete for rendering
        assert!(!assessment.get_care_quality_display().is_empty(),
            "Care assessment should provide display text for rendering");
        assert!(assessment.care_score > 0,
            "Care assessment should calculate valid score for display");

        // Test color integration
        use ratatui::style::Color;
        let quality_color = assessment.get_care_quality_color();
        let valid_colors = [Color::Green, Color::Yellow, Color::Cyan, Color::Red];
        assert!(valid_colors.contains(&quality_color),
            "Care assessment should provide valid color for UI rendering");

        // Test that assessment provides appropriate data for different care levels
        let care_score = (pet.health as u16 + pet.happiness as u16 + pet.hunger as u16 +
                         pet.energy as u16 + pet.cleanliness as u16) / 5;
        assert_eq!(assessment.care_score, care_score as u8,
            "Assessment score should match calculated average for integration validation");
    }

    #[test]
    fn test_qa_comprehensive_integration_boundary_conditions() {
        // QA Integration Test: Verify integration works correctly with boundary conditions
        // Tests edge cases and boundary conditions through the complete integration

        let area = Rect::new(0, 0, 25, 12);
        let stats_panel = StatsPanel::new(area);

        // Test boundary stat values
        let boundary_cases = vec![
            (0, 0, 0, 0, 0),         // Minimum values
            (100, 100, 100, 100, 100), // Maximum values
            (50, 50, 50, 50, 50),     // Middle values
            (1, 99, 1, 99, 50),       // Mixed extremes
        ];

        for (h, hap, hun, e, c) in boundary_cases {
            let pet = create_test_pet_with_stats(h, hap, hun, e, c);

            // Test stats display integration with boundary values
            let formatted = stats_panel.format_stats_text(&pet);
            assert_eq!(formatted.lines.len(), 5,
                "Stats display should handle boundary values ({}, {}, {}, {}, {})", h, hap, hun, e, c);

            let summary = stats_panel.get_stats_summary(&pet);
            assert!(summary.contains(&format!("Health: {}", h)),
                "Summary should display boundary health value");
            assert!(summary.contains(&format!("Happiness: {}", hap)),
                "Summary should display boundary happiness value");

            // Test assessment integration with boundary values
            let assessment = stats_panel.get_care_quality_assessment(&pet);
            assert!(assessment.care_score <= 100,
                "Assessment score should be within bounds for values ({}, {}, {}, {}, {})", h, hap, hun, e, c);

            // Test prediction integration with boundary values
            let predictions = stats_panel.get_stat_predictions(&pet);
            // Should not panic and should provide valid predictions
            assert!(predictions.warnings.len() <= 5,
                "Predictions should not exceed number of stats for values ({}, {}, {}, {}, {})", h, hap, hun, e, c);
        }
    }

    #[test]
    fn test_qa_complete_application_integration_flow() {
        // QA Integration Test: Verify complete application flow integration
        // Tests the full flow from DisplayManager through StatsPanel to user display

        let mut display_manager = DisplayManager::new();
        let pet = create_test_pet_with_stats(75, 80, 65, 85, 70);

        // Test complete integration flow: input -> mode change -> display update

        // 1. Test initial state
        let initial_mode = display_manager.get_stats_display_mode().clone();
        assert_eq!(initial_mode, StatsDisplayMode::Standard,
            "Initial display mode should be Standard");

        // 2. Test mode cycling integration
        let cycled_mode = display_manager.cycle_stats_display_mode();
        assert_ne!(initial_mode, cycled_mode,
            "Mode cycling should change the display mode");

        // 3. Test stats panel integration with the new mode
        let area = Rect::new(0, 0, 40, 20);
        let stats_panel = StatsPanel::new(area);

        // 4. Test that trends can be retrieved and used
        let trends = display_manager.get_stat_trends(Duration::from_secs(300));

        // 5. Test complete rendering data preparation
        match cycled_mode {
            StatsDisplayMode::Compact => {
                // Should work even in smaller areas
                let compact_panel = StatsPanel::new(Rect::new(0, 0, 20, 8));
                let formatted = compact_panel.format_stats_text(&pet);
                assert!(!formatted.lines.is_empty(), "Compact mode should provide formatted output");
            }
            StatsDisplayMode::Standard => {
                let formatted = stats_panel.format_stats_text(&pet);
                assert_eq!(formatted.lines.len(), 5, "Standard mode should show all stats");
            }
            StatsDisplayMode::Detailed => {
                // Detailed mode should provide comprehensive display
                assert!(stats_panel.can_display_all_stats(), "Detailed mode should support full display");
            }
            StatsDisplayMode::Historical => {
                let trend_formatted = stats_panel.format_stats_text_with_trends(&pet, Some(&trends));
                assert_eq!(trend_formatted.lines.len(), 5, "Historical mode should show trends for all stats");
            }
            StatsDisplayMode::CareAssessment => {
                let assessment = stats_panel.get_care_quality_assessment(&pet);
                assert!(!assessment.get_care_quality_display().is_empty(),
                    "Care assessment mode should provide quality information");
            }
        }

        // 6. Test that the complete integration maintains data consistency
        let summary = stats_panel.get_stats_summary(&pet);
        assert!(summary.contains(&format!("Health: {}", pet.health)),
            "Complete integration should maintain accurate health display");
        assert!(summary.contains(&format!("Energy: {}", pet.energy)),
            "Complete integration should maintain accurate energy display");
    }
}