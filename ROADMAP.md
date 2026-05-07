# Texas Poker SDK

高性能、**无状态**的扑克计算引擎 SDK，编译为 WebAssembly (WASM)。

> **定位**: 本 SDK 是一个纯计算层 — 接收牌桌状态，返回分析结果。
> 它不包含游戏流程管理、多人同步、UI 渲染等逻辑。

## 核心能力

| 功能 | 描述 |
|------|------|
| **手牌评估器** | 5 卡/7 卡评估，原生 18.68M evals/sec，WASM 4.92M evals/sec |
| **实时推荐引擎** | 蒙特卡洛 EV + PreflopStrategy 胜率表 + 对手模型 → 动作推荐 |
| **胜率计算** | MC 模拟对手手牌，计算 win/tie/lose 概率 |
| **CFR 策略引擎** | Counterfactual Regret Minimization，Kuhn Poker 纳什均衡验证通过 |
| **Web Worker** | 异步 Worker 封装，推荐计算不阻塞 UI |
| **TypeScript SDK** | `@texas/sdk` ES Module，完整 .d.ts 类型，辅助工具函数 |

## 架构

```
┌──────────────────────────────────────────────────────┐
│              前端应用（游戏 / UI 层）                   │
│  牌桌渲染 · 多人同步 · 筹码管理 · 牌局记录 · 用户交互   │
└─────────────────────┬────────────────────────────────┘
                      │ 当前牌桌快照
                      ▼
┌──────────────────────────────────────────────────────┐
│           @texas/sdk（纯计算引擎 — 无状态）             │
│                                                       │
│  ┌──────────────┐ ┌───────────────┐ ┌──────────────┐ │
│  │  手牌评估器   │ │  推荐引擎      │ │  胜率计算     │ │
│  │  evaluate5/7  │ │  recommend()  │ │  equity()    │ │
│  └──────────────┘ └───────┬───────┘ └──────────────┘ │
│                           │                           │
│         ┌─────────────────┼─────────────────┐         │
│         │                 ▼                 │         │
│         │  ┌──────────────────────────┐     │         │
│         │  │ PreflopStrategy          │     │         │
│         │  │ 169 手牌类 × 1000 MC 模拟 │     │         │
│         │  │ 首次调用自动预热 (~100ms)  │     │         │
│         │  └──────────────────────────┘     │         │
│         │                                   │         │
│         │  MC EV (800 sims) + GTO baseline  │         │
│         │  + 对手模型偏移 → 概率分布          │         │
│         └───────────────────────────────────┘         │
│                                                       │
│  ┌──────────────────────────────────────────────────┐ │
│  │ Web Worker (可选)                                  │ │
│  │ TexasWorkerClient → Worker 线程 → WASM 计算        │ │
│  └──────────────────────────────────────────────────┘ │
│                                                       │
│                   WASM (Rust)                          │
└──────────────────────────────────────────────────────┘
                      │
                      ▼
               { action, confidence, distribution }
```

## 技术栈

| 层级 | 技术 |
|------|------|
| 核心逻辑 | Rust 2021 Edition |
| WASM 桥接 | wasm-bindgen 0.2.100 + wee_alloc |
| 评估算法 | 非重叠基数编码 + 直方图统计 |
| 策略引擎 | PreflopStrategy (MC 胜率表) + equity-aware GTO baseline |
| CFR | Vanilla CFR + FxHashMap 信息集 |
| 推荐引擎 | MC EV (800 sims) + 策略基线 (60/40) + 对手模型 |
| TS SDK | TypeScript 5.5, ES Modules, Vitest |

---

## 快速开始

```bash
# 运行全部 Rust 测试 (35 tests: 25 evaluator + 10 cfr)
cargo test --workspace

# Clippy 检查 (0 warnings)
cargo clippy --workspace

# 构建 WASM
cargo build --target wasm32-unknown-unknown --release -p texas-bindings
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/release/texas_bindings.wasm

# 运行 TS SDK 测试 (29 tests)
cd sdk && npm install && npm test

# 运行 Node.js Demo
node examples/node-integration/index.mjs
```

