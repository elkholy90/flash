import { FlashClient } from "../index.js";

/**
 * Drop-in Vercel AI SDK (`ai` package) tools & middleware backed by Flash Strata.
 */
export function createFlashTools(client = new FlashClient(), { scope = "user" } = {}) {
  return {
    flashRemember: {
      description: "Save a verified memory or architectural decision to the local Strata causal log.",
      parameters: {
        type: "object",
        properties: {
          content: { type: "string" },
          nodeType: { type: "string", enum: ["fact", "pattern", "decision", "note", "preference"] },
          tags: { type: "array", items: { type: "string" } },
        },
        required: ["content"],
      },
      execute: async ({ content, nodeType = "note", tags = [] }) => {
        return client.remember(content, { nodeType, tags, scope });
      },
    },
    flashRecall: {
      description: "Recall memories by exact handle or exact-token BM25 with proof receipts.",
      parameters: {
        type: "object",
        properties: {
          handle: { type: "string" },
          query: { type: "string" },
          limit: { type: "number" },
        },
      },
      execute: async ({ handle, query, limit = 5 }) => {
        return client.recall({ handle, query, limit, scope });
      },
    },
  };
}
