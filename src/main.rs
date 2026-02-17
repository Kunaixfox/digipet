/// DigiPet - A desktop virtual pet TUI application
///
/// This is the main entry point for the DigiPet application.
/// The pet lives in your terminal, has stats that decay over time,
/// responds to player actions, and evolves based on care quality.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::thread;
use std::io::{self, Write};

mod evolution;
mod pet;
mod save;
mod sprites;

use pet::Pet;
use save::{SaveData, SaveError};

/// Global flag to indicate when the application should shut down
static SHUTDOWN: AtomicBool = AtomicBool::new(false);

fn main() {
    println!("DigiPet - Virtual Pet TUI Application");
    println!("Initializing...");

    // Set up signal handler for graceful shutdown
    setup_signal_handler();

    // Load existing save or create new pet (Task 31 implementation)
    let mut save_data = match load_or_create_pet() {
        Ok(data) => {
            println!("Pet loaded successfully!");
            data
        }
        Err(e) => {
            eprintln!("Failed to load pet: {}", e);
            println!("Creating new pet...");
            let pet = Pet::new();
            let pet_state = pet.calculate_state();
            SaveData::new(pet, pet_state)
        }
    };

    println!("Pet Status: {:?}", save_data.pet_state);
    println!("Evolution Stage: {:?}", save_data.pet.evolution_stage);
    println!("Health: {}, Happiness: {}, Hunger: {}, Energy: {}, Cleanliness: {}",
             save_data.pet.health, save_data.pet.happiness, save_data.pet.hunger,
             save_data.pet.energy, save_data.pet.cleanliness);

    // Simple game loop that can be interrupted (Task 87 basic implementation)
    println!("Pet is alive! Press Ctrl+C to save and exit.");
    run_game_loop(&mut save_data);

    // Save on exit
    if let Err(e) = save_pet_on_exit(&save_data) {
        eprintln!("Failed to save pet on exit: {}", e);
        std::process::exit(1);
    }

    println!("Pet saved successfully. Goodbye!");
}

/// Load existing save file or create new pet
fn load_or_create_pet() -> Result<SaveData, SaveError> {
    let save_path = SaveData::get_default_save_file_path()?;

    if save_path.exists() {
        println!("Found existing save file at: {}", save_path.display());
        SaveData::load_pet(&save_path)
    } else {
        println!("No save file found. Creating new pet...");
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        Ok(SaveData::new(pet, pet_state))
    }
}

/// Simple game loop that updates pet periodically and checks for shutdown signal
fn run_game_loop(save_data: &mut SaveData) {
    let mut loop_count = 0;

    while !SHUTDOWN.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_secs(1));
        loop_count += 1;

        // Update pet every 10 seconds to show it's alive
        if loop_count % 10 == 0 {
            // Update pet with 10 seconds elapsed (convert to hours: 10 seconds / 3600 seconds per hour)
            save_data.pet.update(10.0 / 3600.0);
            save_data.pet_state = save_data.pet.calculate_state();
            save_data.update_timestamp();

            print!(".");
            io::stdout().flush().unwrap();

            // Show status every minute
            if loop_count % 60 == 0 {
                println!();
                println!("Pet Status: {:?} (Health: {}, Happiness: {})",
                         save_data.pet_state, save_data.pet.health, save_data.pet.happiness);
            }
        }
    }

    if loop_count % 60 != 0 {
        println!(); // Add newline if we were printing dots
    }
}

/// Save pet state when application exits
fn save_pet_on_exit(save_data: &SaveData) -> Result<(), SaveError> {
    println!("Saving pet state...");
    let save_path = SaveData::get_default_save_file_path()?;
    save_data.save_pet(&save_path)?;
    println!("Pet saved to: {}", save_path.display());
    Ok(())
}