---

## 卡牌编码

每张牌用 `u8` (0-51) 表示: `index = suit * 13 + rank`

```
Suit:  0=♣  1=♦  2=♥  3=♠
Rank:  0=2  1=3  2=4  3=5  4=6  5=7  6=8  7=9  8=T  9=J  10=Q  11=K  12=A

辅助函数:
const fn ci(suit: u8, rank: u8) -> u8 { suit * 13 + rank }

A♠ = 51   K♠ = 50   2♣ = 0   A♣ = 12
```

---

## 手牌评估器 API

### Rust

```rust
use evaluator::{evaluate_5cards, evaluate_7cards, hand_type, HandType};

let rank = evaluate_5cards(&[51, 50, 49, 48, 47]); // 皇家同花顺
assert_eq!(hand_type(rank), HandType::StraightFlush);

let rank = evaluate_7cards(&[51, 50, 49, 48, 47, 0, 13]);
```

### TypeScript

```typescript
import { init, evaluate5, evaluate7, compareHands } from "@texas/sdk";

await init(wasmBytes);
const result = await evaluate5([47, 48, 49, 50, 51]);
console.log(result.typeName); // "Straight Flush"
```

### 手牌排名编码 (分数越低 = 越强)

| 类型 | Base | 最大值 |
|------|------|--------|
| Straight Flush | 0 | 156 |
| Four of a Kind | 200 | 368 |
| Full House | 500 | 668 |
| Flush | 1000 | 10372 |
| Straight | 11000 | 11156 |
| Three of a Kind | 11200 | 13436 |
| Two Pair | 14000 | 16196 |
| One Pair | 17000 | 45560 |
| High Card | 46000 | 55372 |

---

## 实时推荐引擎

输入当前牌桌快照 → 输出推荐动作 + 概率分布。

### 推荐算法

```
输入: { hole_cards, community_cards, pot, to_call, stack, street,
        action_history, opponent_profile }
                                    ↓
                  ┌────────────────┴────────────────┐
                  │         RecommenderEngine        │
                  │                                  │
                  │  1. 手牌抽象 → 强度桶 (169/10)   │
                  │                                  │
                  │  2. PreflopStrategy 查询胜率     │
                  │     169 手牌类 × 1000 MC 模拟    │
                  │     → equity-aware GTO baseline  │
                  │                                  │
                  │  3. 蒙特卡洛 EV (800 次模拟)     │
                  │     → 每个合法动作的 EV 估计      │
                  │                                  │
                  │  4. 混合: 60% EV + 40% GTO      │
                  │                                  │
                  │  5. 对手模型偏移                  │
                  │     tightness → bluff 频率       │
                  │     aggression → fold 频率       │
                  │                                  │
                  └────────────────┬────────────────┘
                                    ↓
输出: { action: "raise_pot", amount: 7, confidence: 0.31,
        distribution: {fold: 0.003, call: 0.158, raise_33: 0.272, ...} }
```

### TypeScript

```typescript
import {
  init, Recommender, Street, ActionType,
  OpponentPresets, handDisplayName
} from "@texas/sdk";

await init(wasmBytes);

const rec = await Recommender.create(OpponentPresets.TightAggressive);

const result = await rec.recommend({
  holeCards: [12, 25],           // A♣A♦
  communityCards: [0, 13, 26],
  pot: 100,
  toCall: 50,
  minRaise: 4,
  stack: 500,
  street: Street.Flop,
  numOpponents: 1,
  actionHistory: [
    { street: Street.PreFlop, action: ActionType.RaiseSmall },
    { street: Street.Flop, action: ActionType.Call },
  ],
});

console.log(`${handDisplayName([12, 25])} → ${result.action} $${result.amount}`);
console.log(`置信度: ${(result.confidence * 100).toFixed(1)}%`);
console.log(`分布:`, result.distribution);

rec.destroy();
```

### Rust

