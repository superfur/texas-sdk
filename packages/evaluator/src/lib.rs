//! Texas Poker Hand Evaluator
//!
//! Fast 5-card and 7-card hand evaluation.
//! Rankings: lower value = stronger hand.

mod cards;
mod evaluator;
mod hand;

pub use cards::{Card, Rank, Suit};
pub use evaluator::ComparisonResult;
pub use hand::HandType;

static EVALUATOR: evaluator::InnerEvaluator = evaluator::InnerEvaluator::new();

#[inline]
pub fn evaluate_5cards(cards: &[u8; 5]) -> u16 {
    EVALUATOR.evaluate_5(cards)
}

#[inline]
pub fn evaluate_7cards(cards: &[u8; 7]) -> u16 {
    EVALUATOR.evaluate_7(cards)
}

pub fn evaluate_5cards_batch(hands: &[[u8; 5]]) -> Vec<u16> {
    hands.iter().map(evaluate_5cards).collect()
}

pub fn evaluate_7cards_batch(hands: &[[u8; 7]]) -> Vec<u16> {
    hands.iter().map(evaluate_7cards).collect()
}

#[inline]
pub fn compare_5cards(hand1: &[u8; 5], hand2: &[u8; 5]) -> ComparisonResult {
    match evaluate_5cards(hand1).cmp(&evaluate_5cards(hand2)) {
        std::cmp::Ordering::Less => ComparisonResult::Win,
        std::cmp::Ordering::Greater => ComparisonResult::Loss,
        std::cmp::Ordering::Equal => ComparisonResult::Tie,
    }
}

#[inline]
pub fn compare_7cards(hand1: &[u8; 7], hand2: &[u8; 7]) -> ComparisonResult {
    match evaluate_7cards(hand1).cmp(&evaluate_7cards(hand2)) {
        std::cmp::Ordering::Less => ComparisonResult::Win,
        std::cmp::Ordering::Greater => ComparisonResult::Loss,
        std::cmp::Ordering::Equal => ComparisonResult::Tie,
    }
}

pub fn hand_type(rank: u16) -> HandType {
    HandType::from_rank(rank)
}

