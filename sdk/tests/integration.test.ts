import { beforeAll, describe, it, expect } from "vitest";
import { readFileSync } from "fs";
import { join, dirname } from "path";
import { fileURLToPath } from "url";
import {
  init,
  evaluate5,
  evaluate7,
  compareHands,
  Recommender,
  HandType,
  Comparison,
  Street,
  ActionType,
  OpponentPresets,
  isPremiumHand,
  cardToString,
  handDisplayName,
} from "../src/index.js";

const __dirname = dirname(fileURLToPath(import.meta.url));
const wasmPath = join(__dirname, "..", "..", "pkg", "texas_bindings_bg.wasm");

const ci = (suit: number, rank: number): number => suit * 13 + rank;

beforeAll(async () => {
  const wasmBytes = readFileSync(wasmPath);
  await init(wasmBytes);
});

// ── Hand Evaluation ──────────────────────────────────────────

describe("Hand Evaluation (5-card)", () => {
  it("evaluates a royal flush", async () => {
    const result = await evaluate5([ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)]);
    expect(result.type).toBe(HandType.StraightFlush);
    expect(result.rank).toBeLessThan(200);
    expect(result.typeName).toBe("Straight Flush");
  });

  it("evaluates four of a kind", async () => {
    const result = await evaluate5([ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)]);
    expect(result.type).toBe(HandType.FourOfAKind);
  });

  it("evaluates full house", async () => {
    const result = await evaluate5([ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)]);
    expect(result.type).toBe(HandType.FullHouse);
  });

  it("evaluates flush", async () => {
    const result = await evaluate5([ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 10)]);
    expect(result.type).toBe(HandType.Flush);
  });

  it("evaluates straight", async () => {
    const result = await evaluate5([ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7)]);
    expect(result.type).toBe(HandType.Straight);
  });

  it("evaluates wheel straight (A-2-3-4-5)", async () => {
    const result = await evaluate5([ci(0, 12), ci(1, 0), ci(2, 1), ci(3, 2), ci(0, 3)]);
    expect(result.type).toBe(HandType.Straight);
  });

  it("evaluates three of a kind", async () => {
    const result = await evaluate5([ci(0, 0), ci(1, 0), ci(2, 0), ci(0, 3), ci(1, 5)]);
    expect(result.type).toBe(HandType.ThreeOfAKind);
  });

  it("evaluates two pair", async () => {
    const result = await evaluate5([ci(0, 12), ci(1, 12), ci(0, 11), ci(1, 11), ci(2, 3)]);
    expect(result.type).toBe(HandType.TwoPair);
  });

  it("evaluates one pair", async () => {
    const result = await evaluate5([ci(0, 12), ci(1, 12), ci(0, 11), ci(2, 10), ci(3, 9)]);
    expect(result.type).toBe(HandType.OnePair);
  });

  it("evaluates high card", async () => {
    const result = await evaluate5([ci(0, 12), ci(1, 11), ci(2, 10), ci(3, 9), ci(0, 7)]);
    expect(result.type).toBe(HandType.HighCard);
  });
});

describe("Hand Evaluation (7-card)", () => {
  it("finds quads in 7 cards", async () => {
    const result = await evaluate7([ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 3), ci(1, 4), ci(2, 5)]);
    expect(result.type).toBe(HandType.FourOfAKind);
  });

  it("finds flush in 7 cards", async () => {
    const result = await evaluate7([ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 8), ci(1, 12), ci(2, 11)]);
    expect(result.type).toBe(HandType.Flush);
  });

  it("finds straight in 7 cards", async () => {
    const result = await evaluate7([ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7), ci(1, 12), ci(2, 11)]);
    expect(result.type).toBe(HandType.Straight);
  });
});

