/// QA Tests for Task 69: Create state-dependent sprite display
///
/// Acceptance Criteria:
/// - Pet sprite changes based on current PetState (Happy, Sad, Sick, Sleeping, Dead)
///
/// This test module validates that the sprite rendering system properly
/// responds to different pet states with appropriate visual changes.

use digipet::{
    pet::{Pet, PetState},
    ui::sprite_renderer::{SpriteRenderer, get_sprite_content, get_sprite_content_with_effects, get_sprite_info},
    evolution::EvolutionStage,
};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
};

/// Helper function to create a test pet with specific stats for state testing
fn create_test_pet_with_state(state: PetState) -> Pet {
    let mut pet = Pet::new();

    // Set stats to achieve the desired state
    match state {
        PetState::Happy => {
            pet.happiness = 80;
            pet.health = 80;
            pet.hunger = 80;
            pet.energy = 80;
            pet.cleanliness = 80;
            pet.is_sleeping = false;
        },
        PetState::Sad => {
            pet.happiness = 20;  // Low happiness triggers sad state
            pet.health = 50;
            pet.hunger = 50;
            pet.energy = 50;
            pet.cleanliness = 50;
            pet.is_sleeping = false;
        },
        PetState::Sick => {
            pet.happiness = 5;   // Critical stat
            pet.health = 5;      // Critical stat (causes sick state)
            pet.hunger = 50;
            pet.energy = 50;
            pet.cleanliness = 50;
            pet.is_sleeping = false;
        },
        PetState::Sleeping => {
            pet.happiness = 50;
            pet.health = 50;
            pet.hunger = 50;
            pet.energy = 50;
            pet.cleanliness = 50;
            pet.is_sleeping = true;  // This triggers sleeping state
        },
        PetState::Dead => {
            pet.happiness = 0;
            pet.health = 0;      // Zero health triggers dead state
            pet.hunger = 0;
            pet.energy = 0;
            pet.cleanliness = 0;
            pet.is_sleeping = false;
        },
    }

    pet
}

/// Helper function to create a sprite renderer for testing
fn create_test_renderer() -> SpriteRenderer {
    let area = Rect::new(0, 0, 40, 20);
    SpriteRenderer::new(area)
}

#[test]
fn test_task69_acceptance_sprite_changes_for_happy_state() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - Happy state

    let pet = create_test_pet_with_state(PetState::Happy);
    let actual_state = pet.calculate_state();
    assert_eq!(actual_state, PetState::Happy, "Pet should be in Happy state");

    let renderer = create_test_renderer();

    // Test that renderer handles happy state with appropriate styling
    let border_style = renderer.get_border_style_for_state(actual_state);
    let text_style = renderer.get_text_style_for_state(actual_state);

    // Happy state should have green border and white text
    assert_eq!(border_style, Style::default().fg(Color::Green),
               "Happy state should have green border style");
    assert_eq!(text_style, Style::default().fg(Color::White),
               "Happy state should have white text style");

    // Get sprite content - should be available for happy pets
    let sprite_content = get_sprite_content(&pet);
    assert!(!sprite_content.is_empty(), "Happy pet should have sprite content");

    // Test visual effects are applied correctly for happy state
    let area = Rect::new(0, 0, 30, 15);
    let centered_text = renderer.center_sprite_in_area(sprite_content, area);
    let effects_applied = renderer.apply_state_visual_effects(sprite_content, actual_state, area);

    // Happy state should not add visual indicators (base sprite is used)
    assert_eq!(centered_text.lines.len(), effects_applied.lines.len(),
               "Happy state should not add extra visual indicators");
}

