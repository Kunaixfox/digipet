/// QA Tests for Task 86: Optimize rendering performance
///
/// Acceptance Criteria:
/// - UI renders smoothly without flickering
/// - Efficient update cycles
///
/// This module validates that the rendering performance optimizations prevent
/// excessive updates, maintain smooth rendering, and implement efficient
/// update cycle management.

use digipet::pet::Pet;
use digipet::save::SaveData;
use digipet::ui::display_manager::DisplayManager;
use std::time::{Duration, Instant};
use std::thread;

// Helper functions for testing
fn create_test_pet() -> Pet {
    Pet::new()
}

fn create_test_save_data() -> SaveData {
    let pet = create_test_pet();
    let state = pet.calculate_state();
    SaveData::new(pet, state)
}

/// QA Test 1: Verify refresh interval limiting prevents excessive updates
///
/// Tests that the display manager enforces minimum refresh intervals to prevent
/// flickering caused by too-frequent updates.
#[test]
fn test_qa1_refresh_interval_prevents_excessive_updates() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(100));
    let mut pet = create_test_pet();

    // First update should be allowed (forced refresh for new manager)
    assert!(manager.needs_update(&pet), "Initial update should be allowed");

    // Immediate subsequent calls should be blocked by refresh interval
    for attempt in 1..=10 {
        let needs_update = manager.needs_update(&pet);
        assert!(!needs_update,
                "Attempt {}: Should block rapid updates to prevent flickering", attempt);
    }

    // After refresh interval passes, but without changes, should still not update
    // (needs both time_based_refresh AND state_changed)
    thread::sleep(Duration::from_millis(110));
    assert!(!manager.needs_update(&pet),
            "Should not update after interval without pet state changes");

    // After refresh interval passes AND with changes, should update
    pet.set_health(pet.health as i16 - 5);  // Make a change
    assert!(manager.needs_update(&pet),
            "Should update after interval when pet state changes");
}

/// QA Test 2: Verify change detection prevents unnecessary renders
///
/// Tests that the display manager only updates when pet state actually changes,
/// ensuring efficient update cycles.
#[test]
fn test_qa2_change_detection_prevents_unnecessary_renders() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(10));
    let pet = create_test_pet();

    // Initial update
    assert!(manager.needs_update(&pet), "Initial update should be needed");

    // Wait for refresh interval
    thread::sleep(Duration::from_millis(15));

    // No changes to pet - should not need update
    assert!(!manager.needs_update(&pet),
            "Should not update when pet state hasn't changed");

    // Verify multiple calls with no changes continue to be blocked
    for attempt in 1..=5 {
        thread::sleep(Duration::from_millis(15));
        assert!(!manager.needs_update(&pet),
                "Attempt {}: Should not render without pet state changes", attempt);
    }
}

/// QA Test 3: Verify efficient update cycles with state changes
///
/// Tests that updates occur efficiently when needed (state changes) but not when
/// unnecessary, maintaining smooth rendering.
#[test]
fn test_qa3_efficient_update_cycles_with_changes() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(10));
    let mut pet = create_test_pet();

    // Track update efficiency
    let mut update_count = 0;
    let mut change_count = 0;

    // Initial state
    assert!(manager.needs_update(&pet), "Initial update should be needed");
    update_count += 1;

    // Test series of changes with appropriate timing
    let test_changes = vec![
        ("health", 40u8),
        ("happiness", 30u8),
        ("hunger", 70u8),
        ("energy", 80u8),
        ("cleanliness", 20u8),
    ];

    for (stat_name, new_value) in test_changes {
        // Wait for refresh interval
        thread::sleep(Duration::from_millis(15));

        // Make change
        match stat_name {
            "health" => pet.set_health(new_value as i16),
            "happiness" => pet.set_happiness(new_value as i16),
            "hunger" => pet.set_hunger(new_value as i16),
            "energy" => pet.set_energy(new_value as i16),
            "cleanliness" => pet.set_cleanliness(new_value as i16),
            _ => panic!("Unknown stat"),
        }
        change_count += 1;

        // Should need update after change
        let needs_update = manager.needs_update(&pet);
        assert!(needs_update, "Should need update after changing {}", stat_name);
        if needs_update {
            update_count += 1;
        }

        // Immediate second check should not need update (no new changes)
        assert!(!manager.needs_update(&pet),
                "Should not need immediate second update for {}", stat_name);
    }

    // Verify efficient ratio: updates should equal changes + initial update
    assert_eq!(update_count, change_count + 1,
               "Update count ({}) should equal change count ({}) + 1 (initial)",
               update_count, change_count);
}

