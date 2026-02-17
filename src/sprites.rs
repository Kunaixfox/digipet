/// ASCII sprite system for DigiPet
///
/// This module contains ASCII art representations for each evolution stage
/// of the pet. Each sprite is designed to be visually distinct and represent
/// the characteristics of that particular life stage.
use crate::evolution::EvolutionStage;

/// Returns the ASCII sprite for a given evolution stage
///
/// Each sprite is designed as a multi-line string that visually represents
/// the pet at that particular stage of development. Sprites are sized to
/// fit comfortably in a terminal display.
///
/// # Arguments
/// * `stage` - The evolution stage to get the sprite for
///
/// # Returns
/// * `&'static str` - A multi-line ASCII art string representing the pet
#[allow(dead_code)]
pub fn get_sprite(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => get_egg_sprite(),
        EvolutionStage::Baby => get_baby_sprite(),
        EvolutionStage::Child => get_child_sprite(),
        EvolutionStage::Teen => get_teen_sprite(),
        EvolutionStage::Adult => get_adult_sprite(),
        EvolutionStage::Elder => get_elder_sprite(),
    }
}

/// ASCII sprite for the Egg stage
/// A simple egg waiting to hatch
#[allow(dead_code)]
pub fn get_egg_sprite() -> &'static str {
    r#"
    ╭─────╮
   ╱       ╲
  ╱   ◯ ◯   ╲
 │           │
 │     ◠     │
 │           │
  ╲         ╱
   ╲_______╱
    "#
}

/// ASCII sprite for the Baby stage
/// A newly hatched, small pet with wide eyes
#[allow(dead_code)]
pub fn get_baby_sprite() -> &'static str {
    r#"
      ∩───∩
     (  ◉ ◉  )
      ╲  ○  ╱
       ╲___╱
        │ │
      ╭─┴─┴─╮
      │     │
      ╰─────╯
    "#
}

/// ASCII sprite for the Child stage
/// A playful young pet with curious expression
#[allow(dead_code)]
pub fn get_child_sprite() -> &'static str {
    r#"
     ∩─────∩
    ╱  ● ●  ╲
   │    ᵕ    │
   │  ╲___╱  │
   ╰─┐     ┌─╯
     │ ╲ ╱ │
     │  V  │
     ╰─────╯
    "#
}

/// ASCII sprite for the Teen stage
/// A rebellious adolescent with attitude
#[allow(dead_code)]
pub fn get_teen_sprite() -> &'static str {
    r#"
      ╱╲   ╱╲
     ╱  ╲_╱  ╲
    │  ◔   ◔  │
    │     ∩   │
    │   ╱─╲   │
    ╰─┬─────┬─╯
      │ ▓▓▓ │
      │     │
      ╰─────╯
    "#
}

/// ASCII sprite for the Adult stage
/// A mature, confident pet with strong features
#[allow(dead_code)]
pub fn get_adult_sprite() -> &'static str {
    r#"
    ╭───╲ ╱───╮
   ╱    ╲╱    ╲
  │   ●     ●   │
  │      ∩      │
  │   ╲─────╱   │
  ╰─┬─────────┬─╯
    │ ████████ │
    │         │
    ╰─────────╯
    "#
}

/// ASCII sprite for the Elder stage
/// A wise elderly pet with distinguished appearance
#[allow(dead_code)]
pub fn get_elder_sprite() -> &'static str {
    r#"
   ╭─╴╲     ╱╶─╮
  ╱    ╲___╱    ╲
 │   ◐     ◑   │
 │      ≈      │
 │   ╲_____╱   │
 ╰─┬─────────┬─╯
   │ ░░░░░░░ │
   │ ∿∿∿∿∿∿∿ │
   ╰─────────╯
    "#
}

