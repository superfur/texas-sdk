//! Core hand evaluation engine.
//!
//! Non-overlapping encoding:
//!   Straight Flush:  BASE_SF     (0)      + kicker   → max 156
//!   Four of a Kind:  BASE_QUADS  (200)    + kicker   → max 368
//!   Full House:      BASE_FH     (500)    + kicker   → max 668
//!   Flush:           BASE_FLUSH  (1000)   + kicker   → max 10372
//!   Straight:        BASE_STR    (11000)  + kicker   → max 11156
//!   Three of a Kind: BASE_TRIPS  (11200)  + kicker   → max 13436
//!   Two Pair:        BASE_2PAIR  (14000)  + kicker   → max 16196
//!   One Pair:        BASE_1PAIR  (17000)  + kicker   → max 45560
//!   High Card:       BASE_HI     (46000)  + kicker   → max 55372
//!
//! Lower score = stronger hand. All values fit in u16.

const BASE_SF: u16 = 0;
const BASE_QUADS: u16 = 200;
const BASE_FH: u16 = 500;
const BASE_FLUSH: u16 = 1000;
const BASE_STR: u16 = 11000;
const BASE_TRIPS: u16 = 11200;
const BASE_2PAIR: u16 = 14000;
const BASE_1PAIR: u16 = 17000;
const BASE_HI: u16 = 46000;

#[inline]
fn encode_kicker_5(r0: u8, r1: u8, r2: u8, r3: u8, r4: u8) -> u16 {
    let r0 = (r0 as u16).min(12);
    let r1 = (r1 as u16).min(12);
    let r2 = (r2 as u16).min(12);
    let r3 = (r3 as u16).min(12);
    let r4 = (r4 as u16).min(12);
    r0 * 625 + r1 * 125 + r2 * 25 + r3 * 5 + r4
}

#[inline]
fn encode_kicker_3(r0: u8, r1: u8, r2: u8) -> u16 {
    let r0 = (r0 as u16).min(12);
    let r1 = (r1 as u16).min(12);
    let r2 = (r2 as u16).min(12);
    r0 * 169 + r1 * 13 + r2
}

pub enum ComparisonResult {
    Win,
    Loss,
    Tie,
}

/// Compact evaluator producing comparable hand ranks in u16.
pub struct InnerEvaluator {
    _private: (),
}

impl InnerEvaluator {
    pub const fn new() -> Self {
        Self { _private: () }
    }

    #[inline]
    pub fn evaluate_5(&self, cards: &[u8; 5]) -> u16 {
        self.classify_5(cards)
    }

    #[inline]
    pub fn evaluate_7(&self, cards: &[u8; 7]) -> u16 {
        let mut best = u16::MAX;
        for &mask in &C5_MASKS {
            let mut five = [0u8; 5];
            let mut fi = 0usize;
            let mut bit = 0u8;
            while bit < 7 && fi < 5 {
                if mask & (1 << bit) != 0 {
                    five[fi] = cards[bit as usize];
                    fi += 1;
                }
                bit += 1;
            }
            let rank = self.classify_5(&five);
            if rank < best {
                best = rank;
            }
        }
        best
    }

