/// Statistics panel component for DigiPet TUI application
///
/// This module handles the rendering of pet statistics within a dedicated panel area,
/// providing clear labels for each stat (health, happiness, hunger, energy, cleanliness)
/// and proper visual presentation of the pet's current status.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};
use crate::pet::Pet;
use crate::evolution::{CareQuality, assess_care_quality};
use chrono::{DateTime, Utc};

/// Statistics panel component that displays all pet stats with labels
pub struct StatsPanel {
    /// The area allocated for statistics display
    area: Rect,
    /// Whether to show borders around the statistics panel
    show_borders: bool,
    /// Title for the statistics panel
    title: String,
    /// Whether to show stats as progress bars or text
    use_progress_bars: bool,
}

impl StatsPanel {
    /// Create a new statistics panel component
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the statistics panel within
    ///
    /// # Returns
    /// A new StatsPanel instance configured for the given area
    pub fn new(area: Rect) -> Self {
        Self {
            area,
            show_borders: true,
            title: "Pet Stats".to_string(),
            use_progress_bars: false,
        }
    }

    /// Create a statistics panel without borders
    ///
    /// # Arguments
    /// * `area` - The rectangular area to render the statistics panel within
    ///
    /// # Returns
    /// A new StatsPanel instance without borders
    #[allow(dead_code)]
    pub fn without_borders(area: Rect) -> Self {
        Self {
            area,
            show_borders: false,
            title: String::new(),
            use_progress_bars: false,
        }
    }

    /// Set a custom title for the statistics panel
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

    /// Enable progress bar display mode for statistics
    ///
    /// # Returns
    /// Self for method chaining
    #[allow(dead_code)]
    pub fn with_progress_bars(mut self) -> Self {
        self.use_progress_bars = true;
        self
    }

