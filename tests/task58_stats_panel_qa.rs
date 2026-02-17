/// QA tests for Task 58: Create statistics panel component
///
/// These tests validate the acceptance criteria:
/// - Panel showing all pet stats (health, happiness, hunger, energy, cleanliness) with labels

use digipet::{pet::Pet, ui::StatsPanel};
use ratatui::layout::Rect;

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
fn test_task_58_qa_panel_displays_health_stat_with_label() {
    // **Task 58 QA Test**
    // Verify: Panel showing health stat with label

    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(95, 80, 70, 60, 50);

    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Find the health line
    let health_line = lines.iter().find(|line| {
        format!("{:?}", line).contains("Health")
    });

    assert!(health_line.is_some(), "Panel should display Health stat with label");

    let health_content = format!("{:?}", health_line.unwrap());
    assert!(health_content.contains("95"), "Health line should show correct value");

    // Verify in summary format too
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Health: 95"), "Summary should contain Health stat with label and value");
}

#[test]
fn test_task_58_qa_panel_displays_happiness_stat_with_label() {
    // **Task 58 QA Test**
    // Verify: Panel showing happiness stat with label

    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(95, 85, 70, 60, 50);

    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Find the happiness line
    let happiness_line = lines.iter().find(|line| {
        format!("{:?}", line).contains("Happiness")
    });

    assert!(happiness_line.is_some(), "Panel should display Happiness stat with label");

    let happiness_content = format!("{:?}", happiness_line.unwrap());
    assert!(happiness_content.contains("85"), "Happiness line should show correct value");

    // Verify in summary format too
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Happiness: 85"), "Summary should contain Happiness stat with label and value");
}

#[test]
fn test_task_58_qa_panel_displays_hunger_stat_with_label() {
    // **Task 58 QA Test**
    // Verify: Panel showing hunger stat with label

    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(95, 85, 75, 60, 50);

    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Find the hunger line
    let hunger_line = lines.iter().find(|line| {
        format!("{:?}", line).contains("Hunger")
    });

    assert!(hunger_line.is_some(), "Panel should display Hunger stat with label");

    let hunger_content = format!("{:?}", hunger_line.unwrap());
    assert!(hunger_content.contains("75"), "Hunger line should show correct value");

    // Verify in summary format too
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Hunger: 75"), "Summary should contain Hunger stat with label and value");
}

#[test]
fn test_task_58_qa_panel_displays_energy_stat_with_label() {
    // **Task 58 QA Test**
    // Verify: Panel showing energy stat with label

    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(95, 85, 75, 65, 50);

    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Find the energy line
    let energy_line = lines.iter().find(|line| {
        format!("{:?}", line).contains("Energy")
    });

    assert!(energy_line.is_some(), "Panel should display Energy stat with label");

    let energy_content = format!("{:?}", energy_line.unwrap());
    assert!(energy_content.contains("65"), "Energy line should show correct value");

    // Verify in summary format too
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Energy: 65"), "Summary should contain Energy stat with label and value");
}

#[test]
fn test_task_58_qa_panel_displays_cleanliness_stat_with_label() {
    // **Task 58 QA Test**
    // Verify: Panel showing cleanliness stat with label

    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(95, 85, 75, 65, 55);

    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Find the cleanliness line
    let cleanliness_line = lines.iter().find(|line| {
        format!("{:?}", line).contains("Cleanliness")
    });

    assert!(cleanliness_line.is_some(), "Panel should display Cleanliness stat with label");

    let cleanliness_content = format!("{:?}", cleanliness_line.unwrap());
    assert!(cleanliness_content.contains("55"), "Cleanliness line should show correct value");

    // Verify in summary format too
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Cleanliness: 55"), "Summary should contain Cleanliness stat with label and value");
}

#[test]
fn test_task_58_qa_panel_displays_all_five_stats_simultaneously() {
    // **Task 58 QA Test**
    // Verify: Panel showing ALL pet stats with labels

    let area = Rect::new(0, 0, 30, 15);
    let panel = StatsPanel::new(area);
    let pet = create_test_pet_with_stats(100, 90, 80, 70, 60);

    // Test formatted text display
    let formatted_text = panel.format_stats_text(&pet);
    let lines = formatted_text.lines;

    // Should have exactly 5 lines for the 5 stats
    assert_eq!(lines.len(), 5, "Panel should display exactly 5 stats");

    // Convert all lines to searchable text
    let all_text = lines.iter()
        .map(|line| format!("{:?}", line))
        .collect::<Vec<String>>()
        .join(" ");

    // Verify all required stats are present with labels
    assert!(all_text.contains("Health"), "Panel should display Health with label");
    assert!(all_text.contains("Happiness"), "Panel should display Happiness with label");
    assert!(all_text.contains("Hunger"), "Panel should display Hunger with label");
    assert!(all_text.contains("Energy"), "Panel should display Energy with label");
    assert!(all_text.contains("Cleanliness"), "Panel should display Cleanliness with label");

    // Verify all values are present
    assert!(all_text.contains("100"), "Panel should display health value");
    assert!(all_text.contains("90"), "Panel should display happiness value");
    assert!(all_text.contains("80"), "Panel should display hunger value");
    assert!(all_text.contains("70"), "Panel should display energy value");
    assert!(all_text.contains("60"), "Panel should display cleanliness value");

    // Test summary format as well
    let summary = panel.get_stats_summary(&pet);
    assert!(summary.contains("Health: 100"), "Summary should contain Health");
    assert!(summary.contains("Happiness: 90"), "Summary should contain Happiness");
    assert!(summary.contains("Hunger: 80"), "Summary should contain Hunger");
    assert!(summary.contains("Energy: 70"), "Summary should contain Energy");
    assert!(summary.contains("Cleanliness: 60"), "Summary should contain Cleanliness");
}

