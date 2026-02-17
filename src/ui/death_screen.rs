/// Death screen component for DigiPet TUI application
///
/// This module provides UI components and functionality for displaying death state
/// information and managing the death screen interface with restart options.
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};
use crate::pet::{Pet, PetState};

/// Death screen component that shows death message and restart options
pub struct DeathScreen {
    /// The area allocated for death screen display
    area: Rect,
    /// Whether to show borders around the death screen
    show_borders: bool,
    /// Title for the death screen
    title: String,
    /// Current selection state for restart menu
    list_state: ListState,
    /// Available restart options
    restart_options: Vec<RestartOption>,
    /// Selected restart option index
    selected_index: usize,
    /// Death message to display
    death_message: String,
    /// Pet's final stats for display
    final_stats: Option<PetStats>,
}

/// Represents the different restart options available when pet dies
#[derive(Debug, Clone, PartialEq)]
pub enum RestartOption {
    /// Start a new game with a fresh pet
    NewGame,
    /// Quit the application
    Quit,
}

/// Pet stats snapshot for death screen display
#[derive(Debug, Clone)]
pub struct PetStats {
    pub health: u8,
    pub happiness: u8,
    pub hunger: u8,
    pub energy: u8,
    pub cleanliness: u8,
}

impl DeathScreen {
    /// Create a new death screen component
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the death screen within
    ///
    /// # Returns
    /// A new DeathScreen instance configured for the given area
    pub fn new(area: Rect) -> Self {
        let restart_options = vec![RestartOption::NewGame, RestartOption::Quit];
        let mut screen = Self {
            area,
            show_borders: true,
            title: "Pet has died".to_string(),
            list_state: ListState::default(),
            restart_options,
            selected_index: 0,
            death_message: "Your pet has died. Better care is needed to keep your pet healthy.".to_string(),
            final_stats: None,
        };
        screen.list_state.select(Some(0));
        screen
    }

    /// Create a death screen without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the death screen within
    ///
    /// # Returns
    /// A new DeathScreen instance without borders
    pub fn without_borders(area: Rect) -> Self {
        let restart_options = vec![RestartOption::NewGame, RestartOption::Quit];
        let mut screen = Self {
            area,
            show_borders: false,
            title: String::new(),
            list_state: ListState::default(),
            restart_options,
            selected_index: 0,
            death_message: "Your pet has died. Better care is needed to keep your pet healthy.".to_string(),
            final_stats: None,
        };
        screen.list_state.select(Some(0));
        screen
    }

    /// Set a custom title for the death screen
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

    /// Set a custom death message
    ///
    /// # Arguments
    /// * `message` - The death message to display
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_death_message<S: Into<String>>(mut self, message: S) -> Self {
        self.death_message = message.into();
        self
    }

    /// Update the death screen with current pet information
    ///
    /// # Arguments
    /// * `pet` - The dead pet to display information for
    pub fn update_from_pet(&mut self, pet: &Pet) {
        if pet.calculate_state() == PetState::Dead {
            self.final_stats = Some(PetStats {
                health: pet.health,
                happiness: pet.happiness,
                hunger: pet.hunger,
                energy: pet.energy,
                cleanliness: pet.cleanliness,
            });

            // Set death message based on cause of death (health = 0)
            if pet.health == 0 {
                self.death_message = "Your pet died from poor health. Take better care next time!".to_string();
            } else {
                self.death_message = "Your pet has died. Better care is needed to keep your pet healthy.".to_string();
            }
        }
    }

    /// Get the available restart options
    ///
    /// # Returns
    /// A slice of all RestartOptions available
    pub fn get_restart_options(&self) -> &[RestartOption] {
        &self.restart_options
    }

    /// Get the currently selected restart option
    ///
    /// # Returns
    /// The currently selected RestartOption, or None if nothing is selected
    pub fn get_selected_option(&self) -> Option<RestartOption> {
        if self.selected_index < self.restart_options.len() {
            Some(self.restart_options[self.selected_index].clone())
        } else {
            None
        }
    }

