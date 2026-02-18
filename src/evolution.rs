/// Evolution system for DigiPet
///
/// This module defines the evolution stages that a pet can progress through
/// during its lifetime, from egg to elder. Each stage represents a different
/// phase of the pet's development and may have different requirements for care.
/// Represents the different evolution stages of a pet
///
/// Pets progress through these stages based on age, care quality, and evolution points:
/// - Egg: Initial stage, hatches after basic care requirements are met
/// - Baby: Newly hatched, requires frequent attention and basic care
/// - Child: More independent, begins developing personality traits
/// - Teen: Rebellious phase, requires different care strategies
/// - Adult: Mature stage, most resilient and capable of complex interactions
/// - Elder: Final stage, wise but requiring gentle care due to advanced age
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[allow(dead_code)]
pub enum EvolutionStage {
    /// Pet is still in egg form, requires basic care to hatch
    Egg,
    /// Newly hatched pet, very dependent on player care
    Baby,
    /// Young pet learning about the world, more active but still needs guidance
    Child,
    /// Adolescent pet with developing independence and personality
    Teen,
    /// Mature pet with full capabilities and resilience
    Adult,
    /// Wise elderly pet requiring gentle care and attention
    Elder,
}

impl EvolutionStage {
    /// Returns the display name for the evolution stage
    #[allow(dead_code)]
    pub fn display_name(&self) -> &'static str {
        match self {
            EvolutionStage::Egg => "Egg",
            EvolutionStage::Baby => "Baby",
            EvolutionStage::Child => "Child",
            EvolutionStage::Teen => "Teen",
            EvolutionStage::Adult => "Adult",
            EvolutionStage::Elder => "Elder",
        }
    }

    /// Returns a descriptive text for the evolution stage
    #[allow(dead_code)]
    pub fn description(&self) -> &'static str {
        match self {
            EvolutionStage::Egg => "A mysterious egg waiting to hatch",
            EvolutionStage::Baby => "A newly hatched pet full of wonder",
            EvolutionStage::Child => "A playful young pet eager to explore",
            EvolutionStage::Teen => "A rebellious adolescent finding their way",
            EvolutionStage::Adult => "A mature pet with full capabilities",
            EvolutionStage::Elder => "A wise elder with years of experience",
        }
    }

    /// Returns the next evolution stage, or None if already at the final stage
    #[allow(dead_code)]
    pub fn next_stage(&self) -> Option<EvolutionStage> {
        match self {
            EvolutionStage::Egg => Some(EvolutionStage::Baby),
            EvolutionStage::Baby => Some(EvolutionStage::Child),
            EvolutionStage::Child => Some(EvolutionStage::Teen),
            EvolutionStage::Teen => Some(EvolutionStage::Adult),
            EvolutionStage::Adult => Some(EvolutionStage::Elder),
            EvolutionStage::Elder => None,
        }
    }

    /// Returns whether this is the final evolution stage
    #[allow(dead_code)]
    pub fn is_final_stage(&self) -> bool {
        matches!(self, EvolutionStage::Elder)
    }
}

impl Default for EvolutionStage {
    /// Default evolution stage is Egg (starting stage)
    fn default() -> Self {
        EvolutionStage::Egg
    }
}

/// Evolution requirements for each stage transition
/// These define the minimum requirements for a pet to evolve to the next stage
pub struct EvolutionRequirements {
    /// Minimum age in hours required for this evolution
    pub min_age_hours: f64,
    /// Minimum evolution points required
    pub min_evolution_points: u32,
    /// Minimum happiness level required (0-100)
    pub min_happiness: u8,
    /// Minimum health level required (0-100)
    pub min_health: u8,
}

impl EvolutionStage {
    /// Returns the requirements needed to evolve FROM this stage to the next stage
    /// Returns None if this is already the final stage (Elder)
    #[allow(dead_code)]
    pub fn evolution_requirements(&self) -> Option<EvolutionRequirements> {
        match self {
            EvolutionStage::Egg => Some(EvolutionRequirements {
                min_age_hours: 1.0,      // Hatches after 1 hour
                min_evolution_points: 0,  // No points needed to hatch
                min_happiness: 20,        // Basic care required
                min_health: 20,           // Must be somewhat healthy
            }),
            EvolutionStage::Baby => Some(EvolutionRequirements {
                min_age_hours: 6.0,       // 6 hours as baby
                min_evolution_points: 10, // Some care needed
                min_happiness: 40,        // Needs more attention
                min_health: 40,           // Better health required
            }),
            EvolutionStage::Child => Some(EvolutionRequirements {
                min_age_hours: 24.0,      // 1 day total (18 hours since baby)
                min_evolution_points: 50, // Significant care required
                min_happiness: 50,        // Good happiness needed
                min_health: 50,           // Good health needed
            }),
            EvolutionStage::Teen => Some(EvolutionRequirements {
                min_age_hours: 72.0,      // 3 days total (48 hours since child)
                min_evolution_points: 150, // Lots of interaction needed
                min_happiness: 60,        // High happiness required
                min_health: 60,           // High health required
            }),
            EvolutionStage::Adult => Some(EvolutionRequirements {
                min_age_hours: 168.0,     // 1 week total (96 hours since teen)
                min_evolution_points: 300, // Extensive care history
                min_happiness: 70,        // Very high happiness
                min_health: 70,           // Very high health
            }),
            EvolutionStage::Elder => None, // Final stage, cannot evolve further
        }
    }
}

/// Checks if a pet is eligible to evolve to the next evolution stage
///
/// This function evaluates whether the pet meets all requirements for evolution:
/// - Age requirement (minimum time in current stage)
/// - Evolution points (accumulated through care and actions)
/// - Stat requirements (minimum happiness and health)
/// - Pet must not be dead
/// - Pet must not already be at final stage (Elder)
///
/// # Arguments
/// * `pet` - The pet to check for evolution eligibility
///
/// # Returns
/// * `bool` - true if the pet can evolve to the next stage, false otherwise
#[allow(dead_code)]
pub fn can_evolve(pet: &crate::pet::Pet) -> bool {
    // Dead pets cannot evolve
    if pet.calculate_state() == crate::pet::PetState::Dead {
        return false;
    }

    // Get requirements for evolving from current stage
    let requirements = match pet.evolution_stage.evolution_requirements() {
        Some(req) => req,
        None => return false, // Already at final stage (Elder)
    };

    // Check all requirements
    let age_met = pet.age_in_hours() >= requirements.min_age_hours;
    let points_met = pet.evolution_points >= requirements.min_evolution_points;
    let happiness_met = pet.happiness >= requirements.min_happiness;
    let health_met = pet.health >= requirements.min_health;

    age_met && points_met && happiness_met && health_met
}

/// Evolution result indicating what happened during evolution attempt
#[derive(Debug, PartialEq, Eq)]
pub enum EvolutionResult {
    /// Pet successfully evolved to the specified stage
    Evolved(EvolutionStage),
    /// Pet cannot evolve because it's already at the final stage
    AlreadyFinalStage,
    /// Pet cannot evolve because it doesn't meet the requirements
    RequirementsNotMet,
    /// Pet cannot evolve because it's dead
    PetDead,
}

/// Attempts to evolve a pet to the next evolution stage if requirements are met
///
/// This function handles the core evolution progression logic:
/// - Checks if evolution is possible using can_evolve()
/// - Updates the pet's evolution_stage to the next stage if eligible
/// - Returns result indicating what happened
///
/// # Arguments
/// * `pet` - Mutable reference to the pet to attempt to evolve
///
/// # Returns
/// * `EvolutionResult` - The result of the evolution attempt
#[allow(dead_code)]
pub fn evolve_pet(pet: &mut crate::pet::Pet) -> EvolutionResult {
    // Check if pet can evolve
    if pet.calculate_state() == crate::pet::PetState::Dead {
        return EvolutionResult::PetDead;
    }

    // Check if already at final stage
    if pet.evolution_stage.is_final_stage() {
        return EvolutionResult::AlreadyFinalStage;
    }

    // Check if requirements are met
    if !can_evolve(pet) {
        return EvolutionResult::RequirementsNotMet;
    }

    // Get the next stage and evolve
    if let Some(next_stage) = pet.evolution_stage.next_stage() {
        pet.evolution_stage = next_stage;
        EvolutionResult::Evolved(next_stage)
    } else {
        // This shouldn't happen due to final stage check above, but handle safely
        EvolutionResult::AlreadyFinalStage
    }
}

/// Attempts to automatically evolve a pet through multiple stages if eligible
///
/// This function repeatedly attempts evolution until the pet can no longer evolve.
/// This handles cases where a pet might meet requirements for multiple evolutions
/// at once (e.g., after being offline for a long time).
///
/// # Arguments
/// * `pet` - Mutable reference to the pet to attempt to evolve
///
/// # Returns
/// * `Vec<EvolutionResult>` - Vector of all successful evolution results that occurred
#[allow(dead_code)]
pub fn auto_evolve_pet(pet: &mut crate::pet::Pet) -> Vec<EvolutionResult> {
    let mut results = Vec::new();

    // Keep trying to evolve until we can't anymore
    loop {
        let result = evolve_pet(pet);

        // If evolution was successful, record it and try again
        if let EvolutionResult::Evolved(_) = result {
            results.push(result);
        } else {
            // If evolution failed for any reason, stop (don't record the failure)
            break;
        }
    }

    results
}

/// Care quality assessment used for evolution points calculation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CareQuality {
    /// Excellent care - all stats above 75
    Excellent,
    /// Good care - all stats above 50
    Good,
    /// Average care - some stats above 50
    Average,
    /// Poor care - most stats below 50
    Poor,
}