    /// Render the statistics panel component with all pet stats and labels
    ///
    /// This is the main rendering function that displays all pet statistics
    /// (health, happiness, hunger, energy, cleanliness) with clear labels.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    #[allow(dead_code)]
    pub fn render(&self, frame: &mut Frame, pet: &Pet) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            // Create bordered block and get inner area
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        if self.use_progress_bars {
            self.render_progress_bars(frame, pet, render_area);
        } else {
            self.render_text_stats(frame, pet, render_area);
        }
    }

    /// Render the statistics panel based on the specified display mode
    ///
    /// This method provides different visualization modes for the statistics panel:
    /// - Compact: Minimal stats display - only essential information
    /// - Standard: Standard stats display - all basic stats with labels
    /// - Detailed: Detailed stats display - stats with progress bars and additional info
    /// - Historical: Historical stats display - stats with trend indicators and history
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `mode` - The display mode to use for rendering
    /// * `trends` - Optional stat trends for historical mode
    pub fn render_with_mode(&self, frame: &mut Frame, pet: &Pet, mode: &crate::ui::display_manager::StatsDisplayMode, trends: Option<&crate::ui::display_manager::StatTrends>) {
        use crate::ui::display_manager::StatsDisplayMode;

        match mode {
            StatsDisplayMode::Compact => self.render_compact_stats(frame, pet),
            StatsDisplayMode::Standard => self.render(frame, pet),
            StatsDisplayMode::Detailed => self.render_detailed_stats(frame, pet),
            StatsDisplayMode::Historical => self.render_with_trends(frame, pet, trends),
            StatsDisplayMode::CareAssessment => self.render_with_care_assessment(frame, pet, true),
        }
    }

    /// Render the statistics panel with trend information
    ///
    /// This enhanced version displays current stats along with trend indicators
    /// based on historical stat changes.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `trends` - Stat trends over time for analysis
    pub fn render_with_trends(&self, frame: &mut Frame, pet: &Pet, trends: Option<&crate::ui::display_manager::StatTrends>) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            // Create bordered block and get inner area
            let block = Block::default()
                .borders(Borders::ALL)
                .title(self.title.as_str())
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        if self.use_progress_bars {
            self.render_progress_bars(frame, pet, render_area);
        } else {
            self.render_text_stats_with_trends(frame, pet, trends, render_area);
        }
    }

    /// Render statistics as text with labels
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `area` - The area to render within
    fn render_text_stats(&self, frame: &mut Frame, pet: &Pet, area: Rect) {
        let stats_text = self.format_stats_text(pet);

        let stats_paragraph = Paragraph::new(stats_text)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Left);

        frame.render_widget(stats_paragraph, area);
    }

    /// Render statistics as progress bars
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `area` - The area to render within
    fn render_progress_bars(&self, frame: &mut Frame, pet: &Pet, area: Rect) {
        // We need at least 5 lines for the 5 stats
        if area.height < 5 {
            self.render_text_stats(frame, pet, area);
            return;
        }

        let stats = [
            ("Health", pet.health, Color::Red),
            ("Happiness", pet.happiness, Color::Yellow),
            ("Hunger", pet.hunger, Color::Green),
            ("Energy", pet.energy, Color::Blue),
            ("Cleanliness", pet.cleanliness, Color::Magenta),
        ];

        for (i, (label, value, color)) in stats.iter().enumerate() {
            let y_offset = i as u16;
            if y_offset >= area.height {
                break;
            }

            let gauge_area = Rect {
                x: area.x,
                y: area.y + y_offset,
                width: area.width,
                height: 1,
            };

            let gauge = Gauge::default()
                .block(Block::default().title(format!("{}: {}", label, value)))
                .gauge_style(Style::default().fg(*color))
                .percent(*value as u16);

            frame.render_widget(gauge, gauge_area);
        }
    }

    /// Format pet statistics as text with labels
    ///
    /// # Arguments
    /// * `pet` - The pet whose statistics to format
    ///
    /// # Returns
    /// A Text object with formatted statistics
    pub fn format_stats_text<'a>(&self, pet: &Pet) -> Text<'a> {
        let mut lines = Vec::new();

        // Health stat with color coding
        let health_color = if pet.health == 0 {
            Color::Red
        } else if pet.health < 30 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Health: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.health), Style::default().fg(health_color).add_modifier(Modifier::BOLD)),
        ]));

        // Happiness stat
        let happiness_color = if pet.happiness < 20 {
            Color::Red
        } else if pet.happiness < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Happiness: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.happiness), Style::default().fg(happiness_color).add_modifier(Modifier::BOLD)),
        ]));

        // Hunger stat (lower is hungrier, so we invert the color logic)
        let hunger_color = if pet.hunger < 20 {
            Color::Red
        } else if pet.hunger < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Hunger: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.hunger), Style::default().fg(hunger_color).add_modifier(Modifier::BOLD)),
        ]));

        // Energy stat
        let energy_color = if pet.energy < 20 {
            Color::Red
        } else if pet.energy < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Energy: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.energy), Style::default().fg(energy_color).add_modifier(Modifier::BOLD)),
        ]));

        // Cleanliness stat
        let cleanliness_color = if pet.cleanliness < 20 {
            Color::Red
        } else if pet.cleanliness < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Cleanliness: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.cleanliness), Style::default().fg(cleanliness_color).add_modifier(Modifier::BOLD)),
        ]));

        Text::from(lines)
    }

    /// Render statistics as text with trend indicators
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `trends` - Optional trend data for displaying changes
    /// * `area` - The area to render within
    fn render_text_stats_with_trends(&self, frame: &mut Frame, pet: &Pet, trends: Option<&crate::ui::display_manager::StatTrends>, area: Rect) {
        let stats_text = self.format_stats_text_with_trends(pet, trends);

        let stats_paragraph = Paragraph::new(stats_text)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Left);

        frame.render_widget(stats_paragraph, area);
    }

    /// Format pet statistics as text with trend indicators
    ///
    /// # Arguments
    /// * `pet` - The pet whose statistics to format
    /// * `trends` - Optional trend data for displaying changes
    ///
    /// # Returns
    /// A Text object with formatted statistics including trend indicators
    pub fn format_stats_text_with_trends<'a>(&self, pet: &Pet, trends: Option<&crate::ui::display_manager::StatTrends>) -> Text<'a> {
        let mut lines = Vec::new();

        // Health stat with color coding and trend
        let health_color = if pet.health == 0 {
            Color::Red
        } else if pet.health < 30 {
            Color::Yellow
        } else {
            Color::Green
        };

        let health_trend = trends.map(|t| self.format_trend_indicator(t.health_change)).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("Health: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.health), Style::default().fg(health_color).add_modifier(Modifier::BOLD)),
            Span::styled(health_trend, Style::default().fg(self.get_trend_color(trends.map(|t| t.health_change).unwrap_or(0)))),
        ]));

        // Happiness stat with trend
        let happiness_color = if pet.happiness < 20 {
            Color::Red
        } else if pet.happiness < 50 {
            Color::Yellow
        } else {
            Color::Green
        };

        let happiness_trend = trends.map(|t| self.format_trend_indicator(t.happiness_change)).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("Happiness: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.happiness), Style::default().fg(happiness_color).add_modifier(Modifier::BOLD)),
            Span::styled(happiness_trend, Style::default().fg(self.get_trend_color(trends.map(|t| t.happiness_change).unwrap_or(0)))),
        ]));

        // Hunger stat with trend (lower is hungrier, so we invert the color logic)
        let hunger_color = if pet.hunger < 20 {
            Color::Red
        } else if pet.hunger < 50 {
            Color::Yellow
        } else {
            Color::Green
        };

        let hunger_trend = trends.map(|t| self.format_trend_indicator(t.hunger_change)).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("Hunger: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.hunger), Style::default().fg(hunger_color).add_modifier(Modifier::BOLD)),
            Span::styled(hunger_trend, Style::default().fg(self.get_trend_color(trends.map(|t| t.hunger_change).unwrap_or(0)))),
        ]));

        // Energy stat with trend
        let energy_color = if pet.energy < 20 {
            Color::Red
        } else if pet.energy < 50 {
            Color::Yellow
        } else {
            Color::Green
        };

        let energy_trend = trends.map(|t| self.format_trend_indicator(t.energy_change)).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("Energy: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.energy), Style::default().fg(energy_color).add_modifier(Modifier::BOLD)),
            Span::styled(energy_trend, Style::default().fg(self.get_trend_color(trends.map(|t| t.energy_change).unwrap_or(0)))),
        ]));

        // Cleanliness stat with trend
        let cleanliness_color = if pet.cleanliness < 20 {
            Color::Red
        } else if pet.cleanliness < 50 {
            Color::Yellow
        } else {
            Color::Green
        };

        let cleanliness_trend = trends.map(|t| self.format_trend_indicator(t.cleanliness_change)).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("Cleanliness: ", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.cleanliness), Style::default().fg(cleanliness_color).add_modifier(Modifier::BOLD)),
            Span::styled(cleanliness_trend, Style::default().fg(self.get_trend_color(trends.map(|t| t.cleanliness_change).unwrap_or(0)))),
        ]));

        Text::from(lines)
    }

    /// Format a trend indicator based on the change value
    ///
    /// # Arguments
    /// * `change` - The stat change value (positive or negative)
    ///
    /// # Returns
    /// A string representing the trend (arrows and magnitude)
    fn format_trend_indicator(&self, change: i16) -> String {
        match change {
            c if c > 5 => format!(" ↑↑ +{}", c),
            c if c > 0 => format!(" ↑ +{}", c),
            0 => " →".to_string(),
            c if c < -5 => format!(" ↓↓ {}", c),
            c if c < 0 => format!(" ↓ {}", c),
            _ => "".to_string(),
        }
    }

    /// Get color for trend indicator based on change direction
    ///
    /// # Arguments
    /// * `change` - The stat change value (positive or negative)
    ///
    /// # Returns
    /// Color for the trend indicator
    fn get_trend_color(&self, change: i16) -> Color {
        match change {
            c if c > 0 => Color::Green,
            0 => Color::Gray,
            _ => Color::Red,
        }
    }

    /// Render statistics in compact mode - only essential information
    ///
    /// This shows only the most critical stats in a minimal format,
    /// suitable for small screen areas or when space is limited.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    fn render_compact_stats(&self, frame: &mut Frame, pet: &Pet) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Stats")
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Create compact text with only the most essential stats
        let mut lines = Vec::new();

        // Health (most critical)
        let health_color = if pet.health == 0 {
            Color::Red
        } else if pet.health < 30 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("H:", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.health), Style::default().fg(health_color).add_modifier(Modifier::BOLD)),
        ]));

        // Energy (second most critical)
        let energy_color = if pet.energy < 20 {
            Color::Red
        } else if pet.energy < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("E:", Style::default().fg(Color::White)),
            Span::styled(format!("{:3}", pet.energy), Style::default().fg(energy_color).add_modifier(Modifier::BOLD)),
        ]));

        // Hunger (inverted logic - lower is hungrier)
        let hunger_color = if pet.hunger < 20 {
            Color::Red
        } else if pet.hunger < 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("F:", Style::default().fg(Color::White)), // F for Food
            Span::styled(format!("{:3}", pet.hunger), Style::default().fg(hunger_color).add_modifier(Modifier::BOLD)),
        ]));

        let stats_text = Text::from(lines);
        let stats_paragraph = Paragraph::new(stats_text)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Left);

        frame.render_widget(stats_paragraph, render_area);
    }

    /// Render statistics in detailed mode with progress bars and additional information
    ///
    /// This shows all stats as progress bars with detailed information,
    /// providing a comprehensive view of the pet's condition.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    fn render_detailed_stats(&self, frame: &mut Frame, pet: &Pet) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Detailed Stats")
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        // Use progress bars for detailed view
        self.render_progress_bars(frame, pet, render_area);
    }

    /// Get all pet statistics as a formatted summary
    ///
    /// # Arguments
    /// * `pet` - The pet whose statistics to summarize
    ///
    /// # Returns
    /// A string with all statistics formatted for display
    #[allow(dead_code)]
    pub fn get_stats_summary(&self, pet: &Pet) -> String {
        format!(
            "Health: {} | Happiness: {} | Hunger: {} | Energy: {} | Cleanliness: {}",
            pet.health, pet.happiness, pet.hunger, pet.energy, pet.cleanliness
        )
    }

    /// Check if the statistics panel can properly display all stats
    ///
    /// This verifies that the panel area has sufficient space to render
    /// all five pet statistics with proper labels.
    ///
    /// # Returns
    /// true if the area can display all statistics, false otherwise
    #[allow(dead_code)]
    pub fn can_display_all_stats(&self) -> bool {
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

        // Need at least 5 lines for all stats and reasonable width for labels
        effective_height >= 5 && effective_width >= 15
    }

    /// Update the display area for this statistics panel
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
    /// Get predictive stat analysis with early warnings for stats becoming critical within 2 hours
    ///
    /// This method calculates which stats will become critical (≤20) within the next 2 hours
    /// based on the current stat decay rates.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for predictive warnings
    ///
    /// # Returns
    /// A StatPrediction struct containing predictions and warnings
    pub fn get_stat_predictions(&self, pet: &Pet) -> StatPrediction {
        StatPrediction::analyze(pet, 2.0) // 2 hours prediction window
    }

    /// Check if any stats will become critical within the specified hours
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze
    /// * `hours` - Hours to look ahead (default: 2.0)
    ///
    /// # Returns
    /// True if any stats will become critical within the time window
    #[allow(dead_code)]
    pub fn has_critical_predictions(&self, pet: &Pet, hours: f64) -> bool {
        let prediction = StatPrediction::analyze(pet, hours);
        !prediction.warnings.is_empty()
    }

    /// Get early warning messages for display
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for warnings
    ///
    /// # Returns
    /// Vector of warning messages for display in the UI
    #[allow(dead_code)]
    pub fn get_early_warnings(&self, pet: &Pet) -> Vec<String> {
        let prediction = self.get_stat_predictions(pet);
        prediction.warnings.into_iter().map(|w| w.message).collect()
    }

    /// Get care quality assessment for the pet
    ///
    /// This provides comprehensive care evaluation including quality level,
    /// numerical score, improvement areas, and recommendations.
    ///
    /// # Arguments
    /// * `pet` - The pet to assess for care quality
    ///
    /// # Returns
    /// CareQualityAssessment with complete evaluation
    pub fn get_care_quality_assessment(&self, pet: &Pet) -> CareQualityAssessment {
        CareQualityAssessment::assess(pet)
    }

    /// Render statistics panel with care quality assessment information
    ///
    /// This enhanced rendering mode includes care quality score, improvement areas,
    /// and recommendations alongside the regular stats display.
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `show_assessment` - Whether to include care quality assessment
    pub fn render_with_care_assessment(&self, frame: &mut Frame, pet: &Pet, show_assessment: bool) {
        // Calculate the rendering area (account for borders if enabled)
        let render_area = if self.show_borders {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Pet Stats & Care Assessment")
                .style(Style::default().fg(Color::Cyan));

            let inner_area = block.inner(self.area);
            frame.render_widget(block, self.area);
            inner_area
        } else {
            self.area
        };

        if show_assessment {
            self.render_stats_with_care_quality(frame, pet, render_area);
        } else {
            self.render_text_stats(frame, pet, render_area);
        }
    }

    /// Render statistics with integrated care quality assessment
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    /// * `pet` - The pet whose statistics to display
    /// * `area` - The area to render within
    fn render_stats_with_care_quality(&self, frame: &mut Frame, pet: &Pet, area: Rect) {
        let assessment = self.get_care_quality_assessment(pet);
        let mut lines = Vec::new();

        // Add care quality header
        lines.push(Line::from(vec![
            Span::styled("Care Quality: ", Style::default().fg(Color::White)),
            Span::styled(
                assessment.get_care_quality_display(),
                Style::default()
                    .fg(assessment.get_care_quality_color())
                    .add_modifier(Modifier::BOLD)
            ),
        ]));

        // Add a separator line if we have space
        if area.height > 7 {
            lines.push(Line::from("─".repeat(area.width.saturating_sub(2).max(10) as usize)));
        }

        // Add regular stats
        let stats_text = self.format_stats_text(pet);
        lines.extend(stats_text.lines);

        // Add care assessment info if we have space
        if area.height > 10 && !assessment.areas_for_improvement.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("Areas for Improvement:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]));

            // Show up to 2 improvement areas to avoid crowding
            for area_text in assessment.areas_for_improvement.iter().take(2) {
                if lines.len() as u16 >= area.height {
                    break;
                }
                lines.push(Line::from(vec![
                    Span::styled("• ", Style::default().fg(Color::Yellow)),
                    Span::styled(area_text.clone(), Style::default().fg(Color::White)),
                ]));
            }
        }

        // Add top recommendation if we have space
        if area.height > 15 && !assessment.recommendations.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("💡 ", Style::default().fg(Color::Cyan)),
                Span::styled(
                    assessment.recommendations[0].clone(),
                    Style::default().fg(Color::Cyan)
                ),
            ]));
        }

        let stats_text = Text::from(lines);
        let stats_paragraph = Paragraph::new(stats_text)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Left);

        frame.render_widget(stats_paragraph, area);
    }
}

