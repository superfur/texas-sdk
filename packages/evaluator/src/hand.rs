use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HandType {
    StraightFlush = 0,
    FourOfAKind = 1,
    FullHouse = 2,
    Flush = 3,
    Straight = 4,
    ThreeOfAKind = 5,
    TwoPair = 6,
    OnePair = 7,
    HighCard = 8,
}

impl HandType {
    pub fn name(self) -> &'static str {
        match self {
            HandType::StraightFlush => "Straight Flush",
            HandType::FourOfAKind => "Four of a Kind",
            HandType::FullHouse => "Full House",
            HandType::Flush => "Flush",
            HandType::Straight => "Straight",
            HandType::ThreeOfAKind => "Three of a Kind",
            HandType::TwoPair => "Two Pair",
            HandType::OnePair => "One Pair",
            HandType::HighCard => "High Card",
        }
    }

    pub fn from_rank(rank: u16) -> Self {
        if rank < 200 {
            HandType::StraightFlush
        } else if rank < 500 {
            HandType::FourOfAKind
        } else if rank < 1000 {
            HandType::FullHouse
        } else if rank < 11000 {
            HandType::Flush
        } else if rank < 11200 {
            HandType::Straight
        } else if rank < 14000 {
            HandType::ThreeOfAKind
        } else if rank < 17000 {
            HandType::TwoPair
        } else if rank < 46000 {
            HandType::OnePair
        } else {
            HandType::HighCard
        }
    }
}
