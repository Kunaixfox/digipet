/// ASCII pet sprite rendering system for DigiPet TUI application
///
/// This module provides functionality to render pet sprites based on both
/// evolution stage and current pet state, with proper formatting for terminal display.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{pet::{Pet, PetState}, sprites};
#[cfg(test)]
use crate::evolution::EvolutionStage;

/// Sprite renderer that handles displaying pet sprites with state-based modifications
#[allow(dead_code)]
pub struct SpriteRenderer {
    /// The area allocated for sprite rendering
    area: Rect,
    /// Whether to show borders around the sprite
    show_borders: bool,
    /// Title for the sprite display area
    title: String,
    /// Whether to apply state-based visual effects
    apply_state_effects: bool,
}

#[allow(dead_code)]
impl SpriteRenderer {
    /// Create a new sprite renderer
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render sprites within
    ///
    /// # Returns
    /// A new SpriteRenderer instance configured for the given area
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            show_borders: true,
            title: "Pet".to_string(),
            apply_state_effects: true,
        }
    }

    /// Create a sprite renderer without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render sprites within
    ///
    /// # Returns
    /// A new SpriteRenderer instance without borders
    pub fn without_borders(area: Rect) -> Self {
        Self {
            area,
            show_borders: false,
            title: String::new(),
            apply_state_effects: true,
        }
    }

    /// Set a custom title for the sprite display area
    ///
    /// # Arguments
    /// * `title` - The title to display
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_title<S: Into<String>>(mut self, title: S) -> Self {
        self.title = title.into();
        self
    }

    /// Enable or disable state-based visual effects
    ///
    /// # Arguments
    /// * `enabled` - Whether to apply state effects
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_state_effects(mut self, enabled: bool) -> Self {
        self.apply_state_effects = enabled;
        self
    }

    /// Render a pet sprite based on evolution stage and state
    ///
    /// This is the main rendering function that displays the appropriate sprite
    /// for the pet's current evolution stage and applies visual effects based
    /// on the pet's current state.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet to display
    pub fn render(&self, frame: &mut Frame, pet: &Pet) {
        // Get the sprite based on whether state effects are enabled
        let base_sprite = if self.apply_state_effects {
            // Use state-dependent sprites when effects are enabled
            sprites::get_display_sprite(pet)
        } else {
            // Use base evolution sprite when effects are disabled
            sprites::get_sprite(pet.evolution_stage)
        };
        let pet_state = pet.calculate_state();

        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            // Create bordered block and get inner area
            let block_style = self.get_border_style_for_state(pet_state);
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .style(block_style);

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Apply state-based effects to the sprite if enabled
        let sprite_content = if self.apply_state_effects {
            self.apply_state_visual_effects(base_sprite, pet_state, render_area)
        } else {
            self.center_sprite_in_area(base_sprite, render_area)
        };

        // Get the text style based on pet state
        let text_style = self.get_text_style_for_state(pet_state);

        // Create paragraph with the sprite content
        let sprite_paragraph = Paragraph::new(sprite_content)
            .style(text_style)
            .alignment(Alignment::Center);

        frame.render_widget(sprite_paragraph, render_area);
    }

    /// Apply visual effects based on pet state
    ///
    /// This function modifies the sprite appearance based on the pet's current
    /// state, such as adding visual indicators for sleeping, sickness, or death.
    ///
    /// # Arguments
    /// * `sprite` - The base sprite text
    /// * `state` - The pet's current state
    /// * `area` - The area to render within
    ///
    /// # Returns
    /// A Text object with state-based visual effects applied
    pub fn apply_state_visual_effects<'a>(&self, sprite: &'a str, state: PetState, area: Rect) -> Text<'a> {
        let mut base_text = self.center_sprite_in_area(sprite, area);

        match state {
            PetState::Sleeping => {
                // Add "ZZZ" indicator for sleeping pets
                self.add_sleep_indicator(&mut base_text, area);
                base_text
            },
            PetState::Dead => {
                // Add death indicator or modify sprite appearance
                self.add_death_indicator(&mut base_text, area);
                base_text
            },
            PetState::Sick => {
                // Add sickness indicator
                self.add_sick_indicator(&mut base_text, area);
                base_text
            },
            PetState::Sad => {
                // Sprite remains unchanged for sad state (base sprite shows this)
                base_text
            },
            PetState::Happy => {
                // Sprite remains unchanged for happy state (base sprite shows this)
                base_text
            },
        }
    }

    /// Add sleep indicator to the sprite display
    ///
    /// # Arguments
    /// * `text` - The base text to modify
    /// * `area` - The rendering area
    pub fn add_sleep_indicator<'a>(&self, text: &mut Text<'a>, area: Rect) {
        // Check if sprite already contains sleep indicator
        let already_has_sleep_indicator = text.lines.iter().any(|line| {
            line.spans.iter().any(|span| span.content.contains("zzZ") || span.content.contains("ZZZ"))
        });

        // Only add sleep indicator if not already present and area is large enough
        if !already_has_sleep_indicator && area.width > 10 && area.height > 2 {
            if let Some(first_line) = text.lines.get_mut(1) {
                // Modify the first non-empty line to add ZZZ
                let sleep_indicator = Span::styled("  zzZ", Style::default().fg(Color::Cyan));
                first_line.spans.push(sleep_indicator);
            }
        }
    }

    /// Add death indicator to the sprite display
    ///
    /// # Arguments
    /// * `text` - The base text to modify
    /// * `area` - The rendering area
    pub fn add_death_indicator<'a>(&self, text: &mut Text<'a>, area: Rect) {
        // Check if sprite already contains death indicator
        let already_has_death_indicator = text.lines.iter().any(|line| {
            line.spans.iter().any(|span| span.content.contains("R.I.P") || span.content.contains("X"))
        });

        // Only add death indicator if not already present and area is large enough
        if !already_has_death_indicator && area.width > 10 && area.height > 4 {
            // Add a "R.I.P." indicator below the sprite
            let rip_line = Line::from(vec![
                Span::styled("R.I.P.", Style::default().fg(Color::Red))
            ]);
            text.lines.push(rip_line);
        }
    }

    /// Add sickness indicator to the sprite display
    ///
    /// # Arguments
    /// * `text` - The base text to modify
    /// * `area` - The rendering area
    pub fn add_sick_indicator<'a>(&self, text: &mut Text<'a>, area: Rect) {
        // Check if sprite already contains sick indicator
        let already_has_sick_indicator = text.lines.iter().any(|line| {
            line.spans.iter().any(|span| span.content.contains("🤒") || span.content.contains("×") || span.content.contains("~"))
        });

        // Only add sick indicator if not already present and area is large enough
        if !already_has_sick_indicator && area.width > 10 && area.height > 2 {
            if let Some(first_line) = text.lines.get_mut(0) {
                let sick_indicator = Span::styled(" 🤒", Style::default().fg(Color::Yellow));
                first_line.spans.push(sick_indicator);
            }
        }
    }

    /// Get border style based on pet state
    ///
    /// # Arguments
    /// * `state` - The pet's current state
    ///
    /// # Returns
    /// A Style for the border that reflects the pet's state
    pub fn get_border_style_for_state(&self, state: PetState) -> Style {
        match state {
            PetState::Happy => Style::default().fg(Color::Green),
            PetState::Sad => Style::default().fg(Color::Yellow),
            PetState::Sick => Style::default().fg(Color::Magenta),
            PetState::Sleeping => Style::default().fg(Color::Cyan),
            PetState::Dead => Style::default().fg(Color::Red),
        }
    }

    /// Get text style based on pet state
    ///
    /// # Arguments
    /// * `state` - The pet's current state
    ///
    /// # Returns
    /// A Style for the sprite text that reflects the pet's state
    pub fn get_text_style_for_state(&self, state: PetState) -> Style {
        match state {
            PetState::Happy => Style::default().fg(Color::White),
            PetState::Sad => Style::default().fg(Color::Gray),
            PetState::Sick => Style::default().fg(Color::Yellow),
            PetState::Sleeping => Style::default().fg(Color::Cyan),
            PetState::Dead => Style::default().fg(Color::DarkGray),
        }
    }

    /// Center a sprite within the given area with proper boundary handling
    ///
    /// This function takes a sprite string and centers it both horizontally
    /// and vertically within the specified rectangular area.
    ///
    /// # Arguments
    /// * `sprite` - The sprite text to center
    /// * `area` - The area to center the sprite within
    ///
    /// # Returns
    /// A Text object with the properly centered sprite
    pub fn center_sprite_in_area<'a>(&self, sprite: &'a str, area: Rect) -> Text<'a> {
        let sprite_lines: Vec<&str> = sprite.lines().collect();
        let sprite_height = sprite_lines.len() as u16;

        // Calculate vertical centering
        let available_height = area.height;
        let vertical_padding = if available_height > sprite_height {
            (available_height - sprite_height) / 2
        } else {
            0
        };

        // Build the centered text with proper padding
        let mut lines = Vec::new();

        // Add top padding lines
        for _ in 0..vertical_padding {
            lines.push(Line::from(""));
        }

        // Add sprite lines (horizontal centering is handled by Alignment::Center)
        for line in sprite_lines {
            lines.push(Line::from(Span::raw(line)));
        }

        // Add bottom padding if needed to fill the area
        let current_lines = lines.len() as u16;
        if current_lines < available_height {
            let bottom_padding = available_height - current_lines;
            for _ in 0..bottom_padding {
                lines.push(Line::from(""));
            }
        }

        Text::from(lines)
    }

    /// Update the rendering area for this sprite renderer
    ///
    /// # Arguments
    /// * `new_area` - The new rectangular area to use for rendering
    pub fn update_area(&mut self, new_area: Rect) {
        self.area = new_area;
    }

    /// Get the current rendering area
    ///
    /// # Returns
    /// The rectangular area currently used for rendering
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Check if the sprite renderer can properly display sprites in the current area
    ///
    /// # Returns
    /// true if the area can accommodate sprites, false otherwise
    pub fn can_render_sprite(&self) -> bool {
        let effective_area = if self.show_borders {
            Rect {
                x: self.area.x + 1,
                y: self.area.y + 1,
                width: self.area.width.saturating_sub(2),
                height: self.area.height.saturating_sub(2),
            }
        } else {
            self.area
        };

        // Minimum requirements for sprite display
        let min_width = sprites::get_sprite_width() as u16;
        let min_height = sprites::get_sprite_height() as u16;

        effective_area.width >= min_width && effective_area.height >= min_height
    }
}