/// Represents a prediction for a single stat becoming critical
#[derive(Debug, Clone, PartialEq)]
pub struct StatWarning {
    /// The stat that will become critical
    pub stat_name: String,
    /// Current value of the stat
    pub current_value: u8,
    /// Predicted value after decay
    pub predicted_value: u8,
    /// Hours until the stat becomes critical
    pub hours_until_critical: f64,
    /// Warning message for display
    pub message: String,
}

/// Comprehensive predictive analysis results for all pet stats
#[derive(Debug, Clone)]
pub struct StatPrediction {
    /// List of warnings for stats that will become critical
    pub warnings: Vec<StatWarning>,
    /// Prediction time window in hours
    #[allow(dead_code)]
    pub prediction_window: f64,
    /// Timestamp when the prediction was made
    #[allow(dead_code)]
    pub predicted_at: DateTime<Utc>,
}

impl StatPrediction {
    /// Analyze pet stats and predict which will become critical within the time window
    ///
    /// Uses the same decay rates as Pet::decay_stats():
    /// - Happiness: -2 per hour
    /// - Health: -1 per hour
    /// - Hunger: -3 per hour
    /// - Energy: -1.5 per hour
    /// - Cleanliness: -2.5 per hour
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze
    /// * `hours` - Hours to look ahead for predictions
    ///
    /// # Returns
    /// StatPrediction with warnings for stats that will become critical
    pub fn analyze(pet: &Pet, hours: f64) -> Self {
        let mut warnings = Vec::new();

        // Define decay rates (same as Pet::decay_stats)
        let decay_rates = [
            ("Happiness", pet.happiness, 2.0),
            ("Health", pet.health, 1.0),
            ("Hunger", pet.hunger, 3.0),
            ("Energy", pet.energy, 1.5),
            ("Cleanliness", pet.cleanliness, 2.5),
        ];

        for (stat_name, current_value, hourly_decay_rate) in decay_rates {
            // Calculate predicted value after decay
            let total_decay = (hourly_decay_rate * hours).floor() as i16;
            let predicted_value = (current_value as i16 - total_decay).max(0) as u8;

            // Check if stat will become critical (≤20)
            if predicted_value <= 20 && current_value > 20 {
                // Calculate when exactly it becomes critical
                let decay_to_critical = (current_value as i16 - 20).max(0) as f64;
                let hours_until_critical = decay_to_critical / hourly_decay_rate;

                let message = format!(
                    "⚠ {} will be critical in {:.1} hours (dropping to {})",
                    stat_name, hours_until_critical, predicted_value
                );

                warnings.push(StatWarning {
                    stat_name: stat_name.to_string(),
                    current_value,
                    predicted_value,
                    hours_until_critical,
                    message,
                });
            } else if current_value <= 20 {
                // Already critical
                let message = format!(
                    "🚨 {} is already critical! ({})",
                    stat_name, current_value
                );

                warnings.push(StatWarning {
                    stat_name: stat_name.to_string(),
                    current_value,
                    predicted_value: current_value,
                    hours_until_critical: 0.0,
                    message,
                });
            }
        }

        // Sort warnings by urgency (soonest first)
        warnings.sort_by(|a, b| a.hours_until_critical.partial_cmp(&b.hours_until_critical).unwrap());

        Self {
            warnings,
            prediction_window: hours,
            predicted_at: Utc::now(),
        }
    }