    /// Get the index of the currently selected restart option
    ///
    /// # Returns
    /// The zero-based index of the selected option
    pub fn get_selected_index(&self) -> usize {
        self.selected_index
    }

    /// Move selection to the next restart option (wrapping around to start)
    pub fn select_next(&mut self) {
        if !self.restart_options.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.restart_options.len();
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Move selection to the previous restart option (wrapping around to end)
    pub fn select_previous(&mut self) {
        if !self.restart_options.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.restart_options.len() - 1
            } else {
                self.selected_index - 1
            };
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Select a specific restart option by index
    ///
    /// # Arguments
    /// * `index` - The index of the option to select
    ///
    /// # Returns
    /// true if the selection was successful, false if index is out of bounds
    pub fn select_option(&mut self, index: usize) -> bool {
        if index < self.restart_options.len() {
            self.selected_index = index;
            self.list_state.select(Some(index));
            true
        } else {
            false
        }
    }

    /// Check if the death screen should be displayed (pet is dead)
    ///
    /// # Arguments
    /// * `pet` - The pet to check
    ///
    /// # Returns
    /// true if the death screen should be shown
    pub fn should_display(pet: &Pet) -> bool {
        pet.calculate_state() == PetState::Dead
    }

    /// Get the death message text
    ///
    /// # Returns
    /// The current death message
    pub fn get_death_message(&self) -> &str {
        &self.death_message
    }

    /// Get final stats for display
    ///
    /// # Returns
    /// Optional reference to the final pet stats
    pub fn get_final_stats(&self) -> Option<&PetStats> {
        self.final_stats.as_ref()
    }

    /// Render the death screen component
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    pub fn render(&mut self, frame: &mut Frame) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .title_alignment(Alignment::Center)
                .style(Style::default().fg(Color::Red));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Create layout for death screen content
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Death message area
                Constraint::Length(6), // Final stats area
                Constraint::Min(4),    // Restart options area
            ])
            .split(render_area);

        // Render death message
        self.render_death_message(frame, chunks[0]);

        // Render final stats if available
        if let Some(ref stats) = self.final_stats {
            self.render_final_stats(frame, chunks[1], stats);
        }

        // Render restart options
        self.render_restart_options(frame, chunks[2]);
    }

    /// Render the death message section
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The area to render the death message in
    fn render_death_message(&self, frame: &mut Frame, area: Rect) {
        let death_content = vec![
            Line::from(vec![
                Span::styled(
                    "💀",
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(
                    "GAME OVER",
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(
                    "💀",
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                self.death_message.clone(),
                Style::default().fg(Color::Yellow),
            )),
        ];

        let paragraph = Paragraph::new(death_content)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White));

        frame.render_widget(paragraph, area);
    }

    /// Render the final stats section
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The area to render the final stats in
    /// * `stats` - The pet stats to display
    fn render_final_stats(&self, frame: &mut Frame, area: Rect, stats: &PetStats) {
        let stats_content = vec![
            Line::from(Span::styled(
                "Final Stats:",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("Health: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", stats.health),
                    Style::default().fg(if stats.health == 0 { Color::Red } else { Color::White }),
                ),
                Span::raw("  "),
                Span::styled("Happiness: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", stats.happiness),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(vec![
                Span::styled("Hunger: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", stats.hunger),
                    Style::default().fg(Color::White),
                ),
                Span::raw("   "),
                Span::styled("Energy: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", stats.energy),
                    Style::default().fg(Color::White),
                ),
                Span::raw("  "),
                Span::styled("Clean: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", stats.cleanliness),
                    Style::default().fg(Color::White),
                ),
            ]),
        ];

        let paragraph = Paragraph::new(stats_content)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White));

        frame.render_widget(paragraph, area);
    }

    /// Render the restart options menu
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `area` - The area to render the restart options in
    fn render_restart_options(&mut self, frame: &mut Frame, area: Rect) {
        // Create restart option list items
        let list_items: Vec<ListItem> = self
            .restart_options
            .iter()
            .enumerate()
            .map(|(i, option)| {
                let content = match option {
                    RestartOption::NewGame => "New Game",
                    RestartOption::Quit => "Quit",
                };

                let style = if i == self.selected_index {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::White)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                ListItem::new(Line::from(Span::styled(content, style)))
            })
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .title("Choose an option:")
                    .title_alignment(Alignment::Center)
                    .borders(Borders::ALL)
                    .style(Style::default().fg(Color::Green)),
            )
            .highlight_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD),
            );

        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    /// Update the display area for this death screen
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
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Get the effective rendering area (excluding borders if present)
    ///
    /// # Returns
    /// The rectangular area available for content rendering
    pub fn get_content_area(&self) -> Rect {
        if self.show_borders {
            Rect {
                x: self.area.x + 1,
                y: self.area.y + 1,
                width: self.area.width.saturating_sub(2),
                height: self.area.height.saturating_sub(2),
            }
        } else {
            self.area
        }
    }

    /// Reset the death screen to default state
    pub fn reset(&mut self) {
        self.selected_index = 0;
        self.list_state.select(Some(0));
        self.final_stats = None;
        self.death_message = "Your pet has died. Better care is needed to keep your pet healthy.".to_string();
    }
}

