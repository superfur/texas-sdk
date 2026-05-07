use crate::game::Street;

const NUM_STRENGTH_BUCKETS: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandBucket(pub u16);

impl HandBucket {
    pub fn raw(self) -> u16 {
        self.0
    }
}

pub fn abstract_preflop(c1: u8, c2: u8) -> u16 {
    let r1 = (c1 % 13).min(c2 % 13);
    let r2 = (c1 % 13).max(c2 % 13);
    let suited = (c1 / 13) == (c2 / 13);

    if r1 == r2 {
        (12 - r1) as u16
    } else if suited {
        13 + (12 - r2) as u16 * 12 + (12 - r1) as u16
    } else {
        13 + 144 + (12 - r2) as u16 * 12 + (12 - r1) as u16
    }
}

pub fn abstract_postflop(rank: u16) -> u8 {
    let strength = 55372 - rank as u32;
    let bucket = (strength * NUM_STRENGTH_BUCKETS as u32 / 55372).min((NUM_STRENGTH_BUCKETS - 1) as u32);
    bucket as u8
}

pub fn abstract_hand(hole: [u8; 2], community: &[u8], street: Street) -> HandBucket {
    match street {
        Street::PreFlop => HandBucket(abstract_preflop(hole[0], hole[1])),
        _ => {
            let rank = evaluate_hand(hole, community);
            let bucket = abstract_postflop(rank);
            HandBucket(bucket as u16)
        }
    }
}

fn evaluate_hand(hole: [u8; 2], community: &[u8]) -> u16 {
    let mut all = Vec::with_capacity(7);
    all.push(hole[0]);
    all.push(hole[1]);
    all.extend_from_slice(community);

    match all.len() {
        5 => {
            let arr: [u8; 5] = [all[0], all[1], all[2], all[3], all[4]];
            evaluator::evaluate_5cards(&arr)
        }
        6 => {
            let mut best = u16::MAX;
            for skip in 0..6usize {
                let five: Vec<u8> = all.iter().enumerate()
                    .filter(|(i, _)| *i != skip)
                    .map(|(_, &v)| v)
                    .collect();
                let arr: [u8; 5] = [five[0], five[1], five[2], five[3], five[4]];
                let rank = evaluator::evaluate_5cards(&arr);
                if rank < best {
                    best = rank;
                }
            }
            best
        }
        7 => {
            let arr: [u8; 7] = [all[0], all[1], all[2], all[3], all[4], all[5], all[6]];
            evaluator::evaluate_7cards(&arr)
        }
        _ => u16::MAX,
    }
}

pub fn infoset_key(street: Street, bucket: HandBucket, action_history: &[u8], pot_bucket: u8) -> u64 {
    let mut key: u64 = 14695981039346656037;
    key ^= street as u64;
    key = key.wrapping_mul(1099511628211);
    key ^= bucket.raw() as u64;
    key = key.wrapping_mul(1099511628211);
    key ^= pot_bucket as u64;
    key = key.wrapping_mul(1099511628211);
    for &a in action_history.iter().take(4) {
        key ^= a as u64;
        key = key.wrapping_mul(1099511628211);
    }
    key
}
