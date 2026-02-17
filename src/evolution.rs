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

#[cfg(test)]
mod tests {
    use super::*;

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
}