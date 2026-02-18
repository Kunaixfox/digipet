/// Action menu component for DigiPet TUI application
///
/// This module provides an interactive menu component that displays all available player actions
/// (Feed, Play, Train, Clean, Sleep) in a selectable menu format for the terminal user interface.
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};
use crate::actions::{PlayerAction, get_action_status};

/// Action menu component that displays available player actions in an interactive menu
pub struct ActionMenu {
    /// The area allocated for action menu display
    area: Rect,
    /// Whether to show borders around the action menu
    show_borders: bool,
    /// Title for the action menu
    title: String,
    /// Current selection state for the menu
    list_state: ListState,
    /// Available actions to display
    actions: Vec<PlayerAction>,
    /// Selected action index
    selected_index: usize,
    /// Action availability status - tracks which actions are enabled/disabled
    action_availability: Vec<(bool, String)>, // (is_enabled, status_message)
    /// Whether to show visual availability indicators
    show_availability_indicators: bool,
}

impl ActionMenu {
    /// Create a new action menu component
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the action menu within
    ///
    /// # Returns
    /// A new ActionMenu instance configured for the given area
    pub fn new(area: Rect) -> Self {
        let actions = PlayerAction::all_actions().to_vec();
        let action_count = actions.len();
        let mut menu = Self {
            area,
            show_borders: true,
            title: "Actions".to_string(),
            list_state: ListState::default(),
            actions,
            selected_index: 0,
            action_availability: vec![(true, "Available".to_string()); action_count],
            show_availability_indicators: true,
        };
        menu.list_state.select(Some(0));
        menu
    }

    /// Create an action menu without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the action menu within
    ///
    /// # Returns
    /// A new ActionMenu instance without borders
    #[allow(dead_code)]
    pub fn without_borders(area: Rect) -> Self {
        let actions = PlayerAction::all_actions().to_vec();
        let action_count = actions.len();
        let mut menu = Self {
            area,
            show_borders: false,
            title: String::new(),
            list_state: ListState::default(),
            actions,
            selected_index: 0,
            action_availability: vec![(true, "Available".to_string()); action_count],
            show_availability_indicators: true,
        };
        menu.list_state.select(Some(0));
        menu
    }

    /// Set a custom title for the action menu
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

    /// Enable or disable visual availability indicators
    ///
    /// # Arguments
    /// * `show_indicators` - Whether to show visual indicators for enabled/disabled actions
    ///
    /// # Returns
    /// Self for method chaining
    #[allow(dead_code)]
    pub fn with_availability_indicators(mut self, show_indicators: bool) -> Self {
        self.show_availability_indicators = show_indicators;
        self
    }

    /// Get all available actions displayed in the menu
    ///
    /// # Returns
    /// A slice of all PlayerActions shown in the menu
    #[allow(dead_code)]
    pub fn get_actions(&self) -> &[PlayerAction] {
        &self.actions
    }

    /// Get the currently selected action
    ///
    /// # Returns
    /// The currently selected PlayerAction, or None if nothing is selected
    #[allow(dead_code)]
    pub fn get_selected_action(&self) -> Option<PlayerAction> {
        if self.selected_index < self.actions.len() {
            Some(self.actions[self.selected_index])
        } else {
            None
        }
    }

    /// Get the index of the currently selected action
    ///
    /// # Returns
    /// The zero-based index of the selected action
    #[allow(dead_code)]
    pub fn get_selected_index(&self) -> usize {
        self.selected_index
    }

