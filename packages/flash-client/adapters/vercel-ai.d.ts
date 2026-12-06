import { FlashClient } from "../index.js";

export function createFlashTools(
  client?: FlashClient,
  options?: { scope?: string }
): Record<string, {
  description: string;
  parameters: Record<string, unknown>;
  execute: (args: any) => Promise<unknown>;
}>;