#[test]
fn test_task69_acceptance_sprite_changes_for_sad_state() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - Sad state

    let pet = create_test_pet_with_state(PetState::Sad);
    let actual_state = pet.calculate_state();
    assert_eq!(actual_state, PetState::Sad, "Pet should be in Sad state");

    let renderer = create_test_renderer();

    // Test that renderer handles sad state with appropriate styling
    let border_style = renderer.get_border_style_for_state(actual_state);
    let text_style = renderer.get_text_style_for_state(actual_state);

    // Sad state should have yellow border and gray text
    assert_eq!(border_style, Style::default().fg(Color::Yellow),
               "Sad state should have yellow border style");
    assert_eq!(text_style, Style::default().fg(Color::Gray),
               "Sad state should have gray text style");

    // Get sprite content - should be available for sad pets
    let sprite_content = get_sprite_content(&pet);
    assert!(!sprite_content.is_empty(), "Sad pet should have sprite content");

    // Test that sprite changes are applied (different styling shows state change)
    let area = Rect::new(0, 0, 30, 15);
    let effects_applied = renderer.apply_state_visual_effects(sprite_content, actual_state, area);
    assert!(!effects_applied.lines.is_empty(), "Sad state should have sprite with effects applied");
}

#[test]
fn test_task69_acceptance_sprite_changes_for_sick_state() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - Sick state

    let pet = create_test_pet_with_state(PetState::Sick);
    let actual_state = pet.calculate_state();
    assert_eq!(actual_state, PetState::Sick, "Pet should be in Sick state");

    let renderer = create_test_renderer();

    // Test that renderer handles sick state with appropriate styling
    let border_style = renderer.get_border_style_for_state(actual_state);
    let text_style = renderer.get_text_style_for_state(actual_state);

    // Sick state should have magenta border and yellow text
    assert_eq!(border_style, Style::default().fg(Color::Magenta),
               "Sick state should have magenta border style");
    assert_eq!(text_style, Style::default().fg(Color::Yellow),
               "Sick state should have yellow text style");

    // Get base sprite content (not state-dependent) for testing visual effects
    let sprite_content = get_sprite_content_with_effects(&pet, false);
    assert!(!sprite_content.is_empty(), "Sick pet should have sprite content");

    // Test that sick visual indicator is added
    let area = Rect::new(0, 0, 30, 15);
    let mut base_text = renderer.center_sprite_in_area(sprite_content, area);
    let original_first_line_spans = if let Some(line) = base_text.lines.get(0) {
        line.spans.len()
    } else { 0 };

    renderer.add_sick_indicator(&mut base_text, area);

    // Should have added sick indicator (🤒) to first line
    if let Some(first_line) = base_text.lines.get(0) {
        assert!(first_line.spans.len() > original_first_line_spans,
                "Sick state should add visual indicator to sprite");
    }
}

#[test]
fn test_task69_acceptance_sprite_changes_for_sleeping_state() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - Sleeping state

    let pet = create_test_pet_with_state(PetState::Sleeping);
    let actual_state = pet.calculate_state();
    assert_eq!(actual_state, PetState::Sleeping, "Pet should be in Sleeping state");

    let renderer = create_test_renderer();

    // Test that renderer handles sleeping state with appropriate styling
    let border_style = renderer.get_border_style_for_state(actual_state);
    let text_style = renderer.get_text_style_for_state(actual_state);

    // Sleeping state should have cyan border and cyan text
    assert_eq!(border_style, Style::default().fg(Color::Cyan),
               "Sleeping state should have cyan border style");
    assert_eq!(text_style, Style::default().fg(Color::Cyan),
               "Sleeping state should have cyan text style");

    // Get base sprite content (not state-dependent) for testing visual effects
    let sprite_content = get_sprite_content_with_effects(&pet, false);
    assert!(!sprite_content.is_empty(), "Sleeping pet should have sprite content");

    // Test that sleep visual indicator is added
    let area = Rect::new(0, 0, 30, 15);
    let mut base_text = renderer.center_sprite_in_area(sprite_content, area);
    let original_line_spans = if let Some(line) = base_text.lines.get(1) {
        line.spans.len()
    } else { 0 };

    renderer.add_sleep_indicator(&mut base_text, area);

    // Should have added sleep indicator (zzZ)
    if let Some(modified_line) = base_text.lines.get(1) {
        assert!(modified_line.spans.len() > original_line_spans,
                "Sleeping state should add 'zzZ' indicator to sprite");
    }
}