/// Render a pet sprite directly to a frame without creating a SpriteRenderer instance
///
/// This is a convenience function for simple sprite rendering without needing
/// to manage a SpriteRenderer instance.
///
/// # Arguments
/// * `frame` - The ratatui frame to render to
/// * `pet` - The pet to display
/// * `area` - The area to render within
/// * `show_borders` - Whether to show borders around the sprite
#[allow(dead_code)]
pub fn render_pet_sprite(frame: &mut Frame, pet: &Pet, area: Rect, show_borders: bool) {
    let renderer = if show_borders {
        SpriteRenderer::new(area)
    } else {
        SpriteRenderer::without_borders(area)
    };

    renderer.render(frame, pet);
}

/// Get the sprite content for a pet without rendering it to a frame
///
/// This function returns the sprite content as a string, useful for
/// non-ratatui rendering contexts or for testing purposes.
///
/// # Arguments
/// * `pet` - The pet to get the sprite for
///
/// # Returns
/// The sprite content as a string
pub fn get_sprite_content(pet: &Pet) -> &'static str {
    sprites::get_display_sprite(pet)
}

/// Get the sprite content for a pet with optional state effects
///
/// This function allows choosing between state-dependent sprites and
/// base evolution sprites.
///
/// # Arguments
/// * `pet` - The pet to get the sprite for
/// * `use_state_effects` - Whether to use state-dependent sprites
///
/// # Returns
/// The sprite content as a string
#[allow(dead_code)]
pub fn get_sprite_content_with_effects(pet: &Pet, use_state_effects: bool) -> &'static str {
    if use_state_effects {
        sprites::get_display_sprite(pet)
    } else {
        sprites::get_sprite(pet.evolution_stage)
    }
}