```rust
use cfr::{RecommenderEngine, GameSnapshot, OpponentProfile, Street, ActionRecord, Action};

let mut engine = RecommenderEngine::new();
engine.initialize(); // 预热 PreflopStrategy (~100ms, 仅首次)
engine.set_opponent(OpponentProfile { tightness: 0.8, aggression: 0.8 });

let snap = GameSnapshot {
    hole_cards: [12, 25],
    community_cards: vec![0, 13, 26],
    pot: 100, to_call: 50, min_raise: 4, stack: 500,
    street: Street::Flop, num_opponents: 1,
    action_history: vec![
        ActionRecord { street: Street::PreFlop, action: Action::RaiseSmall },
        ActionRecord { street: Street::Flop, action: Action::Call },
    ],
};

let rec = engine.recommend(&snap);
println!("推荐: {} ${} (confidence: {:.1}%)", rec.action.as_str(), rec.amount, rec.confidence * 100.0);
```

### 对手模型预设

```typescript
import { OpponentPresets } from "@texas/sdk";

// 预设值:
OpponentPresets.TightPassive     // { tightness: 0.8, aggression: 0.2 }
OpponentPresets.TightAggressive  // { tightness: 0.8, aggression: 0.8 }
OpponentPresets.LoosePassive     // { tightness: 0.2, aggression: 0.2 }
OpponentPresets.LooseAggressive  // { tightness: 0.2, aggression: 0.9 }
OpponentPresets.Balanced         // { tightness: 0.5, aggression: 0.5 }

const rec = await Recommender.create(OpponentPresets.TightAggressive);
```

### 手牌抽象

| 街道 | 桶数量 | 方法 |
|------|--------|------|
| PreFlop | 169 | 同花/非同手牌矩阵 (13 pairs + 78 suited + 78 offsuit) |
| Flop/Turn/River | 10 | 基于手牌强度排名均匀分桶 |

---

## Action History

动作历史从前端传递到推荐引擎，用于提升信息集精度。

### 编码格式

每个动作记录编码为 1 字节: `street * 8 + action`

```
Street:  0=PreFlop  1=Flop  2=Turn  3=River
Action:  0=Fold  1=Check  2=Call  3=RaiseSmall  4=RaisePot  5=AllIn

示例: PreFlop+RaiseSmall = 0*8+3 = 3
      Flop+Call          = 1*8+2 = 10
```

### TypeScript 使用

```typescript
const result = await rec.recommend({
  // ... 其他参数 ...
  actionHistory: [
    { street: Street.PreFlop, action: ActionType.RaiseSmall },
    { street: Street.Flop, action: ActionType.Call },
  ],
});
```

---

## Web Worker 集成

将 WASM 计算移入 Worker 线程，避免阻塞 UI。

### 前端使用

```typescript
import { TexasWorkerClient } from "@texas/sdk";

// 1. 创建 Worker 客户端
const worker = new TexasWorkerClient(new URL(
  "./node_modules/@texas/sdk/dist/worker-impl.js",
  import.meta.url,
));

// 2. 初始化 (传入 WASM 绑定和二进制的 URL)
await worker.init(
  "/pkg/texas_bindings.js",    // wasm-bindgen JS 胶水代码 URL
  "/pkg/texas_bindings_bg.wasm", // WASM 二进制 URL
);

// 3. 使用 (所有调用都是异步的，在 Worker 中执行)
const hand = await worker.evaluate5([47, 48, 49, 50, 51]);
console.log(hand.typeName); // "Straight Flush"

await worker.setOpponent(0.8, 0.8);
const rec = await worker.recommend({
  holeCards: [12, 25],
  communityCards: [0, 13, 26],
  pot: 100, toCall: 50, minRaise: 4, stack: 500,
  street: 1, numOpponents: 1,
});

const equity = await worker.calculateEquity({
  holeCards: [12, 25],
  communityCards: [],
  opponents: 1,
  simulations: 5000,
});

// 4. 销毁
worker.destroy();
```

---

## 辅助工具函数

