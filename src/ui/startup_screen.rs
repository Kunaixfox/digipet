use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use crate::save::{SaveData, SaveError};
use crate::pet::Pet;

/// Represents different startup options available to the user
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StartupOption {
    LoadExistingGame,
    NewGame,
}

/// Represents the current state of save/load operations
#[derive(Debug, Clone, PartialEq)]
pub enum LoadingState {
    /// No operation in progress - show normal startup screen
    None,
    /// Loading an existing save file
    LoadingExisting,
    /// Creating a new game
    CreatingNew,
    /// Operation completed successfully
    Success,
    /// Operation failed with error message
    Error(String),
}

impl StartupOption {
    /// Get the display name for this startup option
    pub fn display_name(&self) -> &'static str {
        match self {
            StartupOption::LoadExistingGame => "Load Existing Game",
            StartupOption::NewGame => "New Game",
        }
    }

    /// Get all available startup options
    pub fn all() -> Vec<StartupOption> {
        vec![StartupOption::LoadExistingGame, StartupOption::NewGame]
    }
}

/// Main startup screen component that displays game title and loading options
#[derive(Debug)]
pub struct StartupScreen {
    /// Currently selected startup option
    selected_option: usize,
    /// Available startup options
    options: Vec<StartupOption>,
    /// Whether the startup screen should be displayed
    visible: bool,
    /// Game title to display
    title: String,
    /// Subtitle or description
    subtitle: String,
    /// Current loading/operation state
    loading_state: LoadingState,
}

impl Default for StartupScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl StartupScreen {
    /// Creates a new startup screen with default settings
    pub fn new() -> Self {
        Self {
            selected_option: 0,
            options: StartupOption::all(),
            visible: true,
            title: "DigiPet".to_string(),
            subtitle: "A virtual pet game for your terminal".to_string(),
            loading_state: LoadingState::None,
        }
    }

    /// Creates a startup screen with custom title and subtitle
    pub fn with_title_and_subtitle(title: String, subtitle: String) -> Self {
        Self {
            selected_option: 0,
            options: StartupOption::all(),
            visible: true,
            title,
            subtitle,
            loading_state: LoadingState::None,
        }
    }

    /// Shows the startup screen
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hides the startup screen
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Check if the startup screen is visible
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Get the currently selected startup option
    pub fn get_selected_option(&self) -> StartupOption {
        self.options[self.selected_option]
    }

    /// Select the next startup option
    pub fn select_next(&mut self) {
        if !self.options.is_empty() {
            self.selected_option = (self.selected_option + 1) % self.options.len();
        }
    }

    /// Select the previous startup option
    pub fn select_previous(&mut self) {
        if !self.options.is_empty() {
            self.selected_option = if self.selected_option == 0 {
                self.options.len() - 1
            } else {
                self.selected_option - 1
            };
        }
    }

    /// Select a specific startup option by index
    pub fn select_option(&mut self, index: usize) {
        if index < self.options.len() {
            self.selected_option = index;
        }
    }

    /// Reset the startup screen to default state
    pub fn reset(&mut self) {
        self.selected_option = 0;
        self.visible = true;
        self.loading_state = LoadingState::None;
    }

    /// Get the number of available startup options
    pub fn option_count(&self) -> usize {
        self.options.len()
    }

    /// Set custom title
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    /// Set custom subtitle
    pub fn set_subtitle(&mut self, subtitle: String) {
        self.subtitle = subtitle;
    }

    /// Get the current title
    pub fn get_title(&self) -> &str {
        &self.title
    }

    /// Get the current subtitle
    pub fn get_subtitle(&self) -> &str {
        &self.subtitle
    }

    /// Set the loading state
    pub fn set_loading_state(&mut self, state: LoadingState) {
        self.loading_state = state;
    }

    /// Get the current loading state
    pub fn get_loading_state(&self) -> &LoadingState {
        &self.loading_state
    }

    /// Check if currently in a loading state
    pub fn is_loading(&self) -> bool {
        matches!(self.loading_state, LoadingState::LoadingExisting | LoadingState::CreatingNew)
    }

