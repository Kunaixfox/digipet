/// Tests for TUI dependencies in Cargo.toml
/// Verifies that ratatui and crossterm dependencies are added with appropriate versions

use std::fs;

#[test]
fn test_ratatui_dependency_exists() {
    let cargo_content = fs::read_to_string("Cargo.toml")
        .expect("Failed to read Cargo.toml");

    // Check that ratatui dependency exists and is not commented out
    let has_ratatui = cargo_content.lines()
        .any(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("ratatui") &&
            !trimmed.starts_with("#") &&
            trimmed.contains("=")
        });

    assert!(has_ratatui, "ratatui dependency not found in Cargo.toml or is commented out");

    // Verify it has a version
    let ratatui_line = cargo_content.lines()
        .find(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("ratatui") &&
            !trimmed.starts_with("#") &&
            trimmed.contains("=")
        })
        .expect("ratatui dependency line not found");

    // Check for version string (should contain quotes indicating a version)
    assert!(ratatui_line.contains("\""), "ratatui dependency should have a version specified");

    // Verify it's a reasonable version (0.20+ is current as of 2024)
    let version_part = ratatui_line.split("=").nth(1)
        .expect("Version not found after =")
        .trim()
        .trim_matches('"')
        .trim_matches('\'');

    // Parse version number - should be 0.20 or higher
    if let Some(version) = version_part.split('.').next() {
        if let Some(minor) = version_part.split('.').nth(1) {
            let major: f32 = version.parse().unwrap_or(0.0);
            let minor_num: f32 = minor.parse().unwrap_or(0.0);
            let version_float = major + minor_num / 100.0;

            assert!(version_float >= 0.20, "ratatui version should be 0.20 or higher, got {}", version_part);
        }
    }
}

#[test]
fn test_crossterm_dependency_exists() {
    let cargo_content = fs::read_to_string("Cargo.toml")
        .expect("Failed to read Cargo.toml");

    // Check that crossterm dependency exists and is not commented out
    let has_crossterm = cargo_content.lines()
        .any(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("crossterm") &&
            !trimmed.starts_with("#") &&
            trimmed.contains("=")
        });

    assert!(has_crossterm, "crossterm dependency not found in Cargo.toml or is commented out");

    // Verify it has a version
    let crossterm_line = cargo_content.lines()
        .find(|line| {
            let trimmed = line.trim();
            trimmed.starts_with("crossterm") &&
            !trimmed.starts_with("#") &&
            trimmed.contains("=")
        })
        .expect("crossterm dependency line not found");

    // Check for version string (should contain quotes indicating a version)
    assert!(crossterm_line.contains("\""), "crossterm dependency should have a version specified");

    // Verify it's a reasonable version (0.25+ is current as of 2024)
    let version_part = crossterm_line.split("=").nth(1)
        .expect("Version not found after =")
        .trim()
        .trim_matches('"')
        .trim_matches('\'');

    // Parse version number - should be 0.25 or higher
    if let Some(version) = version_part.split('.').next() {
        if let Some(minor) = version_part.split('.').nth(1) {
            let major: f32 = version.parse().unwrap_or(0.0);
            let minor_num: f32 = minor.parse().unwrap_or(0.0);
            let version_float = major + minor_num / 100.0;

            assert!(version_float >= 0.25, "crossterm version should be 0.25 or higher, got {}", version_part);
        }
    }
}

#[test]
fn test_tui_dependencies_in_dependencies_section() {
    let cargo_content = fs::read_to_string("Cargo.toml")
        .expect("Failed to read Cargo.toml");

    // Find the [dependencies] section
    let mut in_dependencies_section = false;
    let mut found_ratatui = false;
    let mut found_crossterm = false;

    for line in cargo_content.lines() {
        let trimmed = line.trim();

        // Check if we're entering dependencies section
        if trimmed == "[dependencies]" {
            in_dependencies_section = true;
            continue;
        }

        // Check if we're leaving dependencies section (entering new section)
        if trimmed.starts_with("[") && trimmed != "[dependencies]" {
            in_dependencies_section = false;
            continue;
        }

        // If we're in dependencies section, look for our dependencies
        if in_dependencies_section {
            if trimmed.starts_with("ratatui") && !trimmed.starts_with("#") {
                found_ratatui = true;
            }
            if trimmed.starts_with("crossterm") && !trimmed.starts_with("#") {
                found_crossterm = true;
            }
        }
    }

    assert!(found_ratatui, "ratatui should be in the [dependencies] section and not commented out");
    assert!(found_crossterm, "crossterm should be in the [dependencies] section and not commented out");
}

#[test]
fn test_cargo_toml_is_valid() {
    // This test ensures that after adding dependencies, Cargo.toml is still valid
    // by attempting to read it as TOML-like structure
    let cargo_content = fs::read_to_string("Cargo.toml")
        .expect("Failed to read Cargo.toml");

    // Basic validation - should have required sections
    assert!(cargo_content.contains("[package]"), "Cargo.toml should contain [package] section");
    assert!(cargo_content.contains("[dependencies]"), "Cargo.toml should contain [dependencies] section");

    // Should not have malformed lines (basic check)
    for (line_num, line) in cargo_content.lines().enumerate() {
        if !line.trim().is_empty() && !line.starts_with("#") && !line.starts_with("[") {
            assert!(line.contains("=") || line.starts_with(" ") || line.starts_with("\t"),
                    "Line {} appears malformed: {}", line_num + 1, line);
        }
    }
}