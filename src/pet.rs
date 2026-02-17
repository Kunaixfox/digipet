/// Pet struct representing a virtual pet with basic stats
///
/// Each stat is represented as a u8 value in the range 0-100:
/// - happiness: How happy the pet is (affects overall mood)
/// - health: Physical wellness (death occurs when this reaches 0)
/// - hunger: How hungry the pet is (lower values mean hungrier)
/// - energy: Energy level (affects ability to perform actions)
/// - cleanliness: How clean the pet is (affects health and happiness)
#[allow(dead_code)]
pub struct Pet {
    /// Pet's happiness level (0-100)
    pub happiness: u8,
    /// Pet's health level (0-100, death occurs at 0)
    pub health: u8,
    /// Pet's hunger level (0-100, lower means hungrier)
    pub hunger: u8,
    /// Pet's energy level (0-100)
    pub energy: u8,
    /// Pet's cleanliness level (0-100)
    pub cleanliness: u8,
}