/// QA Test 4: Verify smooth rendering with default performance settings
///
/// Tests that the default refresh interval (100ms = 10 FPS) provides smooth
/// rendering without being excessive.
#[test]
fn test_qa4_smooth_rendering_with_default_settings() {
    let mut manager = DisplayManager::new();
    let stats = manager.get_stats();

    // Verify default settings are optimized for smooth rendering
    assert_eq!(stats.refresh_interval, Duration::from_millis(100),
               "Default refresh interval should be 100ms (10 FPS) for smooth rendering");

    let mut pet = create_test_pet();

    // Test with a faster timed refresh for testing purposes, but verify with a realistic scenario
    let mut fast_manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(100));

    // Test smooth update pattern over 1 second with regular changes
    let start_time = Instant::now();
    let mut successful_updates = 0;
    let mut blocked_updates = 0;
    let mut change_count = 0;

    // Simulate rendering over 1 second with various changes
    while start_time.elapsed() < Duration::from_secs(1) {
        // Make frequent changes to test update efficiency
        if start_time.elapsed().as_millis() % 150 == 0 {
            pet.set_health((pet.health as i16) - 1);
            change_count += 1;
        }

        if fast_manager.needs_update(&pet) {
            successful_updates += 1;
        } else {
            blocked_updates += 1;
        }

        thread::sleep(Duration::from_millis(10)); // 100 FPS attempt rate
    }

    // Should have reasonable update rate based on changes + timed refresh
    // With 100ms timed refresh, expect ~10 timed updates plus change-based updates
    assert!(successful_updates >= 6 && successful_updates <= 20,
            "Should have 6-20 successful updates in 1 second for smooth rendering, got {} with {} changes",
            successful_updates, change_count);

    // Should block many more updates than allowed (efficiency)
    assert!(blocked_updates > successful_updates * 3,
            "Should block >3x more updates ({}) than allow ({}) for efficiency",
            blocked_updates, successful_updates);
}

/// QA Test 5: Verify timed refresh provides smooth updates without flickering
///
/// Tests that the timed refresh system provides regular updates for smooth
/// rendering without excessive frequency.
#[test]
fn test_qa5_timed_refresh_smooth_updates() {
    let mut manager = DisplayManager::with_timed_refresh_interval(Duration::from_millis(50));
    let pet = create_test_pet();

    // Initial update
    assert!(manager.needs_update(&pet), "Should need initial update");

    // Track timed refresh behavior
    let mut timed_updates = 0;
    let start_time = Instant::now();

    // Test timed refresh over 300ms (should get ~6 updates at 50ms intervals)
    while start_time.elapsed() < Duration::from_millis(300) {
        thread::sleep(Duration::from_millis(10));

        if manager.needs_update(&pet) {
            timed_updates += 1;
        }
    }

    // Should have regular timed updates (approximately 6 in 300ms at 50ms intervals)
    assert!(timed_updates >= 4 && timed_updates <= 8,
            "Should have 4-8 timed updates in 300ms for smooth refresh, got {}",
            timed_updates);
}

