import { readFileSync } from "fs";
import { join, dirname } from "path";
import { fileURLToPath } from "url";

const __dirname = dirname(fileURLToPath(import.meta.url));

import {
  init,
  evaluate5,
  evaluate7,
  compareHands,
  Recommender,
  Comparison,
  Street,
  ActionType,
  OpponentPresets,
  isPremiumHand,
  cardToString,
  handDisplayName,
} from "../../sdk/dist/index.js";

const wasmPath = join(__dirname, "..", "..", "pkg", "texas_bindings_bg.wasm");
const wasmBytes = readFileSync(wasmPath);

await init(wasmBytes);

console.log("=== Texas Poker SDK — 实时推荐引擎 Demo ===\n");

const ci = (suit, rank) => suit * 13 + rank;

// ── 1. 手牌评估 ─────────────────────────────────────────────
console.log("--- Hand Evaluation ---");

const royalFlush = [ci(3, 8), ci(3, 9), ci(3, 10), ci(3, 11), ci(3, 12)];
const r1 = await evaluate5(royalFlush);
console.log(`Royal Flush: rank=${r1.rank} type=${r1.typeName}`);
console.log(`  ${r1.description}`);

const sevenCards = [ci(0, 0), ci(1, 0), ci(2, 0), ci(3, 0), ci(0, 4), ci(1, 7), ci(2, 9)];
const r2 = await evaluate7(sevenCards);
console.log(`7-card (best=Quads): rank=${r2.rank} type=${r2.typeName}\n`);

// ── 2. 动作推荐 ─────────────────────────────────────────────
console.log("--- Action Recommender ---");

// 场景 1: AA preflop — 应该推荐加注
const rec = await Recommender.create();
const aaRec = await rec.recommend({
  holeCards: [ci(0, 12), ci(1, 12)], // AA
  communityCards: [],
  pot: 3,
  toCall: 2,
  minRaise: 2,
  stack: 1000,
  street: Street.PreFlop,
  numOpponents: 1,
});
console.log(`场景 1: AA preflop → 推荐: ${aaRec.action} $${aaRec.amount} (confidence: ${(aaRec.confidence * 100).toFixed(1)}%)`);
console.log(`  分布: ${JSON.stringify(aaRec.distribution)}`);

// 场景 2: 同花听牌 flop
const flushRec = await rec.recommend({
  holeCards: [ci(3, 12), ci(3, 11)], // A♠K♠
  communityCards: [ci(3, 10), ci(3, 9), ci(2, 5)], // Q♠J♠5♥
  pot: 100,
  toCall: 0,
  minRaise: 4,
  stack: 500,
  street: Street.Flop,
  numOpponents: 1,
});
console.log(`\n场景 2: AKs 同花听牌 → 推荐: ${flushRec.action} $${flushRec.amount} (confidence: ${(flushRec.confidence * 100).toFixed(1)}%)`);
console.log(`  分布: ${JSON.stringify(flushRec.distribution)}`);

// 场景 3: 弱牌面对紧凶对手
rec.setOpponent(OpponentPresets.TightAggressive);
const weakRec = await rec.recommend({
  holeCards: [ci(0, 5), ci(1, 3)], // 7♣5♦
  communityCards: [ci(2, 12), ci(3, 10), ci(0, 8)], // A♥T♠9♣
  pot: 200,
  toCall: 100,
  minRaise: 4,
  stack: 600,
  street: Street.Flop,
  numOpponents: 1,
  actionHistory: [
    { street: Street.PreFlop, action: ActionType.RaiseSmall },
    { street: Street.Flop, action: ActionType.Call },
  ],
});
console.log(`\n场景 3: 弱牌 vs 紧凶对手 → 推荐: ${weakRec.action} $${weakRec.amount} (confidence: ${(weakRec.confidence * 100).toFixed(1)}%)`);
console.log(`  分布: ${JSON.stringify(weakRec.distribution)}`);

rec.destroy();

// ── 3b. 辅助工具 ──────────────────────────────────────────────
console.log("\n--- Helper Functions ---");
console.log(`AA is premium: ${isPremiumHand([ci(0, 12), ci(1, 12)])}`);
console.log(`AKs name: ${handDisplayName([ci(0, 12), ci(0, 11)])}`);
console.log(`A♠ = ${cardToString(ci(3, 12))}`);
console.log(`OpponentPresets: ${JSON.stringify(OpponentPresets)}`);

// ── 3. 性能基准 ─────────────────────────────────────────────
console.log("\n--- Performance Benchmark ---");
const wasm = await import("../../pkg/texas_bindings.js");
const sdk = new wasm.PokerSDK();
const benchCards = new Uint8Array([ci(0, 0), ci(1, 4), ci(2, 8), ci(3, 12), ci(0, 6)]);
const N = 100000;
const t0 = performance.now();
for (let i = 0; i < N; i++) sdk.evaluate_5(benchCards);
const elapsed = performance.now() - t0;
console.log(`5-card eval: ${(N / (elapsed / 1000) / 1e6).toFixed(2)}M evals/sec`);
sdk.free();

console.log("\n=== Demo Complete ===");
