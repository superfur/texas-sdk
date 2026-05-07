use crate::game::{Action, GameState, Player, Street};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TexasHoldemConfig {
    pub num_players: usize,
    pub small_blind: u32,
    pub big_blind: u32,
    pub starting_chips: u32,
}

impl Default for TexasHoldemConfig {
    fn default() -> Self {
        Self {
            num_players: 2,
            small_blind: 1,
            big_blind: 2,
            starting_chips: 1000,
        }
    }
}

impl TexasHoldemConfig {
    pub fn heads_up() -> Self {
        Self { num_players: 2, ..Self::default() }
    }

    pub fn six_max() -> Self {
        Self { num_players: 6, ..Self::default() }
    }
}

#[derive(Clone, Debug)]
pub struct TexasHoldemState {
    config: TexasHoldemConfig,
    street: Street,
    current_player_idx: usize,
    dealer_idx: usize,
    pot: u32,
    chips: Vec<u32>,
    round_bet: Vec<u32>,
    total_bet: Vec<u32>,
    folded: Vec<bool>,
    hole_cards: Vec<[u8; 2]>,
    community_cards: Vec<u8>,
    actions_this_round: Vec<(usize, Action)>,
    last_raiser: Option<usize>,
    min_raise: u32,
    deck: Vec<u8>,
    #[allow(dead_code)]
    game_id: u64,
}

impl TexasHoldemState {
    pub fn new(config: TexasHoldemConfig) -> Self {
        let n = config.num_players;
        let mut chips = vec![config.starting_chips; n];
        chips[1 % n] -= config.small_blind;
        chips[2 % n] -= config.big_blind;

        let mut round_bet = vec![0u32; n];
        round_bet[1 % n] = config.small_blind;
        round_bet[2 % n] = config.big_blind;

        let game_id = Self::next_game_id();
        let mut deck: Vec<u8> = (0..52).collect();
        Self::shuffle_deck(&mut deck, game_id);

        let mut hole_cards = Vec::with_capacity(n);
        for _ in 0..n {
            hole_cards.push([deck.pop().unwrap_or(0), deck.pop().unwrap_or(0)]);
        }

        let first_to_act = if n == 2 { 0 } else { 3 % n };
        let initial_pot = config.small_blind + config.big_blind;
        let min_raise = config.big_blind;

        Self {
            config,
            street: Street::PreFlop,
            current_player_idx: first_to_act,
            dealer_idx: 0,
            pot: initial_pot,
            chips,
            round_bet,
            total_bet: vec![0u32; n],
            folded: vec![false; n],
            hole_cards,
            community_cards: Vec::new(),
            actions_this_round: Vec::new(),
            last_raiser: Some(2 % n),
            min_raise,
            deck,
            game_id,
        }
    }