    /// Check if there are any critical warnings
    #[allow(dead_code)]
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// Get the most urgent warning (soonest to become critical)
    #[allow(dead_code)]
    pub fn get_most_urgent(&self) -> Option<&StatWarning> {
        self.warnings.first()
    }

    /// Get count of warnings by urgency level
    #[allow(dead_code)]
    pub fn get_urgency_counts(&self) -> (usize, usize, usize) {
        let immediate = self.warnings.iter().filter(|w| w.hours_until_critical <= 0.5).count();
        let soon = self.warnings.iter().filter(|w| w.hours_until_critical > 0.5 && w.hours_until_critical <= 1.0).count();
        let later = self.warnings.iter().filter(|w| w.hours_until_critical > 1.0).count();
        (immediate, soon, later)
    }
}

/// Comprehensive care quality assessment for pet care evaluation
#[derive(Debug, Clone, PartialEq)]
pub struct CareQualityAssessment {
    /// Overall care quality level (Excellent, Good, Average, Poor)
    pub care_quality: CareQuality,
    /// Numerical care score (0-100) for precise evaluation
    pub care_score: u8,
    /// Areas where the pet needs improvement
    pub areas_for_improvement: Vec<String>,
    /// Specific recommendations for better care
    pub recommendations: Vec<String>,
    /// Timestamp when assessment was performed
    pub assessed_at: DateTime<Utc>,
}

impl CareQualityAssessment {
    /// Perform comprehensive care quality assessment for a pet
    ///
    /// This analyzes all pet statistics to provide:
    /// - Overall care quality level and numerical score
    /// - Specific areas needing improvement
    /// - Actionable recommendations for better care
    ///
    /// # Arguments
    /// * `pet` - The pet to assess for care quality
    ///
    /// # Returns
    /// A CareQualityAssessment with complete evaluation
    pub fn assess(pet: &Pet) -> Self {
        let care_quality = assess_care_quality(pet);
        let care_score = Self::calculate_care_score(pet);
        let areas_for_improvement = Self::identify_improvement_areas(pet);
        let recommendations = Self::generate_recommendations(pet, &care_quality);

        Self {
            care_quality,
            care_score,
            areas_for_improvement,
            recommendations,
            assessed_at: Utc::now(),
        }
    }

