//! Card representation utilities.
//!
//! Card indices 0-51:
//!   Suit 0 (Clubs):    0-12  → 2♣, 3♣, ..., A♣
//!   Suit 1 (Diamonds): 13-25 → 2♦, 3♦, ..., A♦
//!   Suit 2 (Hearts):   26-38 → 2♥, 3♥, ..., A♥
//!   Suit 3 (Spades):   39-51 → 2♠, 3♠, ..., A♠

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Clubs = 0,
    Diamonds = 1,
    Hearts = 2,
    Spades = 3,
}

impl Suit {
    #[inline]
    pub fn from_index(index: u8) -> Self {
        match index / 13 {
            0 => Suit::Clubs,
            1 => Suit::Diamonds,
            2 => Suit::Hearts,
            _ => Suit::Spades,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rank {
    Two = 0,
    Three = 1,
    Four = 2,
    Five = 3,
    Six = 4,
    Seven = 5,
    Eight = 6,
    Nine = 7,
    Ten = 8,
    Jack = 9,
    Queen = 10,
    King = 11,
    Ace = 12,
}

impl Rank {
    #[inline]
    pub fn from_index(index: u8) -> Self {
        match index % 13 {
            0 => Rank::Two,
            1 => Rank::Three,
            2 => Rank::Four,
            3 => Rank::Five,
            4 => Rank::Six,
            5 => Rank::Seven,
            6 => Rank::Eight,
            7 => Rank::Nine,
            8 => Rank::Ten,
            9 => Rank::Jack,
            10 => Rank::Queen,
            11 => Rank::King,
            12 => Rank::Ace,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub fn value(self) -> u8 {
        self as u8
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "T",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
    pub index: u8,
}

impl Card {
    #[inline]
    pub fn from_index(index: u8) -> Self {
        let suit = Suit::from_index(index);
        let rank = Rank::from_index(index);
        Self { rank, suit, index }
    }

    #[inline]
    pub fn new(rank: Rank, suit: Suit) -> Self {
        let index = (suit as u8) * 13 + (rank as u8);
        Self { rank, suit, index }
    }

    #[inline]
    pub fn rank_index(self) -> u8 {
        self.rank as u8
    }

    #[inline]
    pub fn suit_index(self) -> u8 {
        self.suit as u8
    }
}

impl std::fmt::Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.rank.symbol(), self.suit.symbol())
    }
}