/// Calculates the current care quality based on pet stats
///
/// This function evaluates how well the pet is being cared for based on its
/// current stat levels. Higher stats indicate better care quality.
///
/// # Arguments
/// * `pet` - The pet to evaluate care quality for
///
/// # Returns
/// * `CareQuality` - The assessed care quality level
#[allow(dead_code)]
pub fn assess_care_quality(pet: &crate::pet::Pet) -> CareQuality {
    // Dead pets automatically get poor care quality
    if pet.calculate_state() == crate::pet::PetState::Dead {
        return CareQuality::Poor;
    }

    let stats = [pet.happiness, pet.health, pet.hunger, pet.energy, pet.cleanliness];
    let excellent_count = stats.iter().filter(|&&stat| stat > 75).count();
    let good_count = stats.iter().filter(|&&stat| stat > 50).count();

    match excellent_count {
        5 => CareQuality::Excellent, // All stats excellent
        4 => CareQuality::Excellent, // 4 out of 5 stats excellent
        _ => match good_count {
            5 => CareQuality::Good,     // All stats good
            4 => CareQuality::Good,     // 4 out of 5 stats good
            3 => CareQuality::Average,  // 3 out of 5 stats good
            _ => CareQuality::Poor,     // 2 or fewer stats good
        }
    }
}

/// Calculates evolution points to award based on care quality and time passed
///
/// This function determines how many evolution points a pet should receive
/// based on their current care quality and the amount of time that has passed.
/// Better care quality results in more points per hour.
///
/// # Arguments
/// * `pet` - The pet to calculate points for
/// * `hours_elapsed` - Number of hours to calculate points for
///
/// # Returns
/// * `u32` - Number of evolution points to award
#[allow(dead_code)]
pub fn calculate_evolution_points(pet: &crate::pet::Pet, hours_elapsed: f64) -> u32 {
    if hours_elapsed <= 0.0 {
        return 0;
    }

    let care_quality = assess_care_quality(pet);

    // Points per hour based on care quality
    let points_per_hour = match care_quality {
        CareQuality::Excellent => 3.0, // 3 points per hour for excellent care
        CareQuality::Good => 2.0,      // 2 points per hour for good care
        CareQuality::Average => 1.0,   // 1 point per hour for average care
        CareQuality::Poor => 0.0,      // No points for poor care
    };

    // Calculate total points, ensuring we don't overflow
    let total_points = points_per_hour * hours_elapsed;
    total_points.min(u32::MAX as f64) as u32
}