impl Default for DeathScreen {
    fn default() -> Self {
        Self::new(Rect::new(0, 0, 50, 20))
    }
}

impl RestartOption {
    /// Get all available restart options
    ///
    /// # Returns
    /// Array slice of all RestartOption variants
    pub fn all_options() -> &'static [RestartOption] {
        &[RestartOption::NewGame, RestartOption::Quit]
    }

    /// Get the display name for this restart option
    ///
    /// # Returns
    /// Human-readable name for the restart option
    pub fn display_name(&self) -> &'static str {
        match self {
            RestartOption::NewGame => "New Game",
            RestartOption::Quit => "Quit",
        }
    }

    /// Check if this restart option requires confirmation
    ///
    /// # Returns
    /// true if the option should show a confirmation dialog
    pub fn requires_confirmation(&self) -> bool {
        matches!(self, RestartOption::Quit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use ratatui::layout::Rect;

    fn create_test_pet() -> Pet {
        Pet::new()
    }

    fn create_dead_pet() -> Pet {
        let mut pet = Pet::new();
        pet.health = 0;
        pet
    }

    #[test]
    fn test_death_screen_creation() {
        let area = Rect::new(0, 0, 50, 20);
        let screen = DeathScreen::new(area);

        assert_eq!(screen.area, area);
        assert_eq!(screen.show_borders, true);
        assert_eq!(screen.title, "Pet has died");
        assert_eq!(screen.selected_index, 0);
        assert_eq!(screen.restart_options.len(), 2);
        assert!(screen.death_message.contains("pet has died"));
    }

    #[test]
    fn test_death_screen_without_borders() {
        let area = Rect::new(0, 0, 50, 20);
        let screen = DeathScreen::without_borders(area);

        assert_eq!(screen.show_borders, false);
        assert_eq!(screen.title, "");
    }

    #[test]
    fn test_death_screen_with_custom_title() {
        let area = Rect::new(0, 0, 50, 20);
        let screen = DeathScreen::new(area).with_title("Game Over");

        assert_eq!(screen.title, "Game Over");
    }

    #[test]
    fn test_death_screen_with_custom_message() {
        let area = Rect::new(0, 0, 50, 20);
        let screen = DeathScreen::new(area).with_death_message("Custom death message");

        assert_eq!(screen.death_message, "Custom death message");
    }

    #[test]
    fn test_should_display() {
        let alive_pet = create_test_pet();
        let dead_pet = create_dead_pet();

        assert!(!DeathScreen::should_display(&alive_pet));
        assert!(DeathScreen::should_display(&dead_pet));
    }

    #[test]
    fn test_update_from_pet() {
        let area = Rect::new(0, 0, 50, 20);
        let mut screen = DeathScreen::new(area);
        let dead_pet = create_dead_pet();

        screen.update_from_pet(&dead_pet);

        assert!(screen.final_stats.is_some());
        let stats = screen.final_stats.as_ref().unwrap();
        assert_eq!(stats.health, 0);
        assert!(screen.death_message.contains("poor health"));
    }

    #[test]
    fn test_restart_option_selection() {
        let area = Rect::new(0, 0, 50, 20);
        let mut screen = DeathScreen::new(area);

        // Test initial selection
        assert_eq!(screen.get_selected_index(), 0);
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));

        // Test select next
        screen.select_next();
        assert_eq!(screen.get_selected_index(), 1);
        assert_eq!(screen.get_selected_option(), Some(RestartOption::Quit));

        // Test wrap around to start
        screen.select_next();
        assert_eq!(screen.get_selected_index(), 0);
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));

        // Test select previous
        screen.select_previous();
        assert_eq!(screen.get_selected_index(), 1);
        assert_eq!(screen.get_selected_option(), Some(RestartOption::Quit));

        // Test select specific option
        assert!(screen.select_option(0));
        assert_eq!(screen.get_selected_index(), 0);
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));

        // Test invalid selection
        assert!(!screen.select_option(5));
        assert_eq!(screen.get_selected_index(), 0);
    }

    #[test]
    fn test_restart_options() {
        let options = RestartOption::all_options();
        assert_eq!(options.len(), 2);
        assert_eq!(options[0], RestartOption::NewGame);
        assert_eq!(options[1], RestartOption::Quit);

        assert_eq!(RestartOption::NewGame.display_name(), "New Game");
        assert_eq!(RestartOption::Quit.display_name(), "Quit");

        assert!(!RestartOption::NewGame.requires_confirmation());
        assert!(RestartOption::Quit.requires_confirmation());
    }

    #[test]
    fn test_area_management() {
        let initial_area = Rect::new(0, 0, 50, 20);
        let mut screen = DeathScreen::new(initial_area);

        assert_eq!(screen.get_area(), initial_area);

        let new_area = Rect::new(10, 5, 60, 25);
        screen.update_area(new_area);
        assert_eq!(screen.get_area(), new_area);
    }

    #[test]
    fn test_content_area_calculation() {
        let area = Rect::new(10, 5, 50, 20);

        // Test with borders
        let screen_with_borders = DeathScreen::new(area);
        let content_area = screen_with_borders.get_content_area();
        assert_eq!(content_area.x, 11);
        assert_eq!(content_area.y, 6);
        assert_eq!(content_area.width, 48);
        assert_eq!(content_area.height, 18);

        // Test without borders
        let screen_without_borders = DeathScreen::without_borders(area);
        let content_area_no_border = screen_without_borders.get_content_area();
        assert_eq!(content_area_no_border, area);
    }

    #[test]
    fn test_reset() {
        let area = Rect::new(0, 0, 50, 20);
        let mut screen = DeathScreen::new(area);
        let dead_pet = create_dead_pet();

        // Modify screen state
        screen.select_next();
        screen.update_from_pet(&dead_pet);
        assert_eq!(screen.selected_index, 1);
        assert!(screen.final_stats.is_some());

        // Reset and verify
        screen.reset();
        assert_eq!(screen.selected_index, 0);
        assert!(screen.final_stats.is_none());
        assert!(screen.death_message.contains("Better care is needed"));
    }

    #[test]
    fn test_pet_stats_snapshot() {
        let mut pet = create_test_pet();
        pet.health = 10;
        pet.happiness = 20;
        pet.hunger = 30;
        pet.energy = 40;
        pet.cleanliness = 50;

        let stats = PetStats {
            health: pet.health,
            happiness: pet.happiness,
            hunger: pet.hunger,
            energy: pet.energy,
            cleanliness: pet.cleanliness,
        };

        assert_eq!(stats.health, 10);
        assert_eq!(stats.happiness, 20);
        assert_eq!(stats.hunger, 30);
        assert_eq!(stats.energy, 40);
        assert_eq!(stats.cleanliness, 50);
    }

    // QA Test for Task 74 Acceptance Criteria
    #[test]
    fn test_task_74_acceptance_criteria_special_ui_state_when_pet_dies() {
        // **Task 74 Acceptance Criteria Test**
        // Test: "Special UI state when pet dies, showing death message and restart options"

        let area = Rect::new(0, 0, 60, 25);
        let mut screen = DeathScreen::new(area);
        let dead_pet = create_dead_pet();

        // Test that death screen should be displayed for dead pet
        assert!(DeathScreen::should_display(&dead_pet), "Death screen should be displayed for dead pet");

        // Test that death screen should NOT be displayed for alive pet
        let alive_pet = create_test_pet();
        assert!(!DeathScreen::should_display(&alive_pet), "Death screen should not be displayed for alive pet");

        // Update death screen with dead pet information
        screen.update_from_pet(&dead_pet);

        // Verify death message is displayed
        let death_message = screen.get_death_message();
        assert!(death_message.contains("died"), "Death message should contain 'died'");
        assert!(death_message.len() > 0, "Death message should not be empty");

        // Verify final stats are captured
        let final_stats = screen.get_final_stats();
        assert!(final_stats.is_some(), "Final stats should be available for dead pet");
        let stats = final_stats.unwrap();
        assert_eq!(stats.health, 0, "Dead pet should have 0 health");

        // Verify restart options are available
        let restart_options = screen.get_restart_options();
        assert_eq!(restart_options.len(), 2, "Should have exactly 2 restart options");
        assert!(restart_options.contains(&RestartOption::NewGame), "Should have New Game option");
        assert!(restart_options.contains(&RestartOption::Quit), "Should have Quit option");

        // Verify initial selection is New Game
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame), "Should initially select New Game");

        // Verify navigation between restart options works
        screen.select_next();
        assert_eq!(screen.get_selected_option(), Some(RestartOption::Quit), "Should be able to navigate to Quit");

        screen.select_previous();
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame), "Should be able to navigate back to New Game");

        // Verify display areas are properly configured
        assert!(screen.get_area().width >= 50, "Death screen should have adequate width");
        assert!(screen.get_area().height >= 15, "Death screen should have adequate height");
        let content_area = screen.get_content_area();
        assert!(content_area.width > 0 && content_area.height > 0, "Content area should be valid");
    }

    #[test]
    fn test_task_74_acceptance_criteria_death_screen_displays_appropriate_content() {
        // **Task 74 Additional Acceptance Test**
        // Test: Death screen displays comprehensive death information and options

        let area = Rect::new(0, 0, 70, 30);
        let mut screen = DeathScreen::new(area).with_title("GAME OVER");

        // Create a dead pet with specific stats
        let mut dead_pet = create_dead_pet();
        dead_pet.happiness = 45;
        dead_pet.hunger = 80;
        dead_pet.energy = 20;
        dead_pet.cleanliness = 35;

        screen.update_from_pet(&dead_pet);

        // Verify custom death message for health-related death
        assert!(screen.get_death_message().contains("poor health"),
               "Should show health-specific death message");

        // Verify all final stats are properly captured
        let stats = screen.get_final_stats().unwrap();
        assert_eq!(stats.health, 0, "Health should be 0");
        assert_eq!(stats.happiness, 45, "Happiness should be preserved");
        assert_eq!(stats.hunger, 80, "Hunger should be preserved");
        assert_eq!(stats.energy, 20, "Energy should be preserved");
        assert_eq!(stats.cleanliness, 35, "Cleanliness should be preserved");

        // Verify restart option functionality
        let new_game_option = RestartOption::NewGame;
        let quit_option = RestartOption::Quit;

        assert_eq!(new_game_option.display_name(), "New Game");
        assert_eq!(quit_option.display_name(), "Quit");
        assert!(!new_game_option.requires_confirmation());
        assert!(quit_option.requires_confirmation());

        // Verify screen can be reset for reuse
        screen.reset();
        assert_eq!(screen.get_selected_index(), 0);
        assert!(screen.get_final_stats().is_none());
        assert!(screen.get_death_message().contains("Better care is needed"));
    }

    #[test]
    fn test_task_74_acceptance_criteria_complete_death_screen_functionality() {
        // **Task 74 Comprehensive Acceptance Test**
        // Test: Complete death screen implementation with all required features

        let area = Rect::new(0, 0, 80, 35);
        let mut screen = DeathScreen::new(area);

        // 1. Test initial state
        assert_eq!(screen.title, "Pet has died");
        assert!(screen.show_borders);
        assert_eq!(screen.selected_index, 0);
        assert!(screen.final_stats.is_none());

        // 2. Test with alive pet (should not display)
        let alive_pet = create_test_pet();
        assert!(!DeathScreen::should_display(&alive_pet));
        screen.update_from_pet(&alive_pet);
        assert!(screen.final_stats.is_none()); // Stats should not be captured for alive pet

        // 3. Test with dead pet (should display)
        let mut dead_pet = create_dead_pet();
        dead_pet.happiness = 65;
        dead_pet.hunger = 90;
        dead_pet.energy = 15;
        dead_pet.cleanliness = 25;

        assert!(DeathScreen::should_display(&dead_pet));
        screen.update_from_pet(&dead_pet);

        // Verify death message and stats
        assert!(screen.get_death_message().contains("died"));
        let stats = screen.get_final_stats().unwrap();
        assert_eq!(stats.health, 0);
        assert_eq!(stats.happiness, 65);
        assert_eq!(stats.hunger, 90);
        assert_eq!(stats.energy, 15);
        assert_eq!(stats.cleanliness, 25);

        // 4. Test all restart options
        let options = screen.get_restart_options();
        assert_eq!(options.len(), 2);

        // Test navigation through options
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));
        screen.select_next();
        assert_eq!(screen.get_selected_option(), Some(RestartOption::Quit));
        screen.select_next(); // Should wrap around
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));

        // Test backward navigation
        screen.select_previous();
        assert_eq!(screen.get_selected_option(), Some(RestartOption::Quit));

        // 5. Test direct selection
        assert!(screen.select_option(0));
        assert_eq!(screen.get_selected_option(), Some(RestartOption::NewGame));
        assert!(!screen.select_option(10)); // Invalid index

        // 6. Test area management
        let new_area = Rect::new(5, 5, 90, 40);
        screen.update_area(new_area);
        assert_eq!(screen.get_area(), new_area);

        let content_area = screen.get_content_area();
        assert_eq!(content_area.x, 6); // x + 1 for border
        assert_eq!(content_area.y, 6); // y + 1 for border
        assert_eq!(content_area.width, 88); // width - 2 for borders
        assert_eq!(content_area.height, 38); // height - 2 for borders

        // 7. Test reset functionality
        screen.reset();
        assert_eq!(screen.selected_index, 0);
        assert!(screen.final_stats.is_none());
        assert!(screen.get_death_message().contains("Better care"));

        // 8. Test customization options
        let custom_screen = DeathScreen::new(area)
            .with_title("CUSTOM GAME OVER")
            .with_death_message("Custom death message here");

        assert_eq!(custom_screen.title, "CUSTOM GAME OVER");
        assert_eq!(custom_screen.death_message, "Custom death message here");

        // 9. Test without borders
        let borderless_screen = DeathScreen::without_borders(area);
        assert!(!borderless_screen.show_borders);
        assert_eq!(borderless_screen.get_content_area(), area); // No border adjustment
    }
}