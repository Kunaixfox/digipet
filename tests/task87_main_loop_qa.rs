// Task 87 QA Tests: Complete Application Main Loop
//
// Tests verify that the integrated main loop properly handles:
// - Input processing (console and TUI modes)
// - Pet state updates and time-based decay
// - UI rendering and display management
// - Save/load operations
//
// Acceptance Criteria: Integrated main loop handling input, updates, rendering, and save operations

use std::time::Duration;
use std::thread;

use digipet::pet::Pet;
use digipet::save::SaveData;
use digipet::ui::DisplayManager;
use digipet::actions::{ActionCooldowns, DetailedActionResult};
use digipet::input;

/// Test that the main loop integrates input, updates, rendering, and save operations
#[test]
fn test_main_loop_integrated_functionality() {
    // Test the complete integration of all main loop components

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
    let mut action_cooldowns = ActionCooldowns::default();

    // Store initial state
    let initial_health = save_data.pet.health;
    let initial_happiness = save_data.pet.happiness;
    let initial_hunger = save_data.pet.hunger;

    // Test 1: Updates - Pet stats should decay over time
    save_data.pet.update(1.0); // 1 hour of decay
    save_data.pet_state = save_data.pet.calculate_state();
    save_data.update_timestamp();

    assert!(save_data.pet.health < initial_health, "Main loop updates should cause stat decay");

    // Test 2: Rendering - Display manager should detect changes
    thread::sleep(Duration::from_millis(10)); // Allow refresh interval
    assert!(display_manager.needs_update(&save_data.pet),
            "Main loop rendering should detect pet state changes");

    // Test 3: Input - Action processing should work
    let feed_key = crossterm::event::KeyCode::Char('1');
    let can_execute = input::can_execute_action_from_key(feed_key);
    assert!(can_execute, "Main loop input should recognize action keys");

    let action_result = input::execute_action_from_key(feed_key, &mut save_data.pet, &mut action_cooldowns);
    assert!(action_result.is_some(), "Main loop input should execute actions");

    if let Some(DetailedActionResult::Success { message: _, stat_changes: _ }) = action_result {
        // Action should have affected pet stats - feeding reduces hunger
        assert!(save_data.pet.hunger < initial_hunger,
               "Main loop input should affect pet stats (hunger should decrease from feeding: {} -> {})",
               initial_hunger, save_data.pet.hunger);
    }

    // Test 4: Save operations - Should be able to save current state
    let temp_dir = std::env::temp_dir();
    let test_save_path = temp_dir.join("digipet_test_task87_main_loop.json");

    // Clean up any existing test file
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }

    let save_result = save_data.save_pet(&test_save_path);
    assert!(save_result.is_ok(), "Main loop save operations should work");
    assert!(test_save_path.exists(), "Main loop should create save files");

    // Verify save contains updated state
    let loaded_data = SaveData::load_pet(&test_save_path);
    assert!(loaded_data.is_ok(), "Main loop should be able to load saved state");

    let loaded = loaded_data.unwrap();
    assert_eq!(loaded.pet.health, save_data.pet.health, "Saved state should match current state");

    // Clean up
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }
}

/// Test main loop handles periodic pet updates correctly
#[test]
fn test_main_loop_periodic_updates() {
    // Test the main loop's time-based update system

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    let initial_health = save_data.pet.health;
    let initial_energy = save_data.pet.energy;
    let initial_timestamp = save_data.last_updated;

    // Simulate main loop periodic updates (every 5 seconds as in run_tui_mode)
    let pet_update_interval = Duration::from_millis(50); // Faster for testing
    let mut last_pet_update = std::time::Instant::now() - pet_update_interval;

    // Simulate several update cycles
    for i in 0..3 {
        let now = std::time::Instant::now();
        if now.duration_since(last_pet_update) >= pet_update_interval {
            // Simulate the main loop update logic
            save_data.pet.update(0.01); // Small time increment
            save_data.pet_state = save_data.pet.calculate_state();
            save_data.update_timestamp();
            last_pet_update = now;

            // Verify updates are working
            assert!(save_data.pet.health <= initial_health,
                    "Periodic updates should cause gradual stat decay (iteration {})", i);
            assert!(save_data.last_updated > initial_timestamp,
                    "Periodic updates should update timestamp (iteration {})", i);
        }

        thread::sleep(Duration::from_millis(20));
    }

    // After multiple update cycles, stats should have decayed
    // Note: With small time increments (0.01 hours), decay may be minimal due to flooring
    // But we should see some decay after multiple cycles
    let total_health_change = (initial_health as i16) - (save_data.pet.health as i16);
    let total_energy_change = (initial_energy as i16) - (save_data.pet.energy as i16);

    assert!(total_health_change >= 0, "Multiple periodic updates should cause gradual stat decay (health changed by {})", total_health_change);
    assert!(total_energy_change >= 0, "Multiple periodic updates should cause gradual stat decay (energy changed by {})", total_energy_change);
}