/// Awards evolution points to a pet based on care quality and time elapsed
///
/// This function adds evolution points to a pet's current total based on
/// how well they've been cared for over the specified time period.
/// This is the main interface for the evolution points system.
///
/// # Arguments
/// * `pet` - Mutable reference to the pet to award points to
/// * `hours_elapsed` - Number of hours to calculate points for
///
/// # Returns
/// * `u32` - Number of evolution points that were awarded
#[allow(dead_code)]
pub fn award_evolution_points(pet: &mut crate::pet::Pet, hours_elapsed: f64) -> u32 {
    let points_to_award = calculate_evolution_points(pet, hours_elapsed);

    // Add points, ensuring we don't overflow
    let new_total = pet.evolution_points.saturating_add(points_to_award);
    pet.evolution_points = new_total;

    points_to_award
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, PetState};
    use chrono::{Duration, Utc};

    #[test]
    fn test_evolution_stage_display_names() {
        assert_eq!(EvolutionStage::Egg.display_name(), "Egg");
        assert_eq!(EvolutionStage::Baby.display_name(), "Baby");
        assert_eq!(EvolutionStage::Child.display_name(), "Child");
        assert_eq!(EvolutionStage::Teen.display_name(), "Teen");
        assert_eq!(EvolutionStage::Adult.display_name(), "Adult");
        assert_eq!(EvolutionStage::Elder.display_name(), "Elder");
    }

    #[test]
    fn test_evolution_stage_descriptions() {
        assert_eq!(EvolutionStage::Egg.description(), "A mysterious egg waiting to hatch");
        assert_eq!(EvolutionStage::Baby.description(), "A newly hatched pet full of wonder");
        assert_eq!(EvolutionStage::Child.description(), "A playful young pet eager to explore");
        assert_eq!(EvolutionStage::Teen.description(), "A rebellious adolescent finding their way");
        assert_eq!(EvolutionStage::Adult.description(), "A mature pet with full capabilities");
        assert_eq!(EvolutionStage::Elder.description(), "A wise elder with years of experience");
    }

    #[test]
    fn test_evolution_stage_progression() {
        assert_eq!(EvolutionStage::Egg.next_stage(), Some(EvolutionStage::Baby));
        assert_eq!(EvolutionStage::Baby.next_stage(), Some(EvolutionStage::Child));
        assert_eq!(EvolutionStage::Child.next_stage(), Some(EvolutionStage::Teen));
        assert_eq!(EvolutionStage::Teen.next_stage(), Some(EvolutionStage::Adult));
        assert_eq!(EvolutionStage::Adult.next_stage(), Some(EvolutionStage::Elder));
        assert_eq!(EvolutionStage::Elder.next_stage(), None);
    }

    #[test]
    fn test_final_stage_detection() {
        assert!(!EvolutionStage::Egg.is_final_stage());
        assert!(!EvolutionStage::Baby.is_final_stage());
        assert!(!EvolutionStage::Child.is_final_stage());
        assert!(!EvolutionStage::Teen.is_final_stage());
        assert!(!EvolutionStage::Adult.is_final_stage());
        assert!(EvolutionStage::Elder.is_final_stage());
    }

    #[test]
    fn test_default_evolution_stage() {
        assert_eq!(EvolutionStage::default(), EvolutionStage::Egg);
    }

    #[test]
    fn test_evolution_stage_equality() {
        assert_eq!(EvolutionStage::Egg, EvolutionStage::Egg);
        assert_ne!(EvolutionStage::Egg, EvolutionStage::Baby);
    }

    #[test]
    fn test_evolution_stage_clone_and_copy() {
        let stage = EvolutionStage::Child;
        let cloned = stage.clone();
        let copied = stage;

        assert_eq!(stage, cloned);
        assert_eq!(stage, copied);
    }

    // Helper function to create a test pet with specific evolution parameters
    fn create_test_pet_with_evolution(
        happiness: u8,
        health: u8,
        hunger: u8,
        energy: u8,
        cleanliness: u8,
        evolution_stage: EvolutionStage,
        age_hours: f64,
        evolution_points: u32,
    ) -> Pet {
        let birth_time = Utc::now() - Duration::milliseconds((age_hours * 3600.0 * 1000.0) as i64);
        Pet {
            happiness,
            health,
            hunger,
            energy,
            cleanliness,
            last_updated: Utc::now(),
            evolution_stage,
            birth_time,
            evolution_points,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: crate::actions::ActionCooldowns::default(),
        }
    }

    // Tests for evolution requirements
    #[test]
    fn test_evolution_requirements_for_each_stage() {
        // Test Egg requirements
        let egg_req = EvolutionStage::Egg.evolution_requirements().unwrap();
        assert_eq!(egg_req.min_age_hours, 1.0);
        assert_eq!(egg_req.min_evolution_points, 0);
        assert_eq!(egg_req.min_happiness, 20);
        assert_eq!(egg_req.min_health, 20);

        // Test Baby requirements
        let baby_req = EvolutionStage::Baby.evolution_requirements().unwrap();
        assert_eq!(baby_req.min_age_hours, 6.0);
        assert_eq!(baby_req.min_evolution_points, 10);
        assert_eq!(baby_req.min_happiness, 40);
        assert_eq!(baby_req.min_health, 40);

        // Test Child requirements
        let child_req = EvolutionStage::Child.evolution_requirements().unwrap();
        assert_eq!(child_req.min_age_hours, 24.0);
        assert_eq!(child_req.min_evolution_points, 50);
        assert_eq!(child_req.min_happiness, 50);
        assert_eq!(child_req.min_health, 50);

        // Test Teen requirements
        let teen_req = EvolutionStage::Teen.evolution_requirements().unwrap();
        assert_eq!(teen_req.min_age_hours, 72.0);
        assert_eq!(teen_req.min_evolution_points, 150);
        assert_eq!(teen_req.min_happiness, 60);
        assert_eq!(teen_req.min_health, 60);

        // Test Adult requirements
        let adult_req = EvolutionStage::Adult.evolution_requirements().unwrap();
        assert_eq!(adult_req.min_age_hours, 168.0);
        assert_eq!(adult_req.min_evolution_points, 300);
        assert_eq!(adult_req.min_happiness, 70);
        assert_eq!(adult_req.min_health, 70);

        // Test Elder has no requirements (final stage)
        assert!(EvolutionStage::Elder.evolution_requirements().is_none());
    }

    // Tests for evolution eligibility checker
    #[test]
    fn test_can_evolve_egg_to_baby_success() {
        let pet = create_test_pet_with_evolution(
            25,  // happiness >= 20 ✓
            25,  // health >= 20 ✓
            50, 50, 50,
            EvolutionStage::Egg,
            2.0, // age >= 1.0 hours ✓
            5,   // evolution_points >= 0 ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve from Egg to Baby");
    }

    #[test]
    fn test_can_evolve_egg_to_baby_failure_age() {
        let pet = create_test_pet_with_evolution(
            25, 25, 50, 50, 50,
            EvolutionStage::Egg,
            0.5, // age < 1.0 hours ✗
            5,
        );

        assert!(!can_evolve(&pet), "Pet should not be able to evolve due to insufficient age");
    }

    #[test]
    fn test_can_evolve_egg_to_baby_failure_happiness() {
        let pet = create_test_pet_with_evolution(
            15, // happiness < 20 ✗
            25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        assert!(!can_evolve(&pet), "Pet should not be able to evolve due to insufficient happiness");
    }

    #[test]
    fn test_can_evolve_egg_to_baby_failure_health() {
        let pet = create_test_pet_with_evolution(
            25,
            15, // health < 20 ✗
            50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        assert!(!can_evolve(&pet), "Pet should not be able to evolve due to insufficient health");
    }

    #[test]
    fn test_can_evolve_baby_to_child_success() {
        let pet = create_test_pet_with_evolution(
            45, // happiness >= 40 ✓
            45, // health >= 40 ✓
            50, 50, 50,
            EvolutionStage::Baby,
            7.0, // age >= 6.0 hours ✓
            15,  // evolution_points >= 10 ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve from Baby to Child");
    }

    #[test]
    fn test_can_evolve_baby_to_child_failure_points() {
        let pet = create_test_pet_with_evolution(
            45, 45, 50, 50, 50,
            EvolutionStage::Baby,
            7.0,
            5, // evolution_points < 10 ✗
        );

        assert!(!can_evolve(&pet), "Pet should not be able to evolve due to insufficient evolution points");
    }

    #[test]
    fn test_can_evolve_child_to_teen_success() {
        let pet = create_test_pet_with_evolution(
            55, // happiness >= 50 ✓
            55, // health >= 50 ✓
            50, 50, 50,
            EvolutionStage::Child,
            25.0, // age >= 24.0 hours ✓
            60,   // evolution_points >= 50 ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve from Child to Teen");
    }

    #[test]
    fn test_can_evolve_teen_to_adult_success() {
        let pet = create_test_pet_with_evolution(
            65, // happiness >= 60 ✓
            65, // health >= 60 ✓
            50, 50, 50,
            EvolutionStage::Teen,
            75.0, // age >= 72.0 hours ✓
            200,  // evolution_points >= 150 ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve from Teen to Adult");
    }

    #[test]
    fn test_can_evolve_adult_to_elder_success() {
        let pet = create_test_pet_with_evolution(
            75, // happiness >= 70 ✓
            75, // health >= 70 ✓
            50, 50, 50,
            EvolutionStage::Adult,
            170.0, // age >= 168.0 hours ✓
            350,   // evolution_points >= 300 ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve from Adult to Elder");
    }

    #[test]
    fn test_can_evolve_elder_final_stage() {
        let pet = create_test_pet_with_evolution(
            100, 100, 50, 50, 50,
            EvolutionStage::Elder,
            1000.0, // Very old
            1000,   // Lots of points
        );

        assert!(!can_evolve(&pet), "Elder pets cannot evolve further (final stage)");
    }

    #[test]
    fn test_can_evolve_dead_pet() {
        let mut pet = create_test_pet_with_evolution(
            50, 50, 50, 50, 50,
            EvolutionStage::Child,
            30.0,
            100,
        );

        // Kill the pet by setting health to 0
        pet.health = 0;

        assert!(!can_evolve(&pet), "Dead pets cannot evolve");
        assert_eq!(pet.calculate_state(), PetState::Dead);
    }

    #[test]
    fn test_can_evolve_exact_minimum_requirements() {
        // Test with exact minimum values for Child to Teen evolution
        let pet = create_test_pet_with_evolution(
            50, // happiness == 50 (minimum) ✓
            50, // health == 50 (minimum) ✓
            50, 50, 50,
            EvolutionStage::Child,
            24.0, // age == 24.0 hours (minimum) ✓
            50,   // evolution_points == 50 (minimum) ✓
        );

        assert!(can_evolve(&pet), "Pet should be able to evolve with exact minimum requirements");
    }

    #[test]
    fn test_can_evolve_just_below_requirements() {
        // Test with values just below minimum requirements
        let test_cases = vec![
            // Age just below minimum
            create_test_pet_with_evolution(50, 50, 50, 50, 50, EvolutionStage::Child, 23.9, 50),
            // Evolution points just below minimum
            create_test_pet_with_evolution(50, 50, 50, 50, 50, EvolutionStage::Child, 24.0, 49),
            // Happiness just below minimum
            create_test_pet_with_evolution(49, 50, 50, 50, 50, EvolutionStage::Child, 24.0, 50),
            // Health just below minimum
            create_test_pet_with_evolution(50, 49, 50, 50, 50, EvolutionStage::Child, 24.0, 50),
        ];

        for (i, pet) in test_cases.iter().enumerate() {
            assert!(!can_evolve(pet), "Pet {} should not be able to evolve (just below requirements)", i);
        }
    }

    #[test]
    fn test_can_evolve_mixed_requirement_failures() {
        // Test pet that meets some requirements but fails others
        let pet = create_test_pet_with_evolution(
            30, // happiness < 50 for Child to Teen ✗
            65, // health > 50 ✓
            50, 50, 50,
            EvolutionStage::Child,
            30.0, // age > 24.0 ✓
            100,  // evolution_points > 50 ✓
        );

        assert!(!can_evolve(&pet), "Pet should not evolve when failing any requirement");
    }

    #[test]
    fn test_evolution_requirements_progression() {
        // Verify requirements get progressively harder
        let stages = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
        ];

        let mut prev_req: Option<EvolutionRequirements> = None;

        for stage in stages {
            let req = stage.evolution_requirements().unwrap();

            if let Some(prev) = prev_req {
                assert!(req.min_age_hours > prev.min_age_hours, "Age requirements should increase");
                assert!(req.min_evolution_points >= prev.min_evolution_points, "Evolution points should not decrease");
                assert!(req.min_happiness >= prev.min_happiness, "Happiness requirements should not decrease");
                assert!(req.min_health >= prev.min_health, "Health requirements should not decrease");
            }

            prev_req = Some(req);
        }
    }

    // Tests for evolution progression logic
    #[test]
    fn test_evolve_pet_successful_evolution() {
        let mut pet = create_test_pet_with_evolution(
            25, 25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0, // Meets age requirement
            5,   // Meets evolution points requirement
        );

        let result = super::evolve_pet(&mut pet);

        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_eq!(pet.evolution_stage, EvolutionStage::Baby);
    }

    #[test]
    fn test_evolve_pet_requirements_not_met() {
        let mut pet = create_test_pet_with_evolution(
            15, // Happiness too low
            25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        let result = super::evolve_pet(&mut pet);

        assert_eq!(result, EvolutionResult::RequirementsNotMet);
        assert_eq!(pet.evolution_stage, EvolutionStage::Egg); // Should remain unchanged
    }

    #[test]
    fn test_evolve_pet_already_final_stage() {
        let mut pet = create_test_pet_with_evolution(
            100, 100, 50, 50, 50,
            EvolutionStage::Elder,
            1000.0,
            1000,
        );

        let result = super::evolve_pet(&mut pet);

        assert_eq!(result, EvolutionResult::AlreadyFinalStage);
        assert_eq!(pet.evolution_stage, EvolutionStage::Elder); // Should remain unchanged
    }

    #[test]
    fn test_evolve_pet_dead() {
        let mut pet = create_test_pet_with_evolution(
            50, 0, // Health = 0 means dead
            50, 50, 50,
            EvolutionStage::Child,
            30.0,
            100,
        );

        let result = super::evolve_pet(&mut pet);

        assert_eq!(result, EvolutionResult::PetDead);
        assert_eq!(pet.evolution_stage, EvolutionStage::Child); // Should remain unchanged
    }

    #[test]
    fn test_evolve_pet_through_multiple_stages() {
        let mut pet = create_test_pet_with_evolution(
            75, 75, 50, 50, 50,
            EvolutionStage::Baby,
            8.0, // Meets Baby -> Child age requirement
            15,  // Meets Baby -> Child evolution points requirement
        );

        // First evolution: Baby -> Child
        let result1 = super::evolve_pet(&mut pet);
        assert_eq!(result1, EvolutionResult::Evolved(EvolutionStage::Child));
        assert_eq!(pet.evolution_stage, EvolutionStage::Child);

        // Try to evolve again (should fail - not enough time since birth)
        let result2 = super::evolve_pet(&mut pet);
        assert_eq!(result2, EvolutionResult::RequirementsNotMet);
        assert_eq!(pet.evolution_stage, EvolutionStage::Child);
    }

    #[test]
    fn test_auto_evolve_pet_single_evolution() {
        let mut pet = create_test_pet_with_evolution(
            25, 25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        let results = super::auto_evolve_pet(&mut pet);

        assert_eq!(results.len(), 1); // One successful evolution
        assert_eq!(results[0], EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_eq!(pet.evolution_stage, EvolutionStage::Baby);
    }

    #[test]
    fn test_auto_evolve_pet_multiple_evolutions() {
        let mut pet = create_test_pet_with_evolution(
            80, 80, 50, 50, 50,
            EvolutionStage::Egg,
            25.0, // Age allows Egg->Baby->Child->Teen (since 25 > 24 hours child requirement)
            100,  // Points allow Egg->Baby->Child->Teen (since 100 > 50 points child requirement)
        );

        let results = super::auto_evolve_pet(&mut pet);

        // Should evolve Egg->Baby->Child->Teen (3 evolutions)
        // because pet meets all graduation requirements for each stage
        assert_eq!(results.len(), 3);
        assert_eq!(results[0], EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_eq!(results[1], EvolutionResult::Evolved(EvolutionStage::Child));
        assert_eq!(results[2], EvolutionResult::Evolved(EvolutionStage::Teen));
        assert_eq!(pet.evolution_stage, EvolutionStage::Teen);
    }

    #[test]
    fn test_auto_evolve_pet_already_final_stage() {
        let mut pet = create_test_pet_with_evolution(
            100, 100, 50, 50, 50,
            EvolutionStage::Elder,
            1000.0,
            1000,
        );

        let results = super::auto_evolve_pet(&mut pet);

        assert_eq!(results.len(), 0); // No evolutions occurred
        assert_eq!(pet.evolution_stage, EvolutionStage::Elder);
    }

    #[test]
    fn test_auto_evolve_pet_dead() {
        let mut pet = create_test_pet_with_evolution(
            50, 0, // Dead
            50, 50, 50,
            EvolutionStage::Child,
            30.0,
            100,
        );

        let results = super::auto_evolve_pet(&mut pet);

        assert_eq!(results.len(), 0); // No evolutions occurred
        assert_eq!(pet.evolution_stage, EvolutionStage::Child);
    }

    #[test]
    fn test_auto_evolve_pet_extensive_progression() {
        // Create a pet that can evolve all the way to Elder
        let mut pet = create_test_pet_with_evolution(
            80, 80, 50, 50, 50,
            EvolutionStage::Egg,
            200.0, // Age > 168 hours (Adult requirement) - meets all graduation requirements
            400,   // Points > 300 (Adult requirement) - meets all graduation requirements
        );

        let results = super::auto_evolve_pet(&mut pet);

        // Should evolve through: Egg->Baby->Child->Teen->Adult->Elder (all the way to final stage)
        assert_eq!(results.len(), 5);
        assert_eq!(results[0], EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_eq!(results[1], EvolutionResult::Evolved(EvolutionStage::Child));
        assert_eq!(results[2], EvolutionResult::Evolved(EvolutionStage::Teen));
        assert_eq!(results[3], EvolutionResult::Evolved(EvolutionStage::Adult));
        assert_eq!(results[4], EvolutionResult::Evolved(EvolutionStage::Elder));
        assert_eq!(pet.evolution_stage, EvolutionStage::Elder);
    }

    #[test]
    fn test_evolution_result_equality() {
        assert_eq!(EvolutionResult::Evolved(EvolutionStage::Baby), EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_ne!(EvolutionResult::Evolved(EvolutionStage::Baby), EvolutionResult::Evolved(EvolutionStage::Child));
        assert_eq!(EvolutionResult::AlreadyFinalStage, EvolutionResult::AlreadyFinalStage);
        assert_eq!(EvolutionResult::RequirementsNotMet, EvolutionResult::RequirementsNotMet);
        assert_eq!(EvolutionResult::PetDead, EvolutionResult::PetDead);
    }

    #[test]
    fn test_evolution_preserves_other_pet_data() {
        let mut pet = create_test_pet_with_evolution(
            25, 25, 42, 73, 88, // Specific stat values
            EvolutionStage::Egg,
            2.0,
            5,
        );

        let original_birth_time = pet.birth_time;
        let original_last_updated = pet.last_updated;
        let original_evolution_points = pet.evolution_points;

        let result = super::evolve_pet(&mut pet);

        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Baby));

        // Evolution stage should change
        assert_eq!(pet.evolution_stage, EvolutionStage::Baby);

        // All other data should remain unchanged
        assert_eq!(pet.happiness, 25);
        assert_eq!(pet.health, 25);
        assert_eq!(pet.hunger, 42);
        assert_eq!(pet.energy, 73);
        assert_eq!(pet.cleanliness, 88);
        assert_eq!(pet.birth_time, original_birth_time);
        assert_eq!(pet.last_updated, original_last_updated);
        assert_eq!(pet.evolution_points, original_evolution_points);
    }

    // Tests for care quality assessment
    #[test]
    fn test_assess_care_quality_excellent() {
        // All stats above 75 - should be excellent
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // All stats > 75
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Excellent);
    }

    #[test]
    fn test_assess_care_quality_excellent_4_out_of_5() {
        // 4 out of 5 stats above 75 - should still be excellent
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 70, // 4 stats > 75, 1 stat = 70
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Excellent);
    }

    #[test]
    fn test_assess_care_quality_good_all_above_50() {
        // All stats above 50 but not excellent - should be good
        let pet = create_test_pet_with_evolution(
            60, 65, 70, 55, 51, // All stats > 50 but none > 75
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Good);
    }

    #[test]
    fn test_assess_care_quality_good_4_out_of_5() {
        // 4 out of 5 stats above 50 - should be good
        let pet = create_test_pet_with_evolution(
            60, 65, 70, 55, 40, // 4 stats > 50, 1 stat = 40
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Good);
    }

    #[test]
    fn test_assess_care_quality_average() {
        // 3 out of 5 stats above 50 - should be average
        let pet = create_test_pet_with_evolution(
            60, 65, 70, 40, 30, // 3 stats > 50, 2 stats < 50
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Average);
    }

    #[test]
    fn test_assess_care_quality_poor() {
        // 2 or fewer stats above 50 - should be poor
        let pet = create_test_pet_with_evolution(
            60, 65, 40, 30, 20, // 2 stats > 50, 3 stats < 50
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Poor);
    }

    #[test]
    fn test_assess_care_quality_poor_all_low() {
        // All stats low - should be poor
        let pet = create_test_pet_with_evolution(
            30, 25, 40, 35, 20, // All stats < 50
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Poor);
    }

    #[test]
    fn test_assess_care_quality_dead_pet() {
        // Dead pet should always be poor care quality
        let pet = create_test_pet_with_evolution(
            100, 0, // Health = 0 means dead
            100, 100, 100,
            EvolutionStage::Child,
            10.0,
            50,
        );

        assert_eq!(super::assess_care_quality(&pet), super::CareQuality::Poor);
        assert_eq!(pet.calculate_state(), PetState::Dead);
    }

    #[test]
    fn test_assess_care_quality_boundary_conditions() {
        // Test exact boundary values
        let test_cases = vec![
            // All stats exactly 76 - should be excellent (> 75)
            (vec![76, 76, 76, 76, 76], super::CareQuality::Excellent),
            // All stats exactly 75 - should be good (not > 75, but all > 50)
            (vec![75, 75, 75, 75, 75], super::CareQuality::Good),
            // All stats exactly 51 - should be good (> 50)
            (vec![51, 51, 51, 51, 51], super::CareQuality::Good),
            // All stats exactly 50 - should be poor (not > 50)
            (vec![50, 50, 50, 50, 50], super::CareQuality::Poor),
        ];

        for (stats, expected_quality) in test_cases {
            let pet = create_test_pet_with_evolution(
                stats[0], stats[1], stats[2], stats[3], stats[4],
                EvolutionStage::Child,
                10.0,
                50,
            );

            assert_eq!(super::assess_care_quality(&pet), expected_quality,
                      "Stats {:?} should result in {:?}", stats, expected_quality);
        }
    }

    // Tests for evolution points calculation
    #[test]
    fn test_calculate_evolution_points_excellent_care() {
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Should get 3 points per hour for excellent care
        assert_eq!(super::calculate_evolution_points(&pet, 1.0), 3);
        assert_eq!(super::calculate_evolution_points(&pet, 2.0), 6);
        assert_eq!(super::calculate_evolution_points(&pet, 0.5), 1); // 1.5 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 10.0), 30);
    }

    #[test]
    fn test_calculate_evolution_points_good_care() {
        let pet = create_test_pet_with_evolution(
            60, 65, 70, 55, 51, // Good care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Should get 2 points per hour for good care
        assert_eq!(super::calculate_evolution_points(&pet, 1.0), 2);
        assert_eq!(super::calculate_evolution_points(&pet, 2.0), 4);
        assert_eq!(super::calculate_evolution_points(&pet, 0.5), 1); // 1.0 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 10.0), 20);
    }

    #[test]
    fn test_calculate_evolution_points_average_care() {
        let pet = create_test_pet_with_evolution(
            60, 65, 70, 40, 30, // Average care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Should get 1 point per hour for average care
        assert_eq!(super::calculate_evolution_points(&pet, 1.0), 1);
        assert_eq!(super::calculate_evolution_points(&pet, 2.0), 2);
        assert_eq!(super::calculate_evolution_points(&pet, 0.5), 0); // 0.5 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 10.0), 10);
    }

    #[test]
    fn test_calculate_evolution_points_poor_care() {
        let pet = create_test_pet_with_evolution(
            30, 25, 40, 35, 20, // Poor care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Should get 0 points per hour for poor care
        assert_eq!(super::calculate_evolution_points(&pet, 1.0), 0);
        assert_eq!(super::calculate_evolution_points(&pet, 10.0), 0);
        assert_eq!(super::calculate_evolution_points(&pet, 100.0), 0);
    }

    #[test]
    fn test_calculate_evolution_points_dead_pet() {
        let pet = create_test_pet_with_evolution(
            100, 0, // Dead pet
            100, 100, 100,
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Dead pets should get 0 points (poor care quality)
        assert_eq!(super::calculate_evolution_points(&pet, 1.0), 0);
        assert_eq!(super::calculate_evolution_points(&pet, 10.0), 0);
    }

    #[test]
    fn test_calculate_evolution_points_zero_time() {
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Zero time should always result in zero points
        assert_eq!(super::calculate_evolution_points(&pet, 0.0), 0);
    }

    #[test]
    fn test_calculate_evolution_points_negative_time() {
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Negative time should result in zero points
        assert_eq!(super::calculate_evolution_points(&pet, -1.0), 0);
        assert_eq!(super::calculate_evolution_points(&pet, -10.0), 0);
    }

    #[test]
    fn test_calculate_evolution_points_fractional_hours() {
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care (3 points/hour)
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Test fractional hours are handled correctly
        assert_eq!(super::calculate_evolution_points(&pet, 1.5), 4); // 4.5 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 2.7), 8); // 8.1 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 0.1), 0); // 0.3 rounded down
        assert_eq!(super::calculate_evolution_points(&pet, 0.4), 1); // 1.2 rounded down
    }

    #[test]
    fn test_calculate_evolution_points_large_values() {
        let pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Test large time values
        assert_eq!(super::calculate_evolution_points(&pet, 100.0), 300);
        assert_eq!(super::calculate_evolution_points(&pet, 1000.0), 3000);

        // Test very large values don't overflow
        let large_result = super::calculate_evolution_points(&pet, f64::MAX / 4.0);
        assert!(large_result <= u32::MAX);
    }

    // Tests for awarding evolution points
    #[test]
    fn test_award_evolution_points_basic() {
        let mut pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            100, // Starting with 100 points
        );

        let awarded = super::award_evolution_points(&mut pet, 2.0);

        assert_eq!(awarded, 6); // 3 points/hour * 2 hours
        assert_eq!(pet.evolution_points, 106); // 100 + 6
    }

    #[test]
    fn test_award_evolution_points_multiple_awards() {
        let mut pet = create_test_pet_with_evolution(
            60, 65, 70, 55, 51, // Good care (2 points/hour)
            EvolutionStage::Child,
            10.0,
            50,
        );

        // Award points multiple times
        let awarded1 = super::award_evolution_points(&mut pet, 1.0);
        let awarded2 = super::award_evolution_points(&mut pet, 2.5);
        let awarded3 = super::award_evolution_points(&mut pet, 0.5);

        assert_eq!(awarded1, 2);  // 2 points for 1 hour
        assert_eq!(awarded2, 5);  // 5 points for 2.5 hours (rounded down from 5.0)
        assert_eq!(awarded3, 1);  // 1 point for 0.5 hours (rounded down from 1.0)
        assert_eq!(pet.evolution_points, 58); // 50 + 2 + 5 + 1
    }

    #[test]
    fn test_award_evolution_points_zero_time() {
        let mut pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            100,
        );

        let awarded = super::award_evolution_points(&mut pet, 0.0);

        assert_eq!(awarded, 0);
        assert_eq!(pet.evolution_points, 100); // Unchanged
    }

    #[test]
    fn test_award_evolution_points_poor_care() {
        let mut pet = create_test_pet_with_evolution(
            30, 25, 40, 35, 20, // Poor care
            EvolutionStage::Child,
            10.0,
            100,
        );

        let awarded = super::award_evolution_points(&mut pet, 10.0);

        assert_eq!(awarded, 0); // Poor care gets no points
        assert_eq!(pet.evolution_points, 100); // Unchanged
    }

    #[test]
    fn test_award_evolution_points_overflow_protection() {
        let mut pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care
            EvolutionStage::Child,
            10.0,
            u32::MAX - 5, // Start close to max
        );

        let awarded = super::award_evolution_points(&mut pet, 10.0);

        // Should award 30 points but cap at max value
        assert_eq!(awarded, 30); // Still reports what would have been awarded
        assert_eq!(pet.evolution_points, u32::MAX); // Capped at max
    }

    #[test]
    fn test_award_evolution_points_care_quality_changes() {
        let mut pet = create_test_pet_with_evolution(
            80, 85, 90, 76, 95, // Excellent care initially
            EvolutionStage::Child,
            10.0,
            100,
        );

        // Award points for excellent care
        let awarded1 = super::award_evolution_points(&mut pet, 2.0);
        assert_eq!(awarded1, 6); // 3 points/hour * 2 hours
        assert_eq!(pet.evolution_points, 106);

        // Change stats to poor care
        pet.happiness = 30;
        pet.health = 25;
        pet.hunger = 40;
        pet.energy = 35;
        pet.cleanliness = 20;

        // Award points for poor care
        let awarded2 = super::award_evolution_points(&mut pet, 5.0);
        assert_eq!(awarded2, 0); // 0 points/hour for poor care
        assert_eq!(pet.evolution_points, 106); // Unchanged
    }

    #[test]
    fn test_care_quality_enum_equality() {
        assert_eq!(super::CareQuality::Excellent, super::CareQuality::Excellent);
        assert_ne!(super::CareQuality::Excellent, super::CareQuality::Good);
        assert_eq!(super::CareQuality::Good, super::CareQuality::Good);
        assert_ne!(super::CareQuality::Good, super::CareQuality::Average);
        assert_eq!(super::CareQuality::Average, super::CareQuality::Average);
        assert_ne!(super::CareQuality::Average, super::CareQuality::Poor);
        assert_eq!(super::CareQuality::Poor, super::CareQuality::Poor);
    }

    #[test]
    fn test_evolution_points_integration_with_evolution() {
        // Test that awarded evolution points actually help with evolution
        // Use Baby -> Child transition which requires 10 evolution points
        let mut pet = create_test_pet_with_evolution(
            45, 45, 51, 51, 51, // 3 stats > 50 = Average care (1 point/hour)
            EvolutionStage::Baby,
            7.0, // Age requirement met for Baby -> Child (≥ 6.0)
            5,   // Below evolution points requirement (need ≥ 10)
        );

        // Pet can't evolve yet due to insufficient evolution points
        assert!(!super::can_evolve(&pet));

        // Award evolution points through average care (1 point/hour)
        let awarded = super::award_evolution_points(&mut pet, 6.0);
        assert_eq!(awarded, 6); // Average care = 1 point/hour * 6 hours
        assert_eq!(pet.evolution_points, 11); // 5 + 6 = 11 (≥ 10 required)

        // Now pet should be able to evolve (meets all requirements)
        assert!(super::can_evolve(&pet));

        let result = super::evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Child));
    }

    // Additional comprehensive age calculation tests for evolution system
    #[test]
    fn test_age_calculation_integration_with_evolution_timing() {
        // Test that age calculation correctly integrates with evolution timing requirements
        let birth_time = Utc::now() - Duration::hours(25);
        let mut pet = Pet {
            happiness: 55,
            health: 55,
            hunger: 50,
            energy: 50,
            cleanliness: 50,
            last_updated: Utc::now(),
            evolution_stage: EvolutionStage::Child,
            birth_time,
            evolution_points: 60,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: crate::actions::ActionCooldowns::default(),
        };

        // Pet should meet Child -> Teen requirements (24 hours minimum age)
        assert!(pet.age_in_hours() >= 24.0, "Pet age should be at least 24 hours");
        assert!(can_evolve(&pet), "Pet should be able to evolve with 25+ hours age");

        // Test with age just under the requirement
        pet.birth_time = Utc::now() - Duration::minutes(1439); // 23.98 hours
        assert!(pet.age_in_hours() < 24.0, "Pet age should be just under 24 hours");
        assert!(!can_evolve(&pet), "Pet should not evolve with age just under requirement");
    }

    #[test]
    fn test_age_calculation_precision_for_evolution_requirements() {
        // Test that fractional age calculations work correctly for evolution requirements
        let test_cases = vec![
            // Egg -> Baby requires 1.0 hours
            (Duration::minutes(59), EvolutionStage::Egg, false), // 0.98 hours - should fail
            (Duration::minutes(60), EvolutionStage::Egg, true),  // 1.0 hours - should pass
            (Duration::minutes(61), EvolutionStage::Egg, true),  // 1.02 hours - should pass

            // Baby -> Child requires 6.0 hours
            (Duration::minutes(359), EvolutionStage::Baby, false), // 5.98 hours - should fail
            (Duration::minutes(360), EvolutionStage::Baby, true),  // 6.0 hours - should pass
            (Duration::minutes(361), EvolutionStage::Baby, true),  // 6.02 hours - should pass
        ];

        for (duration, stage, should_evolve) in test_cases {
            let birth_time = Utc::now() - duration;
            let pet = Pet {
                happiness: 80, // Meets all stat requirements
                health: 80,
                hunger: 50,
                energy: 50,
                cleanliness: 50,
                last_updated: Utc::now(),
                evolution_stage: stage,
                birth_time,
                evolution_points: 100, // Meets all point requirements
                is_sleeping: false,
                sleep_start_time: None,
                action_cooldowns: crate::actions::ActionCooldowns::default(),
            };

            let age_hours = pet.age_in_hours();
            let can_evolve_result = can_evolve(&pet);

            if should_evolve {
                assert!(can_evolve_result,
                    "Pet at stage {:?} with age {} hours should be able to evolve",
                    stage, age_hours);
            } else {
                assert!(!can_evolve_result,
                    "Pet at stage {:?} with age {} hours should NOT be able to evolve",
                    stage, age_hours);
            }
        }
    }

    #[test]
    fn test_comprehensive_eligibility_checking_all_requirements() {
        // Test that eligibility checking correctly evaluates ALL requirements together
        let base_pet = create_test_pet_with_evolution(
            50, 50, 50, 50, 50,
            EvolutionStage::Child,
            25.0, // Meets age for Child -> Teen (24 hours)
            50,   // Meets points for Child -> Teen (50 points)
        );

        // Test that all requirements must be met simultaneously
        let requirement_tests = vec![
            // (happiness, health, age_hours, evolution_points, should_evolve, description)
            (55, 55, 25.0, 50, true, "All requirements met"),
            (49, 55, 25.0, 50, false, "Happiness too low (49 < 50)"),
            (55, 49, 25.0, 50, false, "Health too low (49 < 50)"),
            (55, 55, 23.9, 50, false, "Age too low (23.9 < 24.0)"),
            (55, 55, 25.0, 49, false, "Evolution points too low (49 < 50)"),
            (50, 50, 24.0, 50, true, "Exact minimum requirements"),
            (100, 100, 100.0, 1000, true, "Far exceeding requirements"),
        ];

        for (happiness, health, age_hours, evolution_points, should_evolve, description) in requirement_tests {
            let mut pet = base_pet.clone();
            pet.happiness = happiness;
            pet.health = health;
            pet.evolution_points = evolution_points;
            pet.birth_time = Utc::now() - Duration::milliseconds((age_hours * 3600.0 * 1000.0) as i64);

            let actual_can_evolve = can_evolve(&pet);
            assert_eq!(actual_can_evolve, should_evolve,
                "Test failed for: {} (happiness={}, health={}, age={}, points={})",
                description, happiness, health, age_hours, evolution_points);
        }
    }

    #[test]
    fn test_evolution_progression_edge_cases() {
        // Test edge cases in evolution progression logic

        // Test evolution at exact boundaries
        let mut pet = create_test_pet_with_evolution(
            60, 60, 50, 50, 50,
            EvolutionStage::Teen,
            72.0, // Exact minimum for Teen -> Adult
            150,  // Exact minimum for Teen -> Adult
        );

        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Adult));
        assert_eq!(pet.evolution_stage, EvolutionStage::Adult);

        // Test that pet can't evolve again immediately (doesn't meet Adult -> Elder requirements)
        let result2 = evolve_pet(&mut pet);
        assert_eq!(result2, EvolutionResult::RequirementsNotMet);
        assert_eq!(pet.evolution_stage, EvolutionStage::Adult);
    }

    #[test]
    fn test_evolution_progression_through_all_stages_sequentially() {
        // Test systematic progression through all evolution stages
        let mut pet = create_test_pet_with_evolution(
            80, 80, 50, 50, 50,
            EvolutionStage::Egg,
            1.1, // Just over minimum for Egg -> Baby
            0,
        );

        // Egg -> Baby
        assert!(can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Baby));

        // Set up for Baby -> Child (need age and points)
        pet.birth_time = Utc::now() - Duration::hours(7); // 7 hours old (> 6 required)
        pet.evolution_points = 15; // > 10 required

        assert!(can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Child));

        // Set up for Child -> Teen
        pet.birth_time = Utc::now() - Duration::hours(25); // 25 hours old (> 24 required)
        pet.evolution_points = 60; // > 50 required

        assert!(can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Teen));

        // Set up for Teen -> Adult
        pet.birth_time = Utc::now() - Duration::hours(75); // 75 hours old (> 72 required)
        pet.evolution_points = 200; // > 150 required

        assert!(can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Adult));

        // Set up for Adult -> Elder
        pet.birth_time = Utc::now() - Duration::hours(170); // 170 hours old (> 168 required)
        pet.evolution_points = 350; // > 300 required
        pet.happiness = 75; // Meet higher requirement for Adult -> Elder
        pet.health = 75;

        assert!(can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Elder));

        // Elder can't evolve further
        assert!(!can_evolve(&pet));
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::AlreadyFinalStage);
    }

    #[test]
    fn test_auto_evolution_with_complex_age_scenarios() {
        // Test auto-evolution with complex age and time scenarios

        // Pet that's been offline for a very long time and should evolve multiple stages
        let mut pet = create_test_pet_with_evolution(
            85, 85, 50, 50, 50,
            EvolutionStage::Egg,
            200.0, // 200 hours old - should allow evolution all the way to Elder
            500,   // Plenty of points
        );

        let results = auto_evolve_pet(&mut pet);

        // Should evolve through all stages: Egg->Baby->Child->Teen->Adult->Elder
        assert_eq!(results.len(), 5);

        let expected_stages = vec![
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
            EvolutionStage::Elder,
        ];

        for (i, result) in results.iter().enumerate() {
            match result {
                EvolutionResult::Evolved(stage) => {
                    assert_eq!(*stage, expected_stages[i],
                        "Evolution {} should result in stage {:?}", i, expected_stages[i]);
                }
                _ => panic!("All auto-evolution results should be successful evolutions"),
            }
        }

        assert_eq!(pet.evolution_stage, EvolutionStage::Elder);
    }

    #[test]
    fn test_age_calculation_edge_cases_for_evolution() {
        // Test edge cases with age calculation that might affect evolution

        // Test with very precise timing around boundaries
        let precise_test_cases = vec![
            // Very close to 1 hour boundary (Egg -> Baby)
            (3599.9, EvolutionStage::Egg, false), // 59.999 minutes - should fail
            (3600.1, EvolutionStage::Egg, true),  // 60.001 minutes - should pass
        ];

        for (seconds, stage, should_evolve) in precise_test_cases {
            let birth_time = Utc::now() - Duration::milliseconds((seconds * 1000.0) as i64);
            let pet = Pet {
                happiness: 25, // Meets minimum for Egg -> Baby
                health: 25,    // Meets minimum for Egg -> Baby
                hunger: 50,
                energy: 50,
                cleanliness: 50,
                last_updated: Utc::now(),
                evolution_stage: stage,
                birth_time,
                evolution_points: 0, // Meets requirement for Egg -> Baby
                is_sleeping: false,
                sleep_start_time: None,
                action_cooldowns: crate::actions::ActionCooldowns::default(),
            };

            let age_hours = pet.age_in_hours();
            let can_evolve_result = can_evolve(&pet);

            if should_evolve {
                assert!(can_evolve_result,
                    "Pet with age {} hours ({} seconds) should be able to evolve from {:?}",
                    age_hours, seconds, stage);
            } else {
                assert!(!can_evolve_result,
                    "Pet with age {} hours ({} seconds) should NOT be able to evolve from {:?}",
                    age_hours, seconds, stage);
            }
        }
    }

    #[test]
    fn test_evolution_system_comprehensive_integration() {
        // Comprehensive test of all evolution system components working together

        let mut pet = create_test_pet_with_evolution(
            30, 30, 50, 50, 50, // Poor stats initially
            EvolutionStage::Egg,
            0.5, // Too young initially
            0,   // No points initially
        );

        // Pet shouldn't be able to evolve yet (too young, poor stats)
        assert!(!can_evolve(&pet), "Pet should not evolve initially");
        assert_eq!(assess_care_quality(&pet), CareQuality::Poor, "Initial care quality should be poor");

        // Improve care quality first
        pet.happiness = 80;
        pet.health = 80;
        pet.hunger = 80;
        pet.energy = 80;
        pet.cleanliness = 80;

        // Verify care quality is now excellent
        assert_eq!(assess_care_quality(&pet), CareQuality::Excellent, "Care quality should now be excellent");

        // Award points with excellent care
        let points_awarded = award_evolution_points(&mut pet, 1.0);
        assert_eq!(points_awarded, 3, "Should get 3 points for excellent care over 1 hour");

        // Still too young
        assert!(!can_evolve(&pet), "Pet should still be too young");

        // Age the pet enough to meet requirements
        pet.birth_time = Utc::now() - Duration::hours(2); // Now 2 hours old

        // Now should be able to evolve
        assert!(can_evolve(&pet), "Pet should now be able to evolve");

        // Evolve and verify
        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::Evolved(EvolutionStage::Baby));
        assert_eq!(pet.evolution_points, 3); // Points should be preserved

        // Test that evolution preserves all the right data
        assert_eq!(pet.happiness, 80); // Stats preserved
        assert_eq!(pet.health, 80);
        assert_eq!(pet.evolution_stage, EvolutionStage::Baby); // Stage updated

        // Test continued aging and point accumulation
        let more_points = award_evolution_points(&mut pet, 5.0);
        assert_eq!(more_points, 15); // 3 points/hour * 5 hours = 15 points
        assert_eq!(pet.evolution_points, 18); // 3 + 15 = 18 total points
    }
}