#[test]
fn test_task_58_qa_stats_panel_component_comprehensive_acceptance_criteria() {
    // **Task 58 Comprehensive QA Test**
    // Verify complete acceptance criteria: "Panel showing all pet stats (health, happiness, hunger, energy, cleanliness) with labels"

    let area = Rect::new(0, 0, 35, 20);
    let panel = StatsPanel::new(area);

    // Test with various pet stat configurations
    let test_cases = vec![
        (100, 100, 100, 100, 100), // All maximum
        (0, 10, 20, 30, 40),       // Low values with edge case
        (50, 50, 50, 50, 50),      // All medium
        (75, 25, 90, 15, 65),      // Mixed realistic values
    ];

    for (h, hap, hun, e, c) in test_cases {
        let pet = create_test_pet_with_stats(h, hap, hun, e, c);

        // Test that panel can handle all stat configurations
        assert!(panel.can_display_all_stats(),
                "Panel should be able to display all stats for values ({}, {}, {}, {}, {})",
                h, hap, hun, e, c);

        // Test formatted display
        let formatted = panel.format_stats_text(&pet);
        assert_eq!(formatted.lines.len(), 5,
                   "Panel should always display exactly 5 stats for values ({}, {}, {}, {}, {})",
                   h, hap, hun, e, c);

        // Test summary contains all stats with correct values
        let summary = panel.get_stats_summary(&pet);
        assert!(summary.contains(&format!("Health: {}", h)),
                "Summary should contain correct Health value {} for test case ({}, {}, {}, {}, {})",
                h, h, hap, hun, e, c);
        assert!(summary.contains(&format!("Happiness: {}", hap)),
                "Summary should contain correct Happiness value {} for test case ({}, {}, {}, {}, {})",
                hap, h, hap, hun, e, c);
        assert!(summary.contains(&format!("Hunger: {}", hun)),
                "Summary should contain correct Hunger value {} for test case ({}, {}, {}, {}, {})",
                hun, h, hap, hun, e, c);
        assert!(summary.contains(&format!("Energy: {}", e)),
                "Summary should contain correct Energy value {} for test case ({}, {}, {}, {}, {})",
                e, h, hap, hun, e, c);
        assert!(summary.contains(&format!("Cleanliness: {}", c)),
                "Summary should contain correct Cleanliness value {} for test case ({}, {}, {}, {}, {})",
                c, h, hap, hun, e, c);

        // Verify each stat has its label in the formatted text
        let formatted_text = format!("{:?}", formatted);
        assert!(formatted_text.contains("Health"), "Formatted text should contain Health label");
        assert!(formatted_text.contains("Happiness"), "Formatted text should contain Happiness label");
        assert!(formatted_text.contains("Hunger"), "Formatted text should contain Hunger label");
        assert!(formatted_text.contains("Energy"), "Formatted text should contain Energy label");
        assert!(formatted_text.contains("Cleanliness"), "Formatted text should contain Cleanliness label");
    }

    // Test different panel configurations
    let borderless_panel = StatsPanel::without_borders(area);
    let titled_panel = StatsPanel::new(area).with_title("Pet Statistics");
    let progress_panel = StatsPanel::new(area).with_progress_bars();

    let test_pet = create_test_pet_with_stats(88, 77, 66, 55, 44);

    for (name, test_panel) in [
        ("borderless", borderless_panel),
        ("titled", titled_panel),
        ("progress", progress_panel)
    ] {
        assert!(test_panel.can_display_all_stats(),
                "{} panel configuration should support all stats", name);

        let summary = test_panel.get_stats_summary(&test_pet);
        assert!(summary.contains("Health: 88") && summary.contains("Happiness: 77") &&
                summary.contains("Hunger: 66") && summary.contains("Energy: 55") &&
                summary.contains("Cleanliness: 44"),
                "{} panel should provide correct stats summary", name);
    }
}

#[test]
fn test_task_58_qa_stats_panel_file_structure_validation() {
    // **Task 58 QA Test**
    // Verify: Files: src/ui/stats_panel.rs

    // This test validates that the stats panel component exists and is properly structured
    let area = Rect::new(0, 0, 25, 10);
    let panel = StatsPanel::new(area);

    // Basic functionality should work
    assert_eq!(panel.get_area(), area, "StatsPanel should be properly instantiated");

    // Component should provide the required functionality
    let pet = create_test_pet_with_stats(80, 70, 60, 50, 40);

    // Core functionality tests
    assert!(panel.can_display_all_stats(), "StatsPanel should support all stats display");

    let summary = panel.get_stats_summary(&pet);
    assert!(!summary.is_empty(), "StatsPanel should provide stats summary");

    let formatted = panel.format_stats_text(&pet);
    assert_eq!(formatted.lines.len(), 5, "StatsPanel should format exactly 5 stats");

    // Configuration options should work
    let configured_panel = StatsPanel::new(area)
        .with_title("Custom Stats")
        .with_progress_bars();

    assert_eq!(configured_panel.get_area(), area, "Configured panel should work correctly");
}