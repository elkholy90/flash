import assert from "node:assert/strict";
import test from "node:test";
import { FlashClient } from "../index.js";
import { createFlashTools } from "../adapters/vercel-ai.js";
import { FlashLettaAdapter } from "../adapters/letta.js";

function createFakeTransport() {
  const store = [];
  const suppressed = new Set();
  const calls = [];
  const transport = async (tool, args) => {
    calls.push({ tool, args });
    if (tool === "remember") {
      const id = `mem-${String(store.length + 1).padStart(16, "0")}`;
      const rec = {
        id,
        nodeId: id,
        receiptId: `eff-${String(store.length + 1).padStart(16, "0")}`,
        canonicalHash: "cd".repeat(32),
        content: args.content,
        tags: args.tags || [],
      };
      store.push(rec);
      return rec;
    }
    if (tool === "recall") {
      const q = (args.query || "").toLowerCase();
      const results = store.filter((r) => {
        if (suppressed.has(r.id)) return false;
        if (args.handle) return r.id === args.handle || r.tags.includes(args.handle);
        return q && r.content.toLowerCase().includes(q);
      });
      return { results: results.slice(0, args.limit || 10) };
    }
    if (tool === "curate" && args.action === "suppress") {
      assert.ok(args.memoryId, "curate must send memoryId, not handle");
      suppressed.add(args.memoryId);
      return { suppressed: args.memoryId };
    }
    if (tool === "causal_walk") {
      assert.equal(typeof args.max_hops, "number", "causal_walk must send max_hops");
      return { paths: [] };
    }
    if (tool === "precedent") {
      assert.equal(typeof args.query, "string", "precedent must send query, not action");
      return { stops: [] };
    }
    return { ok: true };
  };
  transport.calls = calls;
  return transport;
}

test("@flash/client core + Vercel AI SDK + Letta adapters", async () => {
  const transport = createFakeTransport();
  const client = new FlashClient({ transport });

  const tools = createFlashTools(client);
  const saved = await tools.flashRemember.execute({
    content: "Use Ed25519 receipts on every gate decision",
    nodeType: "decision",
    tags: ["crypto"],
  });
  assert.ok(saved.nodeId.startsWith("mem-"));
  const recalled = await tools.flashRecall.execute({ handle: "crypto" });
  assert.equal(recalled.results.length, 1);

  await client.causalWalk(saved.nodeId, { depth: 3 });
  await client.precedent("stops");

  const letta = new FlashLettaAdapter(client, { agentId: "agent-01" });
  const r2 = await letta.archivalMemoryInsert("Strata never erases bytes");
  const hits = await letta.archivalMemorySearch("erases");
  assert.equal(hits.length, 1);
  await letta.archivalMemoryDelete(r2.nodeId);
  const afterSuppress = await letta.archivalMemorySearch("erases");
  assert.equal(afterSuppress.length, 0);
});
