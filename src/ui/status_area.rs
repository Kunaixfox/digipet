/// Status message area component for DigiPet TUI application
///
/// This module provides a component for displaying action results, notifications,
/// and system messages in a dedicated area of the terminal user interface.
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

/// Types of messages that can be displayed in the status area
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum MessageType {
    /// Action result messages (e.g., "Pet fed successfully!", "Not enough energy to train")
    ActionResult,
    /// General notifications (e.g., "Pet evolved to Adult stage!", "Save file loaded")
    Notification,
    /// System messages (e.g., "Game saved", "Error loading file")
    System,
}

/// A message to be displayed in the status area
#[derive(Debug, Clone)]
pub struct StatusMessage {
    /// The message text content
    pub content: String,
    /// The type of message for appropriate styling
    pub message_type: MessageType,
    /// Whether this is an error message (affects styling)
    pub is_error: bool,
}

impl StatusMessage {
    /// Create a new action result message
    ///
    /// # Arguments
    /// * `content` - The message text
    /// * `is_error` - Whether this represents an error condition
    #[allow(dead_code)]
    pub fn action_result(content: String, is_error: bool) -> Self {
        Self {
            content,
            message_type: MessageType::ActionResult,
            is_error,
        }
    }

    /// Create a new notification message
    ///
    /// # Arguments
    /// * `content` - The notification text
    #[allow(dead_code)]
    pub fn notification(content: String) -> Self {
        Self {
            content,
            message_type: MessageType::Notification,
            is_error: false,
        }
    }

    /// Create a new system message
    ///
    /// # Arguments
    /// * `content` - The system message text
    /// * `is_error` - Whether this represents a system error
    #[allow(dead_code)]
    pub fn system(content: String, is_error: bool) -> Self {
        Self {
            content,
            message_type: MessageType::System,
            is_error,
        }
    }

    /// Get the appropriate style for this message
    #[allow(dead_code)]
    fn get_style(&self) -> Style {
        match (&self.message_type, self.is_error) {
            (MessageType::ActionResult, true) => Style::default().fg(Color::Red),
            (MessageType::ActionResult, false) => Style::default().fg(Color::Green),
            (MessageType::Notification, _) => Style::default().fg(Color::Cyan),
            (MessageType::System, true) => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            (MessageType::System, false) => Style::default().fg(Color::Yellow),
        }
    }
}

/// Status area component that displays messages for action results, notifications, and system messages
#[allow(dead_code)]
pub struct StatusArea {
    /// The area allocated for status message display
    area: Rect,
    /// Whether to show borders around the status area
    show_borders: bool,
    /// Title for the status area
    title: String,
    /// Current messages to display (most recent first)
    messages: Vec<StatusMessage>,
    /// Maximum number of messages to keep
    max_messages: usize,
}

#[allow(dead_code)]
impl StatusArea {
    /// Create a new status area component
    ///
    /// # Arguments
    /// * `area` - The rectangular area for status message display
    /// * `show_borders` - Whether to draw borders around the status area
    /// * `title` - Title to display (if borders are shown)
    pub fn new(area: Rect, show_borders: bool, title: String) -> Self {
        Self {
            area,
            show_borders,
            title,
            messages: Vec::new(),
            max_messages: 10,
        }
    }

    /// Create a new status area with default settings
    ///
    /// # Arguments
    /// * `area` - The rectangular area for status message display
    pub fn default(area: Rect) -> Self {
        Self::new(area, true, "Status".to_string())
    }

    /// Update the area allocated to this status area
    ///
    /// # Arguments
    /// * `new_area` - The new rectangular area for display
    pub fn set_area(&mut self, new_area: Rect) {
        self.area = new_area;
    }

    /// Get the current area allocated to this status area
    pub fn get_area(&self) -> Rect {
        self.area
    }

    /// Add a new action result message
    ///
    /// # Arguments
    /// * `message` - The action result message content
    /// * `is_error` - Whether this represents an error condition
    pub fn add_action_result(&mut self, message: String, is_error: bool) {
        let status_message = StatusMessage::action_result(message, is_error);
        self.add_message(status_message);
    }

    /// Add a new notification message
    ///
    /// # Arguments
    /// * `message` - The notification message content
    pub fn add_notification(&mut self, message: String) {
        let status_message = StatusMessage::notification(message);
        self.add_message(status_message);
    }

    /// Add a new system message
    ///
    /// # Arguments
    /// * `message` - The system message content
    /// * `is_error` - Whether this represents a system error
    pub fn add_system_message(&mut self, message: String, is_error: bool) {
        let status_message = StatusMessage::system(message, is_error);
        self.add_message(status_message);
    }