    /// Move selection to the next action (wrapping around to start)
    #[allow(dead_code)]
    pub fn select_next(&mut self) {
        if !self.actions.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.actions.len();
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Move selection to the previous action (wrapping around to end)
    #[allow(dead_code)]
    pub fn select_previous(&mut self) {
        if !self.actions.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.actions.len() - 1
            } else {
                self.selected_index - 1
            };
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Set the selected action by index
    ///
    /// # Arguments
    /// * `index` - The index to select (will be clamped to valid range)
    #[allow(dead_code)]
    pub fn select_by_index(&mut self, index: usize) {
        if !self.actions.is_empty() {
            self.selected_index = index.min(self.actions.len() - 1);
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Render the action menu component with all available actions
    ///
    /// This is the main rendering function that displays all available player actions
    /// (Feed, Play, Train, Clean, Sleep) in an interactive menu format.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    pub fn render(&mut self, frame: &mut Frame) {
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

        // Create list items for each action with availability indicators
        let list_items: Vec<ListItem> = self.actions
            .iter()
            .enumerate()
            .map(|(i, action)| {
                let (is_available, status_message) = self.action_availability
                    .get(i)
                    .map(|(enabled, msg)| (*enabled, msg.as_str()))
                    .unwrap_or((true, "Available"));

                let base_style = if self.show_availability_indicators {
                    if is_available {
                        // Available actions - normal color
                        Style::default().fg(Color::White)
                    } else {
                        // Disabled actions - dimmed red
                        Style::default().fg(Color::DarkGray)
                    }
                } else {
                    // No indicators - default white
                    Style::default().fg(Color::White)
                };

                let style = if i == self.selected_index {
                    if self.show_availability_indicators && !is_available {
                        // Selected disabled action - red with selection styling
                        base_style
                            .fg(Color::Red)
                            .add_modifier(Modifier::BOLD)
                            .add_modifier(Modifier::REVERSED)
                    } else {
                        // Selected available action - normal selection styling
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                            .add_modifier(Modifier::REVERSED)
                    }
                } else {
                    base_style
                };

                let content = if self.show_availability_indicators && !is_available {
                    format!("{}. {} ({})", i + 1, action.as_str(), status_message)
                } else {
                    format!("{}. {}", i + 1, action.as_str())
                };

                ListItem::new(Line::from(Span::styled(content, style)))
            })
            .collect();

        // Create the list widget
        let list = List::new(list_items)
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
                    .add_modifier(Modifier::REVERSED)
            );

        // Render the list with state
        frame.render_stateful_widget(list, render_area, &mut self.list_state);
    }

    /// Get a text description of all available actions
    ///
    /// # Returns
    /// A formatted string listing all actions with their numbers
    #[allow(dead_code)]
    pub fn get_actions_text(&self) -> String {
        self.actions
            .iter()
            .enumerate()
            .map(|(i, action)| format!("{}. {}", i + 1, action.as_str()))
            .collect::<Vec<String>>()
            .join("\n")
    }

    /// Get the description of the currently selected action
    ///
    /// # Returns
    /// The description of the selected action, or empty string if none selected
    #[allow(dead_code)]
    pub fn get_selected_action_description(&self) -> String {
        if let Some(action) = self.get_selected_action() {
            action.description().to_string()
        } else {
            String::new()
        }
    }

    /// Check if the action menu can properly display all actions
    ///
    /// This verifies that the menu area has sufficient space to render
    /// all five player actions in the menu format.
    ///
    /// # Returns
    /// true if the area can display all actions, false otherwise
    #[allow(dead_code)]
    pub fn can_display_all_actions(&self) -> bool {
        let effective_height = if self.show_borders {
            self.area.height.saturating_sub(2)
        } else {
            self.area.height
        };

        let effective_width = if self.show_borders {
            self.area.width.saturating_sub(2)
        } else {
            self.area.width
        };

        // Need at least 5 lines for all actions and reasonable width for action names
        effective_height >= 5 && effective_width >= 10
    }

    /// Update the display area for this action menu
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

    /// Get the effective rendering area (excluding borders if present)
    ///
    /// # Returns
    /// The rectangular area available for content rendering
    #[allow(dead_code)]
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

    /// Update action availability status based on current pet state
    ///
    /// This method checks each action against the pet's current state and cooldowns
    /// to determine which actions are available and which are disabled.
    ///
    /// # Arguments
    /// * `pet` - The pet to check action availability against
    #[allow(dead_code)]
    pub fn update_action_availability(&mut self, pet: &crate::pet::Pet) {
        self.action_availability = self.actions
            .iter()
            .map(|action| get_action_status(*action, pet))
            .collect();
    }

    /// Update action availability status including cooldown information
    ///
    /// This method checks each action against the pet's current state and cooldowns
    /// to determine which actions are available and which are disabled due to cooldowns.
    ///
    /// # Arguments
    /// * `pet` - The pet to check action availability against
    /// * `cooldowns` - The action cooldowns tracker
    #[allow(dead_code)]
    pub fn update_action_availability_with_cooldowns(&mut self, pet: &crate::pet::Pet, cooldowns: &crate::actions::ActionCooldowns) {
        self.action_availability = self.actions
            .iter()
            .map(|action| {
                // First check basic action validity
                let (is_valid, base_reason) = get_action_status(*action, pet);

                if !is_valid {
                    // If action is invalid due to pet state, return that reason
                    (false, base_reason)
                } else {
                    // Check cooldown status
                    let cooldown_config = crate::actions::ActionCooldownConfig::default();
                    let (is_on_cooldown, remaining_minutes) = crate::actions::get_action_cooldown_status(*action, cooldowns, &cooldown_config);

                    if is_on_cooldown {
                        let remaining = remaining_minutes.unwrap_or(0);
                        (false, format!("On cooldown ({} min remaining)", remaining))
                    } else {
                        (true, "Available".to_string())
                    }
                }
            })
            .collect();
    }

    /// Get the availability status for a specific action
    ///
    /// # Arguments
    /// * `action_index` - The index of the action to check
    ///
    /// # Returns
    /// Option containing (is_enabled, status_message) if index is valid
    #[allow(dead_code)]
    pub fn get_action_availability(&self, action_index: usize) -> Option<(bool, &str)> {
        self.action_availability
            .get(action_index)
            .map(|(enabled, message)| (*enabled, message.as_str()))
    }

    /// Check if the currently selected action is available
    ///
    /// # Returns
    /// true if the selected action is available, false if disabled or no selection
    #[allow(dead_code)]
    pub fn is_selected_action_available(&self) -> bool {
        self.get_action_availability(self.selected_index)
            .map(|(enabled, _)| enabled)
            .unwrap_or(false)
    }

    /// Get the status message for the currently selected action
    ///
    /// # Returns
    /// The status message for the selected action, or empty string if no selection
    #[allow(dead_code)]
    pub fn get_selected_action_status(&self) -> String {
        self.get_action_availability(self.selected_index)
            .map(|(_, message)| message.to_string())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{PlayerAction, ActionValidationResult, validate_action, get_action_status, ActionCooldowns};
    use ratatui::layout::Rect;

    #[test]
    fn test_action_menu_creation() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area);

        assert_eq!(menu.area, area);
        assert_eq!(menu.show_borders, true);
        assert_eq!(menu.title, "Actions");
        assert_eq!(menu.selected_index, 0);
        assert_eq!(menu.actions.len(), 5);
    }

    #[test]
    fn test_action_menu_without_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::without_borders(area);