/// Returns a sad version of the sprite for any evolution stage
/// Features downturned expressions and dejected posture
#[allow(dead_code)]
pub fn get_sad_sprite(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => r#"
    ╭─────╮
   ╱       ╲
  ╱   ◯ ◯   ╲
 │           │
 │     ◡     │
 │           │
  ╲         ╱
   ╲_______╱
    "#,
        EvolutionStage::Baby => r#"
      ∩───∩
     (  ◉ ◉  )
      ╲  ○  ╱
       ╲___╱
        │ │
      ╭─┴─┴─╮
      │ ~~~ │
      ╰─────╯
    "#,
        EvolutionStage::Child => r#"
     ∩─────∩
    ╱  ● ●  ╲
   │    ∩    │
   │  ╲___╱  │
   ╰─┐     ┌─╯
     │ ╲ ╱ │
     │  ∧  │
     ╰─────╯
    "#,
        EvolutionStage::Teen => r#"
      ╱╲   ╱╲
     ╱  ╲_╱  ╲
    │  ◔   ◔  │
    │     ∩   │
    │   ╱ ╲   │
    ╰─┬─────┬─╯
      │ ▓▓▓ │
      │ ~~~ │
      ╰─────╯
    "#,
        EvolutionStage::Adult => r#"
    ╭───╲ ╱───╮
   ╱    ╲╱    ╲
  │   ●     ●   │
  │      ∩      │
  │   ╲_   _╱   │
  ╰─┬─────────┬─╯
    │ ████████ │
    │   ~~~   │
    ╰─────────╯
    "#,
        EvolutionStage::Elder => r#"
   ╭─╴╲     ╱╶─╮
  ╱    ╲___╱    ╲
 │   ◐     ◑   │
 │      ≈      │
 │   ╲__ __╱   │
 ╰─┬─────────┬─╯
   │ ░░░░░░░ │
   │  ∿~~~∿  │
   ╰─────────╯
    "#,
    }
}

/// Returns a sick version of the sprite for any evolution stage
/// Features tired/weak expressions and sickly appearance
#[allow(dead_code)]
pub fn get_sick_sprite(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => r#"
    ╭─────╮
   ╱       ╲
  ╱   × ×   ╲
 │           │
 │     ~     │
 │           │
  ╲         ╱
   ╲_______╱
    "#,
        EvolutionStage::Baby => r#"
      ∩───∩
     (  × ×  )
      ╲  ○  ╱
       ╲~_~╱
        │ │
      ╭─┴─┴─╮
      │ ... │
      ╰─────╯
    "#,
        EvolutionStage::Child => r#"
     ∩─────∩
    ╱  × ×  ╲
   │    ~    │
   │  ╲___╱  │
   ╰─┐     ┌─╯
     │ ╲ ╱ │
     │ ... │
     ╰─────╯
    "#,
        EvolutionStage::Teen => r#"
      ╱╲   ╱╲
     ╱  ╲_╱  ╲
    │  ×   ×  │
    │     ~   │
    │   ╱~╲   │
    ╰─┬─────┬─╯
      │ ▓▓▓ │
      │ ... │
      ╰─────╯
    "#,
        EvolutionStage::Adult => r#"
    ╭───╲ ╱───╮
   ╱    ╲╱    ╲
  │   ×     ×   │
  │      ~      │
  │   ╲__~__╱   │
  ╰─┬─────────┬─╯
    │ ████████ │
    │   ...   │
    ╰─────────╯
    "#,
        EvolutionStage::Elder => r#"
   ╭─╴╲     ╱╶─╮
  ╱    ╲___╱    ╲
 │   ×     ×   │
 │      ~      │
 │   ╲__~__╱   │
 ╰─┬─────────┬─╯
   │ ░░░░░░░ │
   │  ∿...∿  │
   ╰─────────╯
    "#,
    }
}

/// Returns a sleeping version of the sprite for any evolution stage
/// Features closed eyes and peaceful sleeping posture
#[allow(dead_code)]
pub fn get_sleeping_sprite(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => r#"
    ╭─────╮
   ╱       ╲
  ╱   - -   ╲
 │           │
 │     ◠     │
 │           │
  ╲         ╱
   ╲_______╱  zzZ
    "#,
        EvolutionStage::Baby => r#"
      ∩───∩
     (  - -  )
      ╲  ○  ╱
       ╲___╱
        │ │
      ╭─┴─┴─╮ zzZ
      │     │
      ╰─────╯
    "#,
        EvolutionStage::Child => r#"
     ∩─────∩
    ╱  - -  ╲
   │    ᵕ    │
   │  ╲___╱  │
   ╰─┐     ┌─╯ zzZ
     │ ╲ ╱ │
     │  V  │
     ╰─────╯
    "#,
        EvolutionStage::Teen => r#"
      ╱╲   ╱╲
     ╱  ╲_╱  ╲
    │  -   -  │
    │     ∩   │  zzZ
    │   ╱─╲   │
    ╰─┬─────┬─╯
      │ ▓▓▓ │
      │     │
      ╰─────╯
    "#,
        EvolutionStage::Adult => r#"
    ╭───╲ ╱───╮
   ╱    ╲╱    ╲
  │   -     -   │
  │      ∩      │ zzZ
  │   ╲_____╱   │
  ╰─┬─────────┬─╯
    │ ████████ │
    │         │
    ╰─────────╯
    "#,
        EvolutionStage::Elder => r#"
   ╭─╴╲     ╱╶─╮
  ╱    ╲___╱    ╲
 │   -     -   │
 │      ≈      │ zzZ
 │   ╲_____╱   │
 ╰─┬─────────┬─╯
   │ ░░░░░░░ │
   │ ∿∿∿∿∿∿∿ │
   ╰─────────╯
    "#,
    }
}