describe("Hand Comparison", () => {
  it("quads beat full house", async () => {
    const cmp = await compareHands(
      [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)],
      [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)],
    );
    expect(cmp).toBe(Comparison.Win);
  });

  it("higher pair beats lower pair", async () => {
    const cmp = await compareHands(
      [ci(0, 12), ci(1, 12), ci(0, 3), ci(1, 4), ci(2, 5)],
      [ci(0, 0), ci(1, 0), ci(0, 3), ci(1, 4), ci(2, 5)],
    );
    expect(cmp).toBe(Comparison.Win);
  });

  it("identical flush ranks tie", async () => {
    const cmp = await compareHands(
      [ci(0, 0), ci(0, 1), ci(0, 2), ci(0, 3), ci(0, 5)],
      [ci(1, 0), ci(1, 1), ci(1, 2), ci(1, 3), ci(1, 5)],
    );
    expect(cmp).toBe(Comparison.Tie);
  });
});

describe("Hand Strength Hierarchy", () => {
  it("every hand type beats all weaker types", async () => {
    const hands: number[][] = [
      [ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)],
      [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4)],
      [ci(0, 12), ci(1, 12), ci(2, 12), ci(0, 11), ci(1, 11)],
      [ci(0, 0), ci(0, 2), ci(0, 4), ci(0, 6), ci(0, 10)],
      [ci(0, 3), ci(1, 4), ci(2, 5), ci(3, 6), ci(0, 7)],
      [ci(0, 0), ci(1, 0), ci(2, 0), ci(0, 3), ci(1, 5)],
      [ci(0, 12), ci(1, 12), ci(0, 11), ci(1, 11), ci(2, 3)],
      [ci(0, 12), ci(1, 12), ci(0, 11), ci(2, 10), ci(3, 9)],
      [ci(0, 12), ci(1, 11), ci(2, 10), ci(3, 9), ci(0, 7)],
    ];

    for (let i = 0; i < hands.length - 1; i++) {
      const cmp = await compareHands(
        hands[i] as [number, number, number, number, number],
        hands[i + 1] as [number, number, number, number, number],
      );
      expect(cmp).toBe(Comparison.Win);
    }
  });
});

// ── Action Recommender ───────────────────────────────────────

describe("Action Recommender", () => {
  it("recommends an action for AA preflop", async () => {
    const rec = await Recommender.create();
    const result = await rec.recommend({
      holeCards: [ci(0, 12), ci(1, 12)], // AA
      communityCards: [],
      pot: 3,
      toCall: 2,
      minRaise: 2,
      stack: 1000,
      street: Street.PreFlop,
      numOpponents: 1,
    });
    expect(result.confidence).toBeGreaterThan(0);
    expect(result.distribution).toBeDefined();
    expect(["fold", "check", "call", "raise_33", "raise_pot", "all_in"]).toContain(result.action);
    rec.destroy();
  });

  it("recommends an action on the flop with a flush draw", async () => {
    const rec = await Recommender.create();
    const result = await rec.recommend({
      holeCards: [ci(3, 12), ci(3, 11)], // AKs
      communityCards: [ci(3, 10), ci(3, 9), ci(2, 5)], // flush draw
      pot: 100,
      toCall: 0,
      minRaise: 4,
      stack: 500,
      street: Street.Flop,
      numOpponents: 1,
    });
    expect(result.confidence).toBeGreaterThan(0);
    expect(Object.keys(result.distribution).length).toBeGreaterThan(0);
    rec.destroy();
  });

  it("applies tight opponent model", async () => {
    const rec = await Recommender.create({ tightness: 0.9, aggression: 0.2 });
    const result = await rec.recommend({
      holeCards: [ci(0, 10), ci(1, 9)], // JT
      communityCards: [ci(0, 8), ci(1, 7), ci(2, 5)],
      pot: 100,
      toCall: 50,
      minRaise: 4,
      stack: 500,
      street: Street.Flop,
      numOpponents: 1,
    });
    expect(result.confidence).toBeGreaterThan(0);
    rec.destroy();
  });

  it("applies loose-aggressive opponent model", async () => {
    const rec = await Recommender.create({ tightness: 0.2, aggression: 0.9 });
    const result = await rec.recommend({
      holeCards: [ci(0, 12), ci(1, 12)], // AA
      communityCards: [ci(0, 5), ci(1, 7), ci(2, 3)],
      pot: 200,
      toCall: 0,
      minRaise: 4,
      stack: 800,
      street: Street.Flop,
      numOpponents: 1,
    });
    expect(result.confidence).toBeGreaterThan(0);
    rec.destroy();
  });
});