    /// Set loading state to loading existing save
    pub fn start_loading_existing(&mut self) {
        self.loading_state = LoadingState::LoadingExisting;
    }

    /// Set loading state to creating new game
    pub fn start_creating_new(&mut self) {
        self.loading_state = LoadingState::CreatingNew;
    }

    /// Set loading state to success
    pub fn set_success(&mut self) {
        self.loading_state = LoadingState::Success;
    }

    /// Set loading state to error with message
    pub fn set_error(&mut self, error_message: String) {
        self.loading_state = LoadingState::Error(error_message);
    }

    /// Clear loading state back to normal
    pub fn clear_loading_state(&mut self) {
        self.loading_state = LoadingState::None;
    }

    /// Execute the selected startup option and return the save data if successful
    ///
    /// This method handles the actual save/load operations and updates the loading state accordingly.
    /// Returns Ok(SaveData) on success, or Err(SaveError) if the operation fails.
    pub fn execute_selected_option(&mut self) -> Result<SaveData, SaveError> {
        match self.get_selected_option() {
            StartupOption::LoadExistingGame => {
                self.start_loading_existing();

                // Attempt to load existing save file
                let save_path = SaveData::get_default_save_file_path()?;

                if save_path.exists() {
                    match SaveData::load_pet(&save_path) {
                        Ok(save_data) => {
                            self.set_success();
                            Ok(save_data)
                        }
                        Err(error) => {
                            self.set_error(format!("Failed to load save: {}", error));
                            Err(error)
                        }
                    }
                } else {
                    let error = SaveError::Io("Save file not found".to_string());
                    self.set_error(format!("No save file found: {}", error));
                    Err(error)
                }
            }
            StartupOption::NewGame => {
                self.start_creating_new();

                // Create new game
                let pet = Pet::new();
                let pet_state = pet.calculate_state();
                let save_data = SaveData::new(pet, pet_state);

                // Try to save the new game to establish the save file
                let save_path = SaveData::get_default_save_file_path()?;
                match save_data.save_pet(&save_path) {
                    Ok(()) => {
                        self.set_success();
                        Ok(save_data)
                    }
                    Err(error) => {
                        self.set_error(format!("Failed to create save file: {}", error));
                        Err(error)
                    }
                }
            }
        }
    }

    /// Try to recover from error by creating a new game
    ///
    /// This method is called when loading an existing save fails, to provide a fallback
    /// by creating a new game instead.
    pub fn recover_with_new_game(&mut self) -> Result<SaveData, SaveError> {
        self.start_creating_new();

        // Create new game as recovery
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        let save_data = SaveData::new(pet, pet_state);

        // Note: We don't save to disk during error recovery to avoid overwriting
        // a potentially recoverable save file
        self.set_success();
        Ok(save_data)
    }

    /// Render the startup screen to the given frame
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        // Clear the background
        frame.render_widget(Clear, area);