/// QA Test 6: Verify no flickering with rapid state changes
///
/// Tests that rapid state changes are handled smoothly without causing
/// flickering through excessive updates.
#[test]
fn test_qa6_no_flickering_with_rapid_changes() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(50));
    let mut pet = create_test_pet();

    // Simulate rapid state changes
    let start_time = Instant::now();
    let mut total_changes = 0;
    let mut successful_updates = 0;

    // Make rapid changes for 200ms
    while start_time.elapsed() < Duration::from_millis(200) {
        // Rapid changes every 5ms
        pet.set_health((pet.health as i16) - 1);
        if pet.health < 10 {
            pet.set_health(50);
        }
        total_changes += 1;

        if manager.needs_update(&pet) {
            successful_updates += 1;
        }

        thread::sleep(Duration::from_millis(5));
    }

    // Should have made many changes
    assert!(total_changes > 30, "Should have made many rapid changes");

    // But only allow limited updates (prevent flickering)
    assert!(successful_updates <= 8,
            "Should limit updates to prevent flickering, got {} updates for {} changes",
            successful_updates, total_changes);

    // Efficiency ratio: should block most rapid updates
    let efficiency_ratio = (total_changes as f64) / (successful_updates as f64);
    assert!(efficiency_ratio >= 5.0,
            "Should block at least 5x more updates than allowed, ratio: {:.2}",
            efficiency_ratio);
}

/// QA Test 7: Verify efficient memory usage with snapshots
///
/// Tests that the pet snapshot system used for change detection is memory
/// efficient and doesn't cause performance issues.
#[test]
fn test_qa7_efficient_memory_usage_with_snapshots() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(1));
    let mut pet = create_test_pet();

    // Initial update to create snapshot
    assert!(manager.needs_update(&pet), "Initial update should create snapshot");

    // Verify snapshot is created and stored
    let stats = manager.get_stats();
    assert!(stats.has_previous_snapshot, "Should have previous snapshot for efficiency");

    // Make many small changes to test snapshot efficiency
    for i in 0..100 {
        thread::sleep(Duration::from_millis(2));

        // Small incremental changes
        pet.evolution_points += 1;
        pet.set_happiness((pet.happiness as i16) + if i % 2 == 0 { 1 } else { -1 });

        // Each change should be detected efficiently
        let needs_update = manager.needs_update(&pet);

        // Should detect changes efficiently through snapshot comparison
        assert!(needs_update, "Iteration {}: Should efficiently detect changes via snapshot", i);

        // Snapshot should be maintained
        let current_stats = manager.get_stats();
        assert!(current_stats.has_previous_snapshot,
                "Iteration {}: Should maintain snapshot for efficient change detection", i);
    }
}

/// QA Test 8: Verify performance under stress conditions
///
/// Tests that the performance optimizations hold up under stress conditions
/// with many rapid changes and update requests.
#[test]
fn test_qa8_performance_under_stress() {
    let mut manager = DisplayManager::with_refresh_interval(Duration::from_millis(20));
    let mut pet = create_test_pet();

    let stress_start = Instant::now();
    let mut operations = 0;
    let mut updates_allowed = 0;
    let mut updates_blocked = 0;

    // Stress test: 1000 operations in rapid succession
    for i in 0..1000 {
        // Vary the changes to stress different paths
        match i % 5 {
            0 => pet.set_health((pet.health as i16) + (i % 3) as i16 - 1),
            1 => pet.set_happiness((pet.happiness as i16) + (i % 3) as i16 - 1),
            2 => pet.set_hunger((pet.hunger as i16) + (i % 3) as i16 - 1),
            3 => pet.set_energy((pet.energy as i16) + (i % 3) as i16 - 1),
            4 => pet.evolution_points += 1,
            _ => unreachable!(),
        }
        operations += 1;

        // Check if update is needed
        if manager.needs_update(&pet) {
            updates_allowed += 1;
        } else {
            updates_blocked += 1;
        }

        // Small delay to allow some refresh intervals to pass
        if i % 100 == 0 {
            thread::sleep(Duration::from_millis(25));
        }
    }

    let total_time = stress_start.elapsed();

    // Performance assertions
    assert!(total_time < Duration::from_secs(2),
            "Stress test should complete quickly, took {:?}", total_time);

    assert_eq!(operations, 1000, "Should complete all operations");

    // Should block most updates for efficiency
    assert!(updates_blocked > updates_allowed * 10,
            "Should block >10x more updates than allow: allowed={}, blocked={}",
            updates_allowed, updates_blocked);

    // Should still allow some updates (not block everything)
    assert!(updates_allowed > 0, "Should allow some updates under stress");
    assert!(updates_allowed < 100, "Should not allow excessive updates under stress");
}