```typescript
import {
  isPremiumHand,
  cardToString,
  handDisplayName,
  OpponentPresets,
} from "@texas/sdk";

// 判断是否为优质手牌 (AA, KK, QQ, AKs, AKo)
isPremiumHand([ci(0, 12), ci(1, 12)]); // true  (AA)
isPremiumHand([ci(0, 12), ci(0, 11)]); // true  (AKs)
isPremiumHand([ci(0, 2), ci(1, 7)]);   // false (49o)

// 卡牌转字符串
cardToString(ci(3, 12)); // "A♠"
cardToString(ci(0, 0));  // "2♣"

// 手牌显示名
handDisplayName([ci(0, 12), ci(1, 12)]); // "AA"
handDisplayName([ci(0, 12), ci(0, 11)]); // "AKs"
handDisplayName([ci(0, 12), ci(1, 11)]); // "AKo"

// 对手预设
const rec = await Recommender.create(OpponentPresets.TightAggressive);
```

---

## 胜率计算

```typescript
import { init, calculateEquity } from "@texas/sdk";

await init(wasmBytes);

// AA vs 随机对手，5000 次模拟
const equity = await calculateEquity([12, 25], [], 1, 5000);
console.log(`Win: ${(equity.winProb * 100).toFixed(1)}%`);
// Win: ~85%
```

---

## CFR 策略引擎

底层 CFR 求解器，用于学术验证和策略生成。

```rust
use cfr::{CFRSolver, TexasHoldemConfig, TexasHoldemState};

let state = TexasHoldemState::new(TexasHoldemConfig::heads_up());
let mut solver = CFRSolver::new(state);
solver.iterate(10000);
```

---

## 项目结构

```
texas/
├── Cargo.toml                    # Workspace 根配置
├── ROADMAP.md                    # 本文档
├── pkg/                          # WASM 构建输出 (gitignore)
├── packages/
│   ├── evaluator/                # 手牌评估器 (25 tests)
│   │   └── src/
│   │       ├── lib.rs            # 公开 API + 测试
│   │       ├── cards.rs          # Card/Rank/Suit 类型
│   │       ├── evaluator.rs      # 核心评估算法
│   │       └── hand.rs           # HandType 枚举
│   ├── cfr/                      # CFR 引擎 + 推荐系统 (10 tests)
│   │   └── src/
│   │       ├── lib.rs            # 公开 API + Kuhn Poker 测试
│   │       ├── game.rs           # GameState trait + Action/Street/Player
│   │       ├── infoset.rs        # InformationSet + InfoSetStore
│   │       ├── solver.rs         # CFRSolver (Vanilla CFR)
│   │       ├── texas_holdem.rs   # TexasHoldemState 完整游戏状态
│   │       ├── precomputed.rs    # StrategyFile 序列化
│   │       ├── abstraction.rs    # 手牌抽象 (169 preflop + 10 postflop)
│   │       ├── strategy.rs       # PreflopStrategy 胜率表 (MC 模拟)
│   │       └── recommender.rs    # 推荐引擎 (MC EV + equity baseline + 对手模型)
│   └── bindings/                 # WASM 绑定 (PokerSDK + Recommender)
│       └── src/lib.rs
├── sdk/                          # TypeScript SDK (@texas/sdk)
│   ├── src/
│   │   ├── index.ts              # 主 API + Recommender 类
│   │   ├── types.ts              # 类型定义 + 辅助函数 + 对手预设
│   │   ├── worker-impl.ts        # Web Worker 脚本
│   │   └── worker-client.ts      # Worker 主线程客户端
│   └── tests/
│       └── integration.test.ts   # 29 Vitest 测试
└── examples/
    └── node-integration/
        └── index.mjs             # 实时推荐 Demo
```

---

## 性能

| 指标 | 原生 (Release) | WASM (Node.js) |
|------|---------------|----------------|
| 5 卡评估 | **18.68M /sec** | **4.92M /sec** |
| 7 卡评估 | 0.84M /sec | 0.51M /sec |
| 动作推荐 (预热后) | — | ~4ms/call |
| PreflopStrategy 预热 | — | ~100ms (首次自动) |

---

## 验证方法

