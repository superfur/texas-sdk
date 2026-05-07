import type { Card, Hand, HandResult, EquityResult, GameInput, OpponentProfile, Recommendation, ActionRecord } from "./types.js";
import { HandType, Comparison, Street, ActionType } from "./types.js";
export { OpponentPresets, isPremiumHand, cardToString, handDisplayName } from "./types.js";

type WasmModule = typeof import("../../pkg/texas_bindings.js");

interface WasmPokerSDK {
  free(): void;
  evaluate_5(cards: Uint8Array): number;
  evaluate_7(cards: Uint8Array): number;
  compare_hands(hand1: Uint8Array, hand2: Uint8Array): number;
  hand_type_name(rank: number): string;
  hand_description(rank: number, cards: Uint8Array): string;
}

interface WasmRecommender {
  free(): void;
  set_opponent(tightness: number, aggression: number): void;
  initialize(): void;
  recommend_json(
    hole_cards: Uint8Array,
    community_cards: Uint8Array,
    pot: number,
    to_call: number,
    min_raise: number,
    stack: number,
    street: number,
    num_opponents: number,
    action_history: Uint8Array,
  ): string;
}

let wasmPromise: Promise<WasmModule> | null = null;

async function loadWasm(): Promise<WasmModule> {
  if (!wasmPromise) {
    wasmPromise = import("../../pkg/texas_bindings.js").then(async (mod) => {
      await mod.default();
      return mod;
    });
  }
  return wasmPromise;
}

export async function init(moduleOrPath?: BufferSource | WebAssembly.Module): Promise<void> {
  if (moduleOrPath) {
    const mod = await import("../../pkg/texas_bindings.js");
    mod.initSync(moduleOrPath as any);
    wasmPromise = Promise.resolve(mod);
  } else {
    await loadWasm();
  }
}

export { HandType, Comparison, Street, ActionType };
export type {
  Card, Hand, HandResult, EquityResult,
  GameInput, OpponentProfile, Recommendation, ActionRecord,
} from "./types.js";

// ── Hand Evaluation ──────────────────────────────────────────

export async function evaluate5(cards: [Card, Card, Card, Card, Card]): Promise<HandResult> {
  const wasm = await loadWasm();
  const sdk: WasmPokerSDK = new wasm.PokerSDK();
  try {
    const rank = sdk.evaluate_5(new Uint8Array(cards));
    return {
      rank,
      type: rankToHandType(rank),
      typeName: sdk.hand_type_name(rank),
      description: sdk.hand_description(rank, new Uint8Array(cards)),
    };
  } finally {
    sdk.free();
  }
}

export async function evaluate7(cards: [Card, Card, Card, Card, Card, Card, Card]): Promise<HandResult> {
  const wasm = await loadWasm();
  const sdk: WasmPokerSDK = new wasm.PokerSDK();
  try {
    const rank = sdk.evaluate_7(new Uint8Array(cards));
    return {
      rank,
      type: rankToHandType(rank),
      typeName: sdk.hand_type_name(rank),
      description: sdk.hand_description(rank, new Uint8Array(cards)),
    };
  } finally {
    sdk.free();
  }
}

export async function compareHands(hand1: Hand, hand2: Hand): Promise<Comparison> {
  const wasm = await loadWasm();
  const sdk: WasmPokerSDK = new wasm.PokerSDK();
  try {
    return sdk.compare_hands(new Uint8Array(hand1), new Uint8Array(hand2)) as Comparison;
  } finally {
    sdk.free();
  }
}

