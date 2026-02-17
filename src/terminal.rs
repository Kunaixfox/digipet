use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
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

/// Read the next keyboard event
///
/// Blocks until a keyboard event is available and returns it.
/// Returns None if the event is not a keyboard event.
pub fn read_key_event() -> Result<Option<KeyCode>, io::Error> {
    match event::read()? {
        Event::Key(key_event) => Ok(Some(key_event.code)),
        _ => Ok(None),
    }
}

/// Check for quit key press (ESC or 'q')
///
/// Returns true if the user pressed a key that should quit the application.
pub fn is_quit_key(key: KeyCode) -> bool {
    matches!(key, KeyCode::Char('q') | KeyCode::Esc)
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
}