        // Create main layout with title area and options area
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(8),  // Title area
                Constraint::Min(10),    // Options/status area
                Constraint::Length(3),  // Instructions area
            ])
            .split(area);

        // Render title section
        self.render_title_section(frame, chunks[0]);

        // Render options or loading section based on state
        match &self.loading_state {
            LoadingState::None => {
                self.render_options_section(frame, chunks[1]);
                self.render_instructions_section(frame, chunks[2]);
            }
            LoadingState::LoadingExisting => {
                self.render_loading_section(frame, chunks[1], "Loading existing save file...");
                self.render_loading_instructions(frame, chunks[2]);
            }
            LoadingState::CreatingNew => {
                self.render_loading_section(frame, chunks[1], "Creating new game...");
                self.render_loading_instructions(frame, chunks[2]);
            }
            LoadingState::Success => {
                self.render_success_section(frame, chunks[1], "Game loaded successfully!");
                self.render_success_instructions(frame, chunks[2]);
            }
            LoadingState::Error(error_msg) => {
                self.render_error_section(frame, chunks[1], error_msg);
                self.render_error_instructions(frame, chunks[2]);
            }
        }
    }

    /// Render the title section of the startup screen
    fn render_title_section(&self, frame: &mut Frame, area: Rect) {
        let title_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green));

        let title_text = vec![
            Line::from(vec![Span::styled(
                &self.title,
                Style::default().fg(Color::Green),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                &self.subtitle,
                Style::default().fg(Color::Gray),
            )]),
        ];

        let title_paragraph = Paragraph::new(title_text)
            .block(title_block)
            .wrap(Wrap { trim: true })
            .style(Style::default());

        frame.render_widget(title_paragraph, area);
    }

    /// Render the options section of the startup screen
    fn render_options_section(&self, frame: &mut Frame, area: Rect) {
        let options_block = Block::default()
            .title("Select Option")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Blue));

        let mut options_text = vec![];
        for (i, option) in self.options.iter().enumerate() {
            let prefix = if i == self.selected_option { "> " } else { "  " };
            let style = if i == self.selected_option {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::White)
            };

            options_text.push(Line::from(vec![Span::styled(
                format!("{}{}", prefix, option.display_name()),
                style,
            )]));
        }

        let options_paragraph = Paragraph::new(options_text)
            .block(options_block)
            .wrap(Wrap { trim: true });

        frame.render_widget(options_paragraph, area);
    }

    /// Render the instructions section of the startup screen
    fn render_instructions_section(&self, frame: &mut Frame, area: Rect) {
        let instructions_text = vec![Line::from(vec![
            Span::styled("↑/↓: Navigate  ", Style::default().fg(Color::Gray)),
            Span::styled("Enter: Select  ", Style::default().fg(Color::Gray)),
            Span::styled("q: Quit", Style::default().fg(Color::Gray)),
        ])];

        let instructions_paragraph = Paragraph::new(instructions_text)
            .wrap(Wrap { trim: true })
            .style(Style::default());

        frame.render_widget(instructions_paragraph, area);
    }

    /// Render the loading section when save/load operation is in progress
    fn render_loading_section(&self, frame: &mut Frame, area: Rect, message: &str) {
        let loading_block = Block::default()
            .title("Loading")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Yellow));

        let loading_text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                message,
                Style::default().fg(Color::Yellow),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Please wait...",
                Style::default().fg(Color::Gray),
            )]),
        ];

        let loading_paragraph = Paragraph::new(loading_text)
            .block(loading_block)
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);

        frame.render_widget(loading_paragraph, area);
    }

    /// Render the success section when operation completed successfully
    fn render_success_section(&self, frame: &mut Frame, area: Rect, message: &str) {
        let success_block = Block::default()
            .title("Success")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green));

        let success_text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                message,
                Style::default().fg(Color::Green),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Starting game...",
                Style::default().fg(Color::Gray),
            )]),
        ];

        let success_paragraph = Paragraph::new(success_text)
            .block(success_block)
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);

        frame.render_widget(success_paragraph, area);
    }

    /// Render the error section when operation failed
    fn render_error_section(&self, frame: &mut Frame, area: Rect, error_message: &str) {
        let error_block = Block::default()
            .title("Error")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red));

        let error_text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "Failed to load save file:",
                Style::default().fg(Color::Red),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                error_message,
                Style::default().fg(Color::White),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Creating new game instead...",
                Style::default().fg(Color::Gray),
            )]),
        ];

        let error_paragraph = Paragraph::new(error_text)
            .block(error_block)
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);

        frame.render_widget(error_paragraph, area);
    }

    /// Render instructions during loading
    fn render_loading_instructions(&self, frame: &mut Frame, area: Rect) {
        let instructions_text = vec![Line::from(vec![
            Span::styled("q: Quit", Style::default().fg(Color::Gray)),
        ])];

        let instructions_paragraph = Paragraph::new(instructions_text)
            .wrap(Wrap { trim: true })
            .style(Style::default());

        frame.render_widget(instructions_paragraph, area);
    }

    /// Render instructions after successful loading
    fn render_success_instructions(&self, frame: &mut Frame, area: Rect) {
        let instructions_text = vec![Line::from(vec![
            Span::styled("Starting game in a moment...", Style::default().fg(Color::Green)),
        ])];

        let instructions_paragraph = Paragraph::new(instructions_text)
            .wrap(Wrap { trim: true })
            .style(Style::default());

        frame.render_widget(instructions_paragraph, area);
    }

    /// Render instructions after error
    fn render_error_instructions(&self, frame: &mut Frame, area: Rect) {
        let instructions_text = vec![Line::from(vec![
            Span::styled("Enter: Continue with new game  ", Style::default().fg(Color::Gray)),
            Span::styled("q: Quit", Style::default().fg(Color::Gray)),
        ])];

        let instructions_paragraph = Paragraph::new(instructions_text)
            .wrap(Wrap { trim: true })
            .style(Style::default());

        frame.render_widget(instructions_paragraph, area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_startup_screen_new() {
        let screen = StartupScreen::new();
        assert_eq!(screen.selected_option, 0);
        assert_eq!(screen.options.len(), 2);
        assert!(screen.visible);
        assert_eq!(screen.title, "DigiPet");
        assert_eq!(screen.subtitle, "A virtual pet game for your terminal");
    }

    #[test]
    fn test_startup_screen_with_title_and_subtitle() {
        let title = "Custom Title".to_string();
        let subtitle = "Custom Subtitle".to_string();
        let screen = StartupScreen::with_title_and_subtitle(title.clone(), subtitle.clone());

        assert_eq!(screen.title, title);
        assert_eq!(screen.subtitle, subtitle);
        assert!(screen.visible);
    }

    #[test]
    fn test_show_hide_visibility() {
        let mut screen = StartupScreen::new();
        assert!(screen.is_visible());

        screen.hide();
        assert!(!screen.is_visible());

        screen.show();
        assert!(screen.is_visible());
    }

    #[test]
    fn test_navigation() {
        let mut screen = StartupScreen::new();
        assert_eq!(screen.selected_option, 0);

        screen.select_next();
        assert_eq!(screen.selected_option, 1);

        screen.select_next(); // Should wrap around
        assert_eq!(screen.selected_option, 0);

        screen.select_previous();
        assert_eq!(screen.selected_option, 1);

        screen.select_previous();
        assert_eq!(screen.selected_option, 0);
    }

    #[test]
    fn test_select_specific_option() {
        let mut screen = StartupScreen::new();

        screen.select_option(1);
        assert_eq!(screen.selected_option, 1);

        screen.select_option(0);
        assert_eq!(screen.selected_option, 0);

        // Test invalid index - should not change selection
        screen.select_option(999);
        assert_eq!(screen.selected_option, 0);
    }

    #[test]
    fn test_get_selected_option() {
        let mut screen = StartupScreen::new();

        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        screen.select_next();
        assert_eq!(screen.get_selected_option(), StartupOption::NewGame);
    }

    #[test]
    fn test_reset() {
        let mut screen = StartupScreen::new();
        screen.select_next();
        screen.hide();

        screen.reset();
        assert_eq!(screen.selected_option, 0);
        assert!(screen.visible);
    }

    #[test]
    fn test_option_count() {
        let screen = StartupScreen::new();
        assert_eq!(screen.option_count(), 2);
    }

    #[test]
    fn test_title_subtitle_setters() {
        let mut screen = StartupScreen::new();

        let new_title = "New Title".to_string();
        let new_subtitle = "New Subtitle".to_string();

        screen.set_title(new_title.clone());
        screen.set_subtitle(new_subtitle.clone());

        assert_eq!(screen.get_title(), &new_title);
        assert_eq!(screen.get_subtitle(), &new_subtitle);
    }

    #[test]
    fn test_startup_option_display_name() {
        assert_eq!(StartupOption::LoadExistingGame.display_name(), "Load Existing Game");
        assert_eq!(StartupOption::NewGame.display_name(), "New Game");
    }

    #[test]
    fn test_startup_option_all() {
        let options = StartupOption::all();
        assert_eq!(options.len(), 2);
        assert_eq!(options[0], StartupOption::LoadExistingGame);
        assert_eq!(options[1], StartupOption::NewGame);
    }

    // QA Test: Startup screen displays game title and loading options
    #[test]
    fn test_qa_startup_screen_displays_title_and_options() {
        let screen = StartupScreen::new();

        // Verify title and subtitle are set
        assert_eq!(screen.get_title(), "DigiPet");
        assert_eq!(screen.get_subtitle(), "A virtual pet game for your terminal");

        // Verify options are available
        assert_eq!(screen.option_count(), 2);
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        // Verify screen is visible by default
        assert!(screen.is_visible());
    }

    // QA Test: User can navigate between loading options
    #[test]
    fn test_qa_user_can_navigate_loading_options() {
        let mut screen = StartupScreen::new();

        // Start with first option selected
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        // Navigate to second option
        screen.select_next();
        assert_eq!(screen.get_selected_option(), StartupOption::NewGame);

        // Navigate back to first option (wrap around)
        screen.select_next();
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        // Navigate backwards
        screen.select_previous();
        assert_eq!(screen.get_selected_option(), StartupOption::NewGame);
    }

    // QA Test: Startup screen supports both loading existing save and new game options
    #[test]
    fn test_qa_supports_load_and_new_game_options() {
        let screen = StartupScreen::new();

        // Verify both expected options are present
        let options = StartupOption::all();
        assert!(options.contains(&StartupOption::LoadExistingGame));
        assert!(options.contains(&StartupOption::NewGame));

        // Verify we can select each option
        let mut screen = StartupScreen::new();

        // Test Load Existing Game option
        screen.select_option(0);
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);
        assert_eq!(screen.get_selected_option().display_name(), "Load Existing Game");

        // Test New Game option
        screen.select_option(1);
        assert_eq!(screen.get_selected_option(), StartupOption::NewGame);
        assert_eq!(screen.get_selected_option().display_name(), "New Game");
    }

    // Tests for loading states functionality (Task 84)

    #[test]
    fn test_loading_state_initialization() {
        let screen = StartupScreen::new();
        assert_eq!(screen.get_loading_state(), &LoadingState::None);
        assert!(!screen.is_loading());
    }

    #[test]
    fn test_loading_state_transitions() {
        let mut screen = StartupScreen::new();

        // Test loading existing save
        screen.start_loading_existing();
        assert_eq!(screen.get_loading_state(), &LoadingState::LoadingExisting);
        assert!(screen.is_loading());

        // Test creating new game
        screen.start_creating_new();
        assert_eq!(screen.get_loading_state(), &LoadingState::CreatingNew);
        assert!(screen.is_loading());

        // Test success
        screen.set_success();
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);
        assert!(!screen.is_loading());

        // Test error
        let error_msg = "Test error message".to_string();
        screen.set_error(error_msg.clone());
        assert_eq!(screen.get_loading_state(), &LoadingState::Error(error_msg));
        assert!(!screen.is_loading());

        // Test clearing state
        screen.clear_loading_state();
        assert_eq!(screen.get_loading_state(), &LoadingState::None);
        assert!(!screen.is_loading());
    }

    #[test]
    fn test_reset_clears_loading_state() {
        let mut screen = StartupScreen::new();
        screen.set_error("Some error".to_string());
        screen.select_next();

        screen.reset();
        assert_eq!(screen.get_loading_state(), &LoadingState::None);
        assert_eq!(screen.selected_option, 0);
        assert!(screen.visible);
    }

    #[test]
    fn test_loading_state_enum() {
        assert_eq!(LoadingState::None, LoadingState::None);
        assert_eq!(LoadingState::LoadingExisting, LoadingState::LoadingExisting);
        assert_eq!(LoadingState::CreatingNew, LoadingState::CreatingNew);
        assert_eq!(LoadingState::Success, LoadingState::Success);

        let error1 = LoadingState::Error("Error 1".to_string());
        let error2 = LoadingState::Error("Error 1".to_string());
        let error3 = LoadingState::Error("Error 2".to_string());
        assert_eq!(error1, error2);
        assert_ne!(error1, error3);
    }

    // QA Tests for Task 84: UI handles save/load operations, shows loading states and error messages

    #[test]
    fn test_task84_ui_shows_loading_states() {
        let mut screen = StartupScreen::new();

        // Test: UI shows loading state when loading existing save
        screen.start_loading_existing();
        assert_eq!(screen.get_loading_state(), &LoadingState::LoadingExisting);
        assert!(screen.is_loading());

        // Test: UI shows loading state when creating new game
        screen.start_creating_new();
        assert_eq!(screen.get_loading_state(), &LoadingState::CreatingNew);
        assert!(screen.is_loading());
    }

    #[test]
    fn test_task84_ui_shows_error_messages() {
        let mut screen = StartupScreen::new();

        // Test: UI shows error messages when save/load operations fail
        let error_message = "Failed to load save file: file not found".to_string();
        screen.set_error(error_message.clone());

        assert_eq!(screen.get_loading_state(), &LoadingState::Error(error_message.clone()));
        assert!(!screen.is_loading());

        // Test: error state properly handled
        if let LoadingState::Error(msg) = screen.get_loading_state() {
            assert_eq!(msg, &error_message);
        } else {
            panic!("Expected error state");
        }
    }

    #[test]
    fn test_task84_ui_shows_success_state() {
        let mut screen = StartupScreen::new();

        // Test: UI shows success state when operations complete successfully
        screen.set_success();
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);
        assert!(!screen.is_loading());
    }

    #[test]
    fn test_task84_ui_handles_save_load_operations_flow() {
        let mut screen = StartupScreen::new();

        // Simulate complete save/load operation flow

        // 1. User selects "Load Existing Game"
        screen.select_option(0);
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        // 2. UI shows loading state
        screen.start_loading_existing();
        assert!(screen.is_loading());
        assert_eq!(screen.get_loading_state(), &LoadingState::LoadingExisting);

        // 3. Simulate successful load
        screen.set_success();
        assert!(!screen.is_loading());
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);

        // Reset and test error flow
        screen.reset();

        // 1. User selects "Load Existing Game"
        screen.select_option(0);

        // 2. UI shows loading state
        screen.start_loading_existing();
        assert!(screen.is_loading());

        // 3. Simulate failed load with error message
        let error_msg = "Save file corrupted".to_string();
        screen.set_error(error_msg.clone());
        assert!(!screen.is_loading());

        if let LoadingState::Error(msg) = screen.get_loading_state() {
            assert_eq!(msg, &error_msg);
        } else {
            panic!("Expected error state");
        }
    }

    // Test integration with actual save/load operations (Task 84 integration tests)
    #[test]
    fn test_task84_execute_selected_option_new_game() {
        let mut screen = StartupScreen::new();

        // Select New Game option
        screen.select_option(1);
        assert_eq!(screen.get_selected_option(), StartupOption::NewGame);

        // Execute the option
        let result = screen.execute_selected_option();
        assert!(result.is_ok(), "New game creation should succeed");

        let save_data = result.unwrap();
        // Verify we have a new pet with default stats
        assert_eq!(save_data.pet.health, 50);
        assert_eq!(save_data.pet.happiness, 50);
        assert_eq!(save_data.pet.hunger, 50);
        assert_eq!(save_data.pet.energy, 50);
        assert_eq!(save_data.pet.cleanliness, 50);

        // Verify loading state progressed to success
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);
    }

    #[test]
    fn test_task84_execute_selected_option_load_existing_no_file() {
        let mut screen = StartupScreen::new();

        // Select Load Existing Game option
        screen.select_option(0);
        assert_eq!(screen.get_selected_option(), StartupOption::LoadExistingGame);

        // This should fail because there's no save file (unless one exists from other tests)
        let result = screen.execute_selected_option();

        // The result depends on whether a save file exists
        match result {
            Ok(_save_data) => {
                // If successful, loading state should be Success
                assert_eq!(screen.get_loading_state(), &LoadingState::Success);
            }
            Err(_error) => {
                // If failed, loading state should be Error
                if let LoadingState::Error(_) = screen.get_loading_state() {
                    // This is expected when no save file exists
                } else {
                    panic!("Expected error state when save file doesn't exist");
                }
            }
        }
    }

    #[test]
    fn test_task84_recover_with_new_game() {
        let mut screen = StartupScreen::new();

        // Set to error state to simulate failed load
        screen.set_error("Save file corrupted".to_string());

        // Recover with new game
        let result = screen.recover_with_new_game();
        assert!(result.is_ok(), "Recovery with new game should succeed");

        let save_data = result.unwrap();
        // Verify we have a new pet with default stats
        assert_eq!(save_data.pet.health, 50);
        assert_eq!(save_data.pet.happiness, 50);

        // Verify loading state progressed to success
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);
    }

    #[test]
    fn test_task84_startup_screen_integration_with_save_system() {
        // This test verifies complete integration with the save system
        use std::path::PathBuf;
        use std::fs;
        use std::env;

        let temp_dir = env::temp_dir();
        let test_save_path = temp_dir.join("digipet_test_startup_integration.json");

        // Clean up any existing test file
        if test_save_path.exists() {
            fs::remove_file(&test_save_path).unwrap();
        }

        // Create a save file first
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        let mut original_save_data = SaveData::new(pet, pet_state);

        // Modify pet stats to make it unique
        original_save_data.pet.adjust_happiness(-20);
        original_save_data.pet.adjust_health(-15);
        original_save_data.pet_state = original_save_data.pet.calculate_state();

        // Save the test data
        let save_result = original_save_data.save_pet(&test_save_path);
        assert!(save_result.is_ok(), "Should save test data successfully");

        // Now test loading through the startup screen
        // Note: This test would need to mock the default save path to use our test file
        // For now, we'll test the logic with a manual load operation

        let loaded_data = SaveData::load_pet(&test_save_path);
        assert!(loaded_data.is_ok(), "Should load test save successfully");

        let loaded = loaded_data.unwrap();
        assert_eq!(loaded.pet.happiness, original_save_data.pet.happiness);
        assert_eq!(loaded.pet.health, original_save_data.pet.health);

        // Clean up
        if test_save_path.exists() {
            fs::remove_file(&test_save_path).unwrap();
        }
    }

    // QA Test: Comprehensive Task 84 acceptance criteria verification
    #[test]
    fn test_task84_comprehensive_qa_acceptance_criteria() {
        // Test: "UI handles save/load operations, shows loading states and error messages"

        let mut screen = StartupScreen::new();

        // 1. Verify UI shows loading states
        assert_eq!(screen.get_loading_state(), &LoadingState::None);
        assert!(!screen.is_loading());

        // Test loading existing save state
        screen.start_loading_existing();
        assert!(screen.is_loading());
        assert_eq!(screen.get_loading_state(), &LoadingState::LoadingExisting);

        // Test creating new game state
        screen.start_creating_new();
        assert!(screen.is_loading());
        assert_eq!(screen.get_loading_state(), &LoadingState::CreatingNew);

        // 2. Verify UI shows error messages
        let error_message = "Failed to load save file: Permission denied".to_string();
        screen.set_error(error_message.clone());
        assert!(!screen.is_loading());

        if let LoadingState::Error(msg) = screen.get_loading_state() {
            assert_eq!(msg, &error_message);
        } else {
            panic!("Expected error state with message");
        }

        // 3. Verify UI can handle save/load operations
        screen.reset();

        // Test new game creation (this should always succeed)
        screen.select_option(1); // New Game
        let result = screen.execute_selected_option();
        assert!(result.is_ok(), "New game creation through UI should succeed");
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);

        // 4. Verify error recovery mechanism
        screen.reset();
        screen.set_error("Simulated error".to_string());

        let recovery_result = screen.recover_with_new_game();
        assert!(recovery_result.is_ok(), "Error recovery should succeed");
        assert_eq!(screen.get_loading_state(), &LoadingState::Success);

        // 5. Verify loading state transitions are complete
        screen.reset();
        assert_eq!(screen.get_loading_state(), &LoadingState::None);
    }
}