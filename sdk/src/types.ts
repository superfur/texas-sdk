export type Card = number;

export type Hand = Card[];

export enum HandType {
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

export interface HandResult {
  rank: number;
  type: HandType;
  typeName: string;
  description: string;
}

export enum Comparison {
  Win = -1,
  Tie = 0,
  Loss = 1,
}

export enum ActionType {
  Fold = "fold",
  Check = "check",
  Call = "call",
  RaiseSmall = "raise_33",
  RaisePot = "raise_pot",
  AllIn = "all_in",
}

export enum Street {
  PreFlop = 0,
  Flop = 1,
  Turn = 2,
  River = 3,
}

export interface ActionRecord {
  street: Street;
  action: ActionType;
}

export interface OpponentProfile {
  tightness: number;
  aggression: number;
}

export interface GameInput {
  holeCards: [Card, Card];
  communityCards: Card[];
  pot: number;
  toCall: number;
  minRaise: number;
  stack: number;
  street: Street;
  numOpponents: number;
  actionHistory?: ActionRecord[];
}

export interface Recommendation {
  action: ActionType;
  amount: number;
  confidence: number;
  distribution: Record<string, number>;
}

export interface EquityResult {
  winProb: number;
  tieProb: number;
  loseProb: number;
}

export const OpponentPresets = {
  TightPassive: { tightness: 0.8, aggression: 0.2 } as const,
  TightAggressive: { tightness: 0.8, aggression: 0.8 } as const,
  LoosePassive: { tightness: 0.2, aggression: 0.2 } as const,
  LooseAggressive: { tightness: 0.2, aggression: 0.9 } as const,
  Balanced: { tightness: 0.5, aggression: 0.5 } as const,
};

export function isPremiumHand(holeCards: [Card, Card]): boolean {
  const [a, b] = holeCards;
  const r1 = a % 13;
  const r2 = b % 13;
  const suited = Math.floor(a / 13) === Math.floor(b / 13);
  const hi = Math.max(r1, r2);
  const lo = Math.min(r1, r2);
  if (hi === lo && hi >= 10) return true;
  if (hi === 12 && lo === 11) return true;
  if (hi === 12 && lo === 10 && suited) return true;
  return false;
}

export function cardToString(card: Card): string {
  const rank = card % 13;
  const suit = Math.floor(card / 13);
  const rankNames = ["2", "3", "4", "5", "6", "7", "8", "9", "T", "J", "Q", "K", "A"];
  const suitSymbols = ["\u2663", "\u2666", "\u2665", "\u2660"];
  return rankNames[rank] + suitSymbols[suit];
}

export function handDisplayName(holeCards: [Card, Card]): string {
  const [a, b] = holeCards;
  const r1 = a % 13;
  const r2 = b % 13;
  const suited = Math.floor(a / 13) === Math.floor(b / 13);
  const rankNames = ["2", "3", "4", "5", "6", "7", "8", "9", "T", "J", "Q", "K", "A"];
  const hi = Math.max(r1, r2);
  const lo = Math.min(r1, r2);
  if (hi === lo) return rankNames[hi] + rankNames[lo];
  return rankNames[hi] + rankNames[lo] + (suited ? "s" : "o");
}