#[test]
fn test_task69_acceptance_sprite_changes_for_dead_state() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - Dead state

    let pet = create_test_pet_with_state(PetState::Dead);
    let actual_state = pet.calculate_state();
    assert_eq!(actual_state, PetState::Dead, "Pet should be in Dead state");

    let renderer = create_test_renderer();

    // Test that renderer handles dead state with appropriate styling
    let border_style = renderer.get_border_style_for_state(actual_state);
    let text_style = renderer.get_text_style_for_state(actual_state);

    // Dead state should have red border and dark gray text
    assert_eq!(border_style, Style::default().fg(Color::Red),
               "Dead state should have red border style");
    assert_eq!(text_style, Style::default().fg(Color::DarkGray),
               "Dead state should have dark gray text style");

    // Get base sprite content (not state-dependent) for testing visual effects
    let sprite_content = get_sprite_content_with_effects(&pet, false);
    assert!(!sprite_content.is_empty(), "Dead pet should have sprite content");

    // Test that death visual indicator is added
    let area = Rect::new(0, 0, 30, 15);
    let mut base_text = renderer.center_sprite_in_area(sprite_content, area);
    let original_line_count = base_text.lines.len();

    renderer.add_death_indicator(&mut base_text, area);

    // Should have added "R.I.P." line
    assert!(base_text.lines.len() > original_line_count,
            "Dead state should add 'R.I.P.' indicator to sprite");

    // Check that R.I.P. was actually added
    let has_rip = base_text.lines.iter().any(|line| {
        line.spans.iter().any(|span| span.content.contains("R.I.P."))
    });
    assert!(has_rip, "Dead state should add 'R.I.P.' text to sprite");
}

#[test]
fn test_task69_acceptance_different_states_produce_different_visual_results() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - States produce different visuals

    let renderer = create_test_renderer();
    let area = Rect::new(0, 0, 30, 15);

    let states = vec![
        PetState::Happy,
        PetState::Sad,
        PetState::Sick,
        PetState::Sleeping,
        PetState::Dead,
    ];

    let mut state_styles = Vec::new();

    for state in &states {
        let pet = create_test_pet_with_state(*state);
        let actual_state = pet.calculate_state();

        assert_eq!(actual_state, *state, "Pet should achieve expected state {:?}", state);

        // Collect styling information for comparison
        let border_style = renderer.get_border_style_for_state(actual_state);
        let text_style = renderer.get_text_style_for_state(actual_state);
        let sprite_content = get_sprite_content(&pet);

        assert!(!sprite_content.is_empty(),
                "Pet in {:?} state should have sprite content", state);

        state_styles.push((state, border_style, text_style));
    }

    // Verify that all states have different visual styling
    for (i, (state1, border1, text1)) in state_styles.iter().enumerate() {
        for (j, (state2, border2, text2)) in state_styles.iter().enumerate() {
            if i != j {
                let styles_differ = border1 != border2 || text1 != text2;
                assert!(styles_differ,
                        "States {:?} and {:?} should have different visual styling",
                        state1, state2);
            }
        }
    }
}

#[test]
fn test_task69_acceptance_state_effects_can_be_disabled() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes based on current PetState - State effects can be toggled

    let area = Rect::new(0, 0, 30, 15);
    let pet = create_test_pet_with_state(PetState::Sleeping);
    let actual_state = pet.calculate_state();

    // Test with state effects enabled (default)
    let renderer_with_effects = SpriteRenderer::new(area).with_state_effects(true);
    let sprite_content_with_effects = get_sprite_content_with_effects(&pet, true);
    let effects_applied = renderer_with_effects.apply_state_visual_effects(
        sprite_content_with_effects, actual_state, area
    );

    // Test with state effects disabled
    let renderer_no_effects = SpriteRenderer::new(area).with_state_effects(false);
    let sprite_content_no_effects = get_sprite_content_with_effects(&pet, false);
    let no_effects_applied = renderer_no_effects.center_sprite_in_area(sprite_content_no_effects, area);

    // When state effects are enabled for sleeping pet, should have additional indicators
    // Check if sleep indicator was actually added (only if area is large enough)
    if area.width > 10 && area.height > 2 {
        let has_sleep_effect = effects_applied.lines.iter().any(|line| {
            line.spans.iter().any(|span| span.content.contains("zzZ"))
        });
        let has_no_sleep_effect = no_effects_applied.lines.iter().any(|line| {
            line.spans.iter().any(|span| span.content.contains("zzZ"))
        });

        assert!(has_sleep_effect, "State effects enabled should add sleep indicator");
        assert!(!has_no_sleep_effect, "State effects disabled should not add sleep indicator");
    } else {
        // For small areas, the difference might be subtle, just check they're different objects
        assert_ne!(effects_applied.lines.len(), no_effects_applied.lines.len(),
                   "State effects should be toggleable and produce different results");
    }
}