    /// Add a new message to the status area
    ///
    /// # Arguments
    /// * `message` - The status message to add
    pub fn add_message(&mut self, message: StatusMessage) {
        // Insert at the beginning to keep most recent messages first
        self.messages.insert(0, message);

        // Keep only the maximum number of messages
        if self.messages.len() > self.max_messages {
            self.messages.truncate(self.max_messages);
        }
    }

    /// Clear all messages from the status area
    pub fn clear_messages(&mut self) {
        self.messages.clear();
    }

    /// Get the current messages (most recent first)
    pub fn get_messages(&self) -> &[StatusMessage] {
        &self.messages
    }

    /// Check if the area can display messages effectively
    pub fn can_display_messages(&self) -> bool {
        self.area.width >= 10 && self.area.height >= 1
    }

    /// Get the effective display area (accounting for borders)
    pub fn get_display_area(&self) -> Rect {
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

    /// Render the status area to the terminal
    ///
    /// # Arguments
    /// * `frame` - The ratatui frame to render to
    pub fn render(&self, frame: &mut Frame) {
        if !self.can_display_messages() {
            return;
        }

        let display_area = self.get_display_area();
        let lines_available = display_area.height as usize;

        // Create styled text lines from messages
        let mut lines = Vec::new();
        let mut lines_used = 0;

        for message in &self.messages {
            if lines_used >= lines_available {
                break;
            }

            // Split long messages across multiple lines if needed
            let max_width = display_area.width as usize;
            if message.content.len() <= max_width {
                // Message fits on one line
                lines.push(Line::from(Span::styled(
                    message.content.clone(),
                    message.get_style(),
                )));
                lines_used += 1;
            } else {
                // Message needs to wrap - simple word wrapping
                let words: Vec<&str> = message.content.split_whitespace().collect();
                let mut current_line = String::new();

                for word in words {
                    #[allow(clippy::int_plus_one)]
                    if current_line.len() + word.len() + 1 <= max_width {
                        if !current_line.is_empty() {
                            current_line.push(' ');
                        }
                        current_line.push_str(word);
                    } else {
                        // Current line is full, start a new one
                        if !current_line.is_empty() {
                            lines.push(Line::from(Span::styled(
                                current_line.clone(),
                                message.get_style(),
                            )));
                            lines_used += 1;
                            if lines_used >= lines_available {
                                break;
                            }
                        }
                        current_line = word.to_string();
                    }
                }

                // Add the remaining line if there's content and space
                if !current_line.is_empty() && lines_used < lines_available {
                    lines.push(Line::from(Span::styled(
                        current_line,
                        message.get_style(),
                    )));
                    lines_used += 1;
                }

                if lines_used >= lines_available {
                    break;
                }
            }
        }

        // Create the paragraph widget
        let mut paragraph = Paragraph::new(Text::from(lines))
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: false });