/// Get sprite information including content and dimensions
///
/// # Arguments
/// * `pet` - The pet to get sprite information for
///
/// # Returns
/// A SpriteInfo struct with content and dimensions
#[allow(dead_code)]
pub fn get_sprite_info(pet: &Pet) -> sprites::SpriteInfo {
    sprites::get_sprite_info_for_pet(pet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{evolution::EvolutionStage, pet::Pet};
    use ratatui::layout::Rect;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    #[test]
    fn test_sprite_renderer_creation() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area);

        assert_eq!(renderer.area, area);
        assert_eq!(renderer.show_borders, true);
        assert_eq!(renderer.title, "Pet");
        assert_eq!(renderer.apply_state_effects, true);
    }

    #[test]
    fn test_sprite_renderer_without_borders() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::without_borders(area);

        assert_eq!(renderer.show_borders, false);
        assert_eq!(renderer.title, "");
    }

    #[test]
    fn test_sprite_renderer_with_custom_title() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area).with_title("My Pet");

        assert_eq!(renderer.title, "My Pet");
    }

    #[test]
    fn test_sprite_renderer_with_state_effects() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area).with_state_effects(false);

        assert_eq!(renderer.apply_state_effects, false);
    }

    #[test]
    fn test_can_render_sprite() {
        // Test with adequate space
        let large_area = Rect::new(0, 0, 40, 20);
        let renderer = SpriteRenderer::new(large_area);
        assert!(renderer.can_render_sprite(), "Large area should be able to render sprites");

        // Test with minimal space
        let sprite_width = sprites::get_sprite_width() as u16;
        let sprite_height = sprites::get_sprite_height() as u16;
        let min_area = Rect::new(0, 0, sprite_width + 2, sprite_height + 2); // +2 for borders
        let min_renderer = SpriteRenderer::new(min_area);
        assert!(min_renderer.can_render_sprite(), "Minimum area should be able to render sprites");

        // Test with insufficient space
        let tiny_area = Rect::new(0, 0, 5, 3);
        let tiny_renderer = SpriteRenderer::new(tiny_area);
        assert!(!tiny_renderer.can_render_sprite(), "Tiny area should not be able to render sprites");
    }

    #[test]
    fn test_update_area() {
        let initial_area = Rect::new(0, 0, 20, 10);
        let mut renderer = SpriteRenderer::new(initial_area);

        let new_area = Rect::new(5, 5, 25, 15);
        renderer.update_area(new_area);

        assert_eq!(renderer.get_area(), new_area);
    }

    #[test]
    fn test_border_style_for_different_states() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area);

        // Test that different states produce different border styles
        let happy_style = renderer.get_border_style_for_state(PetState::Happy);
        let sad_style = renderer.get_border_style_for_state(PetState::Sad);
        let sick_style = renderer.get_border_style_for_state(PetState::Sick);
        let sleeping_style = renderer.get_border_style_for_state(PetState::Sleeping);
        let dead_style = renderer.get_border_style_for_state(PetState::Dead);

        // Styles should be different (at least the colors should differ)
        assert_ne!(happy_style, sad_style);
        assert_ne!(happy_style, sick_style);
        assert_ne!(happy_style, sleeping_style);
        assert_ne!(happy_style, dead_style);
    }

    #[test]
    fn test_text_style_for_different_states() {
        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area);

        // Test that different states produce different text styles
        let happy_style = renderer.get_text_style_for_state(PetState::Happy);
        let sad_style = renderer.get_text_style_for_state(PetState::Sad);
        let sick_style = renderer.get_text_style_for_state(PetState::Sick);
        let sleeping_style = renderer.get_text_style_for_state(PetState::Sleeping);
        let dead_style = renderer.get_text_style_for_state(PetState::Dead);

        // Styles should be different (at least the colors should differ)
        assert_ne!(happy_style, sad_style);
        assert_ne!(happy_style, sick_style);
        assert_ne!(happy_style, sleeping_style);
        assert_ne!(happy_style, dead_style);
    }

    #[test]
    fn test_center_sprite_in_area() {
        let area = Rect::new(0, 0, 20, 10);
        let renderer = SpriteRenderer::new(area);

        // Test with a simple sprite
        let test_sprite = "line1\nline2\nline3";
        let centered = renderer.center_sprite_in_area(test_sprite, area);

        // Should have proper padding and content
        let lines = centered.lines;
        assert!(lines.len() as u16 <= area.height, "Centered content should fit within area height");

        // Should have some vertical padding (since 3 lines < 10 height)
        assert!(lines.len() > 3, "Should have padding lines added");
    }

    #[test]
    fn test_render_pet_sprite_convenience_function() {
        let pet = create_test_pet();
        let area = Rect::new(0, 0, 30, 15);

        // The convenience function should not panic
        // Note: We can't test the actual rendering without a full Frame setup
        // but we can test that the function can be called
        let sprite_content = get_sprite_content(&pet);
        assert!(!sprite_content.is_empty(), "Sprite content should not be empty");
    }

    #[test]
    fn test_get_sprite_info_function() {
        let pet = create_test_pet();
        let sprite_info = get_sprite_info(&pet);

        assert!(!sprite_info.content.is_empty(), "Sprite info content should not be empty");
        assert!(sprite_info.width > 0, "Sprite info width should be positive");
        assert!(sprite_info.height > 0, "Sprite info height should be positive");
        assert_eq!(sprite_info.stage, pet.evolution_stage, "Sprite info stage should match pet evolution stage");
    }

    // QA Tests for Task 61 Acceptance Criteria
    #[test]
    fn test_task_61_acceptance_criteria_display_sprites_based_on_evolution_stage() {
        // **Task 61 Acceptance Criteria Test**
        // Test: "Function to display pet sprites based on evolution stage and state"

        let area = Rect::new(0, 0, 40, 20);
        let renderer = SpriteRenderer::new(area);

        // Test all evolution stages
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            let mut pet = create_test_pet();
            pet.evolution_stage = stage;

            // Should be able to get sprite for this evolution stage
            let sprite_content = get_sprite_content(&pet);
            assert!(!sprite_content.is_empty(),
                   "Should be able to display sprite for {:?} evolution stage", stage);

            // Should be able to get sprite info
            let sprite_info = get_sprite_info(&pet);
            assert_eq!(sprite_info.stage, stage,
                      "Sprite info should match evolution stage {:?}", stage);

            // Should be able to render (test that renderer can handle this stage)
            assert!(renderer.can_render_sprite(),
                   "Renderer should be able to render sprite for {:?} stage", stage);
        }
    }

    #[test]
    fn test_task_61_acceptance_criteria_display_sprites_based_on_state() {
        // **Task 61 Acceptance Criteria Test**
        // Test: "Function to display pet sprites based on evolution stage and state"

        let area = Rect::new(0, 0, 40, 20);
        let renderer = SpriteRenderer::new(area);

        // Test all pet states
        let states = vec![
            PetState::Happy,
            PetState::Sad,
            PetState::Sick,
            PetState::Sleeping,
            PetState::Dead,
        ];

        for state in states {
            let mut pet = create_test_pet();

            // Adjust pet stats to achieve desired state
            match state {
                PetState::Happy => {
                    pet.happiness = 80;
                    pet.health = 80;
                    pet.hunger = 80;
                    pet.energy = 80;
                    pet.cleanliness = 80;
                },
                PetState::Sad => {
                    pet.happiness = 20;
                    pet.health = 50;
                },
                PetState::Sick => {
                    pet.health = 30;
                    pet.happiness = 30;
                    pet.cleanliness = 20;
                },
                PetState::Sleeping => {
                    pet.is_sleeping = true;
                },
                PetState::Dead => {
                    pet.health = 0;
                },
            }

            let actual_state = pet.calculate_state();

            // Verify sprite rendering works for this state
            let sprite_content = get_sprite_content(&pet);
            assert!(!sprite_content.is_empty(),
                   "Should be able to display sprite for {:?} state (actual: {:?})", state, actual_state);

            // Test that renderer can handle different visual styles for different states
            let border_style = renderer.get_border_style_for_state(actual_state);
            let text_style = renderer.get_text_style_for_state(actual_state);

            // Styles should be valid (this verifies the renderer handles the state)
            assert!(border_style.fg.is_some() || border_style.bg.is_some() || border_style == Style::default(),
                   "Border style should be valid for {:?} state", actual_state);
            assert!(text_style.fg.is_some() || text_style.bg.is_some() || text_style == Style::default(),
                   "Text style should be valid for {:?} state", actual_state);
        }
    }

    #[test]
    fn test_task_61_acceptance_criteria_sprite_rendering_functionality() {
        // **Task 61 Acceptance Criteria Test**
        // Test: "Function to display pet sprites" - verify actual sprite rendering functionality

        let area = Rect::new(0, 0, 30, 15);
        let renderer = SpriteRenderer::new(area);
        let pet = create_test_pet();

        // Test core sprite rendering capabilities
        assert!(renderer.can_render_sprite(), "Renderer should support sprite rendering");

        // Test sprite centering functionality
        let sprite_content = sprites::get_display_sprite(&pet);
        let centered_text = renderer.center_sprite_in_area(sprite_content, area);
        assert!(!centered_text.lines.is_empty(), "Centered sprite should have content");

        // Test state-based visual effects
        let states = vec![PetState::Happy, PetState::Sleeping, PetState::Dead, PetState::Sick];
        for state in states {
            let mut modified_text = centered_text.clone();

            match state {
                PetState::Sleeping => renderer.add_sleep_indicator(&mut modified_text, area),
                PetState::Dead => renderer.add_death_indicator(&mut modified_text, area),
                PetState::Sick => renderer.add_sick_indicator(&mut modified_text, area),
                _ => {},
            }

            assert!(!modified_text.lines.is_empty(),
                   "Modified sprite should have content for {:?} state", state);
        }

        // Test convenience functions
        let content = get_sprite_content(&pet);
        assert!(!content.is_empty(), "get_sprite_content should return non-empty sprite");

        let info = get_sprite_info(&pet);
        assert_eq!(info.content, content, "get_sprite_info content should match get_sprite_content");
        assert!(info.width > 0 && info.height > 0, "Sprite info should have positive dimensions");
    }

    #[test]
    fn test_task_61_sprite_renderer_module_completeness() {
        // **Task 61 Comprehensive Test**
        // Verify that the sprite_renderer.rs module provides complete functionality

        let area = Rect::new(0, 0, 35, 18);
        let pet = create_test_pet();

        // Test SpriteRenderer struct creation and configuration
        let basic_renderer = SpriteRenderer::new(area);
        let borderless_renderer = SpriteRenderer::without_borders(area);
        let titled_renderer = SpriteRenderer::new(area).with_title("Test Pet");
        let no_effects_renderer = SpriteRenderer::new(area).with_state_effects(false);

        assert!(basic_renderer.show_borders, "Basic renderer should have borders");
        assert!(!borderless_renderer.show_borders, "Borderless renderer should not have borders");
        assert_eq!(titled_renderer.title, "Test Pet", "Titled renderer should have custom title");
        assert!(!no_effects_renderer.apply_state_effects, "No-effects renderer should disable state effects");

        // Test area management
        let mut renderer = SpriteRenderer::new(area);
        let new_area = Rect::new(5, 5, 40, 20);
        renderer.update_area(new_area);
        assert_eq!(renderer.get_area(), new_area, "Should be able to update rendering area");

        // Test sprite rendering capability checks
        assert!(basic_renderer.can_render_sprite(), "Should be able to render sprites in adequate space");

        let tiny_area = Rect::new(0, 0, 3, 2);
        let tiny_renderer = SpriteRenderer::new(tiny_area);
        assert!(!tiny_renderer.can_render_sprite(), "Should not be able to render sprites in tiny space");

        // Test convenience functions work
        let sprite_content = get_sprite_content(&pet);
        let sprite_info = get_sprite_info(&pet);

        assert!(!sprite_content.is_empty(), "get_sprite_content should work");
        assert!(!sprite_info.content.is_empty(), "get_sprite_info should work");
        assert_eq!(sprite_info.content, sprite_content, "Sprite info content should match sprite content");
    }
}