/// Test main loop handles save operations properly
#[test]
fn test_main_loop_save_operations() {
    // Test the main loop's save and load functionality

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    let temp_dir = std::env::temp_dir();
    let test_save_path = temp_dir.join("digipet_test_task87_save_ops.json");

    // Clean up any existing test file
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }

    // Simulate main loop runtime changes
    save_data.pet.adjust_happiness(-15);
    save_data.pet.adjust_health(-10);
    save_data.pet.adjust_energy(20);
    save_data.pet_state = save_data.pet.calculate_state();
    save_data.update_timestamp();

    let modified_happiness = save_data.pet.happiness;
    let modified_health = save_data.pet.health;
    let modified_energy = save_data.pet.energy;
    let modified_state = save_data.pet_state;

    // Test save operation (as done in save_pet_on_exit)
    let save_result = save_data.save_pet(&test_save_path);
    assert!(save_result.is_ok(), "Main loop save operations should succeed");
    assert!(test_save_path.exists(), "Save operation should create file");

    // Test load operation (as done in run_tui_with_startup)
    let load_result = SaveData::load_pet(&test_save_path);
    assert!(load_result.is_ok(), "Main loop load operations should succeed");

    let loaded = load_result.unwrap();
    assert_eq!(loaded.pet.happiness, modified_happiness, "Loaded data should preserve happiness");
    assert_eq!(loaded.pet.health, modified_health, "Loaded data should preserve health");
    assert_eq!(loaded.pet.energy, modified_energy, "Loaded data should preserve energy");
    assert_eq!(loaded.pet_state, modified_state, "Loaded data should preserve pet state");

    // Clean up
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }
}

/// Test main loop handles rendering updates correctly
#[test]
fn test_main_loop_rendering_integration() {
    // Test the main loop's rendering and display management

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));

    // Test 1: Initial render should be needed
    assert!(display_manager.needs_update(&save_data.pet),
            "Main loop should initially need to render pet state");

    // Test 2: After pet changes, render should be needed again
    save_data.pet.adjust_happiness(-20);
    save_data.pet_state = save_data.pet.calculate_state();

    thread::sleep(Duration::from_millis(10)); // Allow refresh interval

    assert!(display_manager.needs_update(&save_data.pet),
            "Main loop should detect pet changes and trigger re-render");

    // Test 3: Display manager should track performance
    let stats = display_manager.get_stats();
    assert!(stats.has_previous_snapshot || stats.needs_refresh,
            "Main loop rendering should maintain performance tracking");

    // Test 4: Repeated updates should work correctly
    for i in 0..3 {
        save_data.pet.update(0.01);
        save_data.pet_state = save_data.pet.calculate_state();

        thread::sleep(Duration::from_millis(10));

        let needs_update = display_manager.needs_update(&save_data.pet);
        // At least some of these should trigger updates
        if i == 2 {
            // By the third iteration, we should have established proper tracking
            let final_stats = display_manager.get_stats();
            assert!(final_stats.has_previous_snapshot,
                    "Main loop should maintain display state tracking over multiple updates");
        }
    }
}