    /// Calculate a numerical care score (0-100) based on all pet stats
    ///
    /// The score provides a more precise evaluation than the categorical
    /// CareQuality levels, useful for detailed analysis and trends.
    ///
    /// # Arguments
    /// * `pet` - The pet to calculate score for
    ///
    /// # Returns
    /// Care score from 0 (worst possible care) to 100 (perfect care)
    fn calculate_care_score(pet: &Pet) -> u8 {
        // Handle dead pets
        if pet.calculate_state() == crate::pet::PetState::Dead {
            return 0;
        }

        // Calculate weighted average of all stats
        // All stats have equal weight in the overall care score
        let total_stats = pet.health as u16 +
                         pet.happiness as u16 +
                         pet.hunger as u16 +
                         pet.energy as u16 +
                         pet.cleanliness as u16;

        let average_stat = total_stats / 5;
        average_stat as u8
    }

    /// Identify specific areas where the pet's care could be improved
    ///
    /// This looks at individual stats and identifies which ones are below
    /// acceptable thresholds, providing targeted feedback.
    ///
    /// # Arguments
    /// * `pet` - The pet to analyze for improvement areas
    ///
    /// # Returns
    /// Vector of improvement area descriptions
    fn identify_improvement_areas(pet: &Pet) -> Vec<String> {
        let mut areas = Vec::new();

        // Check each stat against improvement thresholds
        if pet.health < 30 {
            areas.push("Health is critically low".to_string());
        } else if pet.health < 50 {
            areas.push("Health could be better".to_string());
        }

        if pet.happiness < 30 {
            areas.push("Happiness is critically low".to_string());
        } else if pet.happiness < 50 {
            areas.push("Happiness needs attention".to_string());
        }

        if pet.hunger < 30 {
            areas.push("Pet is very hungry".to_string());
        } else if pet.hunger < 50 {
            areas.push("Pet could use more food".to_string());
        }

        if pet.energy < 30 {
            areas.push("Energy is critically low".to_string());
        } else if pet.energy < 50 {
            areas.push("Energy levels need boosting".to_string());
        }

        if pet.cleanliness < 30 {
            areas.push("Cleanliness is critically low".to_string());
        } else if pet.cleanliness < 50 {
            areas.push("Pet needs cleaning".to_string());
        }

        // If no specific issues, check for excellence opportunities
        if areas.is_empty() {
            let excellent_stats = [pet.health, pet.happiness, pet.hunger, pet.energy, pet.cleanliness]
                .iter()
                .filter(|&&stat| stat > 75)
                .count();

            if excellent_stats < 5 {
                areas.push("Consider maintaining all stats above 75 for excellent care".to_string());
            }
        }

        areas
    }

    /// Generate specific recommendations for improving pet care
    ///
    /// Based on the current care quality and specific stat levels, this
    /// provides actionable advice for the player.
    ///
    /// # Arguments
    /// * `pet` - The pet to generate recommendations for
    /// * `care_quality` - Current care quality assessment
    ///
    /// # Returns
    /// Vector of specific care recommendations
    fn generate_recommendations(pet: &Pet, care_quality: &CareQuality) -> Vec<String> {
        let mut recommendations = Vec::new();

        // General recommendations based on care quality level
        match care_quality {
            CareQuality::Excellent => {
                recommendations.push("Great work! Keep maintaining all stats above 75".to_string());
                recommendations.push("Your pet is thriving with excellent care".to_string());
            }
            CareQuality::Good => {
                recommendations.push("Good care! Try to get all stats above 75 for excellence".to_string());
            }
            CareQuality::Average => {
                recommendations.push("Focus on getting more stats above 50".to_string());
                recommendations.push("Regular care actions will improve your pet's condition".to_string());
            }
            CareQuality::Poor => {
                recommendations.push("Immediate attention needed! Focus on critical stats first".to_string());
                recommendations.push("Use Feed, Play, Train, Clean, and Sleep actions regularly".to_string());
            }
        }

        // Specific action recommendations based on lowest stats
        let stats_with_names = [
            (pet.health, "Health", "Train your pet to improve health"),
            (pet.happiness, "Happiness", "Play with your pet to boost happiness"),
            (pet.hunger, "Hunger", "Feed your pet when hungry (hunger < 50)"),
            (pet.energy, "Energy", "Let your pet sleep to restore energy"),
            (pet.cleanliness, "Cleanliness", "Clean your pet regularly"),
        ];

        // Find the lowest stat for priority recommendation
        if let Some((_, _, action)) = stats_with_names.iter().min_by_key(|(stat, _, _)| *stat) {
            recommendations.push(format!("Priority action: {}", action));
        }

        // Add timing recommendations
        if pet.energy < 20 {
            recommendations.push("Consider putting your pet to sleep soon".to_string());
        }
        if pet.hunger < 30 {
            recommendations.push("Feeding is urgently needed".to_string());
        }

        recommendations
    }

    /// Get a formatted summary of the care assessment
    ///
    /// # Returns
    /// String summary suitable for display in the UI
    #[allow(dead_code)]
    pub fn get_summary(&self) -> String {
        format!(
            "Care Quality: {:?} (Score: {})\n{} improvement areas, {} recommendations",
            self.care_quality,
            self.care_score,
            self.areas_for_improvement.len(),
            self.recommendations.len()
        )
    }

    /// Check if the pet needs immediate attention
    ///
    /// # Returns
    /// True if care quality is poor or score is below 30
    #[allow(dead_code)]
    pub fn needs_immediate_attention(&self) -> bool {
        self.care_quality == CareQuality::Poor || self.care_score < 30
    }

    /// Get color for displaying care quality in UI
    ///
    /// # Returns
    /// Color appropriate for the care quality level
    pub fn get_care_quality_color(&self) -> Color {
        match self.care_quality {
            CareQuality::Excellent => Color::Green,
            CareQuality::Good => Color::Yellow,
            CareQuality::Average => Color::Cyan,
            CareQuality::Poor => Color::Red,
        }
    }