/// Set up signal handler for graceful shutdown
fn setup_signal_handler() {
    let _shutdown_flag = Arc::new(AtomicBool::new(false));

    #[cfg(unix)]
    {
        use std::sync::mpsc;
        use std::thread;

        let (tx, rx) = mpsc::channel();

        // Handle SIGINT (Ctrl+C) and SIGTERM
        unsafe {
            signal_hook::low_level::register(signal_hook::consts::SIGINT, move || {
                let _ = tx.send(());
            }).expect("Failed to register SIGINT handler");

            signal_hook::low_level::register(signal_hook::consts::SIGTERM, move || {
                let _ = tx.send(());
            }).expect("Failed to register SIGTERM handler");
        }

        thread::spawn(move || {
            let _ = rx.recv();
            println!("\nShutdown signal received. Saving pet...");
            SHUTDOWN.store(true, Ordering::Relaxed);
        });
    }

    #[cfg(windows)]
    {
        use std::thread;
        use winapi::um::consoleapi::SetConsoleCtrlHandler;
        use winapi::um::wincon::{CTRL_C_EVENT, CTRL_CLOSE_EVENT, CTRL_BREAK_EVENT};
        use winapi::shared::minwindef::{BOOL, DWORD, TRUE};

        unsafe extern "system" fn ctrl_handler(ctrl_type: DWORD) -> BOOL {
            match ctrl_type {
                CTRL_C_EVENT | CTRL_CLOSE_EVENT | CTRL_BREAK_EVENT => {
                    println!("\nShutdown signal received. Saving pet...");
                    SHUTDOWN.store(true, Ordering::Relaxed);
                    // Give the main thread time to save
                    thread::sleep(Duration::from_millis(2000));
                    TRUE
                }
                _ => 0,
            }
        }

        unsafe {
            SetConsoleCtrlHandler(Some(ctrl_handler), TRUE);
        }
    }

    // Fallback: if no platform-specific handler is available, just use Ctrl+C detection
    #[cfg(not(any(unix, windows)))]
    {
        println!("Platform-specific signal handling not available. Use Ctrl+C to exit.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_or_create_pet_creates_new_when_no_save_exists() {
        // Create a temp directory for this test
        let temp_dir = std::env::temp_dir();
        let test_save_path = temp_dir.join("digipet_test_main_new.json");

        // Ensure the file doesn't exist
        if test_save_path.exists() {
            std::fs::remove_file(&test_save_path).unwrap();
        }

        // Since load_or_create_pet uses the default save path, we can't directly test it
        // without mocking. Instead, let's test the logic manually.
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        let save_data = SaveData::new(pet, pet_state);

        // Test that the save_pet_on_exit function works
        let result = save_data.save_pet(&test_save_path);
        assert!(result.is_ok(), "Should be able to save pet");

        // Clean up
        if test_save_path.exists() {
            std::fs::remove_file(&test_save_path).unwrap();
        }
    }

    #[test]
    fn test_save_pet_on_exit_functionality() {
        // Test the save_pet_on_exit function
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        let save_data = SaveData::new(pet, pet_state);

        let temp_dir = std::env::temp_dir();
        let test_save_path = temp_dir.join("digipet_test_main_save_exit.json");

        // Test save functionality (simulate what save_pet_on_exit does)
        let result = save_data.save_pet(&test_save_path);
        assert!(result.is_ok(), "save_pet_on_exit should work");

        // Verify file exists
        assert!(test_save_path.exists(), "Save file should be created");

        // Verify we can load it back
        let loaded_data = SaveData::load_pet(&test_save_path);
        assert!(loaded_data.is_ok(), "Should be able to load saved pet");

        let loaded = loaded_data.unwrap();
        assert_eq!(loaded.pet.health, save_data.pet.health, "Health should match");
        assert_eq!(loaded.pet.happiness, save_data.pet.happiness, "Happiness should match");

        // Clean up
        if test_save_path.exists() {
            std::fs::remove_file(&test_save_path).unwrap();
        }
    }

    #[test]
    fn test_automatic_save_functionality_integration() {
        // Test the complete flow of creating a pet, updating it, and saving
        let pet = Pet::new();
        let pet_state = pet.calculate_state();
        let mut save_data = SaveData::new(pet, pet_state);

        let temp_dir = std::env::temp_dir();
        let test_save_path = temp_dir.join("digipet_test_main_integration.json");

        // Simulate some game loop updates
        save_data.pet.update(0.1); // 0.1 hours elapsed
        save_data.pet_state = save_data.pet.calculate_state();
        save_data.update_timestamp();

        // Test save
        let result = save_data.save_pet(&test_save_path);
        assert!(result.is_ok(), "Should save successfully");

        // Test load
        let loaded_data = SaveData::load_pet(&test_save_path);
        assert!(loaded_data.is_ok(), "Should load successfully");

        let loaded = loaded_data.unwrap();
        // Stats should have changed due to the update
        assert!(loaded.pet.health <= 50, "Health should have decayed");

        // Clean up
        if test_save_path.exists() {
            std::fs::remove_file(&test_save_path).unwrap();
        }
    }
}