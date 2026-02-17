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
use crate::actions::PlayerAction;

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
        let mut menu = Self {
            area,
            show_borders: true,
            title: "Actions".to_string(),
            list_state: ListState::default(),
            actions: PlayerAction::all_actions().to_vec(),
            selected_index: 0,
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
    pub fn without_borders(area: Rect) -> Self {
        let mut menu = Self {
            area,
            show_borders: false,
            title: String::new(),
            list_state: ListState::default(),
            actions: PlayerAction::all_actions().to_vec(),
            selected_index: 0,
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

    /// Get all available actions displayed in the menu
    ///
    /// # Returns
    /// A slice of all PlayerActions shown in the menu
    pub fn get_actions(&self) -> &[PlayerAction] {
        &self.actions
    }

    /// Get the currently selected action
    ///
    /// # Returns
    /// The currently selected PlayerAction, or None if nothing is selected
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
    pub fn get_selected_index(&self) -> usize {
        self.selected_index
    }

    /// Move selection to the next action (wrapping around to start)
    pub fn select_next(&mut self) {
        if !self.actions.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.actions.len();
            self.list_state.select(Some(self.selected_index));
        }
    }

    /// Move selection to the previous action (wrapping around to end)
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

        // Create list items for each action
        let list_items: Vec<ListItem> = self.actions
            .iter()
            .enumerate()
            .map(|(i, action)| {
                let style = if i == self.selected_index {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                        .add_modifier(Modifier::REVERSED)
                } else {
                    Style::default().fg(Color::White)
                };

                let content = format!("{}. {}", i + 1, action.as_str());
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::PlayerAction;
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
}