    /// Get care quality description with score
    ///
    /// # Returns
    /// Formatted string for UI display
    pub fn get_care_quality_display(&self) -> String {
        format!("{:?} ({}%)", self.care_quality, self.care_score)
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

    fn create_test_pet_with_stats(health: u8, happiness: u8, hunger: u8, energy: u8, cleanliness: u8) -> Pet {
        let mut pet = Pet::new();
        pet.health = health;
        pet.happiness = happiness;
        pet.hunger = hunger;
        pet.energy = energy;
        pet.cleanliness = cleanliness;
        pet
    }

    #[test]
    fn test_stats_panel_creation() {
        let area = Rect::new(0, 0, 20, 10);
        let panel = StatsPanel::new(area);

        assert_eq!(panel.area, area);
        assert_eq!(panel.show_borders, true);
        assert_eq!(panel.title, "Pet Stats");
        assert_eq!(panel.use_progress_bars, false);
    }

    #[test]
    fn test_stats_panel_without_borders() {
        let area = Rect::new(0, 0, 20, 10);
        let panel = StatsPanel::without_borders(area);

        assert_eq!(panel.show_borders, false);
        assert_eq!(panel.title, "");
    }

    #[test]
    fn test_stats_panel_with_custom_title() {
        let area = Rect::new(0, 0, 20, 10);
        let panel = StatsPanel::new(area).with_title("My Pet's Stats");

        assert_eq!(panel.title, "My Pet's Stats");
    }

    #[test]
    fn test_stats_panel_with_progress_bars() {
        let area = Rect::new(0, 0, 20, 10);
        let panel = StatsPanel::new(area).with_progress_bars();

        assert_eq!(panel.use_progress_bars, true);
    }

    #[test]
    fn test_format_stats_text() {
        let area = Rect::new(0, 0, 25, 10);
        let panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(75, 60, 40, 80, 30);

        let formatted_text = panel.format_stats_text(&pet);
        let lines = formatted_text.lines;

        // Should have exactly 5 lines for the 5 stats
        assert_eq!(lines.len(), 5, "Should have 5 lines for all pet stats");

        // Each line should have content (not empty)
        for (i, line) in lines.iter().enumerate() {
            assert!(!line.spans.is_empty(), "Line {} should have content", i);
        }

        // Convert lines to strings for verification
        let line_strings: Vec<String> = lines.iter()
            .map(|line| format!("{:?}", line))
            .collect();
        let text_content = line_strings.join(" ");
        assert!(text_content.contains("Health"), "Should contain Health label");
        assert!(text_content.contains("Happiness"), "Should contain Happiness label");
        assert!(text_content.contains("Hunger"), "Should contain Hunger label");
        assert!(text_content.contains("Energy"), "Should contain Energy label");
        assert!(text_content.contains("Cleanliness"), "Should contain Cleanliness label");
    }

    #[test]
    fn test_get_stats_summary() {
        let area = Rect::new(0, 0, 20, 10);
        let panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(90, 85, 70, 60, 50);

        let summary = panel.get_stats_summary(&pet);

        assert!(summary.contains("Health: 90"), "Summary should contain health value");
        assert!(summary.contains("Happiness: 85"), "Summary should contain happiness value");
        assert!(summary.contains("Hunger: 70"), "Summary should contain hunger value");
        assert!(summary.contains("Energy: 60"), "Summary should contain energy value");
        assert!(summary.contains("Cleanliness: 50"), "Summary should contain cleanliness value");
    }

    #[test]
    fn test_can_display_all_stats() {
        // Test with adequate space
        let large_area = Rect::new(0, 0, 30, 10);
        let panel = StatsPanel::new(large_area);
        assert!(panel.can_display_all_stats(), "Large area should be able to display all stats");

        // Test with minimal space that should work
        let min_area = Rect::new(0, 0, 17, 7); // 15+2 for borders, 5+2 for borders
        let min_panel = StatsPanel::new(min_area);
        assert!(min_panel.can_display_all_stats(), "Minimal area should be able to display all stats");

        // Test with insufficient height
        let thin_area = Rect::new(0, 0, 25, 4);
        let thin_panel = StatsPanel::new(thin_area);
        assert!(!thin_panel.can_display_all_stats(), "Thin area should not be able to display all stats");

        // Test with insufficient width
        let narrow_area = Rect::new(0, 0, 10, 10);
        let narrow_panel = StatsPanel::new(narrow_area);
        assert!(!narrow_panel.can_display_all_stats(), "Narrow area should not be able to display all stats");
    }

    #[test]
    fn test_can_display_all_stats_without_borders() {
        // Test without borders should need less space
        let area = Rect::new(0, 0, 15, 5); // Exact minimum
        let panel = StatsPanel::without_borders(area);
        assert!(panel.can_display_all_stats(), "Borderless panel should work with minimal space");
    }

    #[test]
    fn test_update_area() {
        let initial_area = Rect::new(0, 0, 20, 10);
        let mut panel = StatsPanel::new(initial_area);

        let new_area = Rect::new(5, 5, 25, 15);
        panel.update_area(new_area);

        assert_eq!(panel.get_area(), new_area);
    }

    #[test]
    fn test_get_content_area() {
        let area = Rect::new(10, 5, 20, 10);

        // Test with borders
        let panel_with_borders = StatsPanel::new(area);
        let content_area = panel_with_borders.get_content_area();
        assert_eq!(content_area.x, 11);
        assert_eq!(content_area.y, 6);
        assert_eq!(content_area.width, 18);
        assert_eq!(content_area.height, 8);

        // Test without borders
        let panel_without_borders = StatsPanel::without_borders(area);
        let content_area_no_border = panel_without_borders.get_content_area();
        assert_eq!(content_area_no_border, area);
    }

    // QA Tests for Task 58 Acceptance Criteria
    #[test]
    fn test_task_58_acceptance_criteria_panel_showing_all_pet_stats_with_labels() {
        // **Task 58 Acceptance Criteria Test**
        // Test: "Panel showing all pet stats (health, happiness, hunger, energy, cleanliness) with labels"

        let area = Rect::new(0, 0, 30, 15);
        let panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(100, 80, 60, 40, 20);

        // Verify panel can display all required stats
        assert!(panel.can_display_all_stats(),
                "Panel should be capable of displaying all pet stats");

        // Test that formatted text contains all required stats with labels
        let formatted_text = panel.format_stats_text(&pet);
        let text_content = format!("{:?}", formatted_text);

        // Verify all five required stats are present with labels
        assert!(text_content.contains("Health"),
                "Panel should show Health stat with label");
        assert!(text_content.contains("Happiness"),
                "Panel should show Happiness stat with label");
        assert!(text_content.contains("Hunger"),
                "Panel should show Hunger stat with label");
        assert!(text_content.contains("Energy"),
                "Panel should show Energy stat with label");
        assert!(text_content.contains("Cleanliness"),
                "Panel should show Cleanliness stat with label");

        // Verify actual stat values are displayed
        assert!(text_content.contains("100"), "Should display health value");
        assert!(text_content.contains("80"), "Should display happiness value");
        assert!(text_content.contains("60"), "Should display hunger value");
        assert!(text_content.contains("40"), "Should display energy value");
        assert!(text_content.contains("20"), "Should display cleanliness value");

        // Verify we have exactly 5 lines (one for each stat)
        assert_eq!(formatted_text.lines.len(), 5,
                   "Panel should display exactly 5 stats");
    }

    #[test]
    fn test_task_58_acceptance_criteria_stats_summary_functionality() {
        // **Task 58 Acceptance Criteria Test**
        // Test: Additional verification that summary includes all stats with labels

        let area = Rect::new(0, 0, 25, 10);
        let panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(95, 75, 55, 35, 15);

        let summary = panel.get_stats_summary(&pet);

        // Verify all required stats are in summary with labels
        assert!(summary.contains("Health: 95"),
                "Summary should contain Health stat with label and value");
        assert!(summary.contains("Happiness: 75"),
                "Summary should contain Happiness stat with label and value");
        assert!(summary.contains("Hunger: 55"),
                "Summary should contain Hunger stat with label and value");
        assert!(summary.contains("Energy: 35"),
                "Summary should contain Energy stat with label and value");
        assert!(summary.contains("Cleanliness: 15"),
                "Summary should contain Cleanliness stat with label and value");
    }

    #[test]
    fn test_task_58_acceptance_criteria_boundary_cases_for_stats_display() {
        // **Task 58 Acceptance Criteria Test**
        // Test: Boundary conditions for stats display

        let area = Rect::new(0, 0, 20, 8);
        let panel = StatsPanel::new(area);

        // Test with edge case stat values
        let edge_cases = vec![
            (0, 0, 0, 0, 0),       // All minimum
            (100, 100, 100, 100, 100), // All maximum
            (50, 25, 75, 10, 90),  // Mixed values
        ];

        for (h, hap, hun, e, c) in edge_cases {
            let pet = create_test_pet_with_stats(h, hap, hun, e, c);
            let formatted_text = panel.format_stats_text(&pet);

            // Should always have 5 lines regardless of values
            assert_eq!(formatted_text.lines.len(), 5,
                       "Should always display all 5 stats for values ({}, {}, {}, {}, {})",
                       h, hap, hun, e, c);

            // Each line should have content
            for (i, line) in formatted_text.lines.iter().enumerate() {
                assert!(!line.spans.is_empty(),
                        "Line {} should have content for values ({}, {}, {}, {}, {})",
                        i, h, hap, hun, e, c);
            }
        }
    }

    #[test]
    fn test_task_58_acceptance_criteria_complete_stats_panel_functionality() {
        // **Task 58 Comprehensive Test**
        // Verify the complete stats_panel.rs module functionality

        let area = Rect::new(0, 0, 35, 12);
        let pet = create_test_pet_with_stats(88, 72, 64, 56, 48);

        // Test different panel configurations
        let standard_panel = StatsPanel::new(area);
        let borderless_panel = StatsPanel::without_borders(area);
        let titled_panel = StatsPanel::new(area).with_title("Status Dashboard");
        let progress_panel = StatsPanel::new(area).with_progress_bars();

        let panels = vec![
            ("standard", standard_panel),
            ("borderless", borderless_panel),
            ("titled", titled_panel),
            ("progress", progress_panel),
        ];

        for (panel_type, panel) in panels {
            // All panels should be able to display stats
            assert!(panel.can_display_all_stats(),
                    "{} panel should be able to display all stats", panel_type);

            // All panels should provide correct area information
            assert_eq!(panel.get_area(), area,
                      "{} panel should maintain correct area", panel_type);

            // All panels should produce valid stats summary
            let summary = panel.get_stats_summary(&pet);
            assert!(summary.contains("Health: 88"),
                    "{} panel summary should contain correct health", panel_type);
            assert!(summary.contains("Happiness: 72"),
                    "{} panel summary should contain correct happiness", panel_type);
            assert!(summary.contains("Hunger: 64"),
                    "{} panel summary should contain correct hunger", panel_type);
            assert!(summary.contains("Energy: 56"),
                    "{} panel summary should contain correct energy", panel_type);
            assert!(summary.contains("Cleanliness: 48"),
                    "{} panel summary should contain correct cleanliness", panel_type);

            // Content area should be reasonable
            let content_area = panel.get_content_area();
            assert!(content_area.width > 0 && content_area.height > 0,
                    "{} panel should provide valid content area", panel_type);
        }
    }

    #[test]
    fn test_task_58_stats_panel_module_integration() {
        // **Task 58 Integration Test**
        // Verify stats panel integrates properly with Pet struct

        let area = Rect::new(0, 0, 25, 10);
        let mut panel = StatsPanel::new(area);

        // Test with a real pet instance
        let mut pet = create_test_pet();

        // Modify pet stats to known values
        pet.health = 85;
        pet.happiness = 70;
        pet.hunger = 55;
        pet.energy = 40;
        pet.cleanliness = 25;

        // Verify panel correctly reads and displays all stats
        let _formatted = panel.format_stats_text(&pet);
        let summary = panel.get_stats_summary(&pet);

        // Check that all stats are correctly read from pet
        assert!(summary.contains("Health: 85"), "Should read health from pet");
        assert!(summary.contains("Happiness: 70"), "Should read happiness from pet");
        assert!(summary.contains("Hunger: 55"), "Should read hunger from pet");
        assert!(summary.contains("Energy: 40"), "Should read energy from pet");
        assert!(summary.contains("Cleanliness: 25"), "Should read cleanliness from pet");

        // Test area update functionality
        let new_area = Rect::new(10, 10, 30, 15);
        panel.update_area(new_area);
        assert_eq!(panel.get_area(), new_area, "Should update area correctly");

        // Should still function after area update
        assert!(panel.can_display_all_stats(), "Should still work after area update");
    }

    // Tests for CareQualityAssessment system (Task 29)
    #[test]
    fn test_care_quality_assessment_excellent_care() {
        let pet = create_test_pet_with_stats(90, 85, 80, 95, 88);
        let assessment = CareQualityAssessment::assess(&pet);

        assert_eq!(assessment.care_quality, CareQuality::Excellent);
        assert!(assessment.care_score >= 80);
        assert_eq!(assessment.get_care_quality_color(), Color::Green);
        assert!(!assessment.needs_immediate_attention());
    }

    #[test]
    fn test_care_quality_assessment_poor_care() {
        let pet = create_test_pet_with_stats(20, 15, 25, 30, 10);
        let assessment = CareQualityAssessment::assess(&pet);

        assert_eq!(assessment.care_quality, CareQuality::Poor);
        assert!(assessment.care_score < 50);
        assert_eq!(assessment.get_care_quality_color(), Color::Red);
        assert!(assessment.needs_immediate_attention());
        assert!(!assessment.areas_for_improvement.is_empty());
        assert!(!assessment.recommendations.is_empty());
    }

    #[test]
    fn test_care_quality_assessment_dead_pet() {
        let mut pet = create_test_pet_with_stats(0, 0, 0, 0, 0);
        // Ensure pet is actually dead by setting health to 0
        pet.health = 0;
        let assessment = CareQualityAssessment::assess(&pet);

        assert_eq!(assessment.care_quality, CareQuality::Poor);
        assert_eq!(assessment.care_score, 0);
        assert!(assessment.needs_immediate_attention());
    }

    #[test]
    fn test_care_quality_assessment_score_calculation() {
        // Test score calculation accuracy
        let pet = create_test_pet_with_stats(60, 70, 80, 50, 90);
        let assessment = CareQualityAssessment::assess(&pet);

        // Score should be average of all stats: (60+70+80+50+90)/5 = 70
        assert_eq!(assessment.care_score, 70);
    }

    #[test]
    fn test_care_quality_assessment_improvement_areas() {
        // Test with clear boundary cases: health < 30, hunger < 50, cleanliness < 30
        let pet = create_test_pet_with_stats(25, 80, 45, 85, 29);  // Changed cleanliness from 30 to 29
        let assessment = CareQualityAssessment::assess(&pet);

        // Should identify low health (25 < 30), hunger (45 < 50), and cleanliness (29 < 30)
        assert!(assessment.areas_for_improvement.iter().any(|area| area.contains("Health")));
        assert!(assessment.areas_for_improvement.iter().any(|area|
            area.contains("hungry") || area.contains("Hunger") || area.contains("food")
        ));
        assert!(assessment.areas_for_improvement.iter().any(|area|
            area.contains("Cleanliness") || area.contains("cleaning")
        ));
    }

    #[test]
    fn test_care_quality_assessment_recommendations() {
        let pet = create_test_pet_with_stats(10, 20, 15, 25, 30);
        let assessment = CareQualityAssessment::assess(&pet);

        // Poor care should generate recommendations
        assert!(!assessment.recommendations.is_empty());
        assert!(assessment.recommendations.iter().any(|rec| rec.contains("action") || rec.contains("Priority")));
    }

    #[test]
    fn test_care_quality_assessment_boundary_conditions() {
        // Test edge cases
        let test_cases = [
            (100, 100, 100, 100, 100), // Perfect care
            (0, 0, 0, 0, 0),           // Worst care
            (50, 50, 50, 50, 50),      // Average care
            (75, 75, 75, 75, 74),      // Just below excellent threshold
        ];

        for (h, hap, hun, e, c) in test_cases {
            let pet = create_test_pet_with_stats(h, hap, hun, e, c);
            let assessment = CareQualityAssessment::assess(&pet);

            // Assessment should always be valid
            assert!(assessment.care_score <= 100);
            assert!(!assessment.get_care_quality_display().is_empty());

            // Quality should match expected levels
            match assessment.care_score {
                90..=100 => assert!(matches!(assessment.care_quality, CareQuality::Excellent)),
                0..=30 => assert!(matches!(assessment.care_quality, CareQuality::Poor)),
                _ => {} // Other cases are valid for Good/Average
            }
        }
    }

    #[test]
    fn test_stats_panel_care_assessment_integration() {
        let area = Rect::new(0, 0, 40, 20);
        let panel = StatsPanel::new(area);
        let pet = create_test_pet_with_stats(60, 70, 50, 80, 40);

        // Test that panel can get care assessment
        let assessment = panel.get_care_quality_assessment(&pet);
        assert!(!assessment.get_care_quality_display().is_empty());

        // Test that assessment is consistent with pet stats
        let expected_score = (60 + 70 + 50 + 80 + 40) / 5;
        assert_eq!(assessment.care_score, expected_score as u8);
    }

    #[test]
    fn test_care_quality_assessment_display_formatting() {
        let pet = create_test_pet_with_stats(75, 80, 70, 85, 90);
        let assessment = CareQualityAssessment::assess(&pet);

        // Test display formatting
        let display = assessment.get_care_quality_display();
        assert!(display.contains("Good") || display.contains("Excellent"));
        assert!(display.contains(&format!("{}%", assessment.care_score)));

        let summary = assessment.get_summary();
        assert!(summary.contains("Care Quality:"));
        assert!(summary.contains("Score:"));
        assert!(summary.contains("improvement areas"));
        assert!(summary.contains("recommendations"));
    }
}