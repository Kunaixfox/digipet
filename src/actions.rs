/// PlayerAction enum representing the different actions a player can perform on their pet
///
/// This enum defines all possible player actions that can be performed to interact with
/// and care for the pet. Each action affects the pet's stats and behavior in different ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum PlayerAction {
    /// Feed the pet to reduce hunger
    /// - Reduces hunger by 20-30 points
    /// - Has cooldown prevention
    /// - Bounded by stat limits (0-100)
    Feed,

    /// Play with the pet to increase happiness
    /// - Increases happiness by 15-25 points
    /// - Decreases energy by 10-15 points
    /// - Bounded by stat limits (0-100)
    Play,

    /// Train the pet to gain evolution points
    /// - Increases evolution points
    /// - Decreases energy by 15-20 points
    /// - Requires minimum energy threshold
    Train,

    /// Clean the pet to increase cleanliness
    /// - Increases cleanliness by 25-35 points
    /// - Has cooldown system
    /// - Bounded by stat limits (0-100)
    Clean,

    /// Put the pet to sleep for rest
    /// - Transitions pet to Sleeping state
    /// - Prevents other actions during sleep
    /// - Minimum duration and automatic wake after 8 hours
    /// - Restores energy during sleep
    Sleep,
}

impl PlayerAction {
    /// Returns a string representation of the action for display purposes
    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            PlayerAction::Feed => "Feed",
            PlayerAction::Play => "Play",
            PlayerAction::Train => "Train",
            PlayerAction::Clean => "Clean",
            PlayerAction::Sleep => "Sleep",
        }
    }

    /// Returns a description of what the action does
    #[allow(dead_code)]
    pub fn description(&self) -> &'static str {
        match self {
            PlayerAction::Feed => "Give food to reduce pet's hunger",
            PlayerAction::Play => "Play with pet to increase happiness",
            PlayerAction::Train => "Train pet to gain evolution points",
            PlayerAction::Clean => "Clean pet to increase cleanliness",
            PlayerAction::Sleep => "Put pet to sleep to restore energy",
        }
    }

    /// Returns all available player actions
    #[allow(dead_code)]
    pub fn all_actions() -> &'static [PlayerAction] {
        &[
            PlayerAction::Feed,
            PlayerAction::Play,
            PlayerAction::Train,
            PlayerAction::Clean,
            PlayerAction::Sleep,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_action_variants_exist() {
        // Ensure all required variants exist
        let _feed = PlayerAction::Feed;
        let _play = PlayerAction::Play;
        let _train = PlayerAction::Train;
        let _clean = PlayerAction::Clean;
        let _sleep = PlayerAction::Sleep;
    }

    #[test]
    fn test_player_action_equality() {
        assert_eq!(PlayerAction::Feed, PlayerAction::Feed);
        assert_ne!(PlayerAction::Feed, PlayerAction::Play);
    }

    #[test]
    fn test_player_action_as_str() {
        assert_eq!(PlayerAction::Feed.as_str(), "Feed");
        assert_eq!(PlayerAction::Play.as_str(), "Play");
        assert_eq!(PlayerAction::Train.as_str(), "Train");
        assert_eq!(PlayerAction::Clean.as_str(), "Clean");
        assert_eq!(PlayerAction::Sleep.as_str(), "Sleep");
    }

    #[test]
    fn test_player_action_description() {
        assert_eq!(PlayerAction::Feed.description(), "Give food to reduce pet's hunger");
        assert_eq!(PlayerAction::Play.description(), "Play with pet to increase happiness");
        assert_eq!(PlayerAction::Train.description(), "Train pet to gain evolution points");
        assert_eq!(PlayerAction::Clean.description(), "Clean pet to increase cleanliness");
        assert_eq!(PlayerAction::Sleep.description(), "Put pet to sleep to restore energy");
    }

    #[test]
    fn test_all_actions_completeness() {
        let actions = PlayerAction::all_actions();
        assert_eq!(actions.len(), 5);
        assert!(actions.contains(&PlayerAction::Feed));
        assert!(actions.contains(&PlayerAction::Play));
        assert!(actions.contains(&PlayerAction::Train));
        assert!(actions.contains(&PlayerAction::Clean));
        assert!(actions.contains(&PlayerAction::Sleep));
    }

    #[test]
    fn test_player_action_debug_formatting() {
        assert_eq!(format!("{:?}", PlayerAction::Feed), "Feed");
        assert_eq!(format!("{:?}", PlayerAction::Play), "Play");
    }

    #[test]
    fn test_player_action_clone_and_copy() {
        let original = PlayerAction::Feed;
        let cloned = original.clone();
        let copied = original;

        assert_eq!(original, cloned);
        assert_eq!(original, copied);
    }

    #[test]
    fn test_player_action_hash_trait() {
        use std::collections::HashSet;

        let mut actions = HashSet::new();
        actions.insert(PlayerAction::Feed);
        actions.insert(PlayerAction::Play);
        actions.insert(PlayerAction::Feed); // Duplicate should not increase size

        assert_eq!(actions.len(), 2);
        assert!(actions.contains(&PlayerAction::Feed));
        assert!(actions.contains(&PlayerAction::Play));
        assert!(!actions.contains(&PlayerAction::Train));
    }
}