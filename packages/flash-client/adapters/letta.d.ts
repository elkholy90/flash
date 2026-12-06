import { ProofReceipt, FlashClient } from "../index.js";

export class FlashLettaAdapter {
  client: FlashClient;
  agentId: string;
  scope: string;
  constructor(client?: FlashClient, options?: { agentId?: string; scope?: string });
  archivalMemoryInsert(content: string, tags?: string[]): Promise<ProofReceipt>;
  archivalMemorySearch(query: string, options?: { count?: number }): Promise<unknown[]>;
  archivalMemoryDelete(memoryHandle: string): Promise<Record<string, unknown>>;
}
