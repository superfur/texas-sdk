export {}

declare const self: DedicatedWorkerGlobalScope;

interface PendingHandler {
  resolve: (v: unknown) => void;
  reject: (e: Error) => void;
}

let PokerSDK: any = null;
let Recommender: any = null;
let sdk: any = null;
let rec: any = null;
let pendingId = 0;
const pending = new Map<number, PendingHandler>();

self.onmessage = async (e: MessageEvent) => {
  const { id, method, params } = e.data;
  try {
    let result: unknown;
    switch (method) {
      case "init": {
        const mod = await import(params.bindingsUrl);
        if (params.wasmUrl) {
          const response = await fetch(params.wasmUrl);
          const buffer = await response.arrayBuffer();
          await mod.default(buffer);
        }
        PokerSDK = mod.PokerSDK;
        Recommender = mod.Recommender;
        sdk = new PokerSDK();
        rec = new Recommender();
        rec.initialize();
        result = true;
        break;
      }
      case "evaluate5": {
        const rank = sdk.evaluate_5(new Uint8Array(params.cards));
        const typeName = sdk.hand_type_name(rank);
        result = { rank, typeName };
        break;
      }
      case "evaluate7": {
        const rank = sdk.evaluate_7(new Uint8Array(params.cards));
        const typeName = sdk.hand_type_name(rank);
        result = { rank, typeName };
        break;
      }
      case "setOpponent": {
        rec.set_opponent(params.tightness ?? 0.5, params.aggression ?? 0.5);
        result = true;
        break;
      }
      case "recommend": {
        if (params.tightness !== undefined) {
          rec.set_opponent(params.tightness, params.aggression ?? 0.5);
        }
        const actionHistory = params.actionHistory
          ? new Uint8Array(params.actionHistory)
          : new Uint8Array(0);
        const json = rec.recommend_json(
          new Uint8Array(params.holeCards),
          new Uint8Array(params.communityCards ?? []),
          params.pot,
          params.toCall,
          params.minRaise,
          params.stack,
          params.street,
          params.numOpponents,
          actionHistory,
        );
        result = JSON.parse(json);
        break;
      }
      case "calculateEquity": {
        const { holeCards, communityCards, opponents, simulations } = params;
        const fullDeck = Array.from({ length: 52 }, (_, i) => i);
        const known = new Set([...holeCards, ...(communityCards ?? [])]);
        const available = fullDeck.filter((c: number) => !known.has(c));
        let wins = 0;
        let ties = 0;
        let losses = 0;
        const sims = simulations ?? 5000;
        for (let sim = 0; sim < sims; sim++) {
          const shuffled = fisherYatesShuffle([...available]);
          let idx = 0;
          const oppHands: number[][] = [];
          for (let o = 0; o < (opponents ?? 1); o++) {
            oppHands.push([shuffled[idx++], shuffled[idx++]]);
          }
          const board: number[] = [...(communityCards ?? [])];
          while (board.length < 5) board.push(shuffled[idx++]);
          const myRank = sdk.evaluate_7(new Uint8Array([...holeCards, ...board]));
          let bestOpp = Infinity;
          for (const opp of oppHands) {
            const r = sdk.evaluate_7(new Uint8Array([...opp, ...board]));
            if (r < bestOpp) bestOpp = r;
          }
          if (myRank < bestOpp) wins++;
          else if (myRank === bestOpp) ties++;
          else losses++;
        }
        result = {
          winProb: wins / sims,
          tieProb: ties / sims,
          loseProb: losses / sims,
        };
        break;
      }
      default:
        throw new Error(`Unknown method: ${method}`);
    }
    self.postMessage({ id, result });
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    self.postMessage({ id, error: message });
  }
};

function fisherYatesShuffle<T>(arr: T[]): T[] {
  for (let i = arr.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [arr[i], arr[j]] = [arr[j], arr[i]];
  }
  return arr;
}