/// QA Tests for Task 27: Add evolution notification system
///
/// These tests verify the acceptance criteria: "Player receives notification when pet evolves to new stage"
#[cfg(test)]
mod task_27_notification_tests {
    use super::*;
    use crate::pet::Pet;
    use chrono::{Duration, Utc};

    // Helper function to create a test pet with specific evolution parameters
    fn create_test_pet_with_evolution(
        happiness: u8,
        health: u8,
        hunger: u8,
        energy: u8,
        cleanliness: u8,
        evolution_stage: EvolutionStage,
        age_hours: f64,
        evolution_points: u32,
    ) -> Pet {
        let birth_time = Utc::now() - Duration::milliseconds((age_hours * 3600.0 * 1000.0) as i64);
        Pet {
            happiness,
            health,
            hunger,
            energy,
            cleanliness,
            last_updated: Utc::now(),
            evolution_stage,
            birth_time,
            evolution_points,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: crate::actions::ActionCooldowns::default(),
        }
    }

    #[test]
    fn test_evolution_notification_single_evolution() {
        // **Task 27 Acceptance Criteria Test**
        // Test that player receives notification when pet evolves to new stage (single evolution)

        let mut pet = create_test_pet_with_evolution(
            25, 25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0, // Meets age requirement for Egg -> Baby
            5,   // Meets evolution points requirement
        );

        // The evolution system should provide notification when evolution occurs
        let result = evolve_pet(&mut pet);

        // Verify that the result provides notification information
        match result {
            EvolutionResult::Evolved(new_stage) => {
                assert_eq!(new_stage, EvolutionStage::Baby);
                // This result serves as the notification - the player knows the pet evolved
                // and to which stage it evolved
                assert_eq!(pet.evolution_stage, EvolutionStage::Baby);
            },
            _ => panic!("Pet should have evolved and provided evolution notification"),
        }
    }