pub fn hand_description(rank: u16, cards: &[u8]) -> String {
    let ht = hand_type(rank);
    let card_names: Vec<String> = cards.iter().map(|&c| Card::from_index(c).to_string()).collect();
    format!("{} with {:?}", ht.name(), card_names)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ci(suit: u8, rank: u8) -> u8 {
        suit * 13 + rank
    }

    #[test]
    fn test_straight_flush() {
        let wheel_sf = [ci(3, 12), ci(3, 0), ci(3, 1), ci(3, 2), ci(3, 3)];
        let rank = evaluate_5cards(&wheel_sf);
        assert_eq!(hand_type(rank), HandType::StraightFlush);

        let broadway_sf = [ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)];
        let rank2 = evaluate_5cards(&broadway_sf);
        assert_eq!(hand_type(rank2), HandType::StraightFlush);
        assert!(rank2 < rank, "Broadway SF should beat Wheel SF");
    }

    #[test]
    fn test_four_of_a_kind() {
        let quads = [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)];
        let rank = evaluate_5cards(&quads);
        assert_eq!(hand_type(rank), HandType::FourOfAKind);
    }

    #[test]
    fn test_full_house() {
        let fh = [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)];
        let rank = evaluate_5cards(&fh);
        assert_eq!(hand_type(rank), HandType::FullHouse);
    }

    #[test]
    fn test_flush() {
        let flush = [ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 10)];
        let rank = evaluate_5cards(&flush);
        assert_eq!(hand_type(rank), HandType::Flush);
    }

    #[test]
    fn test_straight() {
        let straight = [ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7)];
        let rank = evaluate_5cards(&straight);
        assert_eq!(hand_type(rank), HandType::Straight);
    }

    #[test]
    fn test_three_of_a_kind() {
        let trips = [ci(0, 0), ci(1, 0), ci(2, 0), ci(0, 3), ci(1, 5)];
        let rank = evaluate_5cards(&trips);
        assert_eq!(hand_type(rank), HandType::ThreeOfAKind);
    }

    #[test]
    fn test_two_pair() {
        let tp = [ci(0, 12), ci(1, 12), ci(0, 11), ci(1, 11), ci(2, 3)];
        let rank = evaluate_5cards(&tp);
        assert_eq!(hand_type(rank), HandType::TwoPair);
    }

    #[test]
    fn test_one_pair() {
        let pair = [ci(0, 12), ci(1, 12), ci(0, 11), ci(2, 10), ci(3, 9)];
        let rank = evaluate_5cards(&pair);
        assert_eq!(hand_type(rank), HandType::OnePair);
    }

    #[test]
    fn test_high_card() {
        let hc = [ci(0, 12), ci(1, 11), ci(2, 10), ci(3, 9), ci(0, 7)];
        let rank = evaluate_5cards(&hc);
        assert_eq!(hand_type(rank), HandType::HighCard);
    }

    #[test]
    fn test_hand_strength_hierarchy() {
        let hands: [[u8; 5]; 9] = [
            [ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)], // SF
            [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)],     // Quads
            [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)], // FH
            [ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 10)],    // Flush
            [ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7)],     // Straight
            [ci(0, 0), ci(1, 0), ci(2, 0), ci(0, 3), ci(1, 5)],     // Trips
            [ci(0, 12), ci(1, 12), ci(0, 11), ci(1, 11), ci(2, 3)], // 2Pair
            [ci(0, 12), ci(1, 12), ci(0, 11), ci(2, 10), ci(3, 9)], // 1Pair
            [ci(0, 12), ci(1, 11), ci(2, 10), ci(3, 9), ci(0, 7)],  // HighCard
        ];
        let names = ["SF", "Quads", "FH", "Flush", "Straight", "Trips", "2P", "1P", "HC"];

        let ranks: Vec<u16> = hands.iter().map(evaluate_5cards).collect();
        for i in 0..8 {
            assert!(ranks[i] < ranks[i + 1], "{} ({}) should beat {} ({})", names[i], ranks[i], names[i + 1], ranks[i + 1]);
        }
    }

    #[test]
    fn test_7card_best_hand_quads() {
        let seven = [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 3), ci(1, 4), ci(2, 5)];
        assert_eq!(hand_type(evaluate_7cards(&seven)), HandType::FourOfAKind);
    }

    #[test]
    fn test_7card_best_hand_flush() {
        let seven = [ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 8), ci(1, 12), ci(2, 11)];
        assert_eq!(hand_type(evaluate_7cards(&seven)), HandType::Flush);
    }

    #[test]
    fn test_7card_best_hand_straight() {
        let seven = [ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7), ci(1, 12), ci(2, 11)];
        assert_eq!(hand_type(evaluate_7cards(&seven)), HandType::Straight);
    }

    #[test]
    fn test_compare_5cards_win() {
        let h1 = [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)];
        let h2 = [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)];
        assert!(matches!(compare_5cards(&h1, &h2), ComparisonResult::Win));
    }

    #[test]
    fn test_compare_tie() {
        let h1 = [ci(0, 0), ci(0, 1), ci(0, 2), ci(0, 3), ci(0, 5)];
        let h2 = [ci(1, 0), ci(1, 1), ci(1, 2), ci(1, 3), ci(1, 5)];
        assert_eq!(evaluate_5cards(&h1), evaluate_5cards(&h2));
    }

    #[test]
    fn test_batch_5cards() {
        let hands: [[u8; 5]; 3] = [
            [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)],
            [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)],
            [ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 10)],
        ];
        let results = evaluate_5cards_batch(&hands);
        assert_eq!(results.len(), 3);
        assert!(results[0] < results[1]);
        assert!(results[1] < results[2]);
    }

    #[test]
    fn test_batch_7cards() {
        let hands: [[u8; 7]; 2] = [
            [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 3), ci(1, 4), ci(2, 5)],
            [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11), ci(2, 3), ci(3, 4)],
        ];
        assert_eq!(evaluate_7cards_batch(&hands).len(), 2);
    }

    #[test]
    fn test_wheel_straight() {
        let wheel = [ci(0, 12), ci(1, 0), ci(2, 1), ci(3, 2), ci(0, 3)];
        assert_eq!(hand_type(evaluate_5cards(&wheel)), HandType::Straight);
    }

    #[test]
    fn test_wheel_straight_flush() {
        let wheel_sf = [ci(3, 12), ci(3, 0), ci(3, 1), ci(3, 2), ci(3, 3)];
        assert_eq!(hand_type(evaluate_5cards(&wheel_sf)), HandType::StraightFlush);
    }

    #[test]
    fn test_higher_quads_beats_lower() {
        let hi = [ci(0, 12), ci(1, 12), ci(2, 12), ci(3, 12), ci(0, 0)];
        let lo = [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 12)];
        assert!(evaluate_5cards(&hi) < evaluate_5cards(&lo));
    }

    #[test]
    fn test_higher_flush_beats_lower() {
        let hi = [ci(0, 12), ci(0, 10), ci(0, 8), ci(0, 6), ci(0, 4)];
        let lo = [ci(0, 11), ci(0, 9), ci(0, 7), ci(0, 5), ci(0, 3)];
        assert!(evaluate_5cards(&hi) < evaluate_5cards(&lo));
    }

    #[test]
    fn test_higher_pair_beats_lower() {
        let hi = [ci(0, 12), ci(1, 12), ci(0, 3), ci(1, 4), ci(2, 5)];
        let lo = [ci(0, 0), ci(1, 0), ci(0, 3), ci(1, 4), ci(2, 5)];
        assert!(evaluate_5cards(&hi) < evaluate_5cards(&lo));
    }

    #[test]
    fn test_hand_description() {
        let cards = [ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)];
        let rank = evaluate_5cards(&cards);
        let desc = hand_description(rank, &cards);
        assert!(desc.contains("Straight Flush"));
    }

    #[test]
    fn test_benchmark_5card() {
        let cards = [ci(0, 0), ci(1, 4), ci(2, 8), ci(3, 12), ci(0, 6)];
        let start = std::time::Instant::now();
        let mut count = 0u64;
        while start.elapsed().as_secs() < 1 {
            for _ in 0..10000 {
                std::hint::black_box(evaluate_5cards(&cards));
            }
            count += 10000;
        }
        println!("5-card eval: {}/sec", count);
        assert!(count > 1_000_000, "Should exceed 1M evals/sec, got {}", count);
    }

    #[test]
    fn test_benchmark_7card() {
        let cards = [ci(0, 0), ci(1, 4), ci(2, 8), ci(3, 12), ci(0, 6), ci(1, 7), ci(2, 9)];
        let start = std::time::Instant::now();
        let mut count = 0u64;
        while start.elapsed().as_secs() < 1 {
            for _ in 0..10000 {
                std::hint::black_box(evaluate_7cards(&cards));
            }
            count += 10000;
        }
        println!("7-card eval: {}/sec", count);
        assert!(count > 50_000, "Should exceed 50K 7-card evals/sec (debug), got {}", count);
    }
}