/// Returns a dead version of the sprite for any evolution stage
/// Features X eyes and lifeless appearance
#[allow(dead_code)]
pub fn get_dead_sprite(stage: EvolutionStage) -> &'static str {
    match stage {
        EvolutionStage::Egg => r#"
    ╭─────╮
   ╱       ╲
  ╱   X X   ╲
 │           │
 │     _     │
 │           │
  ╲         ╱
   ╲_______╱
    "#,
        EvolutionStage::Baby => r#"
      ∩───∩
     (  X X  )
      ╲  ○  ╱
       ╲___╱
        │ │
      ╭─┴─┴─╮
      │ R.I.P │
      ╰─────╯
    "#,
        EvolutionStage::Child => r#"
     ∩─────∩
    ╱  X X  ╲
   │    _    │
   │  ╲___╱  │
   ╰─┐     ┌─╯
     │ ╲ ╱ │
     │R.I.P│
     ╰─────╯
    "#,
        EvolutionStage::Teen => r#"
      ╱╲   ╱╲
     ╱  ╲_╱  ╲
    │  X   X  │
    │     _   │
    │   ╱─╲   │
    ╰─┬─────┬─╯
      │ ▓▓▓ │
      │R.I.P│
      ╰─────╯
    "#,
        EvolutionStage::Adult => r#"
    ╭───╲ ╱───╮
   ╱    ╲╱    ╲
  │   X     X   │
  │      _      │
  │   ╲_____╱   │
  ╰─┬─────────┬─╯
    │ ████████ │
    │  R.I.P.  │
    ╰─────────╯
    "#,
        EvolutionStage::Elder => r#"
   ╭─╴╲     ╱╶─╮
  ╱    ╲___╱    ╲
 │   X     X   │
 │      _      │
 │   ╲_____╱   │
 ╰─┬─────────┬─╯
   │ ░░░░░░░ │
   │  R.I.P.  │
   ╰─────────╯
    "#,
    }
}

/// Returns the width (in characters) of the sprite for layout purposes
/// All sprites are designed to have consistent width for display alignment
#[allow(dead_code)]
pub fn get_sprite_width() -> usize {
    17 // All sprites are designed to fit within 17 characters width
}

/// Returns the height (in lines) of the sprite for layout purposes
/// All sprites are designed to have consistent height for display alignment
#[allow(dead_code)]
pub fn get_sprite_height() -> usize {
    9 // All sprites are designed to be 9 lines tall (including empty lines)
}

/// Returns a sprite with a specific pet state variant
/// This function returns different sprite expressions based on the pet's current state
/// while maintaining the evolution stage's base design
#[allow(dead_code)]
pub fn get_sprite_with_state(stage: EvolutionStage, state: crate::pet::PetState) -> &'static str {
    match state {
        crate::pet::PetState::Happy => get_sprite(stage),  // Use base sprite for happy state
        crate::pet::PetState::Sad => get_sad_sprite(stage),
        crate::pet::PetState::Sick => get_sick_sprite(stage),
        crate::pet::PetState::Sleeping => get_sleeping_sprite(stage),
        crate::pet::PetState::Dead => get_dead_sprite(stage),
    }
}

/// Returns the sprite that should be displayed for a pet's current state
/// This is the main interface for the display system to get the appropriate sprite
/// based on both the pet's evolution stage and current state.
#[allow(dead_code)]
pub fn get_display_sprite(pet: &crate::pet::Pet) -> &'static str {
    get_sprite_with_state(pet.evolution_stage, pet.calculate_state())
}

/// Returns sprite information for display layout calculations
/// Provides both the sprite content and its dimensions for proper UI layout
#[allow(dead_code)]
pub fn get_sprite_info(stage: EvolutionStage) -> SpriteInfo {
    SpriteInfo {
        content: get_sprite(stage),
        width: get_sprite_width(),
        height: get_sprite_height(),
        stage,
    }
}