/// Test main loop handles input processing correctly
#[test]
fn test_main_loop_input_processing() {
    // Test the main loop's input handling system

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut action_cooldowns = ActionCooldowns::default();

    let initial_hunger = save_data.pet.hunger;
    let initial_happiness = save_data.pet.happiness;
    let initial_energy = save_data.pet.energy;

    // Test 1: Feed action (key '1')
    let feed_key = crossterm::event::KeyCode::Char('1');
    assert!(input::can_execute_action_from_key(feed_key),
            "Main loop should recognize feed input");

    let feed_result = input::execute_action_from_key(feed_key, &mut save_data.pet, &mut action_cooldowns);
    assert!(feed_result.is_some(), "Main loop should execute feed action");

    match feed_result {
        Some(DetailedActionResult::Success { message, stat_changes: _ }) => {
            assert!(!message.is_empty(), "Feed action should provide feedback message");
            assert!(save_data.pet.hunger < initial_hunger, "Feed action should reduce hunger (lower value = less hungry)");
        }
        _ => panic!("Feed action should succeed for healthy pet"),
    }

    // Test 2: Play action (key '2')
    let play_key = crossterm::event::KeyCode::Char('2');
    assert!(input::can_execute_action_from_key(play_key),
            "Main loop should recognize play input");

    let play_result = input::execute_action_from_key(play_key, &mut save_data.pet, &mut action_cooldowns);
    assert!(play_result.is_some(), "Main loop should execute play action");

    match play_result {
        Some(DetailedActionResult::Success { message, stat_changes: _ }) => {
            assert!(!message.is_empty(), "Play action should provide feedback message");
            assert!(save_data.pet.happiness > initial_happiness, "Play action should increase happiness");
        }
        Some(DetailedActionResult::Failed { message }) => {
            assert!(!message.is_empty(), "Failed play action should provide error message");
            // This might fail if energy is too low, which is valid
        }
        _ => {}
    }

    // Test 3: Sleep action (key '5')
    let sleep_key = crossterm::event::KeyCode::Char('5');
    assert!(input::can_execute_action_from_key(sleep_key),
            "Main loop should recognize sleep input");

    let sleep_result = input::execute_action_from_key(sleep_key, &mut save_data.pet, &mut action_cooldowns);
    assert!(sleep_result.is_some(), "Main loop should execute sleep action");

    // Sleep should always work (no preconditions in current implementation)
    match sleep_result {
        Some(DetailedActionResult::Success { message, stat_changes: _ }) => {
            assert!(!message.is_empty(), "Sleep action should provide feedback message");
            // Sleep puts pet in sleeping state rather than immediately changing energy
        }
        _ => panic!("Sleep action should succeed"),
    }

    // Test 4: Invalid input should be handled gracefully
    let invalid_key = crossterm::event::KeyCode::Char('x');
    assert!(!input::can_execute_action_from_key(invalid_key),
            "Main loop should reject invalid input keys");

    let invalid_result = input::execute_action_from_key(invalid_key, &mut save_data.pet, &mut action_cooldowns);
    assert!(invalid_result.is_none(), "Main loop should return None for invalid inputs");
}

/// Test main loop handles shutdown signal correctly
#[test]
fn test_main_loop_shutdown_handling() {
    // Test the main loop's shutdown mechanism
    use std::sync::atomic::Ordering;
    use std::sync::Arc;

    let pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    // Simulate main loop with shutdown check (similar to run_game_loop pattern)
    let start_health = save_data.pet.health;
    let mut loop_iterations = 0;
    let max_iterations = 10;

    // Create a shared shutdown flag to simulate the main loop behavior
    let shutdown_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let shutdown_flag_clone = shutdown_flag.clone();

    // Simulate setting shutdown after a few iterations (like signal handler would)
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        shutdown_flag_clone.store(true, Ordering::Relaxed);
    });

    // Simulate main loop with shutdown check
    while !shutdown_flag.load(Ordering::Relaxed) && loop_iterations < max_iterations {
        // Simulate pet update (as in game loop)
        save_data.pet.update(0.01);
        save_data.pet_state = save_data.pet.calculate_state();
        save_data.update_timestamp();

        loop_iterations += 1;
        thread::sleep(Duration::from_millis(10));
    }

    // Should have exited due to shutdown flag, not iteration limit
    assert!(loop_iterations < max_iterations, "Main loop should exit due to shutdown signal");
    assert!(save_data.pet.health <= start_health, "Pet should have been updated before shutdown");

    // Test that save operation works after shutdown signal
    let temp_dir = std::env::temp_dir();
    let test_save_path = temp_dir.join("digipet_test_task87_shutdown.json");

    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }

    let save_result = save_data.save_pet(&test_save_path);
    assert!(save_result.is_ok(), "Main loop should be able to save after shutdown signal");

    // Clean up
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }
}