```bash
# 1. Rust 测试 (35 tests: 25 evaluator + 10 cfr)
cargo test --workspace

# 2. Clippy (0 warnings)
cargo clippy --workspace

# 3. TS SDK 测试 (29 tests)
cd sdk && npm test

# 4. Node.js Demo
node examples/node-integration/index.mjs
```

**总测试数: 64** (35 Rust + 29 TypeScript)

---

## 开发流程指南

### 测试 Rust 代码

```bash
cargo test --workspace                    # 全部 (35 tests)
cargo test -p evaluator                   # 评估器 (25 tests)
cargo test -p cfr                         # CFR + 推荐 (10 tests)
cargo test --workspace -- --nocapture     # 显示 println 输出
cargo test --release -p evaluator -- test_benchmark --nocapture  # 性能基准
cargo clippy --workspace                  # 静态检查
cargo check --workspace                   # 仅编译检查
```

### 打包为 WASM

```bash
# 前置 (一次性):
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked

# 构建:
cargo build --target wasm32-unknown-unknown --release -p texas-bindings
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/release/texas_bindings.wasm
```

### TypeScript 测试

```bash
cd sdk
npm install              # 安装依赖
npm test                 # 运行测试 (29 tests)
npm run test:watch       # 监听模式
npx tsc                  # 编译 TypeScript
```

### 完整开发循环

```
修改 Rust 代码
    ↓
cargo test --workspace          # 验证 Rust (35 tests)
cargo clippy --workspace        # 静态检查
    ↓
cargo build --target wasm32-unknown-unknown --release -p texas-bindings
wasm-bindgen --target web --out-dir pkg target/wasm32-unknown-unknown/release/texas_bindings.wasm
    ↓
cd sdk && npx tsc               # 编译 TS
npm test                        # 跑 TS 测试 (29 tests)
    ↓
node examples/node-integration/index.mjs  # 端到端验证
```

---

## 前端集成方式

本 SDK 是**无状态计算引擎**，前端应用负责：

| 前端职责 | SDK 职责 |
|----------|----------|
| 游戏流程 (发牌、轮次、摊牌) | 手牌评估 (evaluate5/7) |
| 牌桌状态管理 (pot, stack, to_call) | 动作推荐 (recommend) |
| UI 渲染和用户交互 | 胜率计算 (calculateEquity) |
| 多人同步/WebSocket | 对手模型 (OpponentProfile) |
| 牌局记录和历史数据 | 手牌分类 (isPremiumHand) |

```typescript
// 典型前端集成
import { init, Recommender, Street, OpponentPresets } from "@texas/sdk";

await init(wasmBytes);

// 每次需要建议时:
const rec = await Recommender.create(currentOpponentProfile);
const result = await rec.recommend({
  holeCards: myHoleCards,
  communityCards: boardCards,
  pot: currentPot,
  toCall: amountToCall,
  minRaise: minRaiseSize,
  stack: myStack,
  street: currentStreet,
  numOpponents: activePlayers,
  actionHistory: thisRoundActions,
});
rec.destroy();

// result.action → 推荐动作
// result.confidence → 置信度
// result.distribution → 完整概率分布
```

---

## 后续优化方向

### 已完成

- [x] **PreflopStrategy 胜率表** — 169 手牌类 MC 模拟，equity-aware GTO baseline
- [x] **Action History** — 完整编码/传递，从前端到推荐引擎
- [x] **Web Worker** — TexasWorkerClient + worker-impl，异步不阻塞
- [x] **TS 辅助工具** — OpponentPresets / isPremiumHand / cardToString / handDisplayName
- [x] **initialize()** — 显式预热策略表

### 待做

- **LUT 优化**: 预计算 7 卡查找表，替代运行时 C(7,5)=21 次枚举
- **对手建模增强**: 基于 VPIP/PFR/AF 历史数据动态拟合对手参数
- **多对手交互建模**: 当前 MC 模拟中对手之间无交互
- **策略表外置**: 支持加载用户自定义 CFR 策略文件
- **MCCFR**: 外部采样 MCCFR 替代 Vanilla CFR，提升训练效率
- **Range vs Range**: 推荐引擎支持对手范围分布而非单一随机手牌