/// Returns sprite information for a pet considering both evolution stage and current state
/// This provides the actual sprite content that would be displayed for the pet
#[allow(dead_code)]
pub fn get_sprite_info_for_pet(pet: &crate::pet::Pet) -> SpriteInfo {
    SpriteInfo {
        content: get_display_sprite(pet),
        width: get_sprite_width(),
        height: get_sprite_height(),
        stage: pet.evolution_stage,
    }
}

/// Information about a sprite for display purposes
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteInfo {
    /// The sprite content as a multi-line string
    pub content: &'static str,
    /// Width in characters
    pub width: usize,
    /// Height in lines
    pub height: usize,
    /// The evolution stage this sprite represents
    pub stage: EvolutionStage,
}

/// Gets all available sprites mapped by their evolution stages
/// Useful for display systems that need to preload or cache sprites
#[allow(dead_code)]
pub fn get_all_sprites() -> Vec<(EvolutionStage, &'static str)> {
    vec![
        (EvolutionStage::Egg, get_egg_sprite()),
        (EvolutionStage::Baby, get_baby_sprite()),
        (EvolutionStage::Child, get_child_sprite()),
        (EvolutionStage::Teen, get_teen_sprite()),
        (EvolutionStage::Adult, get_adult_sprite()),
        (EvolutionStage::Elder, get_elder_sprite()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_sprite_for_all_stages() {
        // Test that we can get sprites for all evolution stages
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let sprite = get_sprite(stage);
            assert!(!sprite.is_empty(), "Sprite for {:?} should not be empty", stage);
            assert!(sprite.contains('\n'), "Sprite for {:?} should be multi-line", stage);
        }
    }

    #[test]
    fn test_individual_sprite_functions() {
        // Test that individual sprite functions return non-empty strings
        assert!(!get_egg_sprite().is_empty());
        assert!(!get_baby_sprite().is_empty());
        assert!(!get_child_sprite().is_empty());
        assert!(!get_teen_sprite().is_empty());
        assert!(!get_adult_sprite().is_empty());
        assert!(!get_elder_sprite().is_empty());
    }

    #[test]
    fn test_sprite_dimensions() {
        // Test that sprite dimensions are reasonable
        let width = get_sprite_width();
        let height = get_sprite_height();

        assert!(width > 0, "Sprite width should be positive");
        assert!(height > 0, "Sprite height should be positive");
        assert!(width <= 50, "Sprite width should be reasonable for terminal display");
        assert!(height <= 20, "Sprite height should be reasonable for terminal display");
    }

    #[test]
    fn test_sprites_are_distinct() {
        // Test that all sprites are different from each other
        let sprites = vec![
            get_egg_sprite(),
            get_baby_sprite(),
            get_child_sprite(),
            get_teen_sprite(),
            get_adult_sprite(),
            get_elder_sprite(),
        ];

        for i in 0..sprites.len() {
            for j in (i + 1)..sprites.len() {
                assert_ne!(sprites[i], sprites[j],
                          "Sprites {} and {} should be different", i, j);
            }
        }
    }

    #[test]
    fn test_sprite_consistency() {
        // Test that get_sprite() returns the same as individual functions
        assert_eq!(get_sprite(EvolutionStage::Egg), get_egg_sprite());
        assert_eq!(get_sprite(EvolutionStage::Baby), get_baby_sprite());
        assert_eq!(get_sprite(EvolutionStage::Child), get_child_sprite());
        assert_eq!(get_sprite(EvolutionStage::Teen), get_teen_sprite());
        assert_eq!(get_sprite(EvolutionStage::Adult), get_adult_sprite());
        assert_eq!(get_sprite(EvolutionStage::Elder), get_elder_sprite());
    }

    #[test]
    fn test_get_sprite_with_state() {
        // Test that get_sprite_with_state works for all combinations
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        let states = vec![
            crate::pet::PetState::Happy,
            crate::pet::PetState::Sad,
            crate::pet::PetState::Sick,
            crate::pet::PetState::Sleeping,
            crate::pet::PetState::Dead,
        ];

        for stage in &stages {
            for state in &states {
                let sprite = get_sprite_with_state(*stage, *state);
                assert!(!sprite.is_empty(),
                       "Sprite for {:?} with state {:?} should not be empty", stage, state);

                // Happy state should match base sprite
                if *state == crate::pet::PetState::Happy {
                    assert_eq!(sprite, get_sprite(*stage),
                              "Happy state sprite should match base sprite for {:?}", stage);
                } else {
                    // Other states should have different sprites
                    assert_ne!(sprite, get_sprite(*stage),
                              "State {:?} sprite should be different from base sprite for {:?}", state, stage);
                }
            }
        }
    }

    #[test]
    fn test_sprites_contain_visual_elements() {
        // Test that sprites contain expected visual characters
        // (This ensures they're actually ASCII art and not just text)
        let sprites = vec![
            ("Egg", get_egg_sprite()),
            ("Baby", get_baby_sprite()),
            ("Child", get_child_sprite()),
            ("Teen", get_teen_sprite()),
            ("Adult", get_adult_sprite()),
            ("Elder", get_elder_sprite()),
        ];

        for (name, sprite) in sprites {
            // Check for box drawing or similar visual characters
            let has_visual_chars = sprite.chars().any(|c| {
                matches!(c,
                    '╭' | '╮' | '╯' | '╰' | '─' | '│' | '╱' | '╲' |
                    '∩' | '●' | '◯' | '◉' | '◐' | '◑' | '◔' | '○' | '◠' |
                    '▓' | '░' | '∿' | '≈' | 'ᵕ' | '█'
                )
            });

            assert!(has_visual_chars,
                   "{} sprite should contain visual ASCII art characters", name);
        }
    }

    #[test]
    fn test_sprite_line_counts() {
        // Test that all sprites have reasonable number of lines
        let sprites = vec![
            get_egg_sprite(),
            get_baby_sprite(),
            get_child_sprite(),
            get_teen_sprite(),
            get_adult_sprite(),
            get_elder_sprite(),
        ];

        for (i, sprite) in sprites.iter().enumerate() {
            let line_count = sprite.lines().count();
            assert!(line_count >= 5, "Sprite {} should have at least 5 lines", i);
            assert!(line_count <= 15, "Sprite {} should have at most 15 lines", i);
        }
    }

    #[test]
    fn test_sprite_characters_are_printable() {
        // Test that all characters in sprites are printable
        let sprites = vec![
            get_egg_sprite(),
            get_baby_sprite(),
            get_child_sprite(),
            get_teen_sprite(),
            get_adult_sprite(),
            get_elder_sprite(),
        ];

        for (i, sprite) in sprites.iter().enumerate() {
            for ch in sprite.chars() {
                // Allow ASCII printable characters, whitespace, and Unicode symbols used in sprites
                assert!(ch.is_ascii_graphic() || ch.is_whitespace() ||
                       (ch as u32 >= 0x1D00 && ch as u32 <= 0x1D7F) || // Phonetic Extensions (ᵕ)
                       (ch as u32 >= 0x2190 && ch as u32 <= 0x21FF) || // Arrows
                       (ch as u32 >= 0x2200 && ch as u32 <= 0x22FF) || // Mathematical Operators (∩)
                       (ch as u32 >= 0x2300 && ch as u32 <= 0x23FF) || // Miscellaneous Technical
                       (ch as u32 >= 0x2500 && ch as u32 <= 0x257F) || // Box Drawing
                       (ch as u32 >= 0x2580 && ch as u32 <= 0x259F) || // Block Elements
                       (ch as u32 >= 0x25A0 && ch as u32 <= 0x25FF) || // Geometric Shapes
                       (ch as u32 >= 0x2600 && ch as u32 <= 0x26FF) || // Miscellaneous Symbols
                       (ch as u32 >= 0x2700 && ch as u32 <= 0x27BF) || // Dingbats
                       (ch as u32 >= 0x1D400 && ch as u32 <= 0x1D7FF), // Mathematical Alphanumeric Symbols
                       "Sprite {} contains non-printable character: {:?} (U+{:04X})", i, ch, ch as u32);
            }
        }
    }

    #[test]
    fn test_display_system_shows_appropriate_sprite_for_evolution_stage() {
        // **Task 26 Acceptance Criteria Test**
        // Test that the display system shows appropriate sprite for current evolution stage

        use crate::pet::Pet;
        use crate::evolution::EvolutionStage;

        // Create pets at each evolution stage
        let mut egg_pet = Pet::new();
        egg_pet.evolution_stage = EvolutionStage::Egg;

        let mut baby_pet = Pet::new();
        baby_pet.evolution_stage = EvolutionStage::Baby;

        let mut child_pet = Pet::new();
        child_pet.evolution_stage = EvolutionStage::Child;

        let mut teen_pet = Pet::new();
        teen_pet.evolution_stage = EvolutionStage::Teen;

        let mut adult_pet = Pet::new();
        adult_pet.evolution_stage = EvolutionStage::Adult;

        let mut elder_pet = Pet::new();
        elder_pet.evolution_stage = EvolutionStage::Elder;

        // Test that get_display_sprite returns the correct sprite for each evolution stage
        assert_eq!(get_display_sprite(&egg_pet), get_egg_sprite(),
                  "Display sprite for Egg stage pet should match egg sprite");
        assert_eq!(get_display_sprite(&baby_pet), get_baby_sprite(),
                  "Display sprite for Baby stage pet should match baby sprite");
        assert_eq!(get_display_sprite(&child_pet), get_child_sprite(),
                  "Display sprite for Child stage pet should match child sprite");
        assert_eq!(get_display_sprite(&teen_pet), get_teen_sprite(),
                  "Display sprite for Teen stage pet should match teen sprite");
        assert_eq!(get_display_sprite(&adult_pet), get_adult_sprite(),
                  "Display sprite for Adult stage pet should match adult sprite");
        assert_eq!(get_display_sprite(&elder_pet), get_elder_sprite(),
                  "Display sprite for Elder stage pet should match elder sprite");

        // Verify that all sprites are distinct and non-empty
        let all_display_sprites = vec![
            ("Egg", get_display_sprite(&egg_pet)),
            ("Baby", get_display_sprite(&baby_pet)),
            ("Child", get_display_sprite(&child_pet)),
            ("Teen", get_display_sprite(&teen_pet)),
            ("Adult", get_display_sprite(&adult_pet)),
            ("Elder", get_display_sprite(&elder_pet)),
        ];

        // Ensure all sprites are non-empty
        for (stage_name, sprite) in &all_display_sprites {
            assert!(!sprite.is_empty(),
                   "Display sprite for {} stage should not be empty", stage_name);
            assert!(sprite.contains('\n'),
                   "Display sprite for {} stage should be multi-line", stage_name);
        }

        // Ensure all sprites are unique
        for i in 0..all_display_sprites.len() {
            for j in (i + 1)..all_display_sprites.len() {
                assert_ne!(all_display_sprites[i].1, all_display_sprites[j].1,
                          "Display sprites for {} and {} should be different",
                          all_display_sprites[i].0, all_display_sprites[j].0);
            }
        }
    }

    #[test]
    fn test_sprite_info_structure_completeness() {
        // Test that SpriteInfo provides complete information for display systems

        use crate::evolution::EvolutionStage;

        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let sprite_info = get_sprite_info(stage);

            // Verify SpriteInfo contains correct data
            assert_eq!(sprite_info.content, get_sprite(stage),
                      "SpriteInfo content should match get_sprite result for {:?}", stage);
            assert_eq!(sprite_info.width, get_sprite_width(),
                      "SpriteInfo width should match get_sprite_width for {:?}", stage);
            assert_eq!(sprite_info.height, get_sprite_height(),
                      "SpriteInfo height should match get_sprite_height for {:?}", stage);
            assert_eq!(sprite_info.stage, stage,
                      "SpriteInfo stage should match requested stage for {:?}", stage);

            // Verify dimensions are consistent
            assert!(sprite_info.width > 0, "Sprite width should be positive for {:?}", stage);
            assert!(sprite_info.height > 0, "Sprite height should be positive for {:?}", stage);

            // Verify content is not empty
            assert!(!sprite_info.content.is_empty(),
                   "Sprite content should not be empty for {:?}", stage);
        }
    }

    #[test]
    fn test_get_all_sprites_completeness() {
        // Test that get_all_sprites returns all evolution stages

        use crate::evolution::EvolutionStage;
        use std::collections::HashSet;

        let all_sprites = get_all_sprites();

        // Should have exactly 6 sprites (one for each evolution stage)
        assert_eq!(all_sprites.len(), 6,
                  "get_all_sprites should return exactly 6 sprites");

        // Extract all stages from the returned sprites
        let returned_stages: HashSet<EvolutionStage> = all_sprites.iter()
            .map(|(stage, _)| *stage)
            .collect();

        // Verify all evolution stages are present
        let expected_stages: HashSet<EvolutionStage> = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ].into_iter().collect();

        assert_eq!(returned_stages, expected_stages,
                  "get_all_sprites should return all evolution stages");

        // Verify each sprite matches the individual sprite functions
        for (stage, sprite) in all_sprites {
            assert_eq!(sprite, get_sprite(stage),
                      "Sprite in get_all_sprites should match get_sprite for {:?}", stage);
        }
    }

    // QA Tests for Task 69 Acceptance Criteria
    #[test]
    fn test_task_69_acceptance_criteria_state_dependent_sprite_display() {
        // **Task 69 Acceptance Criteria Test**
        // Test: "Pet sprite changes based on current PetState (Happy, Sad, Sick, Sleeping, Dead)"

        use crate::pet::{Pet, PetState};

        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let mut pet = Pet::new();
            pet.evolution_stage = stage;

            // Test Happy state (should use base sprite)
            pet.happiness = 80;
            pet.health = 80;
            pet.hunger = 80;
            pet.energy = 80;
            pet.cleanliness = 80;
            pet.is_sleeping = false;
            let happy_sprite = get_display_sprite(&pet);
            assert_eq!(happy_sprite, get_sprite(stage),
                      "Happy state should use base sprite for {:?} stage", stage);

            // Test Sad state
            pet.happiness = 20;
            pet.health = 50;
            let sad_sprite = get_display_sprite(&pet);
            assert_ne!(sad_sprite, happy_sprite,
                      "Sad sprite should be different from happy sprite for {:?} stage", stage);
            assert_eq!(sad_sprite, get_sad_sprite(stage),
                      "Sad state should use sad sprite for {:?} stage", stage);

            // Test Sick state
            pet.health = 15;
            pet.happiness = 30;
            let sick_sprite = get_display_sprite(&pet);
            assert_ne!(sick_sprite, happy_sprite,
                      "Sick sprite should be different from happy sprite for {:?} stage", stage);
            assert_ne!(sick_sprite, sad_sprite,
                      "Sick sprite should be different from sad sprite for {:?} stage", stage);
            assert_eq!(sick_sprite, get_sick_sprite(stage),
                      "Sick state should use sick sprite for {:?} stage", stage);

            // Test Sleeping state
            pet.health = 80;
            pet.happiness = 80;
            pet.is_sleeping = true;
            let sleeping_sprite = get_display_sprite(&pet);
            assert_ne!(sleeping_sprite, happy_sprite,
                      "Sleeping sprite should be different from happy sprite for {:?} stage", stage);
            assert_ne!(sleeping_sprite, sad_sprite,
                      "Sleeping sprite should be different from sad sprite for {:?} stage", stage);
            assert_ne!(sleeping_sprite, sick_sprite,
                      "Sleeping sprite should be different from sick sprite for {:?} stage", stage);
            assert_eq!(sleeping_sprite, get_sleeping_sprite(stage),
                      "Sleeping state should use sleeping sprite for {:?} stage", stage);

            // Test Dead state
            pet.health = 0;
            pet.is_sleeping = false;
            let dead_sprite = get_display_sprite(&pet);
            assert_ne!(dead_sprite, happy_sprite,
                      "Dead sprite should be different from happy sprite for {:?} stage", stage);
            assert_ne!(dead_sprite, sad_sprite,
                      "Dead sprite should be different from sad sprite for {:?} stage", stage);
            assert_ne!(dead_sprite, sick_sprite,
                      "Dead sprite should be different from sick sprite for {:?} stage", stage);
            assert_ne!(dead_sprite, sleeping_sprite,
                      "Dead sprite should be different from sleeping sprite for {:?} stage", stage);
            assert_eq!(dead_sprite, get_dead_sprite(stage),
                      "Dead state should use dead sprite for {:?} stage", stage);
        }
    }

    #[test]
    fn test_task_69_state_sprites_visual_characteristics() {
        // Test that state sprites have the expected visual characteristics
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            // Test sad sprites contain downturned elements
            let sad_sprite = get_sad_sprite(stage);
            assert!(sad_sprite.contains("∩") || sad_sprite.contains("◡") || sad_sprite.contains("∧") || sad_sprite.contains("~"),
                   "Sad sprite for {:?} should contain downturned/sad elements", stage);

            // Test sick sprites contain sick indicators
            let sick_sprite = get_sick_sprite(stage);
            assert!(sick_sprite.contains("×") || sick_sprite.contains("X") || sick_sprite.contains("...") || sick_sprite.contains("~"),
                   "Sick sprite for {:?} should contain sick indicators", stage);

            // Test sleeping sprites contain sleep indicators
            let sleeping_sprite = get_sleeping_sprite(stage);
            assert!(sleeping_sprite.contains("zzZ") || sleeping_sprite.contains("-"),
                   "Sleeping sprite for {:?} should contain sleep indicators", stage);

            // Test dead sprites contain death indicators
            let dead_sprite = get_dead_sprite(stage);
            assert!(dead_sprite.contains("X") || dead_sprite.contains("R.I.P") || dead_sprite.contains("_"),
                   "Dead sprite for {:?} should contain death indicators", stage);

            // All state sprites should still be multi-line ASCII art
            for (state_name, sprite) in vec![
                ("sad", sad_sprite),
                ("sick", sick_sprite),
                ("sleeping", sleeping_sprite),
                ("dead", dead_sprite),
            ] {
                assert!(!sprite.is_empty(),
                       "{} sprite for {:?} should not be empty", state_name, stage);
                assert!(sprite.contains('\n'),
                       "{} sprite for {:?} should be multi-line", state_name, stage);
                assert!(sprite.lines().count() >= 5,
                       "{} sprite for {:?} should have multiple lines", state_name, stage);
            }
        }
    }

    #[test]
    fn test_task_69_sprite_consistency() {
        // Test that sprites maintain consistent dimensions across states
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let base_sprite = get_sprite(stage);
            let sad_sprite = get_sad_sprite(stage);
            let sick_sprite = get_sick_sprite(stage);
            let sleeping_sprite = get_sleeping_sprite(stage);
            let dead_sprite = get_dead_sprite(stage);

            let base_lines = base_sprite.lines().count();

            // All state sprites should have similar line counts (within 1-2 lines)
            let sad_lines = sad_sprite.lines().count();
            let sick_lines = sick_sprite.lines().count();
            let sleeping_lines = sleeping_sprite.lines().count();
            let dead_lines = dead_sprite.lines().count();

            assert!((sad_lines as i32 - base_lines as i32).abs() <= 2,
                   "Sad sprite line count ({}) should be similar to base sprite line count ({}) for {:?}",
                   sad_lines, base_lines, stage);
            assert!((sick_lines as i32 - base_lines as i32).abs() <= 2,
                   "Sick sprite line count ({}) should be similar to base sprite line count ({}) for {:?}",
                   sick_lines, base_lines, stage);
            assert!((sleeping_lines as i32 - base_lines as i32).abs() <= 2,
                   "Sleeping sprite line count ({}) should be similar to base sprite line count ({}) for {:?}",
                   sleeping_lines, base_lines, stage);
            assert!((dead_lines as i32 - base_lines as i32).abs() <= 2,
                   "Dead sprite line count ({}) should be similar to base sprite line count ({}) for {:?}",
                   dead_lines, base_lines, stage);
        }
    }

    #[test]
    fn test_task_69_integration_with_pet_system() {
        // Test integration with actual Pet state calculation
        use crate::pet::Pet;

        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let mut pet = Pet::new();
            pet.evolution_stage = stage;

            // Test that different pet stat configurations lead to different sprites
            let mut sprites_seen = std::collections::HashSet::new();

            // Happy pet
            pet.happiness = 90;
            pet.health = 90;
            pet.hunger = 90;
            pet.energy = 90;
            pet.cleanliness = 90;
            pet.is_sleeping = false;
            sprites_seen.insert(get_display_sprite(&pet));

            // Sad pet
            pet.happiness = 20;
            pet.health = 50;
            sprites_seen.insert(get_display_sprite(&pet));

            // Sick pet
            pet.health = 10;
            pet.happiness = 30;
            pet.cleanliness = 20;
            sprites_seen.insert(get_display_sprite(&pet));

            // Sleeping pet
            pet.health = 80;
            pet.happiness = 80;
            pet.is_sleeping = true;
            sprites_seen.insert(get_display_sprite(&pet));

            // Dead pet
            pet.health = 0;
            pet.is_sleeping = false;
            sprites_seen.insert(get_display_sprite(&pet));

            // Should have seen multiple different sprites (at least 4 different states)
            assert!(sprites_seen.len() >= 4,
                   "Should see multiple different sprites for different pet states for {:?} stage, saw: {}",
                   stage, sprites_seen.len());
        }
    }
}