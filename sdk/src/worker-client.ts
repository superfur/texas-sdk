export class TexasWorkerClient {
  private worker: Worker;
  private pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>();
  private nextId = 0;

  constructor(workerUrl: string | URL) {
    this.worker = new Worker(workerUrl, { type: "module" });
    this.worker.onmessage = (e) => {
      const { id, result, error } = e.data;
      const handlers = this.pending.get(id);
      if (handlers) {
        this.pending.delete(id);
        if (error) handlers.reject(new Error(error));
        else handlers.resolve(result);
      }
    };
  }

  async init(bindingsUrl: string, wasmUrl: string): Promise<void> {
    await this.call("init", { bindingsUrl, wasmUrl });
  }

  async evaluate5(
    cards: [number, number, number, number, number],
  ): Promise<{ rank: number; typeName: string }> {
    return this.call("evaluate5", { cards }) as Promise<{ rank: number; typeName: string }>;
  }

  async evaluate7(cards: number[]): Promise<{ rank: number; typeName: string }> {
    return this.call("evaluate7", { cards }) as Promise<{ rank: number; typeName: string }>;
  }

  async setOpponent(tightness: number, aggression: number): Promise<void> {
    await this.call("setOpponent", { tightness, aggression });
  }

  async recommend(input: {
    holeCards: [number, number];
    communityCards?: number[];
    pot: number;
    toCall: number;
    minRaise: number;
    stack: number;
    street: number;
    numOpponents: number;
    tightness?: number;
    aggression?: number;
    actionHistory?: number[];
  }): Promise<{
    action: string;
    amount: number;
    confidence: number;
    distribution: Record<string, number>;
  }> {
    return this.call("recommend", input) as Promise<{
      action: string;
      amount: number;
      confidence: number;
      distribution: Record<string, number>;
    }>;
  }

  async calculateEquity(input: {
    holeCards: [number, number];
    communityCards?: number[];
    opponents?: number;
    simulations?: number;
  }): Promise<{ winProb: number; tieProb: number; loseProb: number }> {
    return this.call("calculateEquity", input) as Promise<{
      winProb: number;
      tieProb: number;
      loseProb: number;
    }>;
  }

  private call(method: string, params: unknown): Promise<unknown> {
    return new Promise((resolve, reject) => {
      const id = this.nextId++;
      this.pending.set(id, { resolve, reject });
      this.worker.postMessage({ id, method, params });
    });
  }

  destroy(): void {
    this.worker.terminate();
    for (const { reject } of this.pending.values()) {
      reject(new Error("Worker destroyed"));
    }
    this.pending.clear();
  }
}