    fn next_game_id() -> u64 {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    fn shuffle_deck(deck: &mut [u8], seed: u64) {
        let n = deck.len();
        let mut state = seed.wrapping_mul(0x9E3779B97F4A7C15);
        for i in (1..n).rev() {
            state ^= state >> 33;
            state = state.wrapping_mul(0xFF51AFD7ED558CCD);
            state ^= state >> 33;
            state = state.wrapping_mul(0xC4CEB9FE1A85EC53);
            state ^= state >> 33;
            let j = (state as usize) % (i + 1);
            deck.swap(i, j);
        }
    }

    fn active_players(&self) -> usize {
        self.folded.iter().filter(|&&f| !f).count()
    }

    fn max_active_bet(&self) -> u32 {
        self.round_bet.iter().zip(self.folded.iter())
            .filter(|(_, &f)| !f)
            .map(|(&b, _)| b)
            .max()
            .unwrap_or(0)
    }

    fn build_utility(&self, winner: usize) -> Vec<f32> {
        let n = self.config.num_players;
        let mut util = vec![0.0f32; n];
        util[winner] = self.pot as f32;
        for (i, u) in util.iter_mut().enumerate() {
            *u -= self.total_bet[i] as f32;
        }
        util
    }

    fn advance_street(&mut self) {
        self.round_bet.fill(0);
        self.actions_this_round.clear();
        self.last_raiser = None;

        match self.street {
            Street::PreFlop => {
                self.street = Street::Flop;
                for _ in 0..3 {
                    if let Some(c) = self.deck.pop() {
                        self.community_cards.push(c);
                    }
                }
            }
            Street::Flop => {
                self.street = Street::Turn;
                if let Some(c) = self.deck.pop() {
                    self.community_cards.push(c);
                }
            }
            Street::Turn => {
                self.street = Street::River;
                if let Some(c) = self.deck.pop() {
                    self.community_cards.push(c);
                }
            }
            Street::River => {
                self.street = Street::ShowDown;
            }
            Street::ShowDown => {}
        }

        self.current_player_idx = self.first_active_after(self.dealer_idx);
    }

    fn first_active_after(&self, pos: usize) -> usize {
        let n = self.config.num_players;
        (1..=n)
            .map(|i| (pos + i) % n)
            .find(|&idx| !self.folded[idx])
            .unwrap_or(0)
    }

    fn is_round_complete(&self) -> bool {
        let active = self.active_players();
        if active <= 1 || self.actions_this_round.is_empty() {
            return active <= 1;
        }

        let action_count = self.actions_this_round.len();
        let n = self.config.num_players;

        match self.last_raiser {
            Some(raiser) => {
                let last = self.actions_this_round.last();
                match last {
                    Some(&(_, Action::Call | Action::Check)) => {
                        let rounds_since_raise = self.actions_this_round.iter().rev()
                            .take_while(|(p, _)| *p != raiser)
                            .count();
                        let active_after_raiser = (raiser + 1..raiser + n)
                            .filter(|&i| !self.folded[i % n])
                            .count();
                        rounds_since_raise >= active_after_raiser
                    }
                    _ => false,
                }
            }
            None => {
                match self.actions_this_round.last() {
                    Some(&(_, Action::Check)) => action_count >= active,
                    _ => false,
                }
            }
        }
    }

    fn compute_raise_amount(&self, action: &Action) -> u32 {
        let current = self.round_bet[self.current_player_idx];
        let to_call = self.max_active_bet() - current;
        let pot_size = self.pot + to_call;

        match action {
            Action::RaiseSmall => to_call + (self.min_raise / 3).max(1),
            Action::RaisePot => to_call + pot_size,
            Action::AllIn => self.chips[self.current_player_idx],
            _ => 0,
        }
    }
}

impl GameState for TexasHoldemState {
    type Action = Action;
    type Player = Player;

    fn current_player(&self) -> Self::Player {
        Player(self.current_player_idx as u8)
    }

    fn player_index(player: &Self::Player) -> usize {
        player.0 as usize
    }

    fn legal_actions(&self) -> Vec<Self::Action> {
        if self.street == Street::ShowDown {
            return vec![];
        }

        let mut actions = Vec::new();
        let to_call = self.max_active_bet() - self.round_bet[self.current_player_idx];
        let chips = self.chips[self.current_player_idx];

        if to_call == 0 {
            actions.push(Action::Check);
        } else {
            actions.push(Action::Fold);
            if chips >= to_call {
                actions.push(Action::Call);
            }
        }

        if chips > to_call {
            if self.compute_raise_amount(&Action::RaiseSmall) > to_call {
                actions.push(Action::RaiseSmall);
            }
            if self.compute_raise_amount(&Action::RaisePot) > to_call {
                actions.push(Action::RaisePot);
            }
            actions.push(Action::AllIn);
        }

        actions
    }

