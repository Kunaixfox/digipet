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
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
}