/// QA Tests for Task 70: Implement evolution stage sprite switching
///
/// **Acceptance Criteria:**
/// "Sprite automatically updates when pet evolves to new stage"
///
/// These tests verify that the sprite rendering system correctly displays
/// different sprites when a pet's evolution stage changes, ensuring proper
/// automatic updates across all evolution transitions.

#[cfg(test)]
mod task70_evolution_stage_sprite_switching_tests {
    use digipet::{
        pet::Pet,
        evolution::EvolutionStage,
        ui::sprite_renderer::{SpriteRenderer, get_sprite_content, get_sprite_info},
        sprites,
    };
    use ratatui::layout::Rect;

    fn create_test_pet_with_stage(stage: EvolutionStage) -> Pet {
        let mut pet = Pet::new();
        pet.evolution_stage = stage;
        pet
    }

    fn all_evolution_stages() -> Vec<EvolutionStage> {
        vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ]
    }

    #[test]
    fn test_task70_acceptance_criteria_sprite_updates_automatically_on_evolution() {
        // **Task 70 Acceptance Criteria Test**
        // Test: "Sprite automatically updates when pet evolves to new stage"

        let area = Rect::new(0, 0, 40, 20);
        let renderer = SpriteRenderer::new(area);

        // Test evolution progression through all stages
        let mut pet = create_test_pet_with_stage(EvolutionStage::Egg);

        // Capture initial sprite (Egg stage)
        let initial_sprite = get_sprite_content(&pet);
        assert_eq!(initial_sprite, sprites::get_egg_sprite(),
                  "Initial pet should have egg sprite");

        // Verify sprite info matches current stage
        let initial_info = get_sprite_info(&pet);
        assert_eq!(initial_info.stage, EvolutionStage::Egg,
                  "Initial sprite info should reflect egg stage");

        // Simulate evolution to Baby stage
        pet.evolution_stage = EvolutionStage::Baby;
        let baby_sprite = get_sprite_content(&pet);
        let baby_info = get_sprite_info(&pet);

        // Verify sprite automatically updated to Baby stage
        assert_ne!(baby_sprite, initial_sprite,
                  "Sprite should automatically change when evolving from Egg to Baby");
        assert_eq!(baby_sprite, sprites::get_baby_sprite(),
                  "Pet should now have baby sprite after evolution");
        assert_eq!(baby_info.stage, EvolutionStage::Baby,
                  "Sprite info should automatically update to Baby stage");

        // Continue evolution chain: Baby -> Child -> Teen -> Adult -> Elder
        let evolution_progression = vec![
            (EvolutionStage::Child, sprites::get_child_sprite()),
            (EvolutionStage::Teen, sprites::get_teen_sprite()),
            (EvolutionStage::Adult, sprites::get_adult_sprite()),
            (EvolutionStage::Elder, sprites::get_elder_sprite()),
        ];

        let mut previous_sprite = baby_sprite;
        for (new_stage, expected_sprite) in evolution_progression {
            // Simulate evolution to next stage
            pet.evolution_stage = new_stage;

            // Verify sprite automatically updates
            let current_sprite = get_sprite_content(&pet);
            let current_info = get_sprite_info(&pet);

            assert_ne!(current_sprite, previous_sprite,
                      "Sprite should automatically change when evolving to {:?} stage", new_stage);
            assert_eq!(current_sprite, expected_sprite,
                      "Pet should have correct sprite for {:?} stage after evolution", new_stage);
            assert_eq!(current_info.stage, new_stage,
                      "Sprite info should automatically update to {:?} stage", new_stage);

            // Verify renderer can handle the new sprite
            assert!(renderer.can_render_sprite(),
                   "Renderer should be able to handle sprite for {:?} stage", new_stage);

            previous_sprite = current_sprite;
        }
    }

    #[test]
    fn test_task70_sprite_switching_across_all_evolution_pairs() {
        // Test all possible evolution transitions between adjacent stages
        let area = Rect::new(0, 0, 35, 18);
        let renderer = SpriteRenderer::new(area);

        let stages = all_evolution_stages();

        // Test transitions between all adjacent evolution stages
        for i in 0..(stages.len() - 1) {
            let from_stage = stages[i];
            let to_stage = stages[i + 1];

            let mut pet = create_test_pet_with_stage(from_stage);

            // Get sprite before evolution
            let before_sprite = get_sprite_content(&pet);
            let before_info = get_sprite_info(&pet);

            assert_eq!(before_info.stage, from_stage,
                      "Pet should start with {:?} stage sprite info", from_stage);

            // Simulate evolution
            pet.evolution_stage = to_stage;

            // Get sprite after evolution
            let after_sprite = get_sprite_content(&pet);
            let after_info = get_sprite_info(&pet);

            // Verify automatic sprite switching occurred
            assert_ne!(before_sprite, after_sprite,
                      "Sprite should automatically switch from {:?} to {:?}", from_stage, to_stage);
            assert_eq!(after_info.stage, to_stage,
                      "Sprite info should automatically update to {:?} after evolution", to_stage);

            // Verify the new sprite is correct for the target stage
            let expected_sprite = sprites::get_sprite(to_stage);
            assert_eq!(after_sprite, expected_sprite,
                      "New sprite should match expected sprite for {:?} stage", to_stage);

            // Verify renderer compatibility
            assert!(renderer.can_render_sprite(),
                   "Renderer should handle sprite after {:?} -> {:?} evolution", from_stage, to_stage);
        }
    }

    #[test]
    fn test_task70_sprite_switching_with_state_preservation() {
        // Verify that evolution stage changes update sprites while preserving pet state effects
        let area = Rect::new(0, 0, 40, 20);
        let mut pet = create_test_pet_with_stage(EvolutionStage::Baby);

        // Make pet sick to test state preservation during evolution
        pet.health = 20;
        pet.happiness = 30;
        pet.cleanliness = 15;

        let initial_state = pet.calculate_state();
        assert_eq!(initial_state, digipet::pet::PetState::Sick,
                  "Pet should be in sick state for this test");

        // Get initial sprite with state effects
        let baby_sick_sprite = get_sprite_content(&pet);

        // Evolve to Child stage
        pet.evolution_stage = EvolutionStage::Child;
        let child_sick_sprite = get_sprite_content(&pet);

        // Verify sprite updated for new evolution stage
        assert_ne!(baby_sick_sprite, child_sick_sprite,
                  "Sprite should change when evolving from Baby to Child even with sick state");

        // Verify the new sprite reflects both the evolution stage AND the state
        let final_state = pet.calculate_state();
        assert_eq!(final_state, digipet::pet::PetState::Sick,
                  "Pet state should remain sick after evolution");

        // The sprite should be the sick variant for Child stage
        assert_eq!(child_sick_sprite, sprites::get_sick_sprite(EvolutionStage::Child),
                  "Evolved pet should have sick sprite for Child stage");

        // Test evolution to Adult while maintaining sick state
        pet.evolution_stage = EvolutionStage::Adult;
        let adult_sick_sprite = get_sprite_content(&pet);

        assert_ne!(child_sick_sprite, adult_sick_sprite,
                  "Sprite should change when evolving from Child to Adult with sick state");
        assert_eq!(adult_sick_sprite, sprites::get_sick_sprite(EvolutionStage::Adult),
                  "Adult pet should have sick sprite for Adult stage");
    }

    #[test]
    fn test_task70_sprite_switching_backwards_compatibility() {
        // Test that sprite switching works in both directions (forward and backward evolution scenarios)
        let mut pet = create_test_pet_with_stage(EvolutionStage::Adult);

        // Get Adult sprite
        let adult_sprite = get_sprite_content(&pet);
        assert_eq!(adult_sprite, sprites::get_adult_sprite(),
                  "Should start with Adult sprite");

        // Simulate backward evolution to Teen (hypothetical scenario)
        pet.evolution_stage = EvolutionStage::Teen;
        let teen_sprite = get_sprite_content(&pet);

        assert_ne!(adult_sprite, teen_sprite,
                  "Sprite should automatically change when changing from Adult to Teen");
        assert_eq!(teen_sprite, sprites::get_teen_sprite(),
                  "Should have Teen sprite after stage change");

        // Forward evolution back to Adult
        pet.evolution_stage = EvolutionStage::Adult;
        let adult_sprite_2 = get_sprite_content(&pet);

        assert_ne!(teen_sprite, adult_sprite_2,
                  "Sprite should automatically change back to Adult");
        assert_eq!(adult_sprite, adult_sprite_2,
                  "Adult sprite should be consistent across multiple transitions");
    }

    #[test]
    fn test_task70_sprite_switching_with_renderer_integration() {
        // Test sprite switching integration with the SpriteRenderer system
        let area = Rect::new(0, 0, 50, 25);
        let renderer = SpriteRenderer::new(area).with_title("Evolution Test");

        let mut pet = create_test_pet_with_stage(EvolutionStage::Egg);

        // Verify renderer can handle initial stage
        assert!(renderer.can_render_sprite(),
               "Renderer should handle Egg stage sprite");

        // Test evolution through several stages with renderer compatibility
        let test_stages = vec![
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for target_stage in test_stages {
            let before_sprite = get_sprite_content(&pet);

            // Evolve to target stage
            pet.evolution_stage = target_stage;

            // Verify sprite automatically updated
            let after_sprite = get_sprite_content(&pet);
            assert_ne!(before_sprite, after_sprite,
                      "Sprite should automatically update when evolving to {:?}", target_stage);

            // Verify renderer can still handle the new sprite
            assert!(renderer.can_render_sprite(),
                   "Renderer should handle sprite after evolution to {:?}", target_stage);

            // Verify sprite info consistency
            let sprite_info = get_sprite_info(&pet);
            assert_eq!(sprite_info.content, after_sprite,
                      "Sprite info content should match sprite content for {:?}", target_stage);
            assert_eq!(sprite_info.stage, target_stage,
                      "Sprite info stage should match pet evolution stage {:?}", target_stage);
        }
    }

    #[test]
    fn test_task70_sprite_automatic_updates_comprehensive() {
        // Comprehensive test covering all aspects of automatic sprite updating

        // Test all evolution stages have distinct sprites
        let stages = all_evolution_stages();
        let mut all_sprites = std::collections::HashSet::new();

        for stage in &stages {
            let pet = create_test_pet_with_stage(*stage);
            let sprite = get_sprite_content(&pet);
            let info = get_sprite_info(&pet);

            // Each sprite should be unique
            assert!(all_sprites.insert(sprite),
                   "Each evolution stage should have a unique sprite (found duplicate for {:?})", stage);

            // Sprite info should match the stage
            assert_eq!(info.stage, *stage,
                      "Sprite info stage should match pet evolution stage {:?}", stage);
            assert_eq!(info.content, sprite,
                      "Sprite info content should match sprite content for {:?}", stage);

            // Sprite should not be empty
            assert!(!sprite.is_empty(),
                   "Sprite for {:?} stage should not be empty", stage);
            assert!(sprite.contains('\n'),
                   "Sprite for {:?} stage should be multi-line", stage);
        }

        // Verify we tested all expected stages (should have 6 unique sprites)
        assert_eq!(all_sprites.len(), 6,
                  "Should have 6 unique sprites for 6 evolution stages");
    }

    #[test]
    fn test_task70_sprite_switching_consistency() {
        // Test that sprite switching is consistent across multiple calls
        let mut pet = create_test_pet_with_stage(EvolutionStage::Baby);

        // Get sprite multiple times - should be consistent
        let sprite1 = get_sprite_content(&pet);
        let sprite2 = get_sprite_content(&pet);
        let sprite3 = get_sprite_content(&pet);

        assert_eq!(sprite1, sprite2, "Multiple calls should return same sprite");
        assert_eq!(sprite2, sprite3, "Sprite should be consistent across calls");

        // Evolve and test consistency again
        pet.evolution_stage = EvolutionStage::Teen;

        let teen_sprite1 = get_sprite_content(&pet);
        let teen_sprite2 = get_sprite_content(&pet);
        let teen_sprite3 = get_sprite_content(&pet);

        assert_eq!(teen_sprite1, teen_sprite2, "Teen sprite should be consistent");
        assert_eq!(teen_sprite2, teen_sprite3, "Teen sprite should remain consistent");

        // Verify change occurred but new sprite is consistent
        assert_ne!(sprite1, teen_sprite1, "Sprite should have changed after evolution");
    }

    #[test]
    fn test_task70_qa_validation_sprite_updates_automatically() {
        // **QA Validation Test for Task 70 Acceptance Criteria**
        // Comprehensive test that validates: "Sprite automatically updates when pet evolves to new stage"

        let area = Rect::new(0, 0, 45, 22);
        let renderer = SpriteRenderer::new(area);

        // Start with an Egg
        let mut pet = Pet::new(); // Default starts as Egg
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg,
                  "Pet should start as Egg stage");

        // Verify initial sprite
        let egg_sprite = get_sprite_content(&pet);
        let egg_info = get_sprite_info(&pet);
        assert_eq!(egg_sprite, sprites::get_egg_sprite(),
                  "Should display egg sprite initially");
        assert_eq!(egg_info.stage, EvolutionStage::Egg,
                  "Sprite info should indicate Egg stage initially");

        // Track sprites through complete evolution cycle
        let mut previous_sprite = egg_sprite;
        let mut previous_stage = EvolutionStage::Egg;

        let evolution_sequence = vec![
            (EvolutionStage::Baby, sprites::get_baby_sprite()),
            (EvolutionStage::Child, sprites::get_child_sprite()),
            (EvolutionStage::Teen, sprites::get_teen_sprite()),
            (EvolutionStage::Adult, sprites::get_adult_sprite()),
            (EvolutionStage::Elder, sprites::get_elder_sprite()),
        ];

        for (new_stage, expected_sprite) in evolution_sequence {
            // Simulate evolution to new stage
            pet.evolution_stage = new_stage;

            // Get the updated sprite
            let current_sprite = get_sprite_content(&pet);
            let current_info = get_sprite_info(&pet);

            // **CORE ACCEPTANCE CRITERIA VALIDATION**
            // "Sprite automatically updates when pet evolves to new stage"
            assert_ne!(current_sprite, previous_sprite,
                      "✅ ACCEPTANCE CRITERIA: Sprite automatically updated from {:?} to {:?}",
                      previous_stage, new_stage);

            assert_eq!(current_sprite, expected_sprite,
                      "✅ ACCEPTANCE CRITERIA: Correct sprite displayed for {:?} stage", new_stage);

            assert_eq!(current_info.stage, new_stage,
                      "✅ ACCEPTANCE CRITERIA: Sprite info automatically updated to {:?}", new_stage);

            // Verify renderer compatibility with new sprite
            assert!(renderer.can_render_sprite(),
                   "✅ ACCEPTANCE CRITERIA: Renderer compatible with {:?} stage sprite", new_stage);

            // Update for next iteration
            previous_sprite = current_sprite;
            previous_stage = new_stage;
        }

        // Final verification - all stages produced different sprites
        let mut final_test_sprites = Vec::new();
        for stage in all_evolution_stages() {
            pet.evolution_stage = stage;
            final_test_sprites.push(get_sprite_content(&pet));
        }

        // All sprites should be unique
        for i in 0..final_test_sprites.len() {
            for j in (i + 1)..final_test_sprites.len() {
                assert_ne!(final_test_sprites[i], final_test_sprites[j],
                          "✅ ACCEPTANCE CRITERIA: All evolution stages have unique sprites");
            }
        }

        println!("✅ Task 70 Acceptance Criteria PASSED: Sprite automatically updates when pet evolves to new stage");
    }
}