        // Add borders if requested
        if self.show_borders {
            paragraph = paragraph.block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.title.clone())
                    .style(Style::default())
            );
        }

        // Render to the frame
        frame.render_widget(paragraph, self.area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_status_area() -> StatusArea {
        StatusArea::new(Rect::new(0, 0, 40, 5), true, "Test Status".to_string())
    }

    #[test]
    fn test_status_area_creation() {
        let status_area = create_test_status_area();

        assert_eq!(status_area.area, Rect::new(0, 0, 40, 5));
        assert!(status_area.show_borders);
        assert_eq!(status_area.title, "Test Status");
        assert!(status_area.messages.is_empty());
        assert_eq!(status_area.max_messages, 10);
    }

    #[test]
    fn test_default_status_area() {
        let area = Rect::new(10, 10, 30, 4);
        let status_area = StatusArea::default(area);

        assert_eq!(status_area.area, area);
        assert!(status_area.show_borders);
        assert_eq!(status_area.title, "Status");
    }

    #[test]
    fn test_area_management() {
        let mut status_area = create_test_status_area();
        let new_area = Rect::new(5, 5, 50, 6);

        status_area.set_area(new_area);
        assert_eq!(status_area.get_area(), new_area);
    }

    #[test]
    fn test_add_action_result_messages() {
        let mut status_area = create_test_status_area();

        status_area.add_action_result("Pet fed successfully!".to_string(), false);
        status_area.add_action_result("Not enough energy to train".to_string(), true);

        let messages = status_area.get_messages();
        assert_eq!(messages.len(), 2);

        // Most recent message should be first
        assert_eq!(messages[0].content, "Not enough energy to train");
        assert_eq!(messages[0].message_type, MessageType::ActionResult);
        assert!(messages[0].is_error);

        assert_eq!(messages[1].content, "Pet fed successfully!");
        assert_eq!(messages[1].message_type, MessageType::ActionResult);
        assert!(!messages[1].is_error);
    }

    #[test]
    fn test_add_notification_messages() {
        let mut status_area = create_test_status_area();

        status_area.add_notification("Pet evolved to Adult stage!".to_string());
        status_area.add_notification("Save file loaded".to_string());

        let messages = status_area.get_messages();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].message_type, MessageType::Notification);
        assert!(!messages[0].is_error);
        assert_eq!(messages[1].message_type, MessageType::Notification);
        assert!(!messages[1].is_error);
    }

    #[test]
    fn test_add_system_messages() {
        let mut status_area = create_test_status_area();

        status_area.add_system_message("Game saved".to_string(), false);
        status_area.add_system_message("Error loading file".to_string(), true);

        let messages = status_area.get_messages();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].message_type, MessageType::System);
        assert!(messages[0].is_error);
        assert_eq!(messages[1].message_type, MessageType::System);
        assert!(!messages[1].is_error);
    }

    #[test]
    fn test_message_limit() {
        let mut status_area = create_test_status_area();

        // Add more messages than the limit
        for i in 0..15 {
            status_area.add_notification(format!("Message {}", i));
        }

        let messages = status_area.get_messages();
        assert_eq!(messages.len(), 10); // Should be limited to max_messages

        // Most recent message should be first
        assert_eq!(messages[0].content, "Message 14");
        assert_eq!(messages[9].content, "Message 5");
    }

    #[test]
    fn test_clear_messages() {
        let mut status_area = create_test_status_area();

        status_area.add_notification("Test message".to_string());
        assert_eq!(status_area.get_messages().len(), 1);

        status_area.clear_messages();
        assert!(status_area.get_messages().is_empty());
    }

    #[test]
    fn test_can_display_messages() {
        let large_area = StatusArea::new(Rect::new(0, 0, 20, 5), false, "Test".to_string());
        assert!(large_area.can_display_messages());

        let small_area = StatusArea::new(Rect::new(0, 0, 5, 1), false, "Test".to_string());
        assert!(!small_area.can_display_messages());

        let zero_area = StatusArea::new(Rect::new(0, 0, 0, 0), false, "Test".to_string());
        assert!(!zero_area.can_display_messages());
    }

    #[test]
    fn test_display_area_with_borders() {
        let status_area = StatusArea::new(Rect::new(5, 5, 20, 8), true, "Test".to_string());
        let display_area = status_area.get_display_area();

        assert_eq!(display_area.x, 6); // x + 1
        assert_eq!(display_area.y, 6); // y + 1
        assert_eq!(display_area.width, 18); // width - 2
        assert_eq!(display_area.height, 6); // height - 2
    }

    #[test]
    fn test_display_area_without_borders() {
        let status_area = StatusArea::new(Rect::new(5, 5, 20, 8), false, "Test".to_string());
        let display_area = status_area.get_display_area();

        assert_eq!(display_area, Rect::new(5, 5, 20, 8)); // Same as original area
    }

    #[test]
    fn test_message_styling() {
        let action_success = StatusMessage::action_result("Success".to_string(), false);
        let action_error = StatusMessage::action_result("Error".to_string(), true);
        let notification = StatusMessage::notification("Info".to_string());
        let system_normal = StatusMessage::system("System".to_string(), false);
        let system_error = StatusMessage::system("System Error".to_string(), true);

        // Test that different message types have different styles
        assert_ne!(action_success.get_style(), action_error.get_style());
        assert_ne!(action_success.get_style(), notification.get_style());
        assert_ne!(notification.get_style(), system_normal.get_style());
        assert_ne!(system_normal.get_style(), system_error.get_style());
    }

    #[test]
    fn test_mixed_message_types() {
        let mut status_area = create_test_status_area();

        status_area.add_action_result("Action completed".to_string(), false);
        status_area.add_notification("Pet evolved".to_string());
        status_area.add_system_message("Game saved".to_string(), false);

        let messages = status_area.get_messages();
        assert_eq!(messages.len(), 3);

        // Verify message types are preserved
        assert_eq!(messages[0].message_type, MessageType::System);
        assert_eq!(messages[1].message_type, MessageType::Notification);
        assert_eq!(messages[2].message_type, MessageType::ActionResult);
    }
}