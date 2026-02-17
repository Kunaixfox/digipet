/// Cooldown display component for DigiPet TUI application
///
/// This module provides visual countdown timers that show remaining cooldown time for actions,
/// helping players understand when actions will become available again.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use crate::actions::{PlayerAction, ActionCooldowns, ActionCooldownConfig};

/// Cooldown display component that shows visual countdown timers for actions
pub struct CooldownDisplay {
    /// The area allocated for cooldown display
    area: Rect,
    /// Whether to show borders around the cooldown display
    show_borders: bool,
    /// Title for the cooldown display panel
    title: String,
    /// Whether to show detailed timing information
    show_details: bool,
    /// Configuration for cooldown durations
    config: ActionCooldownConfig,
}

/// Display mode for cooldown timers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CooldownDisplayMode {
    /// Show only actions that are currently on cooldown
    CooldownsOnly,
    /// Show all actions with their cooldown status
    AllActions,
    /// Compact mode showing just the essential information
    Compact,
}

/// Information about an action's cooldown status for display
#[derive(Debug, Clone)]
pub struct CooldownInfo {
    /// The action this cooldown info is for
    pub action: PlayerAction,
    /// Whether the action is currently on cooldown
    pub is_on_cooldown: bool,
    /// Remaining cooldown time in minutes (None if not on cooldown)
    pub remaining_minutes: Option<i64>,
    /// Total cooldown duration in minutes
    pub total_duration_minutes: i64,
}

