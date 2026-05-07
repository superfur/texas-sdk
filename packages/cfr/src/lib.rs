mod abstraction;
mod game;
mod infoset;
mod precomputed;
mod recommender;
mod solver;
mod strategy;
mod texas_holdem;

pub use abstraction::{abstract_hand, abstract_postflop, abstract_preflop, HandBucket};
pub use game::{Action, GameState, Player, Street};
pub use infoset::{InformationSet, InfoSetStore};
pub use precomputed::StrategyFile;
pub use recommender::{
    ActionRecord, GameSnapshot, OpponentProfile, Recommendation, RecommenderEngine,
};
pub use solver::CFRSolver;
pub use strategy::PreflopStrategy;
pub use texas_holdem::{TexasHoldemConfig, TexasHoldemState};

#[cfg(test)]
mod tests {
    use crate::game::GameState;
    use crate::solver::CFRSolver;
    use crate::{Action, InfoSetStore, TexasHoldemConfig, TexasHoldemState};

    #[derive(Clone)]
    struct KuhnPoker {
        card_p0: u8,
        card_p1: u8,
        actions: Vec<bool>,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
    enum KuhnAction {
        Pass,
        Bet,
    }

    impl KuhnPoker {
        fn new(card_p0: u8, card_p1: u8) -> Self {
            Self { card_p0, card_p1, actions: vec![] }
        }

        fn is_betting_round_over(&self) -> bool {
            match self.actions.len() {
                0 | 1 => false,
                2 => self.actions[0] || !self.actions[1],
                _ => true,
            }
        }

        fn winner(&self) -> usize {
            if self.card_p0 > self.card_p1 { 0 } else { 1 }
        }
    }

    impl GameState for KuhnPoker {
        type Action = KuhnAction;
        type Player = u8;

        fn current_player(&self) -> Self::Player {
            match self.actions.len() {
                0 => 0,
                1 => 1,
                2 if !self.actions[0] && self.actions[1] => 0,
                _ => 0,
            }
        }

        fn player_index(player: &Self::Player) -> usize {
            *player as usize
        }

        fn legal_actions(&self) -> Vec<Self::Action> {
            if self.is_betting_round_over() { return vec![]; }
            vec![KuhnAction::Pass, KuhnAction::Bet]
        }

        fn apply(&self, action: &Self::Action) -> Self {
            let mut next = self.clone();
            next.actions.push(matches!(action, KuhnAction::Bet));
            next
        }

        fn is_terminal(&self) -> bool {
            self.is_betting_round_over()
        }

        fn utility(&self) -> Vec<f32> {
            let n = self.actions.len();
            let w = self.winner();

            let payoff = if n == 2 && !self.actions[0] && !self.actions[1] {
                if w == 0 { 1.0 } else { -1.0 }
            } else if n == 2 && self.actions[0] && !self.actions[1] {
                1.0
            } else if n == 2 && self.actions[0] && self.actions[1] {
                if w == 0 { 2.0 } else { -2.0 }
            } else if n == 3 && !self.actions[0] && self.actions[1] && !self.actions[2] {
                -1.0
            } else if n == 3 && !self.actions[0] && self.actions[1] && self.actions[2] {
                if w == 0 { 2.0 } else { -2.0 }
            } else {
                0.0
            };

            vec![payoff, -payoff]
        }

        fn information_set_key(&self, player: Self::Player) -> u64 {
            let card = if player == 0 { self.card_p0 } else { self.card_p1 };
            let mut key: u64 = card as u64;
            key |= (player as u64) << 4;
            for (i, &a) in self.actions.iter().enumerate() {
                key |= (a as u64) << (8 + i * 2);
            }
            key
        }

        fn num_players(&self) -> usize { 2 }
    }

    fn train_kuhn(iterations: usize) -> CFRSolver<KuhnPoker> {
        let mut solver: CFRSolver<KuhnPoker> = CFRSolver::new(KuhnPoker::new(0, 0));
        let deals: [(u8, u8); 6] = [
            (0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1),
        ];
        for _ in 0..iterations {
            for &(c0, c1) in &deals {
                solver.cfr(&KuhnPoker::new(c0, c1), &[1.0 / 6.0, 1.0 / 6.0]);
            }
        }
        solver
    }

    #[test]
    fn test_kuhn_nash_equilibrium() {
        let solver = train_kuhn(50000);
        let s = solver.get_average_strategy(&KuhnPoker::new(0, 1));
        assert!(s[1] > 0.1 && s[1] < 0.6, "P0 Jack bet prob ~1/3, got {}", s[1]);

        let s = solver.get_average_strategy(&KuhnPoker::new(2, 0));
        assert!(s[1] > 0.1, "P0 King bet prob should be significant, got {}", s[1]);
    }

    #[test]
    fn test_kuhn_game_value() {
        let mut solver = train_kuhn(100000);
        let deals: [(u8, u8); 6] = [
            (0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1),
        ];
        let total_p0: f32 = deals.iter()
            .map(|&(c0, c1)| solver.cfr(&KuhnPoker::new(c0, c1), &[1.0 / 6.0, 1.0 / 6.0])[0])
            .sum();
        assert!(total_p0 < -0.01, "P0 game value should be negative, got {}", total_p0);
    }

    #[test]
    fn test_texas_holdem_state_creation() {
        let config = TexasHoldemConfig::heads_up();
        let state = TexasHoldemState::new(config);
        assert!(!state.is_terminal());
        assert_eq!(state.num_players(), 2);
        assert!(!state.legal_actions().is_empty());
    }

    #[test]
    fn test_texas_holdem_6max_creation() {
        let config = TexasHoldemConfig::six_max();
        let state = TexasHoldemState::new(config);
        assert!(!state.is_terminal());
        assert_eq!(state.num_players(), 6);
        assert!(!state.legal_actions().is_empty());
    }

    #[test]
    fn test_texas_holdem_fold_terminal() {
        let config = TexasHoldemConfig::heads_up();
        let state = TexasHoldemState::new(config);
        let folded = state.apply(&Action::Fold);
        assert!(folded.is_terminal());
    }

    #[test]
    fn test_texas_holdem_full_hand() {
        let config = TexasHoldemConfig::heads_up();
        let mut state = TexasHoldemState::new(config);

        while !state.is_terminal() {
            let actions = state.legal_actions();
            state = state.apply(&actions[0]);
        }

        let util = state.utility();
        assert_eq!(util.len(), 2);
    }

    #[test]
    fn test_strategy_serialization() {
        use crate::precomputed::StrategyFile;
        let mut store = InfoSetStore::new();
        store.get_or_create(42, 3).regret_sum = vec![1.0, 2.0, 0.5];

        let file = StrategyFile::from_store(&store);
        let bytes = file.to_bytes().unwrap();
        let decoded = StrategyFile::from_bytes(&bytes).unwrap();

        assert_eq!(decoded.num_entries, 1);
        assert_eq!(decoded.entries[0].0, 42);
    }
}
