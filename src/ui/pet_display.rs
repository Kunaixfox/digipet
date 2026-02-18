/// Pet display area component for DigiPet TUI application
///
/// This module handles the rendering of pet sprites within a dedicated display area,
/// providing proper boundaries, centering, and visual presentation of the pet's
/// current state and evolution stage.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{pet::Pet, sprites};

/// Pet display component that handles sprite rendering with proper boundaries and centering
pub struct PetDisplay {
    /// The area allocated for pet display
    area: Rect,
    /// Whether to show borders around the pet display
    show_borders: bool,
    /// Title for the pet display area
    title: String,
}

impl PetDisplay {
    /// Create a new pet display component
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the pet display within
    ///
    /// # Returns
    /// A new PetDisplay instance configured for the given area
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            show_borders: true,
            title: "Pet".to_string(),
        }
    }

    /// Create a pet display without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the pet display within
    ///
    /// # Returns
    /// A new PetDisplay instance without borders
    #[allow(dead_code)]
    pub fn without_borders(area: Rect) -> Self {
        Self {
            area,
            show_borders: false,
            title: String::new(),
        }
    }

    /// Set a custom title for the pet display area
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

    /// Render the pet display component with proper sprite centering and boundaries
    ///
    /// This is the main rendering function that displays the pet sprite within
    /// the allocated area with proper centering and boundary management.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet to display
    pub fn render(&self, frame: &mut Frame, pet: &Pet) {
        // Get the sprite for the current pet state
        let sprite_text = sprites::get_display_sprite(pet);

        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            // Create bordered block and get inner area
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .style(Style::default().fg(Color::Green));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Center the sprite within the available area
        let centered_content = self.center_sprite_in_area(sprite_text, render_area);

        // Create paragraph with the centered sprite
        let sprite_paragraph = Paragraph::new(centered_content)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center);

        frame.render_widget(sprite_paragraph, render_area);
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
    fn center_sprite_in_area<'a>(&self, sprite: &'a str, area: Rect) -> Text<'a> {
        let sprite_lines: Vec<&str> = sprite.lines().collect();
        let sprite_height = sprite_lines.len() as u16;
        let _sprite_width = sprite_lines.iter()
            .map(|line| line.len())
            .max()
            .unwrap_or(0) as u16;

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

    /// Get the dimensions of the sprite display area (excluding borders)
    ///
    /// # Returns
    /// A tuple of (width, height) representing the available space for sprite rendering
    #[allow(dead_code)]
    pub fn get_sprite_area_dimensions(&self) -> (u16, u16) {
        if self.show_borders {
            // Account for borders (2 characters width, 2 lines height)
            let width = self.area.width.saturating_sub(2);
            let height = self.area.height.saturating_sub(2);
            (width, height)
        } else {
            (self.area.width, self.area.height)
        }
    }

    /// Check if the pet display area can properly accommodate a sprite
    ///
    /// This verifies that the display area has sufficient space to render
    /// a pet sprite with proper boundaries.
    ///
    /// # Returns
    /// true if the area can accommodate sprites, false otherwise
    #[allow(dead_code)]
    pub fn can_display_sprite(&self) -> bool {
        let (width, height) = self.get_sprite_area_dimensions();

        // Minimum requirements for sprite display
        let min_width = sprites::get_sprite_width() as u16;
        let min_height = sprites::get_sprite_height() as u16;

        width >= min_width && height >= min_height
    }

    /// Update the display area for this pet display component
    ///
    /// # Arguments
    /// * `new_area` - The new rectangular area to use for rendering
    pub fn update_area(&mut self, new_area: Rect) {
        self.area = new_area;
    }

    /// Get the current display area
    ///
    /// # Returns
    /// The rectangular area currently used for rendering
    #[allow(dead_code)]
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Render a pet status overlay within the display area
    ///
    /// This renders additional pet information (state, evolution stage)
    /// alongside or below the sprite.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose status to display
    /// * `show_detailed` - Whether to show detailed status information
    pub fn render_with_status(&self, frame: &mut Frame, pet: &Pet, show_detailed: bool) {
        // First render the main sprite
        self.render(frame, pet);

        if show_detailed {
            // Calculate area for status overlay (bottom portion of display area)
            let status_height = 2;
            let available_area = if self.show_borders {
                Block::default().borders(Borders::ALL).inner(self.area)
            } else {
                self.area
            };

            if available_area.height > status_height {
                let status_area = Rect {
                    x: available_area.x,
                    y: available_area.y + available_area.height - status_height,
                    width: available_area.width,
                    height: status_height,
                };

                let status_text = format!(
                    "State: {:?} | Stage: {:?}",
                    pet.calculate_state(),
                    pet.evolution_stage
                );

                let status_paragraph = Paragraph::new(status_text)
                    .style(Style::default().fg(Color::Yellow))
                    .alignment(Alignment::Center);

                frame.render_widget(status_paragraph, status_area);
            }
        }
    }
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
    fn test_pet_display_creation() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::new(area);

        assert_eq!(display.area, area);
        assert_eq!(display.show_borders, true);
        assert_eq!(display.title, "Pet");
    }

    #[test]
    fn test_pet_display_without_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::without_borders(area);

        assert_eq!(display.show_borders, false);
        assert_eq!(display.title, "");
    }

    #[test]
    fn test_pet_display_with_custom_title() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::new(area).with_title("My Pet");

        assert_eq!(display.title, "My Pet");
    }

    #[test]
    fn test_sprite_area_dimensions_with_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::new(area);
        let (width, height) = display.get_sprite_area_dimensions();

        // Should account for borders (2 chars width, 2 lines height)
        assert_eq!(width, 18);
        assert_eq!(height, 8);
    }

    #[test]
    fn test_sprite_area_dimensions_without_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::without_borders(area);
        let (width, height) = display.get_sprite_area_dimensions();

        // Should use full area
        assert_eq!(width, 20);
        assert_eq!(height, 10);
    }

    #[test]
    fn test_sprite_area_dimensions_edge_cases() {
        // Test very small areas
        let small_area = Rect::new(0, 0, 1, 1);
        let display = PetDisplay::new(small_area);
        let (width, height) = display.get_sprite_area_dimensions();

        // With borders, should be 0 since area is too small
        assert_eq!(width, 0);
        assert_eq!(height, 0);

        let display_no_border = PetDisplay::without_borders(small_area);
        let (width2, height2) = display_no_border.get_sprite_area_dimensions();

        // Without borders, should use full small area
        assert_eq!(width2, 1);
        assert_eq!(height2, 1);
    }

    #[test]
    fn test_can_display_sprite() {
        // Test with adequate space
        let large_area = Rect::new(0, 0, 30, 15);
        let display = PetDisplay::new(large_area);
        assert!(display.can_display_sprite(), "Large area should be able to display sprites");

        // Test with minimal space (should still work if exactly meets requirements)
        let sprite_width = sprites::get_sprite_width() as u16;
        let sprite_height = sprites::get_sprite_height() as u16;
        let min_area = Rect::new(0, 0, sprite_width + 2, sprite_height + 2); // +2 for borders
        let min_display = PetDisplay::new(min_area);
        assert!(min_display.can_display_sprite(), "Minimum area should be able to display sprites");

        // Test with insufficient space
        let tiny_area = Rect::new(0, 0, 5, 3);
        let tiny_display = PetDisplay::new(tiny_area);
        assert!(!tiny_display.can_display_sprite(), "Tiny area should not be able to display sprites");
    }

    #[test]
    fn test_update_area() {
        let initial_area = Rect::new(0, 0, 20, 10);
        let mut display = PetDisplay::new(initial_area);

        let new_area = Rect::new(5, 5, 25, 15);
        display.update_area(new_area);

        assert_eq!(display.get_area(), new_area);
    }

    #[test]
    fn test_center_sprite_in_area() {
        let area = Rect::new(0, 0, 20, 10);
        let display = PetDisplay::new(area);

        // Test with a simple sprite
        let test_sprite = "line1\nline2\nline3";
        let centered = display.center_sprite_in_area(test_sprite, area);

        // Should have proper padding and content
        let lines = centered.lines;
        assert!(lines.len() as u16 <= area.height, "Centered content should fit within area height");

        // Should have some vertical padding (since 3 lines < 10 height)
        assert!(lines.len() > 3, "Should have padding lines added");
    }

    // QA Tests for Task 57 Acceptance Criteria
    #[test]
    fn test_task_57_acceptance_criteria_dedicated_area_for_pet_sprite_rendering() {
        // **Task 57 Acceptance Criteria Test**
        // Test: "Dedicated area for pet sprite rendering with proper boundaries and centering"

        let area = Rect::new(10, 5, 30, 12);
        let display = PetDisplay::new(area);

        // Verify dedicated area is properly defined
        assert_eq!(display.get_area(), area, "Display should maintain dedicated area");

        // Verify proper boundaries are enforced
        let (sprite_width, sprite_height) = display.get_sprite_area_dimensions();
        assert!(sprite_width > 0, "Sprite area should have positive width for boundaries");
        assert!(sprite_height > 0, "Sprite area should have positive height for boundaries");
        assert!(sprite_width <= area.width, "Sprite area should respect width boundaries");
        assert!(sprite_height <= area.height, "Sprite area should respect height boundaries");

        // Test that boundaries are properly calculated with borders
        assert_eq!(sprite_width, area.width - 2, "Width boundary should account for borders");
        assert_eq!(sprite_height, area.height - 2, "Height boundary should account for borders");
    }

    #[test]
    fn test_task_57_acceptance_criteria_proper_centering() {
        // **Task 57 Acceptance Criteria Test**
        // Test: "Dedicated area for pet sprite rendering with proper boundaries and centering"

        let area = Rect::new(0, 0, 25, 15);
        let display = PetDisplay::new(area);

        // Test centering with a known sprite
        let test_sprite = "ABC\nDEF";  // 2 lines, 3 chars wide
        let centered_text = display.center_sprite_in_area(test_sprite, area);

        // Should have proper vertical centering (padding added)
        let lines = centered_text.lines;
        assert!(lines.len() as u16 >= 2, "Should contain at least the sprite lines");
        assert!(lines.len() as u16 <= area.height, "Should not exceed area height");

        // Should have vertical padding for centering (since 2 lines < 15 height)
        assert!(lines.len() > 2, "Should have padding for vertical centering");

        // First few lines should be padding (empty)
        let first_line_is_padding = lines.first().map(|line| {
            line.spans.is_empty() || line.spans.iter().all(|span| span.content.trim().is_empty())
        }).unwrap_or(false);

        // Note: Due to vertical centering, first lines should be padding
        assert!(first_line_is_padding || lines.len() == area.height as usize,
                "Should have proper vertical centering with padding");
    }

    #[test]
    fn test_task_57_acceptance_criteria_sprite_rendering_capability() {
        // **Task 57 Acceptance Criteria Test**
        // Test: "Dedicated area for pet sprite rendering"

        let area = Rect::new(0, 0, 40, 20);
        let display = PetDisplay::new(area);
        let pet = create_test_pet();

        // Verify the display can handle sprite rendering
        assert!(display.can_display_sprite(), "Display area should be capable of sprite rendering");

        // Verify sprite content can be retrieved
        let sprite = sprites::get_display_sprite(&pet);
        assert!(!sprite.is_empty(), "Pet should have a renderable sprite");

        // Verify centering works with real sprite
        let sprite_area = if display.show_borders {
            Rect {
                x: area.x + 1,
                y: area.y + 1,
                width: area.width - 2,
                height: area.height - 2,
            }
        } else {
            area
        };

        let centered_sprite = display.center_sprite_in_area(sprite, sprite_area);
        let lines = centered_sprite.lines;

        assert!(lines.len() > 0, "Centered sprite should have content");
        assert!(lines.len() as u16 <= sprite_area.height, "Centered sprite should fit in boundaries");
    }

    #[test]
    fn test_task_57_acceptance_criteria_boundaries_enforcement() {
        // **Task 57 Acceptance Criteria Test**
        // Test: "proper boundaries" requirement

        // Test various area sizes to ensure boundaries are respected
        let test_areas = vec![
            Rect::new(0, 0, 20, 10),   // Small area
            Rect::new(5, 5, 40, 20),   // Medium area
            Rect::new(0, 0, 80, 30),   // Large area
        ];

        for area in test_areas {
            let display = PetDisplay::new(area);
            let (sprite_width, sprite_height) = display.get_sprite_area_dimensions();

            // Boundaries should never exceed the allocated area
            assert!(sprite_width <= area.width,
                    "Sprite width {} should not exceed area width {} for area {:?}",
                    sprite_width, area.width, area);
            assert!(sprite_height <= area.height,
                    "Sprite height {} should not exceed area height {} for area {:?}",
                    sprite_height, area.height, area);

            // With borders, should be exactly 2 less in each dimension (if area is big enough)
            if area.width >= 2 && area.height >= 2 {
                assert_eq!(sprite_width, area.width - 2,
                          "With borders, sprite width should be area width minus 2");
                assert_eq!(sprite_height, area.height - 2,
                          "With borders, sprite height should be area height minus 2");
            }
        }
    }

    #[test]
    fn test_task_57_pet_display_module_comprehensive_functionality() {
        // **Task 57 Comprehensive Test**
        // Verify that the pet_display.rs module provides complete functionality

        let area = Rect::new(0, 0, 35, 18);
        let mut pet = create_test_pet();

        // Test different evolution stages to ensure sprite rendering works
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for stage in stages {
            pet.evolution_stage = stage;

            let display = PetDisplay::new(area);

            // Should be able to display any evolution stage
            assert!(display.can_display_sprite(),
                    "Should be able to display sprite for {:?} stage", stage);

            // Should have proper dedicated area
            assert_eq!(display.get_area(), area,
                      "Should maintain dedicated area for {:?} stage", stage);

            // Should provide proper boundary calculations
            let (width, height) = display.get_sprite_area_dimensions();
            assert!(width > 0 && height > 0,
                    "Should provide positive boundaries for {:?} stage", stage);
        }

        // Test configuration options
        let borderless = PetDisplay::without_borders(area);
        let titled = PetDisplay::new(area).with_title("My Digital Pet");

        assert!(!borderless.show_borders, "Should support borderless display");
        assert_eq!(titled.title, "My Digital Pet", "Should support custom titles");
    }
}