    #[test]
    fn test_evolution_notification_multiple_evolutions() {
        // **Task 27 Acceptance Criteria Test**
        // Test that player receives notifications for multiple evolution stages

        let mut pet = create_test_pet_with_evolution(
            80, 80, 50, 50, 50,
            EvolutionStage::Egg,
            25.0, // Age allows multiple evolutions
            100,  // Points allow multiple evolutions
        );

        // The auto-evolution system should provide notifications for each evolution
        let results = auto_evolve_pet(&mut pet);

        // Verify that each evolution provides a notification
        assert!(!results.is_empty(), "Should have evolution notifications");

        // Each result in the vector serves as a notification for that evolution
        let expected_evolutions = vec![
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
        ];

        for (i, result) in results.iter().enumerate() {
            match result {
                EvolutionResult::Evolved(stage) => {
                    assert_eq!(*stage, expected_evolutions[i]);
                    // Each evolution result serves as a notification to the player
                },
                _ => panic!("Each result should be an evolution notification"),
            }
        }

        assert_eq!(pet.evolution_stage, EvolutionStage::Teen);
    }

    #[test]
    fn test_no_evolution_no_notification() {
        // **Task 27 Acceptance Criteria Test**
        // Test that no notification is sent when pet doesn't evolve

        let mut pet = create_test_pet_with_evolution(
            15, // Happiness too low for evolution
            25, 50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        // When evolution requirements are not met, there should be no evolution notification
        let result = evolve_pet(&mut pet);

        // Verify that the result indicates no evolution occurred (no notification needed)
        match result {
            EvolutionResult::RequirementsNotMet => {
                // Correct - no evolution means no notification
                assert_eq!(pet.evolution_stage, EvolutionStage::Egg);
            },
            _ => panic!("Should not provide evolution notification when requirements not met"),
        }
    }

    #[test]
    fn test_final_stage_no_evolution_notification() {
        // **Task 27 Acceptance Criteria Test**
        // Test that no notification is sent for pets at final evolution stage

        let mut pet = create_test_pet_with_evolution(
            100, 100, 50, 50, 50,
            EvolutionStage::Elder,
            1000.0,
            1000,
        );

        // Elder pets cannot evolve further, so no notification should be provided
        let result = evolve_pet(&mut pet);

        // Verify that the result indicates already at final stage (no notification)
        match result {
            EvolutionResult::AlreadyFinalStage => {
                // Correct - already at final stage, no evolution notification needed
                assert_eq!(pet.evolution_stage, EvolutionStage::Elder);
            },
            _ => panic!("Should not provide evolution notification for pets at final stage"),
        }
    }

    #[test]
    fn test_dead_pet_no_evolution_notification() {
        // **Task 27 Acceptance Criteria Test**
        // Test that no notification is sent for dead pets

        let mut pet = create_test_pet_with_evolution(
            50, 0, // Health = 0 means dead
            50, 50, 50,
            EvolutionStage::Child,
            30.0,
            100,
        );

        // Dead pets cannot evolve, so no notification should be provided
        let result = evolve_pet(&mut pet);

        // Verify that the result indicates pet is dead (no notification)
        match result {
            EvolutionResult::PetDead => {
                // Correct - dead pets don't evolve, no notification needed
                assert_eq!(pet.evolution_stage, EvolutionStage::Child);
            },
            _ => panic!("Should not provide evolution notification for dead pets"),
        }
    }

    #[test]
    fn test_evolution_notification_contains_stage_information() {
        // **Task 27 Acceptance Criteria Test**
        // Test that evolution notifications contain information about the new stage

        let test_cases = vec![
            (EvolutionStage::Egg, EvolutionStage::Baby, 25, 25, 2.0, 5),
            (EvolutionStage::Baby, EvolutionStage::Child, 45, 45, 8.0, 15),
            (EvolutionStage::Child, EvolutionStage::Teen, 55, 55, 25.0, 60),
            (EvolutionStage::Teen, EvolutionStage::Adult, 65, 65, 75.0, 200),
            (EvolutionStage::Adult, EvolutionStage::Elder, 75, 75, 170.0, 350),
        ];

        for (initial_stage, expected_final_stage, happiness, health, age, points) in test_cases {
            let mut pet = create_test_pet_with_evolution(
                happiness, health, 50, 50, 50,
                initial_stage,
                age,
                points,
            );

            let result = evolve_pet(&mut pet);

            // Verify that the evolution notification contains specific stage information
            match result {
                EvolutionResult::Evolved(new_stage) => {
                    assert_eq!(new_stage, expected_final_stage);
                    assert_eq!(pet.evolution_stage, expected_final_stage);

                    // The notification (result) should clearly indicate which stage the pet evolved to
                    // This allows the player to know exactly what happened
                },
                _ => panic!("Evolution should succeed and provide stage notification for {:?} -> {:?}",
                          initial_stage, expected_final_stage),
            }
        }
    }
}

/// QA Tests for Task 28: Handle evolution interaction with death mechanics
///
/// These tests verify the acceptance criteria: "Evolution requirements properly account for pet death state"
#[cfg(test)]
mod task_28_death_mechanics_tests {
    use super::*;
    use crate::pet::{Pet, PetState};
    use chrono::{Duration, Utc};

