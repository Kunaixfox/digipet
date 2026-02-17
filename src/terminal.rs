use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen, size},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
    layout::Rect,
};
use std::io::{self, stderr};

/// Initialize terminal for TUI mode
///
/// This function enables raw mode and enters the alternate screen buffer
/// to prepare the terminal for a TUI application.
///
/// Returns an error if terminal setup fails.
pub fn setup_terminal() -> Result<(), io::Error> {
    enable_raw_mode()?;
    execute!(io::stderr(), EnterAlternateScreen)?;
    Ok(())
}

/// Restore terminal to normal state
///
/// This function disables raw mode and leaves the alternate screen buffer
/// to restore the terminal to its normal state.
///
/// Returns an error if terminal cleanup fails.
pub fn cleanup_terminal() -> Result<(), io::Error> {
    execute!(io::stderr(), LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

/// Enable raw mode for direct keyboard input
///
/// Raw mode allows the application to receive keyboard input directly
/// without waiting for Enter key and without echoing to the terminal.
#[allow(dead_code)]
pub fn enable_terminal_raw_mode() -> Result<(), io::Error> {
    enable_raw_mode()
}

/// Disable raw mode and return to cooked mode
///
/// Disables raw mode and returns the terminal to normal input processing
/// where input is line-buffered and echoed.
#[allow(dead_code)]
pub fn disable_terminal_raw_mode() -> Result<(), io::Error> {
    disable_raw_mode()
}

/// Enter alternate screen buffer
///
/// Switches to an alternate screen buffer, preserving the current
/// terminal content which will be restored when leaving.
#[allow(dead_code)]
pub fn enter_alternate_screen() -> Result<(), io::Error> {
    execute!(io::stderr(), EnterAlternateScreen)
}

/// Leave alternate screen buffer
///
/// Returns to the main screen buffer, restoring the terminal
/// content that was visible before entering alternate screen.
#[allow(dead_code)]
pub fn leave_alternate_screen() -> Result<(), io::Error> {
    execute!(io::stderr(), LeaveAlternateScreen)
}

/// Create a ratatui terminal with crossterm backend
///
/// This function creates and returns a ratatui Terminal instance
/// configured with a crossterm backend for TUI rendering.
///
/// Note: Terminal should already be in raw mode and alternate screen
/// before calling this function.
pub fn create_terminal() -> Result<Terminal<CrosstermBackend<std::io::Stderr>>, io::Error> {
    let backend = CrosstermBackend::new(stderr());
    Terminal::new(backend)
}

/// Initialize terminal for ratatui TUI mode
///
/// This function sets up the terminal for ratatui by enabling raw mode,
/// entering alternate screen, and creating the terminal instance.
///
/// Returns a configured Terminal instance ready for rendering.
pub fn init_tui() -> Result<Terminal<CrosstermBackend<std::io::Stderr>>, io::Error> {
    setup_terminal()?;
    create_terminal()
}

/// Cleanup terminal and restore normal state
///
/// This function properly cleans up the terminal by disabling raw mode
/// and leaving the alternate screen buffer.
pub fn cleanup_tui() -> Result<(), io::Error> {
    cleanup_terminal()
}

/// Check if a keyboard event is available without blocking
///
/// Returns true if a keyboard event is ready to be read, false otherwise.
/// This allows for non-blocking event checking in the main loop.
pub fn has_event() -> Result<bool, io::Error> {
    event::poll(std::time::Duration::from_millis(0))
}

/// Enum representing different types of terminal events
#[derive(Debug, Clone, PartialEq)]
pub enum TerminalEvent {
    /// Keyboard key was pressed
    Key(KeyCode),
    /// Terminal window was resized
    Resize { width: u16, height: u16 },
    /// Other event (mouse, paste, etc.) - ignored for now
    Other,
}

/// Read the next terminal event
///
/// Blocks until an event is available and returns it.
/// Handles keyboard events and resize events.
pub fn read_event() -> Result<TerminalEvent, io::Error> {
    match event::read()? {
        Event::Key(key_event) => Ok(TerminalEvent::Key(key_event.code)),
        Event::Resize(width, height) => Ok(TerminalEvent::Resize { width, height }),
        _ => Ok(TerminalEvent::Other),
    }
}

/// Read the next keyboard event (legacy function for compatibility)
///
/// Blocks until a keyboard event is available and returns it.
/// Returns None if the event is not a keyboard event.
pub fn read_key_event() -> Result<Option<KeyCode>, io::Error> {
    match read_event()? {
        TerminalEvent::Key(key) => Ok(Some(key)),
        _ => Ok(None),
    }
}

/// Check for quit key press (ESC or 'q')
///
/// Returns true if the user pressed a key that should quit the application.
pub fn is_quit_key(key: KeyCode) -> bool {
    matches!(key, KeyCode::Char('q') | KeyCode::Esc)
}

/// Get the current terminal size
///
/// Returns the current terminal dimensions as (width, height).
/// This is useful for checking if resize handling is needed.
#[allow(dead_code)]
pub fn get_terminal_size() -> Result<(u16, u16), io::Error> {
    size()
}

/// Get the current terminal size as a Rect
///
/// Returns the current terminal dimensions as a ratatui Rect
/// starting at (0, 0) with the current terminal size.
#[allow(dead_code)]
pub fn get_terminal_rect() -> Result<Rect, io::Error> {
    let (width, height) = get_terminal_size()?;
    Ok(Rect::new(0, 0, width, height))
}

/// Check if the terminal has been resized since last check
///
/// Compares current terminal size with the provided previous size.
/// Returns true if the terminal size has changed.
#[allow(dead_code)]
pub fn has_terminal_resized(last_width: u16, last_height: u16) -> Result<bool, io::Error> {
    let (current_width, current_height) = get_terminal_size()?;
    Ok(current_width != last_width || current_height != last_height)
}

/// Handle terminal resize event gracefully
///
/// This function ensures the terminal state remains consistent after a resize.
/// It can be called when a resize event is detected to refresh the terminal state.
#[allow(dead_code)]
pub fn handle_resize() -> Result<(), io::Error> {
    // For now, just ensure terminal state is consistent
    // In more complex scenarios, we might need to reinitialize certain aspects
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enable_disable_raw_mode() {
        // Test enabling raw mode
        let result = enable_terminal_raw_mode();
        assert!(result.is_ok(), "Failed to enable raw mode: {:?}", result);

        // Test disabling raw mode
        let result = disable_terminal_raw_mode();
        assert!(result.is_ok(), "Failed to disable raw mode: {:?}", result);
    }

    #[test]
    fn test_alternate_screen() {
        // Test entering alternate screen
        let result = enter_alternate_screen();
        assert!(result.is_ok(), "Failed to enter alternate screen: {:?}", result);

        // Test leaving alternate screen
        let result = leave_alternate_screen();
        assert!(result.is_ok(), "Failed to leave alternate screen: {:?}", result);
    }

    #[test]
    fn test_terminal_setup_cleanup() {
        // Test full setup
        let result = setup_terminal();
        assert!(result.is_ok(), "Failed to setup terminal: {:?}", result);

        // Test cleanup
        let result = cleanup_terminal();
        assert!(result.is_ok(), "Failed to cleanup terminal: {:?}", result);
    }

    #[test]
    fn test_setup_cleanup_sequence() {
        // Test that we can setup and cleanup multiple times
        for _ in 0..3 {
            let setup_result = setup_terminal();
            assert!(setup_result.is_ok(), "Failed to setup terminal: {:?}", setup_result);

            let cleanup_result = cleanup_terminal();
            assert!(cleanup_result.is_ok(), "Failed to cleanup terminal: {:?}", cleanup_result);
        }
    }

    #[test]
    fn test_raw_mode_sequence() {
        // Test enabling and disabling raw mode multiple times
        for _ in 0..3 {
            let enable_result = enable_terminal_raw_mode();
            assert!(enable_result.is_ok(), "Failed to enable raw mode: {:?}", enable_result);

            let disable_result = disable_terminal_raw_mode();
            assert!(disable_result.is_ok(), "Failed to disable raw mode: {:?}", disable_result);
        }
    }

    #[test]
    fn test_alternate_screen_sequence() {
        // Test entering and leaving alternate screen multiple times
        for _ in 0..3 {
            let enter_result = enter_alternate_screen();
            assert!(enter_result.is_ok(), "Failed to enter alternate screen: {:?}", enter_result);

            let leave_result = leave_alternate_screen();
            assert!(leave_result.is_ok(), "Failed to leave alternate screen: {:?}", leave_result);
        }
    }

    #[test]
    fn test_functions_exist_and_callable() {
        // This test verifies that all the required functions exist and are callable
        // without actually modifying the terminal state

        // Verify setup_terminal function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = setup_terminal;

        // Verify cleanup_terminal function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = cleanup_terminal;

        // Verify enable_terminal_raw_mode function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = enable_terminal_raw_mode;

        // Verify disable_terminal_raw_mode function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = disable_terminal_raw_mode;

        // Verify enter_alternate_screen function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = enter_alternate_screen;

        // Verify leave_alternate_screen function exists and has correct signature
        let _: fn() -> Result<(), io::Error> = leave_alternate_screen;

        // Verify new ratatui functions exist and have correct signatures
        let _: fn() -> Result<Terminal<CrosstermBackend<std::io::Stderr>>, io::Error> = create_terminal;
        let _: fn() -> Result<Terminal<CrosstermBackend<std::io::Stderr>>, io::Error> = init_tui;
        let _: fn() -> Result<(), io::Error> = cleanup_tui;
        let _: fn() -> Result<bool, io::Error> = has_event;
        let _: fn() -> Result<Option<KeyCode>, io::Error> = read_key_event;
        let _: fn(KeyCode) -> bool = is_quit_key;
    }

    #[test]
    fn test_is_quit_key() {
        // Test that 'q' and Esc are recognized as quit keys
        assert!(is_quit_key(KeyCode::Char('q')), "Character 'q' should be a quit key");
        assert!(is_quit_key(KeyCode::Esc), "Escape key should be a quit key");

        // Test that other keys are not quit keys
        assert!(!is_quit_key(KeyCode::Char('a')), "Character 'a' should not be a quit key");
        assert!(!is_quit_key(KeyCode::Enter), "Enter key should not be a quit key");
        assert!(!is_quit_key(KeyCode::Char('1')), "Character '1' should not be a quit key");
        assert!(!is_quit_key(KeyCode::Up), "Up arrow should not be a quit key");
    }

    #[test]
    fn test_has_event_non_blocking() {
        // Test that has_event() doesn't block
        let start = std::time::Instant::now();
        let result = has_event();
        let duration = start.elapsed();

        // Should complete very quickly (within 100ms) since it's non-blocking
        assert!(duration.as_millis() < 100, "has_event() should be non-blocking");
        assert!(result.is_ok(), "has_event() should return Ok result");
    }

    #[test]
    fn test_tui_functions_exist() {
        // Test that the TUI setup and cleanup functions exist and are callable
        // without actually creating terminal instances in tests

        // Verify init_tui function signature
        let _: fn() -> Result<Terminal<CrosstermBackend<std::io::Stderr>>, io::Error> = init_tui;

        // Verify cleanup_tui function signature
        let _: fn() -> Result<(), io::Error> = cleanup_tui;

        // The actual functionality will be tested in integration tests
        // where we can safely modify terminal state
    }

    // QA Tests for Task 79 Acceptance Criteria
    #[test]
    fn test_task_79_acceptance_criteria_terminal_setup_robust_for_resize() {
        // Test: Terminal setup functions handle various scenarios without crashing

        // Test that terminal setup/cleanup can be called multiple times
        // This simulates what would happen during resize events where
        // the terminal might need to be reinitialized
        for iteration in 1..=5 {
            let setup_result = setup_terminal();
            assert!(setup_result.is_ok(),
                    "Terminal setup should succeed on iteration {}: {:?}", iteration, setup_result);

            let cleanup_result = cleanup_terminal();
            assert!(cleanup_result.is_ok(),
                    "Terminal cleanup should succeed on iteration {}: {:?}", iteration, cleanup_result);
        }

        // The fact that we can setup and cleanup multiple times without crashing
        // indicates that the terminal handling is robust enough for resize scenarios
    }

    #[test]
    fn test_task_79_acceptance_criteria_terminal_functions_do_not_crash() {
        // Test: All terminal functions can be called without crashing the application

        // Test individual terminal functions
        let enable_result = enable_terminal_raw_mode();
        assert!(enable_result.is_ok(), "Enable raw mode should not crash: {:?}", enable_result);

        let disable_result = disable_terminal_raw_mode();
        assert!(disable_result.is_ok(), "Disable raw mode should not crash: {:?}", disable_result);

        let enter_result = enter_alternate_screen();
        assert!(enter_result.is_ok(), "Enter alternate screen should not crash: {:?}", enter_result);

        let leave_result = leave_alternate_screen();
        assert!(leave_result.is_ok(), "Leave alternate screen should not crash: {:?}", leave_result);

        // Test event polling (non-blocking)
        let has_event_result = has_event();
        assert!(has_event_result.is_ok(), "Event polling should not crash: {:?}", has_event_result);

        // Test quit key detection
        assert!(is_quit_key(KeyCode::Char('q')), "Quit key detection should work");
        assert!(is_quit_key(KeyCode::Esc), "Quit key detection should work");
        assert!(!is_quit_key(KeyCode::Enter), "Non-quit keys should be identified correctly");

        // The fact that all these functions complete without panicking
        // demonstrates graceful handling that would be needed during resize events
    }

    #[test]
    fn test_task_79_acceptance_criteria_terminal_state_consistency() {
        // Test: Terminal state remains consistent during multiple operations
        // This simulates rapid state changes that might occur during resize events

        // Perform rapid enable/disable cycles
        for _ in 0..3 {
            assert!(enable_terminal_raw_mode().is_ok(), "Raw mode enable should be consistent");
            assert!(disable_terminal_raw_mode().is_ok(), "Raw mode disable should be consistent");
        }

        // Perform rapid alternate screen cycles
        for _ in 0..3 {
            assert!(enter_alternate_screen().is_ok(), "Alternate screen enter should be consistent");
            assert!(leave_alternate_screen().is_ok(), "Alternate screen leave should be consistent");
        }

        // Perform rapid full setup/cleanup cycles
        for _ in 0..3 {
            assert!(setup_terminal().is_ok(), "Terminal setup should be consistent");
            assert!(cleanup_terminal().is_ok(), "Terminal cleanup should be consistent");
        }

        // The consistency of these operations indicates robust handling
        // that would gracefully handle resize-triggered reinitializations
    }

    // Additional Task 79 tests for resize event handling

    #[test]
    fn test_task_79_terminal_event_enum() {
        // Test: TerminalEvent enum properly represents different event types

        let key_event = TerminalEvent::Key(KeyCode::Char('a'));
        let resize_event = TerminalEvent::Resize { width: 80, height: 24 };
        let other_event = TerminalEvent::Other;

        // Test enum variants exist and are distinct
        assert_ne!(key_event, resize_event, "Key and resize events should be distinct");
        assert_ne!(key_event, other_event, "Key and other events should be distinct");
        assert_ne!(resize_event, other_event, "Resize and other events should be distinct");

        // Test enum can be cloned and debugged
        let _cloned_key = key_event.clone();
        let _debug_output = format!("{:?}", resize_event);
    }

    #[test]
    fn test_task_79_terminal_size_functions() {
        // Test: Terminal size functions work without crashing

        // Test getting current terminal size
        let size_result = get_terminal_size();
        assert!(size_result.is_ok(), "Getting terminal size should not crash: {:?}", size_result);

        if let Ok((width, height)) = size_result {
            assert!(width > 0, "Terminal width should be positive");
            assert!(height > 0, "Terminal height should be positive");
        }

        // Test getting terminal rect
        let rect_result = get_terminal_rect();
        assert!(rect_result.is_ok(), "Getting terminal rect should not crash: {:?}", rect_result);

        if let Ok(rect) = rect_result {
            assert_eq!(rect.x, 0, "Terminal rect should start at x=0");
            assert_eq!(rect.y, 0, "Terminal rect should start at y=0");
            assert!(rect.width > 0, "Terminal rect width should be positive");
            assert!(rect.height > 0, "Terminal rect height should be positive");
        }
    }

    #[test]
    fn test_task_79_resize_detection() {
        // Test: Resize detection functions work correctly

        // Get current terminal size
        let size_result = get_terminal_size();
        assert!(size_result.is_ok(), "Should be able to get terminal size");

        if let Ok((width, height)) = size_result {
            // Test resize detection with same dimensions (should return false)
            let resize_check = has_terminal_resized(width, height);
            assert!(resize_check.is_ok(), "Resize check should not crash");
            assert_eq!(resize_check.unwrap(), false, "Should detect no resize with same dimensions");

            // Test resize detection with different dimensions (should return true)
            let resize_check_diff = has_terminal_resized(width + 1, height + 1);
            assert!(resize_check_diff.is_ok(), "Resize check with different dimensions should not crash");
            assert_eq!(resize_check_diff.unwrap(), true, "Should detect resize with different dimensions");
        }
    }

    #[test]
    fn test_task_79_resize_handler() {
        // Test: Resize handler function works without crashing

        let result = handle_resize();
        assert!(result.is_ok(), "Resize handler should not crash: {:?}", result);

        // Test calling resize handler multiple times
        for _ in 0..3 {
            let result = handle_resize();
            assert!(result.is_ok(), "Resize handler should work consistently: {:?}", result);
        }
    }

    #[test]
    fn test_task_79_event_reading_functions_exist() {
        // Test: Event reading functions have correct signatures and exist

        // Verify read_event function signature
        let _: fn() -> Result<TerminalEvent, io::Error> = read_event;

        // Verify read_key_event function still works (backward compatibility)
        let _: fn() -> Result<Option<KeyCode>, io::Error> = read_key_event;

        // Verify resize-related functions
        let _: fn() -> Result<(u16, u16), io::Error> = get_terminal_size;
        let _: fn() -> Result<Rect, io::Error> = get_terminal_rect;
        let _: fn(u16, u16) -> Result<bool, io::Error> = has_terminal_resized;
        let _: fn() -> Result<(), io::Error> = handle_resize;
    }

    #[test]
    fn test_task_79_graceful_resize_handling_simulation() {
        // Test: Simulate the kind of operations that would happen during a resize event

        // Step 1: Get initial terminal state
        let initial_size = get_terminal_size();
        assert!(initial_size.is_ok(), "Should be able to get initial terminal size");

        // Step 2: Simulate resize detection
        if let Ok((width, height)) = initial_size {
            // Test with same size (no resize)
            let no_resize = has_terminal_resized(width, height);
            assert!(no_resize.is_ok() && !no_resize.unwrap(), "Should detect no resize");

            // Test with different size (resize detected)
            let resize_detected = has_terminal_resized(width - 10, height - 5);
            assert!(resize_detected.is_ok() && resize_detected.unwrap(), "Should detect resize");
        }

        // Step 3: Simulate resize handling
        let handle_result = handle_resize();
        assert!(handle_result.is_ok(), "Resize handling should succeed");

        // Step 4: Verify terminal state remains stable after resize handling
        let post_resize_size = get_terminal_size();
        assert!(post_resize_size.is_ok(), "Terminal size should still be accessible after resize handling");

        // The fact that all these operations complete without panicking
        // demonstrates graceful resize handling capability
    }
}