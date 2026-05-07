use serde::{Deserialize, Serialize};
use std::hash::Hash;

pub trait GameState: Clone {
    type Action: Clone + Copy + Eq + Hash + Send + Sync;
    type Player: Copy + Eq + Hash + Send + Sync;

    fn current_player(&self) -> Self::Player;
    fn player_index(player: &Self::Player) -> usize;
    fn legal_actions(&self) -> Vec<Self::Action>;
    fn apply(&self, action: &Self::Action) -> Self;
    fn is_terminal(&self) -> bool;
    fn utility(&self) -> Vec<f32>;
    fn information_set_key(&self, player: Self::Player) -> u64;
    fn num_players(&self) -> usize;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Street {
    PreFlop,
    Flop,
    Turn,
    River,
    ShowDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    Fold,
    Check,
    Call,
    RaiseSmall,
    RaisePot,
    AllIn,
}

impl Action {
    pub fn as_str(&self) -> &'static str {
        match self {
            Action::Fold => "fold",
            Action::Check => "check",
            Action::Call => "call",
            Action::RaiseSmall => "raise_33",
            Action::RaisePot => "raise_pot",
            Action::AllIn => "all_in",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Player(pub u8);

impl Player {
    pub fn index(self) -> usize {
        self.0 as usize
    }
}