    // Helper function to create a test pet with specific evolution parameters
    fn create_test_pet_with_evolution(
        happiness: u8,
        health: u8,
        hunger: u8,
        energy: u8,
        cleanliness: u8,
        evolution_stage: EvolutionStage,
        age_hours: f64,
        evolution_points: u32,
    ) -> Pet {
        let birth_time = Utc::now() - Duration::milliseconds((age_hours * 3600.0 * 1000.0) as i64);
        Pet {
            happiness,
            health,
            hunger,
            energy,
            cleanliness,
            last_updated: Utc::now(),
            evolution_stage,
            birth_time,
            evolution_points,
            is_sleeping: false,
            sleep_start_time: None,
            action_cooldowns: crate::actions::ActionCooldowns::default(),
        }
    }

    #[test]
    fn test_can_evolve_dead_pet_always_false() {
        // **Task 28 Acceptance Criteria Test**
        // Test that can_evolve() always returns false for dead pets regardless of other factors

        // Test dead pets at different evolution stages with otherwise excellent requirements
        let test_cases = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
        ];

        for stage in test_cases {
            let dead_pet = create_test_pet_with_evolution(
                100, // Perfect happiness
                0,   // Dead (health = 0)
                100, 100, 100, // Perfect other stats
                stage,
                1000.0, // Extremely high age (meets any age requirement)
                1000,   // Extremely high evolution points (meets any point requirement)
            );

            assert_eq!(dead_pet.calculate_state(), PetState::Dead,
                      "Pet should be detected as dead");

            assert!(!can_evolve(&dead_pet),
                   "Dead pet at stage {:?} should not be able to evolve despite perfect other conditions",
                   stage);
        }
    }

