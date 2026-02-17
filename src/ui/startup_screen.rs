use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

/// Represents different startup options available to the user
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StartupOption {
    LoadExistingGame,
    NewGame,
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
                Constraint::Min(10),    // Options area
                Constraint::Length(3),  // Instructions area
            ])
            .split(area);

        // Render title section
        self.render_title_section(frame, chunks[0]);

        // Render options section
        self.render_options_section(frame, chunks[1]);

        // Render instructions section
        self.render_instructions_section(frame, chunks[2]);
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
}