export async function calculateEquity(
  holeCards: [Card, Card],
  communityCards: Card[],
  opponents: number = 1,
  simulations: number = 10000,
): Promise<EquityResult> {
  const wasm = await loadWasm();
  const sdk: WasmPokerSDK = new wasm.PokerSDK();

  try {
    const fullDeck = Array.from({ length: 52 }, (_, i) => i);
    const known = new Set([...holeCards, ...communityCards]);
    const available = fullDeck.filter((c) => !known.has(c));

    let wins = 0;
    let ties = 0;
    let losses = 0;

    for (let sim = 0; sim < simulations; sim++) {
      const shuffled = fisherYatesShuffle([...available]);
      let idx = 0;

      const oppHands: Card[][] = [];
      for (let o = 0; o < opponents; o++) {
        oppHands.push([shuffled[idx++], shuffled[idx++]]);
      }

      const board: Card[] = [...communityCards];
      while (board.length < 5) {
        board.push(shuffled[idx++]);
      }

      const myRank = sdk.evaluate_7(new Uint8Array([...holeCards, ...board]));

      let bestOppRank = Infinity;
      for (const opp of oppHands) {
        const oppRank = sdk.evaluate_7(new Uint8Array([...opp, ...board]));
        if (oppRank < bestOppRank) {
          bestOppRank = oppRank;
        }
      }

      if (myRank < bestOppRank) {
        wins++;
      } else if (myRank === bestOppRank) {
        ties++;
      } else {
        losses++;
      }
    }

    return {
      winProb: wins / simulations,
      tieProb: ties / simulations,
      loseProb: losses / simulations,
    };
  } finally {
    sdk.free();
  }
}

// ── Action Recommender ───────────────────────────────────────

export class Recommender {
  private wasm?: WasmModule;
  private inner?: WasmRecommender;

  static async create(opponent?: OpponentProfile): Promise<Recommender> {
    const instance = new Recommender();
    instance.wasm = await loadWasm();
    instance.inner = new instance.wasm.Recommender() as WasmRecommender;
    if (opponent) {
      instance.inner.set_opponent(opponent.tightness, opponent.aggression);
    }
    return instance;
  }

  setOpponent(profile: OpponentProfile): void {
    this.inner!.set_opponent(profile.tightness, profile.aggression);
  }

  initialize(): void {
    this.inner!.initialize();
  }

  async recommend(input: GameInput): Promise<Recommendation> {
    const actionHistory = input.actionHistory
      ? encodeActionHistory(input.actionHistory)
      : new Uint8Array(0);
    const json = this.inner!.recommend_json(
      new Uint8Array(input.holeCards),
      new Uint8Array(input.communityCards),
      input.pot,
      input.toCall,
      input.minRaise,
      input.stack,
      input.street,
      input.numOpponents,
      actionHistory,
    );
    const parsed = JSON.parse(json);
    return {
      action: parsed.action as ActionType,
      amount: parsed.amount,
      confidence: parsed.confidence,
      distribution: parsed.distribution,
    };
  }

  destroy(): void {
    this.inner?.free();
    this.inner = undefined;
  }
}

// ── Helpers ──────────────────────────────────────────────────

function rankToHandType(rank: number): HandType {
  if (rank < 200) return HandType.StraightFlush;
  if (rank < 500) return HandType.FourOfAKind;
  if (rank < 1000) return HandType.FullHouse;
  if (rank < 11000) return HandType.Flush;
  if (rank < 11200) return HandType.Straight;
  if (rank < 14000) return HandType.ThreeOfAKind;
  if (rank < 17000) return HandType.TwoPair;
  if (rank < 46000) return HandType.OnePair;
  return HandType.HighCard;
}

function fisherYatesShuffle<T>(arr: T[]): T[] {
  for (let i = arr.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [arr[i], arr[j]] = [arr[j], arr[i]];
  }
  return arr;
}

function encodeActionHistory(history: ActionRecord[]): Uint8Array {
  const actionMap: Record<string, number> = {
    [ActionType.Fold]: 0,
    [ActionType.Check]: 1,
    [ActionType.Call]: 2,
    [ActionType.RaiseSmall]: 3,
    [ActionType.RaisePot]: 4,
    [ActionType.AllIn]: 5,
  };
  return new Uint8Array(
    history.map((r) => (r.street as number) * 8 + (actionMap[r.action] ?? 1)),
  );
}

export { TexasWorkerClient } from "./worker-client.js";