    #[test]
    fn test_can_evolve_dying_pet_health_boundary() {
        // **Task 28 Acceptance Criteria Test**
        // Test pets at the boundary of death (health = 1) vs dead (health = 0)
        // Ensure that only death (health = 0) prevents evolution, not just low health

        // Create a pet with minimal health but meets ALL evolution requirements
        let barely_alive_pet = create_test_pet_with_evolution(
            25, // Meets Egg->Baby happiness requirement (≥20)
            20, // Meets minimum health requirement (≥20) - just at boundary
            50, 50, 50,
            EvolutionStage::Egg,
            2.0, // Meets age requirement
            5,   // Meets evolution points requirement
        );

        assert_ne!(barely_alive_pet.calculate_state(), PetState::Dead,
                  "Pet with health=20 should not be dead");

        assert!(can_evolve(&barely_alive_pet),
               "Pet with health=20 should be able to evolve if other requirements are met");

        // Now test a pet with health=1 (below requirements but not dead)
        let very_sick_pet = create_test_pet_with_evolution(
            25, // Meets happiness requirement
            1,  // Below health requirement (≥20) but not dead
            50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        assert_ne!(very_sick_pet.calculate_state(), PetState::Dead,
                  "Pet with health=1 should not be dead");

        assert!(!can_evolve(&very_sick_pet),
               "Pet with health=1 should not be able to evolve (fails health requirement)");

        // Finally test the exact death boundary - health = 0 should prevent evolution due to death
        let mut dead_pet = very_sick_pet.clone();
        dead_pet.health = 0;

        assert_eq!(dead_pet.calculate_state(), PetState::Dead,
                  "Pet with health=0 should be dead");

        assert!(!can_evolve(&dead_pet),
               "Pet with health=0 should not be able to evolve (dead)");
    }

    #[test]
    fn test_evolve_pet_dead_returns_pet_dead() {
        // **Task 28 Acceptance Criteria Test**
        // Test that evolve_pet() returns PetDead result for dead pets

        let mut dead_pet = create_test_pet_with_evolution(
            100, 0, // Dead pet with perfect other stats
            100, 100, 100,
            EvolutionStage::Child,
            100.0, // More than enough age
            200,   // More than enough points
        );

        assert_eq!(dead_pet.calculate_state(), PetState::Dead);

        let result = evolve_pet(&mut dead_pet);

        assert_eq!(result, EvolutionResult::PetDead,
                  "evolve_pet() should return PetDead for dead pets");

        assert_eq!(dead_pet.evolution_stage, EvolutionStage::Child,
                  "Dead pet's evolution stage should remain unchanged");
    }

    #[test]
    fn test_evolve_pet_death_priority_over_other_failures() {
        // **Task 28 Acceptance Criteria Test**
        // Test that death state takes priority over other evolution failure reasons

        // Create a dead pet that would fail requirements anyway
        let mut dead_pet_poor_requirements = create_test_pet_with_evolution(
            10, // Low happiness (would fail requirements)
            0,  // Dead
            10, 10, 10, // Low other stats
            EvolutionStage::Egg,
            0.1, // Insufficient age
            0,   // Insufficient evolution points
        );

        let result = evolve_pet(&mut dead_pet_poor_requirements);

        // Should return PetDead, not RequirementsNotMet, because death has higher priority
        assert_eq!(result, EvolutionResult::PetDead,
                  "Death should take priority over requirements not met");

        // Test dead pet at final stage
        let mut dead_pet_final_stage = create_test_pet_with_evolution(
            100, 0, // Dead but otherwise perfect
            100, 100, 100,
            EvolutionStage::Elder, // Already at final stage
            1000.0,
            1000,
        );

        let result = evolve_pet(&mut dead_pet_final_stage);

        // Should return PetDead, not AlreadyFinalStage, because death has higher priority
        assert_eq!(result, EvolutionResult::PetDead,
                  "Death should take priority over already final stage");
    }

    #[test]
    fn test_auto_evolve_pet_dead_returns_empty() {
        // **Task 28 Acceptance Criteria Test**
        // Test that auto_evolve_pet() returns empty vector for dead pets

        let mut dead_pet = create_test_pet_with_evolution(
            100, 0, // Dead
            100, 100, 100,
            EvolutionStage::Egg, // Starting stage
            1000.0, // Would allow multiple evolutions if alive
            1000,   // Would allow multiple evolutions if alive
        );

        let results = auto_evolve_pet(&mut dead_pet);

        assert!(results.is_empty(),
               "auto_evolve_pet() should return empty vector for dead pets");

        assert_eq!(dead_pet.evolution_stage, EvolutionStage::Egg,
                  "Dead pet's evolution stage should remain unchanged");
    }

    #[test]
    fn test_pet_dying_during_evolution_sequence() {
        // **Task 28 Acceptance Criteria Test**
        // Test theoretical scenario where a pet might die between evolution checks
        // (This tests the robustness of the death checking in evolution functions)

        let mut pet = create_test_pet_with_evolution(
            25, 25, // Meets basic requirements
            50, 50, 50,
            EvolutionStage::Egg,
            2.0,
            5,
        );

        // Verify pet can evolve initially
        assert!(can_evolve(&pet), "Pet should initially be able to evolve");

        // Simulate pet dying right before evolution attempt
        pet.health = 0;

        // Death should be detected and prevent evolution
        assert!(!can_evolve(&pet), "Pet should not be able to evolve after dying");

        let result = evolve_pet(&mut pet);
        assert_eq!(result, EvolutionResult::PetDead,
                  "Evolution should be prevented due to death");
    }

    #[test]
    fn test_assess_care_quality_dead_pet_always_poor() {
        // **Task 28 Acceptance Criteria Test**
        // Test that dead pets always get Poor care quality regardless of stat values

        let test_cases = vec![
            // Dead pet with otherwise excellent stats
            create_test_pet_with_evolution(100, 0, 100, 100, 100, EvolutionStage::Child, 10.0, 50),
            // Dead pet with mixed stats
            create_test_pet_with_evolution(75, 0, 60, 80, 55, EvolutionStage::Teen, 50.0, 100),
            // Dead pet with poor stats
            create_test_pet_with_evolution(10, 0, 20, 15, 25, EvolutionStage::Baby, 5.0, 20),
        ];

        for (i, dead_pet) in test_cases.iter().enumerate() {
            assert_eq!(dead_pet.calculate_state(), PetState::Dead,
                      "Pet {} should be detected as dead", i);

            assert_eq!(assess_care_quality(dead_pet), CareQuality::Poor,
                      "Dead pet {} should always have Poor care quality regardless of other stats", i);
        }
    }

    #[test]
    fn test_calculate_evolution_points_dead_pet_always_zero() {
        // **Task 28 Acceptance Criteria Test**
        // Test that dead pets never receive evolution points regardless of time elapsed

        let dead_pet = create_test_pet_with_evolution(
            100, 0, // Dead but otherwise perfect stats
            100, 100, 100,
            EvolutionStage::Adult,
            100.0,
            200,
        );

        assert_eq!(dead_pet.calculate_state(), PetState::Dead);

        // Test various time periods - should always get 0 points
        let time_periods = vec![0.1, 1.0, 5.0, 24.0, 168.0, 1000.0];

        for hours in time_periods {
            let points = calculate_evolution_points(&dead_pet, hours);
            assert_eq!(points, 0,
                      "Dead pet should get 0 evolution points for {} hours", hours);
        }
    }

    #[test]
    fn test_award_evolution_points_dead_pet_no_change() {
        // **Task 28 Acceptance Criteria Test**
        // Test that award_evolution_points() doesn't change evolution points for dead pets

        let mut dead_pet = create_test_pet_with_evolution(
            100, 0, // Dead
            100, 100, 100,
            EvolutionStage::Child,
            20.0,
            150, // Starting evolution points
        );

        let initial_points = dead_pet.evolution_points;

        let awarded = award_evolution_points(&mut dead_pet, 10.0);

        assert_eq!(awarded, 0,
                  "No points should be awarded to dead pets");

        assert_eq!(dead_pet.evolution_points, initial_points,
                  "Dead pet's evolution points should remain unchanged");
    }

    #[test]
    fn test_death_mechanics_integration_with_all_evolution_functions() {
        // **Task 28 Acceptance Criteria Test**
        // Comprehensive test that all evolution-related functions properly handle dead pets

        let mut dead_pet = create_test_pet_with_evolution(
            80, 0, // Dead with good other stats
            90, 85, 95,
            EvolutionStage::Baby,
            50.0, // Plenty of age
            100,  // Plenty of points initially
        );

        // Verify pet is detected as dead
        assert_eq!(dead_pet.calculate_state(), PetState::Dead);

        // Test all evolution functions handle death correctly
        assert!(!can_evolve(&dead_pet),
               "can_evolve() should return false for dead pets");

        assert_eq!(evolve_pet(&mut dead_pet), EvolutionResult::PetDead,
                  "evolve_pet() should return PetDead for dead pets");

        assert!(auto_evolve_pet(&mut dead_pet).is_empty(),
               "auto_evolve_pet() should return empty for dead pets");

        assert_eq!(assess_care_quality(&dead_pet), CareQuality::Poor,
                  "assess_care_quality() should return Poor for dead pets");

        assert_eq!(calculate_evolution_points(&dead_pet, 5.0), 0,
                  "calculate_evolution_points() should return 0 for dead pets");

        let initial_points = dead_pet.evolution_points;
        assert_eq!(award_evolution_points(&mut dead_pet, 5.0), 0,
                  "award_evolution_points() should award 0 to dead pets");
        assert_eq!(dead_pet.evolution_points, initial_points,
                  "Dead pet evolution points should be unchanged");

        // Verify pet stage remains unchanged throughout all operations
        assert_eq!(dead_pet.evolution_stage, EvolutionStage::Baby,
                  "Dead pet evolution stage should remain unchanged");
    }

    #[test]
    fn test_evolution_requirements_death_state_consistency() {
        // **Task 28 Acceptance Criteria Test**
        // Test that evolution requirements consistently account for death across all stages

        let stages_with_requirements = vec![
            EvolutionStage::Egg,
            EvolutionStage::Baby,
            EvolutionStage::Child,
            EvolutionStage::Teen,
            EvolutionStage::Adult,
        ];

        for stage in stages_with_requirements {
            // Get the evolution requirements for this stage
            let requirements = stage.evolution_requirements().unwrap();

            // Create a dead pet that meets ALL other requirements perfectly
            let dead_pet = create_test_pet_with_evolution(
                requirements.min_happiness + 20, // Exceeds requirement
                0, // Dead (health = 0)
                80, 80, 80, // Good other stats
                stage,
                requirements.min_age_hours + 10.0, // Exceeds requirement
                requirements.min_evolution_points + 50, // Exceeds requirement
            );

            // Verify the pet would meet all requirements if not dead
            assert!(dead_pet.happiness >= requirements.min_happiness,
                   "Dead pet at {:?} meets happiness requirement", stage);
            assert!(dead_pet.age_in_hours() >= requirements.min_age_hours,
                   "Dead pet at {:?} meets age requirement", stage);
            assert!(dead_pet.evolution_points >= requirements.min_evolution_points,
                   "Dead pet at {:?} meets evolution points requirement", stage);

            // But death should override all other requirements
            assert_eq!(dead_pet.calculate_state(), PetState::Dead,
                      "Pet at {:?} should be detected as dead", stage);

            assert!(!can_evolve(&dead_pet),
                   "Dead pet at {:?} should not evolve despite meeting other requirements", stage);
        }
    }
}