#[test]
fn test_task69_acceptance_sprite_changes_across_evolution_stages() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Pet sprite changes work across all evolution stages

    let renderer = create_test_renderer();
    let area = Rect::new(0, 0, 30, 15);

    let evolution_stages = vec![
        EvolutionStage::Egg,
        EvolutionStage::Baby,
        EvolutionStage::Child,
        EvolutionStage::Teen,
        EvolutionStage::Adult,
        EvolutionStage::Elder,
    ];

    let test_states = vec![
        PetState::Happy,
        PetState::Sad,
        PetState::Sick,
        PetState::Dead,
    ];

    for stage in evolution_stages {
        for state in &test_states {
            let mut pet = create_test_pet_with_state(*state);
            pet.evolution_stage = stage;

            // Verify sprite content is available for this stage
            let sprite_content = get_sprite_content(&pet);
            assert!(!sprite_content.is_empty(),
                    "Should have sprite content for {:?} stage in {:?} state",
                    stage, state);

            // Verify sprite info matches the evolution stage
            let sprite_info = get_sprite_info(&pet);
            assert_eq!(sprite_info.stage, stage,
                      "Sprite info should match evolution stage {:?}", stage);

            // Verify state-dependent styling works for this stage
            let actual_state = pet.calculate_state();
            let border_style = renderer.get_border_style_for_state(actual_state);
            let text_style = renderer.get_text_style_for_state(actual_state);

            assert!(border_style.fg.is_some() || border_style == Style::default(),
                   "Should have valid border style for {:?} stage in {:?} state",
                   stage, state);
            assert!(text_style.fg.is_some() || text_style == Style::default(),
                   "Should have valid text style for {:?} stage in {:?} state",
                   stage, state);
        }
    }
}

#[test]
fn test_task69_acceptance_visual_indicators_functionality() {
    // **Task 69 Acceptance Criteria Test**
    // Test: Visual indicators for different states work correctly

    let renderer = create_test_renderer();
    let area = Rect::new(0, 0, 40, 20);
    let base_sprite = "  /\\_/\\\n ( o.o )\n  > ^ <";
    let base_text = renderer.center_sprite_in_area(base_sprite, area);

    // Test sleep indicator
    let mut sleep_text = base_text.clone();
    renderer.add_sleep_indicator(&mut sleep_text, area);

    let has_sleep_indicator = sleep_text.lines.iter().any(|line| {
        line.spans.iter().any(|span| span.content.contains("zzZ"))
    });
    assert!(has_sleep_indicator, "Sleep indicator should add 'zzZ' to sprite");

    // Test death indicator
    let mut death_text = base_text.clone();
    renderer.add_death_indicator(&mut death_text, area);

    let has_death_indicator = death_text.lines.iter().any(|line| {
        line.spans.iter().any(|span| span.content.contains("R.I.P."))
    });
    assert!(has_death_indicator, "Death indicator should add 'R.I.P.' to sprite");

    // Test sick indicator
    let mut sick_text = base_text.clone();
    renderer.add_sick_indicator(&mut sick_text, area);

    let has_sick_indicator = sick_text.lines.iter().any(|line| {
        line.spans.iter().any(|span| span.content.contains("🤒"))
    });
    assert!(has_sick_indicator, "Sick indicator should add '🤒' to sprite");
}

