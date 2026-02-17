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

/// Returns a sprite with a specific pet state overlay (for future use)
/// This function is prepared for when we need to show different expressions
/// based on pet state (Happy, Sad, Sick, Sleeping, Dead)
#[allow(dead_code)]
pub fn get_sprite_with_state(stage: EvolutionStage, _state: crate::pet::PetState) -> &'static str {
    // For now, just return the base sprite
    // Future implementation could overlay different expressions
    get_sprite(stage)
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

                // For now, should return the same as the base sprite
                assert_eq!(sprite, get_sprite(*stage),
                          "Sprite with state should match base sprite (for now)");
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
}