// ── Performance ──────────────────────────────────────────────

describe("WASM Performance", () => {
  it("exceeds 1M 5-card evals/sec in WASM", async () => {
    const wasm = await import("../../pkg/texas_bindings.js");
    const sdk = new wasm.PokerSDK();
    const cards = new Uint8Array([ci(0, 0), ci(1, 4), ci(2, 8), ci(3, 12), ci(0, 6)]);

    const iterations = 50000;
    const start = performance.now();
    for (let i = 0; i < iterations; i++) {
      sdk.evaluate_5(cards);
    }
    const elapsed = performance.now() - start;
    const opsPerSec = iterations / (elapsed / 1000);
    sdk.free();

    expect(opsPerSec).toBeGreaterThan(1_000_000);
  });
});

// ── Action History ──────────────────────────────────────────

describe("Action History", () => {
  it("passes action history to recommender", async () => {
    const rec = await Recommender.create();
    const result = await rec.recommend({
      holeCards: [ci(0, 12), ci(1, 12)],
      communityCards: [],
      pot: 3,
      toCall: 2,
      minRaise: 2,
      stack: 1000,
      street: Street.PreFlop,
      numOpponents: 1,
      actionHistory: [
        { street: Street.PreFlop, action: ActionType.Call },
      ],
    });
    expect(result.confidence).toBeGreaterThan(0);
    rec.destroy();
  });

  it("handles empty action history", async () => {
    const rec = await Recommender.create();
    const result = await rec.recommend({
      holeCards: [ci(0, 12), ci(1, 12)],
      communityCards: [],
      pot: 3,
      toCall: 2,
      minRaise: 2,
      stack: 1000,
      street: Street.PreFlop,
      numOpponents: 1,
      actionHistory: [],
    });
    expect(result.confidence).toBeGreaterThan(0);
    rec.destroy();
  });
});

// ── Helpers & Presets ───────────────────────────────────────

describe("Helper Functions", () => {
  it("identifies premium hands", () => {
    expect(isPremiumHand([ci(0, 12), ci(1, 12)])).toBe(true);
    expect(isPremiumHand([ci(0, 12), ci(0, 11)])).toBe(true);
    expect(isPremiumHand([ci(0, 12), ci(0, 10)])).toBe(true);
    expect(isPremiumHand([ci(0, 12), ci(1, 10)])).toBe(false);
    expect(isPremiumHand([ci(0, 2), ci(1, 7)])).toBe(false);
  });

  it("formats card strings", () => {
    expect(cardToString(ci(3, 12))).toBe("A\u2660");
    expect(cardToString(ci(0, 12))).toBe("A\u2663");
    expect(cardToString(ci(1, 0))).toBe("2\u2666");
  });

  it("displays hand names", () => {
    expect(handDisplayName([ci(0, 12), ci(1, 12)])).toBe("AA");
    expect(handDisplayName([ci(0, 12), ci(0, 11)])).toBe("AKs");
    expect(handDisplayName([ci(0, 12), ci(1, 11)])).toBe("AKo");
  });

  it("provides opponent presets", () => {
    expect(OpponentPresets.TightAggressive.tightness).toBe(0.8);
    expect(OpponentPresets.LooseAggressive.aggression).toBe(0.9);
    expect(OpponentPresets.Balanced.tightness).toBe(0.5);
  });
});

// ── Equity Calculation ──────────────────────────────────────

describe("Equity Calculation", () => {
  it("calculates equity for AA vs random", async () => {
    const { calculateEquity } = await import("../src/index.js");
    const result = await calculateEquity(
      [ci(0, 12), ci(1, 12)],
      [],
      1,
      5000,
    );
    expect(result.winProb).toBeGreaterThan(0.7);
    expect(result.winProb + result.tieProb + result.loseProb).toBeCloseTo(1.0, 4);
  });
});