    fn apply(&self, action: &Self::Action) -> Self {
        let mut next = self.clone();
        let idx = self.current_player_idx;

        match action {
            Action::Fold => {
                next.folded[idx] = true;
            }
            Action::Check => {}
            Action::Call => {
                let to_call = (next.max_active_bet() - next.round_bet[idx]).min(next.chips[idx]);
                next.chips[idx] -= to_call;
                next.round_bet[idx] += to_call;
                next.total_bet[idx] += to_call;
                next.pot += to_call;
            }
            Action::RaiseSmall | Action::RaisePot => {
                let amount = next.compute_raise_amount(action).min(next.chips[idx]);
                next.chips[idx] -= amount;
                next.round_bet[idx] += amount;
                next.total_bet[idx] += amount;
                next.pot += amount;
                next.last_raiser = Some(idx);
            }
            Action::AllIn => {
                let amount = next.chips[idx];
                next.chips[idx] = 0;
                next.round_bet[idx] += amount;
                next.total_bet[idx] += amount;
                next.pot += amount;
                next.last_raiser = Some(idx);
            }
        }

        next.actions_this_round.push((idx, *action));

        if next.active_players() <= 1 {
            next.street = Street::ShowDown;
            return next;
        }

        if next.is_round_complete() {
            next.advance_street();
        } else {
            loop {
                next.current_player_idx = (next.current_player_idx + 1) % next.config.num_players;
                if !next.folded[next.current_player_idx] {
                    break;
                }
            }
        }

        next
    }

    fn is_terminal(&self) -> bool {
        self.street == Street::ShowDown || self.active_players() <= 1
    }

    fn utility(&self) -> Vec<f32> {
        let n = self.config.num_players;
        let active: Vec<usize> = (0..n).filter(|&i| !self.folded[i]).collect();

        if active.len() == 1 {
            return self.build_utility(active[0]);
        }

        if active.is_empty() {
            return vec![0.0; n];
        }

        let mut best_rank = u16::MAX;
        let mut winner = active[0];

        for &p in &active {
            let h = self.hole_cards[p];
            let cc = &self.community_cards;
            let total = 2 + cc.len();

            let rank = if total >= 7 {
                evaluator::evaluate_7cards(&[h[0], h[1], cc[0], cc[1], cc[2], cc[3], cc[4]])
            } else if total == 6 {
                (0..6)
                    .map(|skip| {
                        let five: [u8; 5] = [h[0], h[1], cc[0], cc[1], cc[2]]
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != skip)
                            .map(|(_, &v)| v)
                            .collect::<Vec<_>>()
                            .try_into()
                            .unwrap();
                        evaluator::evaluate_5cards(&five)
                    })
                    .min()
                    .unwrap_or(u16::MAX)
            } else if total == 5 {
                evaluator::evaluate_5cards(&[h[0], h[1], cc[0], cc[1], cc[2]])
            } else {
                u16::MAX
            };

            if rank < best_rank {
                best_rank = rank;
                winner = p;
            }
        }

        self.build_utility(winner)
    }

    fn information_set_key(&self, player: Self::Player) -> u64 {
        let idx = player.index();
        let mut hash: u64 = 14695981039346656037;

        hash ^= self.street as u64;
        hash = hash.wrapping_mul(1099511628211);
        hash ^= idx as u64;
        hash = hash.wrapping_mul(1099511628211);

        if idx < self.hole_cards.len() {
            hash ^= self.hole_cards[idx][0] as u64;
            hash = hash.wrapping_mul(1099511628211);
            hash ^= self.hole_cards[idx][1] as u64;
            hash = hash.wrapping_mul(1099511628211);
        }

        for &c in &self.community_cards {
            hash ^= c as u64;
            hash = hash.wrapping_mul(1099511628211);
        }

        for &(p, a) in self.actions_this_round.iter().take(8) {
            hash ^= (p as u64) << 8 | (a.as_str().bytes().next().unwrap_or(0) as u64);
            hash = hash.wrapping_mul(1099511628211);
        }

        hash
    }

    fn num_players(&self) -> usize {
        self.config.num_players
    }
}