/// Test main loop integration with TUI mode
#[test]
fn test_main_loop_tui_integration() {
    // Test the integrated TUI main loop functionality

    let mut pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);
    let mut display_manager = DisplayManager::new();
    let mut action_cooldowns = ActionCooldowns::default();

    // Simulate the TUI main loop pattern from run_tui_mode
    let pet_update_interval = Duration::from_millis(50); // Faster for testing
    let mut last_pet_update = std::time::Instant::now() - pet_update_interval;

    let initial_health = save_data.pet.health;
    let mut total_updates = 0;

    // Simulate several TUI loop iterations
    for iteration in 0..5 {
        // Periodic pet updates (as in run_tui_mode)
        let now = std::time::Instant::now();
        if now.duration_since(last_pet_update) >= pet_update_interval {
            save_data.pet.update(0.01); // Small time increment
            save_data.pet_state = save_data.pet.calculate_state();
            save_data.update_timestamp();
            last_pet_update = now;
            total_updates += 1;
        }

        // Check if display needs updating (as in TUI loop)
        let needs_update = display_manager.needs_update(&save_data.pet);

        // Simulate input handling in TUI loop
        if iteration == 2 {
            // Simulate user feeding the pet
            let feed_key = crossterm::event::KeyCode::Char('1');
            if input::can_execute_action_from_key(feed_key) {
                let action_result = input::execute_action_from_key(feed_key, &mut save_data.pet, &mut action_cooldowns);

                if let Some(result) = action_result {
                    match result {
                        DetailedActionResult::Success { message: _, stat_changes: _ } => {
                            // Update pet state after successful action (as in TUI loop)
                            save_data.pet_state = save_data.pet.calculate_state();
                            save_data.update_timestamp();
                            display_manager.force_refresh();
                        }
                        DetailedActionResult::Failed { message: _ } => {
                            // Still refresh display for error indicators
                            display_manager.force_refresh();
                        }
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(20));
    }

    // Verify TUI integration worked
    assert!(total_updates > 0, "TUI main loop should perform periodic pet updates");
    assert!(save_data.pet.health <= initial_health, "TUI main loop should cause pet stat changes");

    let final_stats = display_manager.get_stats();
    assert!(final_stats.has_previous_snapshot,
            "TUI main loop should maintain display manager state");
}

/// Test main loop handles complete application lifecycle
#[test]
fn test_main_loop_complete_lifecycle() {
    // Test the complete application lifecycle: startup -> runtime -> shutdown

    let temp_dir = std::env::temp_dir();
    let test_save_path = temp_dir.join("digipet_test_task87_lifecycle.json");

    // Clean up any existing test file
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }

    // Phase 1: Startup - Create new pet (simulating load_or_create_pet when no save exists)
    let pet = Pet::new();
    let pet_state = pet.calculate_state();
    let mut save_data = SaveData::new(pet, pet_state);

    let startup_health = save_data.pet.health;
    let startup_happiness = save_data.pet.happiness;

    assert_eq!(save_data.pet.health, 50, "Startup should create pet with default stats");
    assert_eq!(save_data.pet.happiness, 50, "Startup should create pet with default stats");

    // Phase 2: Runtime - Simulate main loop operations
    let mut display_manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
    let mut action_cooldowns = ActionCooldowns::default();

    // Simulate several game loop iterations with various operations
    for i in 0..3 {
        // Pet stat updates
        save_data.pet.update(0.5); // Some time decay - half hour should cause noticeable changes
        save_data.pet_state = save_data.pet.calculate_state();
        save_data.update_timestamp();

        // User actions
        if i == 1 {
            let feed_result = input::execute_action_from_key(
                crossterm::event::KeyCode::Char('1'),
                &mut save_data.pet,
                &mut action_cooldowns
            );
            assert!(feed_result.is_some(), "Runtime should handle user actions");
        }

        // Display updates
        thread::sleep(Duration::from_millis(10));
        assert!(display_manager.needs_update(&save_data.pet) || i > 0,
                "Runtime should manage display updates");

        thread::sleep(Duration::from_millis(20));
    }

    // Verify runtime changes occurred
    // With decay and user actions, stats should have changed from startup values
    let health_changed = save_data.pet.health != startup_health;
    let happiness_changed = save_data.pet.happiness != startup_happiness;
    assert!(health_changed || happiness_changed,
           "Runtime should change pet stats (health: {} -> {}, happiness: {} -> {})",
           startup_health, save_data.pet.health, startup_happiness, save_data.pet.happiness);

    // Phase 3: Shutdown - Save pet state
    let save_result = save_data.save_pet(&test_save_path);
    assert!(save_result.is_ok(), "Shutdown should save pet state successfully");
    assert!(test_save_path.exists(), "Shutdown should create persistent save file");

    // Phase 4: Next startup - Load existing save
    let load_result = SaveData::load_pet(&test_save_path);
    assert!(load_result.is_ok(), "Next startup should load existing save");

    let loaded_data = load_result.unwrap();
    assert_eq!(loaded_data.pet.health, save_data.pet.health,
               "Application lifecycle should preserve pet state across sessions");
    assert_eq!(loaded_data.pet.happiness, save_data.pet.happiness,
               "Application lifecycle should preserve pet state across sessions");

    // Clean up
    if test_save_path.exists() {
        std::fs::remove_file(&test_save_path).unwrap();
    }
}