/// QA Test 9: Verify integration of all performance optimizations
///
/// Comprehensive test that validates all performance optimization features
/// work together for smooth, efficient rendering.
#[test]
fn test_qa9_comprehensive_performance_optimization_integration() {
    // Test the complete system with all optimizations enabled
    let mut manager = DisplayManager::new(); // Default optimized settings
    let _pet = create_test_pet();
    let mut save_data = create_test_save_data();

    // Verify all optimization features are present
    let stats = manager.get_stats();
    assert_eq!(stats.refresh_interval, Duration::from_millis(100),
               "Should use optimized refresh interval");
    assert_eq!(stats.timed_refresh_interval, Duration::from_secs(1),
               "Should use optimized timed refresh interval");

    // Track comprehensive performance metrics
    let mut metrics = PerformanceMetrics::new();
    let test_start = Instant::now();

    // Simulate comprehensive usage over 2 seconds
    while test_start.elapsed() < Duration::from_secs(2) {
        let _iteration_start = Instant::now();

        // Simulate various activities
        if test_start.elapsed().as_millis() % 200 == 0 {
            // Periodic stat changes (simulating natural decay)
            save_data.pet.update(0.01);
            save_data.pet_state = save_data.pet.calculate_state();
            metrics.stat_changes += 1;
        }

        if test_start.elapsed().as_millis() % 300 == 0 {
            // Periodic evolution point changes
            save_data.pet.evolution_points += 1;
            metrics.evolution_changes += 1;
        }

        // Check for updates
        let needs_update = manager.needs_update(&save_data.pet);
        if needs_update {
            metrics.updates_allowed += 1;
        } else {
            metrics.updates_blocked += 1;
        }

        metrics.total_operations += 1;

        // Small delay to simulate realistic usage
        thread::sleep(Duration::from_millis(10));
    }

    let total_time = test_start.elapsed();

    // Comprehensive performance validation

    // 1. Smooth rendering: reasonable update frequency
    // With 1-second timed refresh + change-based updates, expect ~1-8 total updates in 2 seconds
    let update_rate = (metrics.updates_allowed as f64) / total_time.as_secs_f64();
    assert!(update_rate >= 0.5 && update_rate <= 10.0,
            "Update rate should be 0.5-10 FPS for efficient rendering, got {:.2} with {} changes",
            update_rate, metrics.stat_changes + metrics.evolution_changes);

    // 2. Efficient update cycles: block more than allow
    let efficiency_ratio = (metrics.updates_blocked as f64) / (metrics.updates_allowed as f64);
    assert!(efficiency_ratio >= 3.0,
            "Should block at least 3x more updates than allow, ratio: {:.2}", efficiency_ratio);

    // 3. Responsive to changes: should have some updates when changes occur
    if metrics.stat_changes > 0 || metrics.evolution_changes > 0 {
        assert!(metrics.updates_allowed > 0, "Should allow updates when changes occur");
    }

    // 4. Performance: operations should complete efficiently
    assert!(total_time < Duration::from_millis(2500),
            "Should complete efficiently, took {:?}", total_time);

    // 5. System integration: all components working together
    assert!(metrics.total_operations > 100, "Should complete many operations");

    // Check final state tracking after the test has run
    let final_stats = manager.get_stats();
    assert!(final_stats.has_previous_snapshot, "Should maintain state tracking after operations");
}

/// Helper struct for tracking performance metrics
struct PerformanceMetrics {
    updates_allowed: u32,
    updates_blocked: u32,
    stat_changes: u32,
    evolution_changes: u32,
    total_operations: u32,
}

impl PerformanceMetrics {
    fn new() -> Self {
        Self {
            updates_allowed: 0,
            updates_blocked: 0,
            stat_changes: 0,
            evolution_changes: 0,
            total_operations: 0,
        }
    }
}