        assert_eq!(menu.show_borders, false);
        assert_eq!(menu.title, "");
    }

    #[test]
    fn test_action_menu_with_custom_title() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area).with_title("Pet Actions");

        assert_eq!(menu.title, "Pet Actions");
    }

    #[test]
    fn test_get_actions() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area);

        let actions = menu.get_actions();
        assert_eq!(actions.len(), 5);
        assert!(actions.contains(&PlayerAction::Feed));
        assert!(actions.contains(&PlayerAction::Play));
        assert!(actions.contains(&PlayerAction::Train));
        assert!(actions.contains(&PlayerAction::Clean));
        assert!(actions.contains(&PlayerAction::Sleep));
    }

    #[test]
    fn test_get_selected_action() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area);

        // Initially should have Feed selected (first action)
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Feed));
    }

    #[test]
    fn test_get_selected_index() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area);

        assert_eq!(menu.get_selected_index(), 0);
    }

    #[test]
    fn test_navigation() {
        let area = Rect::new(0, 0, 20, 10);
        let mut menu = ActionMenu::new(area);

        // Test next selection
        menu.select_next();
        assert_eq!(menu.get_selected_index(), 1);
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Play));

        // Test previous selection
        menu.select_previous();
        assert_eq!(menu.get_selected_index(), 0);
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Feed));

        // Test wraparound next (go to last item)
        for _ in 0..5 {
            menu.select_next();
        }
        assert_eq!(menu.get_selected_index(), 0); // Should wrap around

        // Test wraparound previous (go to last item)
        menu.select_previous();
        assert_eq!(menu.get_selected_index(), 4);
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Sleep));
    }

    #[test]
    fn test_select_by_index() {
        let area = Rect::new(0, 0, 20, 10);
        let mut menu = ActionMenu::new(area);

        menu.select_by_index(2);
        assert_eq!(menu.get_selected_index(), 2);
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Train));

        // Test out of bounds clamping
        menu.select_by_index(100);
        assert_eq!(menu.get_selected_index(), 4); // Should clamp to last valid index
    }

    #[test]
    fn test_get_actions_text() {
        let area = Rect::new(0, 0, 20, 10);
        let menu = ActionMenu::new(area);

        let actions_text = menu.get_actions_text();
        assert!(actions_text.contains("1. Feed"));
        assert!(actions_text.contains("2. Play"));
        assert!(actions_text.contains("3. Train"));
        assert!(actions_text.contains("4. Clean"));
        assert!(actions_text.contains("5. Sleep"));
    }

    #[test]
    fn test_get_selected_action_description() {
        let area = Rect::new(0, 0, 20, 10);
        let mut menu = ActionMenu::new(area);

        // Test Feed description
        let description = menu.get_selected_action_description();
        assert_eq!(description, "Give food to reduce pet's hunger");

        // Test Play description
        menu.select_by_index(1);
        let play_description = menu.get_selected_action_description();
        assert_eq!(play_description, "Play with pet to increase happiness");
    }

    #[test]
    fn test_can_display_all_actions() {
        // Test with adequate space
        let large_area = Rect::new(0, 0, 25, 10);
        let menu = ActionMenu::new(large_area);
        assert!(menu.can_display_all_actions(), "Large area should be able to display all actions");

        // Test with minimal space that should work
        let min_area = Rect::new(0, 0, 12, 7); // 10+2 for borders, 5+2 for borders
        let min_menu = ActionMenu::new(min_area);
        assert!(min_menu.can_display_all_actions(), "Minimal area should be able to display all actions");

        // Test with insufficient height
        let thin_area = Rect::new(0, 0, 25, 4);
        let thin_menu = ActionMenu::new(thin_area);
        assert!(!thin_menu.can_display_all_actions(), "Thin area should not be able to display all actions");

        // Test with insufficient width
        let narrow_area = Rect::new(0, 0, 8, 10);
        let narrow_menu = ActionMenu::new(narrow_area);
        assert!(!narrow_menu.can_display_all_actions(), "Narrow area should not be able to display all actions");
    }

    #[test]
    fn test_can_display_all_actions_without_borders() {
        // Test without borders should need less space
        let area = Rect::new(0, 0, 10, 5); // Exact minimum
        let menu = ActionMenu::without_borders(area);
        assert!(menu.can_display_all_actions(), "Borderless menu should work with minimal space");
    }

    #[test]
    fn test_update_area() {
        let initial_area = Rect::new(0, 0, 20, 10);
        let mut menu = ActionMenu::new(initial_area);

        let new_area = Rect::new(5, 5, 25, 15);
        menu.update_area(new_area);

        assert_eq!(menu.get_area(), new_area);
    }

    #[test]
    fn test_get_content_area() {
        let area = Rect::new(10, 5, 20, 10);

        // Test with borders
        let menu_with_borders = ActionMenu::new(area);
        let content_area = menu_with_borders.get_content_area();
        assert_eq!(content_area.x, 11);
        assert_eq!(content_area.y, 6);
        assert_eq!(content_area.width, 18);
        assert_eq!(content_area.height, 8);

        // Test without borders
        let menu_without_borders = ActionMenu::without_borders(area);
        let content_area_no_border = menu_without_borders.get_content_area();
        assert_eq!(content_area_no_border, area);
    }

    // Helper function to create test pets with specific stats
    fn create_test_pet_with_stats(health: u8, hunger: u8, energy: u8, happiness: u8, cleanliness: u8) -> crate::pet::Pet {
        let mut pet = crate::pet::Pet::new();
        pet.health = health;
        pet.hunger = hunger;
        pet.energy = energy;
        pet.happiness = happiness;
        pet.cleanliness = cleanliness;
        pet
    }

    // QA Tests for Task 72 Acceptance Criteria
    #[test]
    fn test_task_72_acceptance_criteria_actions_show_enabled_disabled_based_on_pet_state() {
        // **Task 72 Acceptance Criteria Test**
        // Test: "Actions show as enabled/disabled based on pet state and cooldowns"

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Test with healthy pet - most actions should be available
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);

        // Verify validation logic is working correctly
        for action in menu.get_actions() {
            let validation_result = validate_action(*action, &healthy_pet);

            // For this healthy pet, verify we get proper validation results
            match action {
                PlayerAction::Feed => {
                    // Should be valid - pet is not fully fed (hunger < 100)
                    assert!(validation_result.is_valid(),
                            "Feed should be available for hungry pet (hunger: {})", healthy_pet.hunger);
                }
                PlayerAction::Play => {
                    // Should be valid - pet has enough energy (>= 15)
                    assert!(validation_result.is_valid(),
                            "Play should be available for energetic pet (energy: {})", healthy_pet.energy);
                }
                PlayerAction::Train => {
                    // Should be valid - pet has enough energy (>= 20)
                    assert!(validation_result.is_valid(),
                            "Train should be available for energetic pet (energy: {})", healthy_pet.energy);
                }
                PlayerAction::Clean => {
                    // Should be valid - pet is not perfectly clean (cleanliness < 100)
                    assert!(validation_result.is_valid(),
                            "Clean should be available for dirty pet (cleanliness: {})", healthy_pet.cleanliness);
                }
                PlayerAction::Sleep => {
                    // Should be valid - pet is not fully energized (energy < 100)
                    assert!(validation_result.is_valid(),
                            "Sleep should be available for tired pet (energy: {})", healthy_pet.energy);
                }
            }
        }

        // Test with dead pet - all actions should be disabled
        let dead_pet = create_test_pet_with_stats(0, 50, 50, 50, 50);

        for action in menu.get_actions() {
            let validation_result = validate_action(*action, &dead_pet);
            assert!(!validation_result.is_valid(),
                    "{} should be disabled for dead pet", action.as_str());

            if let ActionValidationResult::Invalid(msg) = validation_result {
                assert!(msg.to_lowercase().contains("dead"),
                        "Error message should mention pet is dead");
            }
        }
    }

    #[test]
    fn test_task_72_acceptance_criteria_actions_disabled_based_on_energy_requirements() {
        // **Task 72 Acceptance Criteria Test - Energy-based validation**
        // Test specific energy requirements for Play and Train actions

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Test low energy pet - Play and Train should be disabled
        let tired_pet = create_test_pet_with_stats(80, 50, 10, 60, 40); // Energy = 10

        for action in menu.get_actions() {
            let validation_result = validate_action(*action, &tired_pet);

            match action {
                PlayerAction::Play => {
                    // Should be invalid - energy (10) < required (15)
                    assert!(!validation_result.is_valid(),
                            "Play should be disabled when energy ({}) < 15", tired_pet.energy);
                    if let ActionValidationResult::Invalid(msg) = validation_result {
                        assert!(msg.to_lowercase().contains("tired") || msg.to_lowercase().contains("energy"),
                                "Error should mention tiredness/energy");
                    }
                }
                PlayerAction::Train => {
                    // Should be invalid - energy (10) < required (20)
                    assert!(!validation_result.is_valid(),
                            "Train should be disabled when energy ({}) < 20", tired_pet.energy);
                    if let ActionValidationResult::Invalid(msg) = validation_result {
                        assert!(msg.to_lowercase().contains("tired") || msg.to_lowercase().contains("energy"),
                                "Error should mention tiredness/energy");
                    }
                }
                PlayerAction::Feed => {
                    // Should still be valid - no energy requirement
                    assert!(validation_result.is_valid(),
                            "Feed should still be available regardless of energy level");
                }
                PlayerAction::Clean => {
                    // Should still be valid - no energy requirement
                    assert!(validation_result.is_valid(),
                            "Clean should still be available regardless of energy level");
                }
                PlayerAction::Sleep => {
                    // Should be valid - low energy pet should be able to sleep
                    assert!(validation_result.is_valid(),
                            "Sleep should be available for tired pet");
                }
            }
        }

        // Test medium energy pet - Play available but Train disabled
        let medium_energy_pet = create_test_pet_with_stats(80, 50, 18, 60, 40); // Energy = 18

        let play_validation = validate_action(PlayerAction::Play, &medium_energy_pet);
        let train_validation = validate_action(PlayerAction::Train, &medium_energy_pet);

        assert!(play_validation.is_valid(),
                "Play should be available when energy ({}) >= 15", medium_energy_pet.energy);
        assert!(!train_validation.is_valid(),
                "Train should be disabled when energy ({}) < 20", medium_energy_pet.energy);
    }

    #[test]
    fn test_task_72_acceptance_criteria_actions_disabled_based_on_stat_maximums() {
        // **Task 72 Acceptance Criteria Test - Stat maximum validation**
        // Test actions disabled when stats are at maximum

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Test pet with full hunger - Feed should be disabled
        let full_hunger_pet = create_test_pet_with_stats(80, 100, 80, 60, 40);

        let feed_validation = validate_action(PlayerAction::Feed, &full_hunger_pet);
        assert!(!feed_validation.is_valid(),
                "Feed should be disabled when hunger is at maximum (100)");
        if let ActionValidationResult::Invalid(msg) = feed_validation {
            assert!(msg.to_lowercase().contains("hunger") || msg.to_lowercase().contains("not hungry"),
                    "Error should mention hunger status");
        }

        // Test pet with maximum cleanliness - Clean should be disabled
        let perfectly_clean_pet = create_test_pet_with_stats(80, 50, 80, 60, 100);

        let clean_validation = validate_action(PlayerAction::Clean, &perfectly_clean_pet);
        assert!(!clean_validation.is_valid(),
                "Clean should be disabled when cleanliness is at maximum (100)");
        if let ActionValidationResult::Invalid(msg) = clean_validation {
            assert!(msg.to_lowercase().contains("clean") || msg.to_lowercase().contains("perfect"),
                    "Error should mention cleanliness status");
        }

        // Test pet with full energy - Sleep should be disabled
        let fully_energized_pet = create_test_pet_with_stats(80, 50, 100, 60, 40);

        let sleep_validation = validate_action(PlayerAction::Sleep, &fully_energized_pet);
        assert!(!sleep_validation.is_valid(),
                "Sleep should be disabled when energy is at maximum (100)");
        if let ActionValidationResult::Invalid(msg) = sleep_validation {
            assert!(msg.to_lowercase().contains("energy") || msg.to_lowercase().contains("energized"),
                    "Error should mention energy status");
        }
    }

    #[test]
    fn test_task_72_acceptance_criteria_actions_disabled_when_sleeping() {
        // **Task 72 Acceptance Criteria Test - Sleeping state validation**
        // Test all actions disabled when pet is sleeping

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Create a sleeping pet
        let mut sleeping_pet = create_test_pet_with_stats(80, 50, 30, 60, 40);
        sleeping_pet.is_sleeping = true;

        // All actions should be disabled when pet is sleeping
        for action in menu.get_actions() {
            let validation_result = validate_action(*action, &sleeping_pet);
            assert!(!validation_result.is_valid(),
                    "{} should be disabled when pet is sleeping", action.as_str());

            if let ActionValidationResult::Invalid(msg) = validation_result {
                assert!(msg.to_lowercase().contains("sleep"),
                        "Error message should mention pet is sleeping");
            }
        }
    }

    #[test]
    fn test_task_72_acceptance_criteria_action_status_function_provides_visual_info() {
        // **Task 72 Acceptance Criteria Test - Action status function**
        // Test that action status function provides info suitable for visual indicators

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Test with healthy pet
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);

        for action in menu.get_actions() {
            let (is_enabled, status_text) = get_action_status(*action, &healthy_pet);

            // Status should provide meaningful information for display
            assert!(!status_text.is_empty(),
                    "Status text should not be empty for {}", action.as_str());

            if is_enabled {
                assert_eq!(status_text, "Available",
                          "Enabled action should show 'Available' status");
            } else {
                assert_ne!(status_text, "Available",
                          "Disabled action should show reason, not 'Available'");
                assert!(status_text.len() > 5,
                        "Disabled action should have descriptive status message");
            }
        }

        // Test with problematic pet states
        let dead_pet = create_test_pet_with_stats(0, 50, 50, 50, 50);

        for action in menu.get_actions() {
            let (is_enabled, status_text) = get_action_status(*action, &dead_pet);
            assert!(!is_enabled, "No actions should be enabled for dead pet");
            assert!(status_text.to_lowercase().contains("dead"),
                    "Status should mention pet is dead");
        }
    }

    #[test]
    fn test_task_72_acceptance_criteria_visual_indicators_differentiate_states() {
        // **Task 72 Acceptance Criteria Test - Visual differentiation**
        // Test that enabled and disabled actions would be visually distinguishable

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // This test verifies the infrastructure exists to support visual indicators
        // The actual visual styling would be tested through rendering, but we can
        // test that the data is available to support different visual states

        // Test that each action can be checked for availability
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);
        let dead_pet = create_test_pet_with_stats(0, 50, 50, 50, 50);
        let tired_pet = create_test_pet_with_stats(80, 50, 10, 60, 40);

        let test_pets = vec![
            ("healthy", healthy_pet),
            ("dead", dead_pet),
            ("tired", tired_pet),
        ];

        for (pet_type, pet) in test_pets {
            for action in menu.get_actions() {
                // Verify we can get action status for visual indication
                let (is_enabled, status_message) = get_action_status(*action, &pet);

                // The information needed for visual indicators should be available
                assert!(!status_message.is_empty(),
                        "Status message should be available for visual tooltips ({} pet, {} action)",
                        pet_type, action.as_str());

                // Different pets should have different availability patterns
                if pet_type == "dead" {
                    assert!(!is_enabled, "Dead pet should have no enabled actions");
                } else if pet_type == "tired" && (*action == PlayerAction::Play || *action == PlayerAction::Train) {
                    assert!(!is_enabled, "Tired pet should not be able to play or train");
                }

                // Verify validation provides enough info for visual styling
                let validation_result = validate_action(*action, &pet);
                let has_error_info = if let ActionValidationResult::Invalid(msg) = validation_result {
                    !msg.is_empty()
                } else {
                    true // Valid actions also have displayable info
                };

                assert!(has_error_info,
                        "Action validation should provide information for visual feedback");
            }
        }
    }

    #[test]
    fn test_task_72_acceptance_criteria_cooldown_integration_support() {
        // **Task 72 Acceptance Criteria Test - Cooldown support**
        // Test that the system can check cooldowns for visual indicators

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Test that cooldown system can provide status for visual indicators
        let mut cooldowns = ActionCooldowns::default();
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);

        // Test actions without cooldowns
        for action in menu.get_actions() {
            let is_on_cooldown = cooldowns.is_on_cooldown(*action, 5); // 5 minute cooldown
            assert!(!is_on_cooldown, "New cooldown tracker should have no active cooldowns");

            let remaining = cooldowns.remaining_cooldown_minutes(*action, 5);
            assert_eq!(remaining, Some(0), "Action without cooldown history should have 0 remaining time");
        }

        // Simulate action execution that triggers cooldown
        cooldowns.update_cooldown(PlayerAction::Feed);

        // Verify cooldown status can be checked (for visual indicators)
        let is_feed_on_cooldown = cooldowns.is_on_cooldown(PlayerAction::Feed, 5);
        assert!(is_feed_on_cooldown, "Feed action should be on cooldown after execution");

        let remaining_feed_cooldown = cooldowns.remaining_cooldown_minutes(PlayerAction::Feed, 5);
        assert!(remaining_feed_cooldown.is_some(), "Should have remaining cooldown time");
        assert!(remaining_feed_cooldown.unwrap() > 0, "Should have positive remaining time");

        // Other actions should not be affected
        assert!(!cooldowns.is_on_cooldown(PlayerAction::Play, 5),
                "Play should not be on cooldown");
        assert!(!cooldowns.is_on_cooldown(PlayerAction::Train, 5),
                "Train should not be on cooldown");
    }

    #[test]
    fn test_task_72_acceptance_criteria_menu_can_display_availability_info() {
        // **Task 72 Acceptance Criteria Test - Menu display capability**
        // Test that action menu has the capability to show availability information

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Verify menu can access all actions for status checking
        let actions = menu.get_actions();
        assert_eq!(actions.len(), 5, "Menu should provide access to all 5 actions");

        // Verify menu provides action descriptions (important for disabled action tooltips)
        let mut menu_mut = ActionMenu::new(area);
        for i in 0..5 {
            menu_mut.select_by_index(i);
            let description = menu_mut.get_selected_action_description();
            assert!(!description.is_empty(),
                    "Action description should be available for tooltips");
        }

        // Verify menu can render in appropriate area
        assert!(menu_mut.can_display_all_actions(),
                "Menu should be able to display all actions with their status");

        // Verify menu maintains action order consistency
        let action_text = menu_mut.get_actions_text();
        assert!(action_text.contains("1. Feed"), "Feed should be first action");
        assert!(action_text.contains("5. Sleep"), "Sleep should be fifth action");

        // Verify menu area calculation supports visual indicators
        let content_area = menu_mut.get_content_area();
        assert!(content_area.width >= 20, "Should have width for action names and status");
        assert!(content_area.height >= 5, "Should have height for all actions");
    }

    // QA Tests for Task 59 Acceptance Criteria
    #[test]
    fn test_task_59_acceptance_criteria_interactive_menu_showing_all_actions() {
        // **Task 59 Acceptance Criteria Test**
        // Test: "Interactive menu showing available actions (Feed, Play, Train, Clean, Sleep)"

        let area = Rect::new(0, 0, 30, 15);
        let menu = ActionMenu::new(area);

        // Verify menu can display all required actions
        assert!(menu.can_display_all_actions(),
                "Menu should be capable of displaying all actions");

        // Verify all five required actions are available
        let actions = menu.get_actions();
        assert_eq!(actions.len(), 5, "Menu should show exactly 5 actions");

        // Verify all expected actions are present
        assert!(actions.contains(&PlayerAction::Feed),
                "Menu should contain Feed action");
        assert!(actions.contains(&PlayerAction::Play),
                "Menu should contain Play action");
        assert!(actions.contains(&PlayerAction::Train),
                "Menu should contain Train action");
        assert!(actions.contains(&PlayerAction::Clean),
                "Menu should contain Clean action");
        assert!(actions.contains(&PlayerAction::Sleep),
                "Menu should contain Sleep action");

        // Verify the menu text displays all actions with numbers
        let actions_text = menu.get_actions_text();
        assert!(actions_text.contains("1. Feed"), "Menu text should show Feed as option 1");
        assert!(actions_text.contains("2. Play"), "Menu text should show Play as option 2");
        assert!(actions_text.contains("3. Train"), "Menu text should show Train as option 3");
        assert!(actions_text.contains("4. Clean"), "Menu text should show Clean as option 4");
        assert!(actions_text.contains("5. Sleep"), "Menu text should show Sleep as option 5");
    }

    #[test]
    fn test_task_59_acceptance_criteria_interactive_menu_functionality() {
        // **Task 59 Acceptance Criteria Test**
        // Test: Interactive functionality - menu can be navigated and selections made

        let area = Rect::new(0, 0, 25, 10);
        let mut menu = ActionMenu::new(area);

        // Test that menu starts with a selection
        assert!(menu.get_selected_action().is_some(),
                "Menu should have an initial selection");
        assert_eq!(menu.get_selected_action().unwrap(), PlayerAction::Feed,
                  "Menu should initially select Feed");

        // Test interactive navigation through all actions
        let expected_actions = [
            PlayerAction::Feed,
            PlayerAction::Play,
            PlayerAction::Train,
            PlayerAction::Clean,
            PlayerAction::Sleep,
        ];

        for (i, expected_action) in expected_actions.iter().enumerate() {
            menu.select_by_index(i);
            assert_eq!(menu.get_selected_action().unwrap(), *expected_action,
                      "Should be able to select {} action at index {}", expected_action.as_str(), i);
        }

        // Test navigation methods work
        menu.select_by_index(0); // Start at Feed
        menu.select_next(); // Should go to Play
        assert_eq!(menu.get_selected_action().unwrap(), PlayerAction::Play,
                  "select_next() should move to Play from Feed");

        menu.select_previous(); // Should go back to Feed
        assert_eq!(menu.get_selected_action().unwrap(), PlayerAction::Feed,
                  "select_previous() should move back to Feed from Play");
    }

    #[test]
    fn test_task_59_acceptance_criteria_menu_shows_action_details() {
        // **Task 59 Acceptance Criteria Test**
        // Test: Menu provides access to action information

        let area = Rect::new(0, 0, 25, 10);
        let mut menu = ActionMenu::new(area);

        // Test that each action provides meaningful description
        for i in 0..5 {
            menu.select_by_index(i);
            let action = menu.get_selected_action().unwrap();
            let description = menu.get_selected_action_description();

            assert!(!description.is_empty(),
                    "Action {} should have a non-empty description", action.as_str());

            // Verify descriptions match expected content
            match action {
                PlayerAction::Feed => assert!(description.to_lowercase().contains("food") && description.to_lowercase().contains("hunger")),
                PlayerAction::Play => assert!(description.to_lowercase().contains("play") && description.to_lowercase().contains("happiness")),
                PlayerAction::Train => assert!(description.to_lowercase().contains("train") && description.to_lowercase().contains("evolution")),
                PlayerAction::Clean => assert!(description.to_lowercase().contains("clean") && description.to_lowercase().contains("cleanliness")),
                PlayerAction::Sleep => assert!(description.to_lowercase().contains("sleep") && description.to_lowercase().contains("energy")),
            }
        }
    }

    #[test]
    fn test_task_59_acceptance_criteria_complete_action_menu_functionality() {
        // **Task 59 Comprehensive Test**
        // Verify the complete action_menu.rs module functionality

        let area = Rect::new(0, 0, 35, 12);

        // Test different menu configurations
        let standard_menu = ActionMenu::new(area);
        let borderless_menu = ActionMenu::without_borders(area);
        let titled_menu = ActionMenu::new(area).with_title("Choose Action");

        let menus = vec![
            ("standard", standard_menu),
            ("borderless", borderless_menu),
            ("titled", titled_menu),
        ];

        for (menu_type, menu) in menus {
            // All menus should be able to display actions
            assert!(menu.can_display_all_actions(),
                    "{} menu should be able to display all actions", menu_type);

            // All menus should provide correct area information
            assert_eq!(menu.get_area(), area,
                      "{} menu should maintain correct area", menu_type);

            // All menus should show all 5 actions
            assert_eq!(menu.get_actions().len(), 5,
                      "{} menu should show exactly 5 actions", menu_type);

            // All menus should have valid initial selection
            assert!(menu.get_selected_action().is_some(),
                    "{} menu should have initial selection", menu_type);

            // All menus should provide valid actions text
            let actions_text = menu.get_actions_text();
            assert!(actions_text.contains("Feed"), "{} menu should list Feed", menu_type);
            assert!(actions_text.contains("Play"), "{} menu should list Play", menu_type);
            assert!(actions_text.contains("Train"), "{} menu should list Train", menu_type);
            assert!(actions_text.contains("Clean"), "{} menu should list Clean", menu_type);
            assert!(actions_text.contains("Sleep"), "{} menu should list Sleep", menu_type);

            // Content area should be reasonable
            let content_area = menu.get_content_area();
            assert!(content_area.width > 0 && content_area.height > 0,
                    "{} menu should provide valid content area", menu_type);
        }
    }

    #[test]
    fn test_task_59_action_menu_integration_with_player_actions() {
        // **Task 59 Integration Test**
        // Verify action menu integrates properly with PlayerAction enum

        let area = Rect::new(0, 0, 25, 10);
        let mut menu = ActionMenu::new(area);

        // Verify menu includes all PlayerAction variants
        let all_player_actions = PlayerAction::all_actions();
        let menu_actions = menu.get_actions();

        assert_eq!(menu_actions.len(), all_player_actions.len(),
                  "Menu should include all PlayerAction variants");

        for player_action in all_player_actions {
            assert!(menu_actions.contains(player_action),
                    "Menu should contain {:?} action", player_action);
        }

        // Test that menu selection maps correctly to PlayerAction methods
        for (i, expected_action) in all_player_actions.iter().enumerate() {
            menu.select_by_index(i);
            let selected = menu.get_selected_action().unwrap();

            assert_eq!(selected, *expected_action,
                      "Menu selection should match PlayerAction at index {}", i);

            assert_eq!(selected.as_str(), expected_action.as_str(),
                      "Action string representation should match");

            assert_eq!(selected.description(), expected_action.description(),
                      "Action description should match");
        }
    }

    #[test]
    fn test_task_59_menu_boundary_conditions() {
        // **Task 59 Boundary Test**
        // Test edge cases for the action menu

        let area = Rect::new(0, 0, 20, 8);
        let mut menu = ActionMenu::new(area);

        // Test navigation at boundaries
        menu.select_by_index(0); // First item
        menu.select_previous(); // Should wrap to last
        assert_eq!(menu.get_selected_index(), 4, "Should wrap to last item when going previous from first");

        menu.select_by_index(4); // Last item
        menu.select_next(); // Should wrap to first
        assert_eq!(menu.get_selected_index(), 0, "Should wrap to first item when going next from last");

        // Test invalid index handling
        menu.select_by_index(999); // Way out of bounds
        assert!(menu.get_selected_index() < menu.get_actions().len(),
                "Invalid index should be clamped to valid range");

        // Test area updates
        let new_area = Rect::new(10, 10, 30, 15);
        menu.update_area(new_area);
        assert_eq!(menu.get_area(), new_area, "Should update area correctly");

        // Should still function after area update
        assert!(menu.can_display_all_actions(), "Should still work after area update");
        assert!(menu.get_selected_action().is_some(), "Should maintain selection after area update");
    }

    // Task 72 Visual Indicator Tests
    #[test]
    fn test_task_72_visual_indicators_initialization() {
        // **Task 72 Test**
        // Test that visual indicators are properly initialized

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area);

        // Should have availability indicators enabled by default
        assert!(menu.show_availability_indicators, "Visual indicators should be enabled by default");

        // Should have initial availability status for all actions
        assert_eq!(menu.action_availability.len(), 5, "Should have availability status for all 5 actions");

        // Initially all actions should be marked as available (before pet state update)
        for (i, (is_available, _)) in menu.action_availability.iter().enumerate() {
            assert!(*is_available, "Action {} should initially be available", i);
        }
    }

    #[test]
    fn test_task_72_visual_indicators_can_be_disabled() {
        // **Task 72 Test**
        // Test that visual indicators can be disabled

        let area = Rect::new(0, 0, 40, 15);
        let menu = ActionMenu::new(area).with_availability_indicators(false);

        assert!(!menu.show_availability_indicators, "Visual indicators should be disabled when requested");
    }

    #[test]
    fn test_task_72_action_availability_update() {
        // **Task 72 Test**
        // Test that action availability updates correctly based on pet state

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Test with healthy pet
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);
        menu.update_action_availability(&healthy_pet);

        // Most actions should be available for healthy pet
        for i in 0..menu.actions.len() {
            let (is_available, _) = menu.get_action_availability(i).unwrap();
            assert!(is_available, "Action {} should be available for healthy pet", i);
        }

        // Test with dead pet
        let dead_pet = create_test_pet_with_stats(0, 50, 50, 50, 50);
        menu.update_action_availability(&dead_pet);

        // No actions should be available for dead pet
        for i in 0..menu.actions.len() {
            let (is_available, status_msg) = menu.get_action_availability(i).unwrap();
            assert!(!is_available, "Action {} should not be available for dead pet", i);
            assert!(status_msg.to_lowercase().contains("dead"),
                    "Status message should mention pet is dead: {}", status_msg);
        }
    }

    #[test]
    fn test_task_72_selected_action_availability_methods() {
        // **Task 72 Test**
        // Test methods for checking selected action availability

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Test with healthy pet (all actions available)
        let healthy_pet = create_test_pet_with_stats(80, 30, 80, 60, 40);
        menu.update_action_availability(&healthy_pet);

        // Select Feed action (index 0)
        menu.select_by_index(0);
        assert!(menu.is_selected_action_available(), "Feed should be available for healthy pet");
        assert_eq!(menu.get_selected_action_status(), "Available");

        // Test with dead pet (no actions available)
        let dead_pet = create_test_pet_with_stats(0, 50, 50, 50, 50);
        menu.update_action_availability(&dead_pet);

        assert!(!menu.is_selected_action_available(), "Feed should not be available for dead pet");
        let status = menu.get_selected_action_status();
        assert!(status.to_lowercase().contains("dead"), "Status should mention pet is dead");
    }

    #[test]
    fn test_task_72_energy_based_action_availability() {
        // **Task 72 Test**
        // Test that energy requirements affect action availability correctly

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Test with low energy pet
        let tired_pet = create_test_pet_with_stats(80, 50, 10, 60, 40); // Energy = 10
        menu.update_action_availability(&tired_pet);

        // Check Play action (requires 15 energy) - should be disabled
        let play_index = menu.actions.iter().position(|&a| a == PlayerAction::Play).unwrap();
        let (play_available, play_status) = menu.get_action_availability(play_index).unwrap();
        assert!(!play_available, "Play should be disabled when energy < 15");
        assert!(play_status.to_lowercase().contains("tired") || play_status.to_lowercase().contains("energy"),
                "Play status should mention energy/tiredness: {}", play_status);

        // Check Train action (requires 20 energy) - should be disabled
        let train_index = menu.actions.iter().position(|&a| a == PlayerAction::Train).unwrap();
        let (train_available, train_status) = menu.get_action_availability(train_index).unwrap();
        assert!(!train_available, "Train should be disabled when energy < 20");
        assert!(train_status.to_lowercase().contains("tired") || train_status.to_lowercase().contains("energy"),
                "Train status should mention energy/tiredness: {}", train_status);

        // Check Feed action (no energy requirement) - should be available
        let feed_index = menu.actions.iter().position(|&a| a == PlayerAction::Feed).unwrap();
        let (feed_available, _) = menu.get_action_availability(feed_index).unwrap();
        assert!(feed_available, "Feed should be available regardless of energy level");
    }

    #[test]
    fn test_task_72_stat_maximum_action_availability() {
        // **Task 72 Test**
        // Test that actions are disabled when relevant stats are at maximum

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Test pet with full hunger
        let full_hunger_pet = create_test_pet_with_stats(80, 100, 80, 60, 40);
        menu.update_action_availability(&full_hunger_pet);

        let feed_index = menu.actions.iter().position(|&a| a == PlayerAction::Feed).unwrap();
        let (feed_available, feed_status) = menu.get_action_availability(feed_index).unwrap();
        assert!(!feed_available, "Feed should be disabled when hunger is at maximum");
        assert!(feed_status.to_lowercase().contains("hunger") || feed_status.to_lowercase().contains("not hungry"),
                "Feed status should mention hunger: {}", feed_status);

        // Test pet with maximum cleanliness
        let perfectly_clean_pet = create_test_pet_with_stats(80, 50, 80, 60, 100);
        menu.update_action_availability(&perfectly_clean_pet);

        let clean_index = menu.actions.iter().position(|&a| a == PlayerAction::Clean).unwrap();
        let (clean_available, clean_status) = menu.get_action_availability(clean_index).unwrap();
        assert!(!clean_available, "Clean should be disabled when cleanliness is at maximum");
        assert!(clean_status.to_lowercase().contains("clean") || clean_status.to_lowercase().contains("perfect"),
                "Clean status should mention cleanliness: {}", clean_status);
    }

    #[test]
    fn test_task_72_sleeping_state_action_availability() {
        // **Task 72 Test**
        // Test that all actions are disabled when pet is sleeping

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Create sleeping pet
        let mut sleeping_pet = create_test_pet_with_stats(80, 50, 30, 60, 40);
        sleeping_pet.is_sleeping = true;

        menu.update_action_availability(&sleeping_pet);

        // All actions should be disabled when pet is sleeping
        for i in 0..menu.actions.len() {
            let (is_available, status_msg) = menu.get_action_availability(i).unwrap();
            assert!(!is_available, "Action {} should be disabled when pet is sleeping", i);
            assert!(status_msg.to_lowercase().contains("sleep"),
                    "Status should mention sleeping: {}", status_msg);
        }
    }

    #[test]
    fn test_task_72_visual_indicators_integration_with_existing_functionality() {
        // **Task 72 Test**
        // Test that visual indicators don't break existing functionality

        let area = Rect::new(0, 0, 40, 15);
        let mut menu = ActionMenu::new(area);

        // Test that navigation still works
        menu.select_next();
        assert_eq!(menu.get_selected_index(), 1, "Navigation should still work with visual indicators");

        // Test that action retrieval still works
        assert_eq!(menu.get_selected_action(), Some(PlayerAction::Play));

        // Test that descriptions still work
        let description = menu.get_selected_action_description();
        assert!(!description.is_empty(), "Action descriptions should still work");

        // Test that area management still works
        let new_area = Rect::new(10, 10, 50, 20);
        menu.update_area(new_area);
        assert_eq!(menu.get_area(), new_area, "Area updates should still work");

        // Test that display capability checking still works
        assert!(menu.can_display_all_actions(), "Display capability checking should still work");
    }
}