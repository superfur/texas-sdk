use crate::abstraction::{self, HandBucket};
use crate::game::{Action, Street};

#[derive(Clone, Debug)]
pub struct OpponentProfile {
    pub tightness: f32,
    pub aggression: f32,
}

impl Default for OpponentProfile {
    fn default() -> Self {
        Self {
            tightness: 0.5,
            aggression: 0.5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct GameSnapshot {
    pub hole_cards: [u8; 2],
    pub community_cards: Vec<u8>,
    pub pot: u32,
    pub to_call: u32,
    pub min_raise: u32,
    pub stack: u32,
    pub street: Street,
    pub num_opponents: u8,
    pub action_history: Vec<ActionRecord>,
}

#[derive(Clone, Copy, Debug)]
pub struct ActionRecord {
    pub street: Street,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub struct Recommendation {
    pub action: Action,
    pub amount: u32,
    pub confidence: f32,
    pub distribution: Vec<f32>,
    pub action_names: Vec<String>,
}

pub struct RecommenderEngine {
    rng_state: u64,
    opponent: OpponentProfile,
}

impl RecommenderEngine {
    pub fn new() -> Self {
        Self {
            rng_state: 0xCAFE_BABE_DEAD_BEEF,
            opponent: OpponentProfile::default(),
        }
    }

    pub fn with_opponent(mut self, profile: OpponentProfile) -> Self {
        self.opponent = profile;
        self
    }

    pub fn set_opponent(&mut self, profile: OpponentProfile) {
        self.opponent = profile;
    }

    pub fn initialize(&mut self) {
        let _ = crate::strategy::PreflopStrategy::global();
    }

    pub fn recommend(&mut self, snapshot: &GameSnapshot) -> Recommendation {
        let legal = self.legal_actions(snapshot);
        if legal.is_empty() {
            return Recommendation {
                action: Action::Check,
                amount: 0,
                confidence: 1.0,
                distribution: vec![],
                action_names: vec![],
            };
        }
        if legal.len() == 1 {
            return Recommendation {
                action: legal[0].action,
                amount: legal[0].amount,
                confidence: 1.0,
                distribution: vec![1.0],
                action_names: vec![legal[0].action.as_str().to_string()],
            };
        }

        let evs = self.compute_evs(snapshot, &legal);

        let bucket = abstraction::abstract_hand(
            snapshot.hole_cards,
            &snapshot.community_cards,
            snapshot.street,
        );
        let pot_bucket = self.pot_bucket(snapshot.pot, snapshot.stack);
        let history_bytes = self.encode_action_history(&snapshot.action_history);
        let _info_key = abstraction::infoset_key(snapshot.street, bucket, &history_bytes, pot_bucket);

        let gto_baseline = self.gto_baseline(&legal, bucket, snapshot.street);

        let mut combined: Vec<(ActionInfo, f32, f32)> = Vec::with_capacity(legal.len());
        let total_ev: f32 = evs.iter().map(|(_, ev)| ev.max(0.0)).sum();
        for (i, (action_info, ev)) in evs.into_iter().enumerate() {
            let ev_norm = if total_ev > 0.0 {
                ev.max(0.0) / total_ev
            } else {
                1.0 / legal.len() as f32
            };
            let gto = gto_baseline.get(i).copied().unwrap_or(ev_norm);
            let combined_prob = 0.6 * ev_norm + 0.4 * gto;
            combined.push((action_info, ev, combined_prob));
        }

        let sum: f32 = combined.iter().map(|(_, _, p)| *p).sum();
        if sum > 0.0 {
            for (_, _, ref mut p) in combined.iter_mut() {
                *p /= sum;
            }
        }

        let adjusted = self.apply_opponent_model(&combined, snapshot);

        let best_idx = adjusted
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
            .unwrap_or(0);

        let best = &adjusted[best_idx];
        let confidence = best.2;
        let distribution: Vec<f32> = adjusted.iter().map(|(_, _, p)| *p).collect();
        let action_names: Vec<String> = adjusted.iter().map(|(a, _, _)| a.action.as_str().to_string()).collect();

        Recommendation {
            action: best.0.action,
            amount: best.0.amount,
            confidence,
            distribution,
            action_names,
        }
    }

    fn legal_actions(&self, snap: &GameSnapshot) -> Vec<ActionInfo> {
        let mut actions = Vec::new();
        if snap.to_call == 0 {
            actions.push(ActionInfo { action: Action::Check, amount: 0 });
        } else {
            actions.push(ActionInfo { action: Action::Fold, amount: 0 });
            if snap.stack >= snap.to_call {
                actions.push(ActionInfo {
                    action: Action::Call,
                    amount: snap.to_call,
                });
            }
        }

        if snap.stack > snap.to_call {
            let small_raise = snap.to_call + snap.min_raise.max(1);
            if small_raise > snap.to_call && small_raise <= snap.stack {
                actions.push(ActionInfo {
                    action: Action::RaiseSmall,
                    amount: small_raise,
                });
            }
            let pot_raise = snap.to_call + snap.pot + snap.to_call;
            if pot_raise > snap.to_call && pot_raise <= snap.stack {
                actions.push(ActionInfo {
                    action: Action::RaisePot,
                    amount: pot_raise,
                });
            }
            actions.push(ActionInfo {
                action: Action::AllIn,
                amount: snap.stack,
            });
        }

        actions
    }

    fn compute_evs(&mut self, snap: &GameSnapshot, legal: &[ActionInfo]) -> Vec<(ActionInfo, f32)> {
        let simulations = 800u32;
        let n_actions = legal.len();
        let mut wins = vec![0u32; n_actions];
        let mut ties = vec![0u32; n_actions];
        let mut total = 0u32;

        let full_deck: Vec<u8> = (0..52).collect();
        let mut known = [false; 52];
        known[snap.hole_cards[0] as usize] = true;
        known[snap.hole_cards[1] as usize] = true;
        for &c in &snap.community_cards {
            known[c as usize] = true;
        }
        let available: Vec<u8> = full_deck.iter().filter(|&&c| !known[c as usize]).copied().collect();

        for _ in 0..simulations {
            let shuffled = self.shuffle(&available);
            let mut idx = 0;

            let mut opp_hands = Vec::with_capacity(snap.num_opponents as usize);
            for _ in 0..snap.num_opponents {
                opp_hands.push([shuffled[idx], shuffled[idx + 1]]);
                idx += 2;
            }

            let mut board = snap.community_cards.clone();
            while board.len() < 5 {
                board.push(shuffled[idx]);
                idx += 1;
            }

            let my_rank = evaluator::evaluate_7cards(&[
                snap.hole_cards[0], snap.hole_cards[1],
                board[0], board[1], board[2], board[3], board[4],
            ]);

            let mut best_opp = u16::MAX;
            for opp in &opp_hands {
                let opp_rank = evaluator::evaluate_7cards(&[
                    opp[0], opp[1],
                    board[0], board[1], board[2], board[3], board[4],
                ]);
                if opp_rank < best_opp {
                    best_opp = opp_rank;
                }
            }

            total += 1;
            for (i, action_info) in legal.iter().enumerate() {
                let fold_ev = if matches!(action_info.action, Action::Fold) {
                    -1.0
                } else {
                    0.0
                };

                if fold_ev < 0.0 {
                    wins[i] += 0;
                    ties[i] += 0;
                    continue;
                }

                match my_rank.cmp(&best_opp) {
                    std::cmp::Ordering::Less => wins[i] += 2,
                    std::cmp::Ordering::Equal => ties[i] += 1,
                    std::cmp::Ordering::Greater => {}
                }
            }
        }

        legal
            .iter()
            .enumerate()
            .map(|(i, action_info)| {
                if matches!(action_info.action, Action::Fold) {
                    (action_info.clone(), -1.0)
                } else {
                    let win_rate = wins[i] as f32 / (total * 2) as f32;
                    let tie_rate = ties[i] as f32 / (total * 2) as f32;
                    let pot_odds = if snap.pot > 0 {
                        action_info.amount as f32 / (snap.pot + action_info.amount) as f32
                    } else {
                        0.0
                    };
                    let ev = win_rate - (1.0 - win_rate - tie_rate) * pot_odds;
                    (action_info.clone(), ev)
                }
            })
            .collect()
    }

    fn gto_baseline(&self, legal: &[ActionInfo], bucket: HandBucket, street: Street) -> Vec<f32> {
        let strategy = crate::strategy::PreflopStrategy::global();

        let equity = match street {
            Street::PreFlop => strategy.equity_by_class(bucket.raw()),
            _ => bucket.raw() as f32 / 9.0 * 0.85 + 0.10,
        };

        let weights = strategy.action_weights_for(equity, street);

        let mut result = Vec::with_capacity(legal.len());
        for action_info in legal {
            let w = weights
                .iter()
                .find(|(a, _)| *a == action_info.action)
                .map(|(_, w)| *w)
                .unwrap_or(0.1);
            result.push(w);
        }

        let sum: f32 = result.iter().sum();
        if sum > 0.0 {
            result.iter().map(|w| w / sum).collect()
        } else {
            vec![1.0 / legal.len() as f32; legal.len()]
        }
    }

    fn apply_opponent_model(
        &self,
        combined: &[(ActionInfo, f32, f32)],
        snap: &GameSnapshot,
    ) -> Vec<(ActionInfo, f32, f32)> {
        let tight = self.opponent.tightness;
        let agg = self.opponent.aggression;

        let mut result: Vec<(ActionInfo, f32, f32)> = combined.to_vec();

        let has_aggressive_action = result.iter().any(|(a, _, _)| {
            matches!(a.action, Action::RaiseSmall | Action::RaisePot | Action::AllIn)
        });

        if has_aggressive_action {
            let bluff_boost = (1.0 - tight) * 0.3;
            let value_boost = tight * 0.2;

            for item in &mut result {
                match item.0.action {
                    Action::Fold => {
                        item.2 *= 1.0 - agg * 0.3;
                    }
                    Action::Check | Action::Call => {
                        item.2 *= 1.0 - bluff_boost * 0.5;
                    }
                    Action::RaiseSmall | Action::RaisePot => {
                        let ev = item.1;
                        if ev > 0.0 {
                            item.2 *= 1.0 + value_boost;
                        } else {
                            item.2 *= 1.0 + bluff_boost * 0.5;
                        }
                    }
                    Action::AllIn => {
                        let ev = item.1;
                        if ev > 0.5 {
                            item.2 *= 1.0 + value_boost;
                        } else {
                            item.2 *= 0.8;
                        }
                    }
                }
            }

            if snap.to_call > 0 && snap.to_call > snap.pot / 2 {
                for item in &mut result {
                    if matches!(item.0.action, Action::Call) {
                        item.2 *= 1.0 - tight * 0.3;
                    }
                }
            }
        }

        let sum: f32 = result.iter().map(|(_, _, p)| *p).sum();
        if sum > 0.0 {
            for (_, _, ref mut p) in result.iter_mut() {
                *p /= sum;
            }
        }

        result
    }

    fn pot_bucket(&self, pot: u32, stack: u32) -> u8 {
        if stack == 0 {
            return 0;
        }
        let ratio = pot as f32 / stack as f32;
        if ratio < 0.1 {
            0
        } else if ratio < 0.25 {
            1
        } else if ratio < 0.5 {
            2
        } else if ratio < 1.0 {
            3
        } else {
            4
        }
    }

    fn encode_action_history(&self, history: &[ActionRecord]) -> Vec<u8> {
        history
            .iter()
            .take(6)
            .map(|r| {
                let street_bits = match r.street {
                    Street::PreFlop => 0,
                    Street::Flop => 1,
                    Street::Turn => 2,
                    Street::River => 3,
                    Street::ShowDown => 4,
                };
                let action_bits = match r.action {
                    Action::Fold => 0,
                    Action::Check => 1,
                    Action::Call => 2,
                    Action::RaiseSmall => 3,
                    Action::RaisePot => 4,
                    Action::AllIn => 5,
                };
                street_bits * 8 + action_bits
            })
            .collect()
    }

    fn shuffle(&mut self, cards: &[u8]) -> Vec<u8> {
        let mut result = cards.to_vec();
        let n = result.len();
        for i in (1..n).rev() {
            self.rng_state ^= self.rng_state >> 33;
            self.rng_state = self.rng_state.wrapping_mul(0xFF51AFD7ED558CCD);
            self.rng_state ^= self.rng_state >> 33;
            self.rng_state = self.rng_state.wrapping_mul(0xC4CEB9FE1A85EC53);
            self.rng_state ^= self.rng_state >> 33;
            let j = (self.rng_state as usize) % (i + 1);
            result.swap(i, j);
        }
        result
    }
}

impl Default for RecommenderEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for GameSnapshot {
    fn default() -> Self {
        Self {
            hole_cards: [0, 1],
            community_cards: vec![],
            pot: 0,
            to_call: 0,
            min_raise: 2,
            stack: 1000,
            street: Street::PreFlop,
            num_opponents: 1,
            action_history: vec![],
        }
    }
}

#[derive(Clone, Debug)]
struct ActionInfo {
    action: Action,
    amount: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ci(suit: u8, rank: u8) -> u8 {
        suit * 13 + rank
    }

    #[test]
    fn test_recommend_preflop() {
        let mut engine = RecommenderEngine::new();
        let snap = GameSnapshot {
            hole_cards: [ci(0, 12), ci(1, 12)], // AA
            community_cards: vec![],
            pot: 3,
            to_call: 2,
            min_raise: 2,
            stack: 1000,
            street: Street::PreFlop,
            num_opponents: 1,
            action_history: vec![],
        };
        let rec = engine.recommend(&snap);
        assert!(!matches!(rec.action, Action::Fold), "AA should not recommend fold");
        assert!(rec.confidence > 0.0);
    }

    #[test]
    fn test_recommend_with_strong_hand() {
        let mut engine = RecommenderEngine::new();
        let snap = GameSnapshot {
            hole_cards: [ci(3, 12), ci(3, 11)],
            community_cards: vec![ci(3, 10), ci(3, 9), ci(3, 8)],
            pot: 100,
            to_call: 0,
            min_raise: 4,
            stack: 500,
            street: Street::Flop,
            num_opponents: 1,
            action_history: vec![],
        };
        let rec = engine.recommend(&snap);
        assert!(rec.confidence > 0.0);
        assert!(!rec.distribution.is_empty());
    }

    #[test]
    fn test_opponent_model_tight() {
        let mut engine = RecommenderEngine::new()
            .with_opponent(OpponentProfile { tightness: 0.9, aggression: 0.2 });

        let snap = GameSnapshot {
            hole_cards: [ci(0, 10), ci(1, 9)], // JT
            community_cards: vec![ci(0, 8), ci(1, 7), ci(2, 5)],
            pot: 100,
            to_call: 50,
            min_raise: 4,
            stack: 500,
            street: Street::Flop,
            num_opponents: 1,
            action_history: vec![],
        };
        let rec = engine.recommend(&snap);
        assert!(rec.confidence > 0.0);
    }
}