    fn classify_5(&self, cards: &[u8; 5]) -> u16 {
        let ranks: [u8; 5] = [
            cards[0] % 13, cards[1] % 13, cards[2] % 13,
            cards[3] % 13, cards[4] % 13,
        ];
        let suits: [u8; 5] = [
            cards[0] / 13, cards[1] / 13, cards[2] / 13,
            cards[3] / 13, cards[4] / 13,
        ];

        let mut hist = [0u8; 13];
        for &r in &ranks {
            hist[r as usize] += 1;
        }

        let mut entries: [(u8, u8); 5] = [(0, 0); 5];
        let mut ei = 0usize;
        for rank in (0..13u8).rev() {
            let count = hist[rank as usize];
            if count > 0 {
                entries[ei] = (rank, count);
                ei += 1;
            }
        }
        entries.sort_by(|a, b| (b.1, b.0).cmp(&(a.1, a.0)));

        let count0 = entries[0].1;
        let count1 = entries[1].1;

        let is_flush = suits[0] == suits[1] && suits[1] == suits[2]
            && suits[2] == suits[3] && suits[3] == suits[4];

        let (is_straight, straight_high) = self.detect_straight(&ranks);

        if is_flush && is_straight {
            return BASE_SF + (12 - straight_high) as u16 * 13;
        }
        if count0 == 4 {
            return BASE_QUADS + (12 - entries[0].0) as u16 * 13 + (12 - entries[1].0) as u16;
        }
        if count0 == 3 && count1 == 2 {
            return BASE_FH + (12 - entries[0].0) as u16 * 13 + (12 - entries[1].0) as u16;
        }
        if is_flush {
            return BASE_FLUSH + encode_kicker_5(
                12 - entries[0].0, 12 - entries[1].0, 12 - entries[2].0,
                12 - entries[3].0, 12 - entries[4].0);
        }
        if is_straight {
            return BASE_STR + (12 - straight_high) as u16 * 13;
        }
        if count0 == 3 {
            return BASE_TRIPS + encode_kicker_3(
                12 - entries[0].0, 12 - entries[2].0, 12 - entries[3].0);
        }
        if count0 == 2 && count1 == 2 {
            let hi = entries[0].0.max(entries[1].0);
            let lo = entries[0].0.min(entries[1].0);
            return BASE_2PAIR + (12 - hi) as u16 * 169 + (12 - lo) as u16 * 13 + (12 - entries[2].0) as u16;
        }
        if count0 == 2 {
            return BASE_1PAIR + (12 - entries[0].0) as u16 * 2197
                + (12 - entries[2].0) as u16 * 169
                + (12 - entries[3].0) as u16 * 13
                + (12 - entries[4].0) as u16;
        }
        BASE_HI + encode_kicker_5(
            12 - entries[0].0, 12 - entries[1].0, 12 - entries[2].0,
            12 - entries[3].0, 12 - entries[4].0)
    }

    #[inline]
    fn detect_straight(&self, ranks: &[u8; 5]) -> (bool, u8) {
        let mut sorted = *ranks;
        sorted.sort_by(|a, b| b.cmp(a));

        // Remove duplicates
        let mut unique: [u8; 5] = [0; 5];
        let mut uc = 0usize;
        for &r in &sorted {
            let mut exists = false;
            for &u in &unique[..uc] {
                if u == r { exists = true; break; }
            }
            if !exists && uc < 5 {
                unique[uc] = r;
                uc += 1;
            }
        }

        if uc < 5 {
            return (false, 0);
        }

        // Wheel: A-5-4-3-2 → descending: [12, 3, 2, 1, 0]
        if unique[0] == 12 && unique[1] == 3 && unique[2] == 2
            && unique[3] == 1 && unique[4] == 0 {
            return (true, 3); // 5-high
        }

        // Normal straight: descending order, unique[i] = start+4-i
        for start in 0..9u8 {
            let ok = (0..5).all(|i| unique[i] == start + 4 - i as u8);
            if ok {
                return (true, start + 4);
            }
        }

        (false, 0)
    }
}

// C(7,5) = 21 combinations
const C5_MASKS: [u8; 21] = {
    let mut masks = [0u8; 21];
    let mut idx = 0;
    let mut skip_a = 0u8;
    while skip_a < 7 {
        let mut skip_b = skip_a + 1;
        while skip_b < 7 {
            let mut mask: u8 = 0;
            let mut bit = 0u8;
            while bit < 7 {
                if bit != skip_a && bit != skip_b {
                    mask |= 1 << bit;
                }
                bit += 1;
            }
            masks[idx] = mask;
            idx += 1;
            skip_b += 1;
        }
        skip_a += 1;
    }
    masks
};
