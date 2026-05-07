use crate::abstraction::abstract_preflop;
use crate::game::{Action, Street};
use std::sync::OnceLock;

const TABLE_SIZE: usize = 302;
const SIMS_PER_CLASS: u32 = 1000;

pub struct PreflopStrategy {
    equities: Vec<f32>,
}

static INSTANCE: OnceLock<PreflopStrategy> = OnceLock::new();

impl PreflopStrategy {
    pub fn global() -> &'static Self {
        INSTANCE.get_or_init(Self::compute)
    }

    pub fn equity(&self, hole: [u8; 2]) -> f32 {
        let class = abstract_preflop(hole[0], hole[1]);
        self.equities.get(class as usize).copied().unwrap_or(0.5)
    }

    pub fn equity_by_class(&self, class: u16) -> f32 {
        self.equities.get(class as usize).copied().unwrap_or(0.5)
    }

    pub fn action_weights_for(&self, equity: f32, street: Street) -> [(Action, f32); 6] {
        match street {
            Street::PreFlop => preflop_weights(equity),
            _ => postflop_weights(equity),
        }
    }

    fn compute() -> Self {
        let mut equities = vec![0.5f32; TABLE_SIZE];
        let mut rng: u64 = 0xDEAD_BEEF_CAFE_1234;

        for r in 0u8..13 {
            let c1 = r;
            let c2 = r + 13;
            let class = abstract_preflop(c1, c2) as usize;
            equities[class] = simulate_equity(c1, c2, &mut rng);
        }

        for r1 in 0u8..13 {
            for r2 in (r1 + 1)..13u8 {
                let class = abstract_preflop(r1, r2) as usize;
                equities[class] = simulate_equity(r1, r2, &mut rng);
            }
        }

        for r1 in 0u8..13 {
            for r2 in (r1 + 1)..13u8 {
                let c2 = r2 + 13;
                let class = abstract_preflop(r1, c2) as usize;
                equities[class] = simulate_equity(r1, c2, &mut rng);
            }
        }

        Self { equities }
    }
}

fn preflop_weights(eq: f32) -> [(Action, f32); 6] {
    let (f, ch, ca, rs, rp, ai) = if eq > 0.75 {
        (0.01, 0.02, 0.12, 0.25, 0.35, 0.25)
    } else if eq > 0.65 {
        (0.01, 0.03, 0.20, 0.35, 0.30, 0.11)
    } else if eq > 0.55 {
        (0.02, 0.05, 0.40, 0.30, 0.15, 0.08)
    } else if eq > 0.45 {
        (0.05, 0.15, 0.40, 0.25, 0.10, 0.05)
    } else if eq > 0.35 {
        (0.10, 0.20, 0.40, 0.20, 0.07, 0.03)
    } else {
        (0.30, 0.20, 0.30, 0.12, 0.05, 0.03)
    };
    [
        (Action::Fold, f),
        (Action::Check, ch),
        (Action::Call, ca),
        (Action::RaiseSmall, rs),
        (Action::RaisePot, rp),
        (Action::AllIn, ai),
    ]
}

fn postflop_weights(eq: f32) -> [(Action, f32); 6] {
    let (f, ch, ca, rs, rp, ai) = if eq > 0.80 {
        (0.01, 0.05, 0.14, 0.30, 0.30, 0.20)
    } else if eq > 0.65 {
        (0.03, 0.10, 0.30, 0.30, 0.17, 0.10)
    } else if eq > 0.50 {
        (0.08, 0.20, 0.35, 0.22, 0.10, 0.05)
    } else if eq > 0.35 {
        (0.20, 0.25, 0.30, 0.15, 0.07, 0.03)
    } else {
        (0.40, 0.25, 0.20, 0.08, 0.04, 0.03)
    };
    [
        (Action::Fold, f),
        (Action::Check, ch),
        (Action::Call, ca),
        (Action::RaiseSmall, rs),
        (Action::RaisePot, rp),
        (Action::AllIn, ai),
    ]
}

fn simulate_equity(hole1: u8, hole2: u8, rng: &mut u64) -> f32 {
    let mut known = [false; 52];
    known[hole1 as usize] = true;
    known[hole2 as usize] = true;
    let available: Vec<u8> = (0..52).filter(|&c| !known[c as usize]).collect();

    let mut wins = 0u32;
    let mut ties = 0u32;

    for _ in 0..SIMS_PER_CLASS {
        let deck = shuffle(&available, rng);
        let my_rank = evaluator::evaluate_7cards(&[
            hole1, hole2, deck[0], deck[1], deck[2], deck[3], deck[4],
        ]);
        let opp_rank = evaluator::evaluate_7cards(&[
            deck[5], deck[6], deck[0], deck[1], deck[2], deck[3], deck[4],
        ]);
        match my_rank.cmp(&opp_rank) {
            std::cmp::Ordering::Less => wins += 1,
            std::cmp::Ordering::Equal => ties += 1,
            std::cmp::Ordering::Greater => {}
        }
    }

    (wins as f32 + ties as f32 * 0.5) / SIMS_PER_CLASS as f32
}

fn shuffle(cards: &[u8], rng: &mut u64) -> Vec<u8> {
    let mut result = cards.to_vec();
    for i in (1..result.len()).rev() {
        *rng ^= *rng >> 33;
        *rng = rng.wrapping_mul(0xFF51AFD7ED558CCD);
        *rng ^= *rng >> 33;
        *rng = rng.wrapping_mul(0xC4CEB9FE1A85EC53);
        *rng ^= *rng >> 33;
        let j = (*rng as usize) % (i + 1);
        result.swap(i, j);
    }
    result
}