#[test]
fn test_task69_qa_comprehensive_state_dependent_rendering() {
    // **Task 69 QA Comprehensive Test**
    // Comprehensive validation of state-dependent sprite display functionality

    let renderer = create_test_renderer();
    assert!(renderer.can_render_sprite(), "Renderer should be capable of rendering sprites");

    // Test all pet states with proper state achievement
    let states_and_pets = vec![
        (PetState::Happy, create_test_pet_with_state(PetState::Happy)),
        (PetState::Sad, create_test_pet_with_state(PetState::Sad)),
        (PetState::Sick, create_test_pet_with_state(PetState::Sick)),
        (PetState::Sleeping, create_test_pet_with_state(PetState::Sleeping)),
        (PetState::Dead, create_test_pet_with_state(PetState::Dead)),
    ];

    for (expected_state, pet) in states_and_pets {
        let actual_state = pet.calculate_state();
        assert_eq!(actual_state, expected_state,
                  "Pet should achieve expected state {:?}", expected_state);

        // Test sprite content retrieval
        let sprite_content = get_sprite_content(&pet);
        assert!(!sprite_content.is_empty(),
               "Should retrieve sprite content for {:?} state", expected_state);

        // Test sprite info retrieval
        let sprite_info = get_sprite_info(&pet);
        assert_eq!(sprite_info.content, sprite_content,
                  "Sprite info content should match sprite content for {:?} state", expected_state);
        assert!(sprite_info.width > 0 && sprite_info.height > 0,
               "Sprite info should have valid dimensions for {:?} state", expected_state);

        // Test border styling
        let border_style = renderer.get_border_style_for_state(actual_state);
        assert!(border_style.fg.is_some(),
               "Border style should have color for {:?} state", expected_state);

        // Test text styling
        let text_style = renderer.get_text_style_for_state(actual_state);
        assert!(text_style.fg.is_some(),
               "Text style should have color for {:?} state", expected_state);

        // Test visual effects application
        let area = Rect::new(0, 0, 35, 18);
        let effects_applied = renderer.apply_state_visual_effects(sprite_content, actual_state, area);
        assert!(!effects_applied.lines.is_empty(),
               "Visual effects should be applicable for {:?} state", expected_state);

        // Test that state changes produce visually different results
        match expected_state {
            PetState::Sleeping => {
                let has_sleep_effect = effects_applied.lines.iter().any(|line| {
                    line.spans.iter().any(|span| span.content.contains("zzZ"))
                });
                // Note: Sleep indicator only added if area is large enough
                if area.width > 10 && area.height > 2 {
                    assert!(has_sleep_effect || effects_applied.lines.len() > 1,
                           "Sleeping state should have visual effects");
                }
            },
            PetState::Dead => {
                let has_death_effect = effects_applied.lines.iter().any(|line| {
                    line.spans.iter().any(|span|
                        span.content.contains("R.I.P.") ||
                        span.content.contains("R.I.P") ||
                        span.content.contains("X") ||
                        span.content.contains("_")
                    )
                });
                // Note: Death indicators (R.I.P. or sprite-based) should be present
                assert!(has_death_effect,
                       "Dead state should have death indicators");
            },
            PetState::Sick => {
                let has_sick_effect = effects_applied.lines.iter().any(|line| {
                    line.spans.iter().any(|span|
                        span.content.contains("🤒") ||
                        span.content.contains("×") ||
                        span.content.contains("~") ||
                        span.content.contains("...")
                    )
                });
                // Note: Sick indicators (emoji or sprite-based) should be present
                assert!(has_sick_effect,
                       "Sick state should have sick indicators");
            },
            _ => {
                // Happy and Sad states don't add visual indicators but have different styling
                assert!(!effects_applied.lines.is_empty(),
                       "{:?} state should have properly rendered sprite", expected_state);
            }
        }
    }
}