impl CooldownDisplay {
    /// Creates a new cooldown display component
    ///
    /// # Arguments
    /// * `area` - The area where the cooldown display should be rendered
    ///
    /// # Returns
    /// A new CooldownDisplay instance
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            show_borders: true,
            title: "Action Cooldowns".to_string(),
            show_details: true,
            config: ActionCooldownConfig::default(),
        }
    }

    /// Creates a cooldown display with custom configuration
    ///
    /// # Arguments
    /// * `area` - The area for the cooldown display
    /// * `config` - Custom cooldown configuration
    ///
    /// # Returns
    /// A new CooldownDisplay instance with custom config
    #[allow(dead_code)]
    pub fn with_config(area: Rect, config: ActionCooldownConfig) -> Self {
        let mut display = Self::new(area);
        display.config = config;
        display
    }

    /// Creates a cooldown display with custom title
    ///
    /// # Arguments
    /// * `area` - The area for the cooldown display
    /// * `title` - Custom title for the display
    ///
    /// # Returns
    /// A new CooldownDisplay instance with custom title
    #[allow(dead_code)]
    pub fn with_title(area: Rect, title: String) -> Self {
        let mut display = Self::new(area);
        display.title = title;
        display
    }

    /// Sets whether to show borders around the display
    ///
    /// # Arguments
    /// * `show_borders` - Whether to show borders
    #[allow(dead_code)]
    pub fn set_show_borders(&mut self, show_borders: bool) {
        self.show_borders = show_borders;
    }

    /// Sets whether to show detailed timing information
    ///
    /// # Arguments
    /// * `show_details` - Whether to show detailed timing info
    #[allow(dead_code)]
    pub fn set_show_details(&mut self, show_details: bool) {
        self.show_details = show_details;
    }

    /// Updates the area for this cooldown display
    ///
    /// # Arguments
    /// * `area` - New area for the display
    pub fn set_area(&mut self, area: Rect) {
        self.area = area;
    }

    /// Gets the current area of the cooldown display
    ///
    /// # Returns
    /// The current area rectangle
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Gets cooldown information for all actions
    ///
    /// # Arguments
    /// * `cooldowns` - The current action cooldowns state
    ///
    /// # Returns
    /// Vector of cooldown info for all actions
    pub fn get_cooldown_info(&self, cooldowns: &ActionCooldowns) -> Vec<CooldownInfo> {
        PlayerAction::all_actions()
            .iter()
            .map(|&action| {
                let total_duration = self.config.get_cooldown_minutes(action);
                let is_on_cooldown = cooldowns.is_on_cooldown(action, total_duration);
                let remaining_minutes = cooldowns.remaining_cooldown_minutes(action, total_duration);

                CooldownInfo {
                    action,
                    is_on_cooldown,
                    remaining_minutes,
                    total_duration_minutes: total_duration,
                }
            })
            .collect()
    }

    /// Gets cooldown information for actions that are currently on cooldown
    ///
    /// # Arguments
    /// * `cooldowns` - The current action cooldowns state
    ///
    /// # Returns
    /// Vector of cooldown info for actions currently on cooldown
    #[allow(dead_code)]
    pub fn get_active_cooldowns(&self, cooldowns: &ActionCooldowns) -> Vec<CooldownInfo> {
        self.get_cooldown_info(cooldowns)
            .into_iter()
            .filter(|info| info.is_on_cooldown)
            .collect()
    }

    /// Formats remaining time as a human-readable string
    ///
    /// # Arguments
    /// * `remaining_minutes` - Remaining time in minutes
    ///
    /// # Returns
    /// Formatted time string (e.g., "2m 30s", "45s", "Ready")
    pub fn format_remaining_time(remaining_minutes: Option<i64>) -> String {
        match remaining_minutes {
            Some(minutes) if minutes > 0 => {
                if minutes >= 1 {
                    format!("{}m", minutes)
                } else {
                    "< 1m".to_string()
                }
            },
            _ => "Ready".to_string(),
        }
    }

    /// Gets the color for a cooldown based on remaining time
    ///
    /// # Arguments
    /// * `info` - The cooldown information
    ///
    /// # Returns
    /// Color to use for displaying this cooldown
    fn get_cooldown_color(info: &CooldownInfo) -> Color {
        if !info.is_on_cooldown {
            return Color::Green; // Ready - green
        }

        match info.remaining_minutes {
            Some(remaining) if remaining > 0 => {
                let percentage = (remaining as f64) / (info.total_duration_minutes as f64);
                if percentage > 0.7 {
                    Color::Red // High cooldown - red
                } else if percentage > 0.3 {
                    Color::Yellow // Medium cooldown - yellow
                } else {
                    Color::LightBlue // Low cooldown - light blue
                }
            }
            _ => Color::Green, // Ready - green
        }
    }

    /// Creates a visual progress indicator for cooldown
    ///
    /// # Arguments
    /// * `info` - The cooldown information
    /// * `width` - Width for the progress bar
    ///
    /// # Returns
    /// String representing the progress bar
    fn create_progress_bar(info: &CooldownInfo, width: usize) -> String {
        if !info.is_on_cooldown {
            return "█".repeat(width); // Full bar when ready
        }

        if let Some(remaining) = info.remaining_minutes {
            if remaining > 0 {
                // Calculate progress: how much cooldown has elapsed (not remaining)
                let progress_percentage = 1.0 - (remaining as f64) / (info.total_duration_minutes as f64);
                let filled_chars = (progress_percentage * width as f64).round() as usize;
                let filled_chars = filled_chars.min(width);
                let empty_chars = width - filled_chars;

                format!("{}{}", "█".repeat(filled_chars), "░".repeat(empty_chars))
            } else {
                "█".repeat(width)
            }
        } else {
            "█".repeat(width)
        }
    }

    /// Renders the cooldown display in the specified mode
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render into
    /// * `cooldowns` - Current action cooldowns state
    /// * `mode` - Display mode to use
    pub fn render(&self, frame: &mut Frame, cooldowns: &ActionCooldowns, mode: CooldownDisplayMode) {
        let cooldown_info = match mode {
            CooldownDisplayMode::CooldownsOnly => self.get_active_cooldowns(cooldowns),
            CooldownDisplayMode::AllActions | CooldownDisplayMode::Compact => self.get_cooldown_info(cooldowns),
        };

        let content_lines = self.create_content_lines(&cooldown_info, mode);
        let content_text = Text::from(content_lines);

        let block = if self.show_borders {
            Block::default()
                .borders(Borders::ALL)
                .title(self.title.clone())
                .style(Style::default())
        } else {
            Block::default()
        };

        let paragraph = Paragraph::new(content_text)
            .block(block)
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, self.area);
    }

    /// Creates the content lines for display
    ///
    /// # Arguments
    /// * `cooldown_info` - Vector of cooldown information
    /// * `mode` - Display mode
    ///
    /// # Returns
    /// Vector of lines to display
    fn create_content_lines(&self, cooldown_info: &[CooldownInfo], mode: CooldownDisplayMode) -> Vec<Line> {
        let mut lines = Vec::new();

        if cooldown_info.is_empty() {
            lines.push(Line::from(vec![Span::styled(
                "All actions ready!",
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            )]));
            return lines;
        }

        for info in cooldown_info {
            let line = match mode {
                CooldownDisplayMode::Compact => self.create_compact_line(info),
                _ => self.create_detailed_line(info),
            };
            lines.push(line);
        }

        lines
    }

    /// Creates a detailed line for an action's cooldown status
    ///
    /// # Arguments
    /// * `info` - Cooldown information for the action
    ///
    /// # Returns
    /// A formatted line showing detailed cooldown information
    fn create_detailed_line(&self, info: &CooldownInfo) -> Line {
        let color = Self::get_cooldown_color(info);
        let time_str = Self::format_remaining_time(info.remaining_minutes);
        let progress_bar = Self::create_progress_bar(info, 8);
        let action_name = format!("{:<6}", info.action.as_str());

        if self.show_details {
            vec![
                Span::styled(action_name, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" ["),
                Span::styled(progress_bar, Style::default().fg(color)),
                Span::raw("] "),
                Span::styled(time_str, Style::default().fg(color)),
            ].into()
        } else {
            vec![
                Span::styled(action_name, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" "),
                Span::styled(time_str, Style::default().fg(color)),
            ].into()
        }
    }

    /// Creates a compact line for an action's cooldown status
    ///
    /// # Arguments
    /// * `info` - Cooldown information for the action
    ///
    /// # Returns
    /// A formatted compact line showing cooldown information
    fn create_compact_line(&self, info: &CooldownInfo) -> Line {
        let color = Self::get_cooldown_color(info);
        let time_str = Self::format_remaining_time(info.remaining_minutes);
        let action_initial = info.action.as_str().chars().next().unwrap_or('?');

        vec![
            Span::styled(action_initial.to_string(), Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(":"),
            Span::styled(time_str, Style::default().fg(color)),
            Span::raw(" "),
        ].into()
    }

    /// Renders a simple cooldown status message for integration with status area
    ///
    /// # Arguments
    /// * `cooldowns` - Current action cooldowns state
    ///
    /// # Returns
    /// A formatted string describing current cooldown status
    #[allow(dead_code)]
    pub fn get_status_message(&self, cooldowns: &ActionCooldowns) -> String {
        let active_cooldowns = self.get_active_cooldowns(cooldowns);

        if active_cooldowns.is_empty() {
            "All actions ready!".to_string()
        } else if active_cooldowns.len() == 1 {
            let info = &active_cooldowns[0];
            let time_str = Self::format_remaining_time(info.remaining_minutes);
            format!("{} ready in {}", info.action.as_str(), time_str)
        } else {
            format!("{} actions on cooldown", active_cooldowns.len())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn create_test_cooldowns() -> ActionCooldowns {
        ActionCooldowns::default()
    }

    fn create_test_cooldowns_with_feed_cooldown() -> ActionCooldowns {
        let mut cooldowns = ActionCooldowns::default();
        cooldowns.update_cooldown(PlayerAction::Feed);
        cooldowns
    }

    #[test]
    fn test_cooldown_display_creation() {
        let area = Rect::new(0, 0, 20, 10);
        let display = CooldownDisplay::new(area);

        assert_eq!(display.get_area(), area);
        assert_eq!(display.title, "Action Cooldowns");
        assert!(display.show_borders);
        assert!(display.show_details);
    }

    #[test]
    fn test_cooldown_display_with_config() {
        let area = Rect::new(0, 0, 20, 10);
        let config = ActionCooldownConfig {
            feed_minutes: 10,
            play_minutes: 5,
            train_minutes: 8,
            clean_minutes: 12,
            sleep_minutes: 3,
        };

        let display = CooldownDisplay::with_config(area, config);
        assert_eq!(display.config.feed_minutes, 10);
        assert_eq!(display.config.play_minutes, 5);
    }

    #[test]
    fn test_cooldown_display_with_title() {
        let area = Rect::new(0, 0, 20, 10);
        let title = "Custom Cooldowns".to_string();
        let display = CooldownDisplay::with_title(area, title.clone());

        assert_eq!(display.title, title);
    }

    #[test]
    fn test_area_management() {
        let area1 = Rect::new(0, 0, 20, 10);
        let area2 = Rect::new(5, 5, 30, 15);
        let mut display = CooldownDisplay::new(area1);

        assert_eq!(display.get_area(), area1);

        display.set_area(area2);
        assert_eq!(display.get_area(), area2);
    }

    #[test]
    fn test_border_and_detail_settings() {
        let area = Rect::new(0, 0, 20, 10);
        let mut display = CooldownDisplay::new(area);

        assert!(display.show_borders);
        assert!(display.show_details);

        display.set_show_borders(false);
        display.set_show_details(false);

        assert!(!display.show_borders);
        assert!(!display.show_details);
    }

    #[test]
    fn test_get_cooldown_info_all_ready() {
        let area = Rect::new(0, 0, 20, 10);
        let display = CooldownDisplay::new(area);
        let cooldowns = create_test_cooldowns();

        let info = display.get_cooldown_info(&cooldowns);
        assert_eq!(info.len(), 5); // All 5 actions

        for action_info in &info {
            assert!(!action_info.is_on_cooldown);
            assert_eq!(action_info.remaining_minutes, Some(0));
            assert!(action_info.total_duration_minutes >= 0);
        }
    }

    #[test]
    fn test_get_cooldown_info_with_active_cooldown() {
        let area = Rect::new(0, 0, 20, 10);
        let display = CooldownDisplay::new(area);
        let cooldowns = create_test_cooldowns_with_feed_cooldown();

        let info = display.get_cooldown_info(&cooldowns);

        // Find the Feed action
        let feed_info = info.iter().find(|i| i.action == PlayerAction::Feed).unwrap();
        assert!(feed_info.is_on_cooldown);
        assert!(feed_info.remaining_minutes.unwrap_or(0) >= 0);

        // Other actions should not be on cooldown
        let other_actions = info.iter().filter(|i| i.action != PlayerAction::Feed);
        for action_info in other_actions {
            assert!(!action_info.is_on_cooldown);
        }
    }

    #[test]
    fn test_get_active_cooldowns() {
        let area = Rect::new(0, 0, 20, 10);
        let display = CooldownDisplay::new(area);
        let cooldowns_ready = create_test_cooldowns();
        let cooldowns_with_feed = create_test_cooldowns_with_feed_cooldown();

        // No active cooldowns
        let active_ready = display.get_active_cooldowns(&cooldowns_ready);
        assert_eq!(active_ready.len(), 0);

        // One active cooldown
        let active_with_feed = display.get_active_cooldowns(&cooldowns_with_feed);
        assert_eq!(active_with_feed.len(), 1);
        assert_eq!(active_with_feed[0].action, PlayerAction::Feed);
        assert!(active_with_feed[0].is_on_cooldown);
    }

    #[test]
    fn test_format_remaining_time() {
        // Test various time values
        assert_eq!(CooldownDisplay::format_remaining_time(None), "Ready");
        assert_eq!(CooldownDisplay::format_remaining_time(Some(0)), "Ready");
        assert_eq!(CooldownDisplay::format_remaining_time(Some(-1)), "Ready");
        assert_eq!(CooldownDisplay::format_remaining_time(Some(1)), "1m");
        assert_eq!(CooldownDisplay::format_remaining_time(Some(5)), "5m");
        assert_eq!(CooldownDisplay::format_remaining_time(Some(60)), "60m");
    }

    #[test]
    fn test_get_cooldown_color() {
        // Test ready action (not on cooldown)
        let ready_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: false,
            remaining_minutes: Some(0),
            total_duration_minutes: 5,
        };
        assert_eq!(CooldownDisplay::get_cooldown_color(&ready_info), Color::Green);

        // Test high cooldown (>70% remaining)
        let high_cooldown_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: true,
            remaining_minutes: Some(4), // 4/5 = 80%
            total_duration_minutes: 5,
        };
        assert_eq!(CooldownDisplay::get_cooldown_color(&high_cooldown_info), Color::Red);

        // Test medium cooldown (30-70% remaining)
        let medium_cooldown_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: true,
            remaining_minutes: Some(2), // 2/5 = 40%
            total_duration_minutes: 5,
        };
        assert_eq!(CooldownDisplay::get_cooldown_color(&medium_cooldown_info), Color::Yellow);

        // Test low cooldown (<30% remaining)
        let low_cooldown_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: true,
            remaining_minutes: Some(1), // 1/5 = 20%
            total_duration_minutes: 5,
        };
        assert_eq!(CooldownDisplay::get_cooldown_color(&low_cooldown_info), Color::LightBlue);
    }

    #[test]
    fn test_create_progress_bar() {
        // Test ready action (full bar)
        let ready_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: false,
            remaining_minutes: Some(0),
            total_duration_minutes: 5,
        };
        let ready_bar = CooldownDisplay::create_progress_bar(&ready_info, 8);
        assert_eq!(ready_bar, "████████");

        // Test partial cooldown
        let partial_info = CooldownInfo {
            action: PlayerAction::Feed,
            is_on_cooldown: true,
            remaining_minutes: Some(2), // 2/5 = 40% remaining = 60% filled
            total_duration_minutes: 5,
        };
        let partial_bar = CooldownDisplay::create_progress_bar(&partial_info, 10);
        // 60% of 10 chars = 6 filled, 4 empty
        assert_eq!(partial_bar, "██████░░░░");
    }

    #[test]
    fn test_get_status_message() {
        let area = Rect::new(0, 0, 20, 10);
        let display = CooldownDisplay::new(area);

        // All ready
        let cooldowns_ready = create_test_cooldowns();
        let message_ready = display.get_status_message(&cooldowns_ready);
        assert_eq!(message_ready, "All actions ready!");

        // One cooldown
        let cooldowns_with_feed = create_test_cooldowns_with_feed_cooldown();
        let message_one = display.get_status_message(&cooldowns_with_feed);
        assert!(message_one.contains("Feed"));
        assert!(message_one.contains("ready in"));
    }

    // QA Task 76 Validation Tests
    // These tests verify that the cooldown display component meets the acceptance criteria

    #[test]
    fn test_task_76_qa_visual_countdown_timers_exist() {
        let area = Rect::new(0, 0, 30, 15);
        let display = CooldownDisplay::new(area);
        let _config = ActionCooldownConfig::default();

        // Verify the component can be created
        assert_eq!(display.get_area().width, 30);
        assert_eq!(display.get_area().height, 15);
        println!("✓ CooldownDisplay component created successfully");

        // Verify it has methods to show countdown timers
        let cooldowns = create_test_cooldowns();
        let info = display.get_cooldown_info(&cooldowns);
        assert_eq!(info.len(), 5); // All 5 actions
        println!("✓ Component can retrieve cooldown information for all actions");

        // Verify it can format time displays
        let time_formats = [
            (Some(0), "Ready"),
            (Some(1), "1m"),
            (Some(5), "5m"),
            (None, "Ready"),
        ];

        for (input, expected) in &time_formats {
            let formatted = CooldownDisplay::format_remaining_time(*input);
            assert_eq!(&formatted, expected);
        }
        println!("✓ Component can format remaining time as visual countdown");

        println!("TASK 76 QA: Visual countdown timers component implemented successfully");
    }

    #[test]
    fn test_task_76_qa_remaining_cooldown_time_display() {
        let area = Rect::new(0, 0, 40, 20);
        let display = CooldownDisplay::new(area);
        let mut cooldowns = create_test_cooldowns();

        // Test with no cooldowns active
        let ready_info = display.get_cooldown_info(&cooldowns);
        for info in &ready_info {
            assert!(!info.is_on_cooldown);
            let time_str = CooldownDisplay::format_remaining_time(info.remaining_minutes);
            assert_eq!(time_str, "Ready");
        }
        println!("✓ Shows 'Ready' for actions not on cooldown");

        // Test with active cooldowns
        cooldowns.update_cooldown(PlayerAction::Feed);
        cooldowns.update_cooldown(PlayerAction::Play);

        let active_info = display.get_cooldown_info(&cooldowns);
        let feed_info = active_info.iter().find(|i| i.action == PlayerAction::Feed).unwrap();
        let play_info = active_info.iter().find(|i| i.action == PlayerAction::Play).unwrap();

        assert!(feed_info.is_on_cooldown);
        assert!(play_info.is_on_cooldown);
        assert!(feed_info.remaining_minutes.unwrap_or(0) >= 0);
        assert!(play_info.remaining_minutes.unwrap_or(0) >= 0);
        println!("✓ Shows remaining time for actions on cooldown");

        println!("TASK 76 QA: Remaining cooldown time display working correctly");
    }

    #[test]
    fn test_task_76_qa_visual_indicators_and_colors() {
        let area = Rect::new(0, 0, 50, 25);
        let _display = CooldownDisplay::new(area);

        // Test color coding for different cooldown states
        let test_cases = [
            (false, Some(0), Color::Green),    // Ready
            (true, Some(4), Color::Red),       // High cooldown (4/5 = 80%)
            (true, Some(2), Color::Yellow),    // Medium cooldown (2/5 = 40%)
            (true, Some(1), Color::LightBlue), // Low cooldown (1/5 = 20%)
        ];

        for (is_on_cooldown, remaining, expected_color) in &test_cases {
            let info = CooldownInfo {
                action: PlayerAction::Feed,
                is_on_cooldown: *is_on_cooldown,
                remaining_minutes: *remaining,
                total_duration_minutes: 5,
            };

            let color = CooldownDisplay::get_cooldown_color(&info);
            assert_eq!(color, *expected_color);
        }
        println!("✓ Different colors for different cooldown states");

        // Test progress bar visual indicators
        let progress_tests = [
            (false, Some(0), 10, "██████████"), // Ready - full bar
            (true, Some(2), 10, "██████░░░░"),   // 60% progress
            (true, Some(4), 5, "█░░░░"),         // 1/5 = 20% progress (4 remaining out of 5 total = 1 elapsed)
        ];

        for (is_on_cooldown, remaining, width, expected) in &progress_tests {
            let info = CooldownInfo {
                action: PlayerAction::Feed,
                is_on_cooldown: *is_on_cooldown,
                remaining_minutes: *remaining,
                total_duration_minutes: 5,
            };

            let progress_bar = CooldownDisplay::create_progress_bar(&info, *width);
            assert_eq!(progress_bar, *expected);
        }
        println!("✓ Progress bar visual indicators working");

        println!("TASK 76 QA: Visual indicators and color coding implemented correctly");
    }
}