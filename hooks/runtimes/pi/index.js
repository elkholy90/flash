/**
 * Flash Hook Extension for Pi (`pi` / pi-coding-agent).
 *
 * Drop this folder into `.pi/extensions/flash/` (project) or
 * `~/.pi/agent/extensions/flash/` (global).
 *
 * Hooks wired:
 *   - session_start           -> SessionStart (capsule, pinned directives, active plans)
 *   - before_agent_start      -> UserPromptSubmit (exact-handle/BM25 recall context)
 *   - tool_call               -> PreToolUse (fail-closed safety rules + Call Coach; returns { block: true, reason })
 *   - tool_result             -> PostToolUse / PostToolUseFailure (failure pairing + post-commit receipts)
 *   - session_before_compact  -> PreCompact memory flush + reflex compact
 *   - agent_settled           -> Stop receipt verification
 */
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

function resolveBridge() {
  if (process.env.FLASH_BRIDGE_PATH && existsSync(process.env.FLASH_BRIDGE_PATH)) {
    return process.env.FLASH_BRIDGE_PATH;
  }
  const installed = join(homedir(), ".flash", "memory", "hooks", "flash-bridge.cjs");
  if (existsSync(installed)) return installed;
  const repoLocal = fileURLToPath(
    new URL("../../../packages/flash-init/hooks/flash-bridge.cjs", import.meta.url)
  );
  if (existsSync(repoLocal)) return repoLocal;
  return installed;
}

function callBridge(event, payload, directory) {
  const bridge = resolveBridge();
  if (!existsSync(bridge)) return {};
  const cwd = payload.cwd || directory || process.cwd();
  const args = [bridge, "--runtime", "pi", "--event", event];
  if (process.env.FLASH_BRIDGE_CONFIG) {
    args.push("--config", process.env.FLASH_BRIDGE_CONFIG);
  }
  const res = spawnSync(process.execPath, args, {
    cwd,
    input: JSON.stringify({ ...payload, hook_event_name: event, cwd }),
    encoding: "utf8",
    timeout: 12000,
    maxBuffer: 1024 * 1024,
    windowsHide: true,
  });
  if (res.status !== 0) {
    const errText = String(res.stderr || "").trim();
    return { deny: true, reason: errText || `Flash bridge blocked execution (exit ${res.status}).` };
  }
  const out = String(res.stdout || "").trim();
  if (!out) return {};
  try {
    return JSON.parse(out.split(/\r?\n/).pop() || "{}");
  } catch {
    return {};
  }
}

function sessionIdOf(ctx) {
  try {
    const id = ctx?.sessionManager?.getSessionId?.();
    if (typeof id === "string" && id.trim()) return id.trim();
  } catch {
    // Fall back to default Pi session identifier.
  }
  return "pi-default";
}

export default function flashPiExtension(pi) {
  const callInputsById = new Map();

  pi.on("session_start", async (_event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    const ans = callBridge("SessionStart", { session_id: sessionIdOf(ctx), cwd, source: "startup" }, cwd);
    if (ans && typeof ans.additionalContext === "string" && ans.additionalContext.trim()) {
      ctx?.ui?.notify?.(ans.additionalContext.trim().slice(0, 240), "info");
    }
  });

  pi.on("before_agent_start", async (event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    const prompt = typeof event?.prompt === "string" ? event.prompt : "";
    const ans = callBridge(
      "UserPromptSubmit",
      { session_id: sessionIdOf(ctx), cwd, prompt },
      cwd
    );
    if (ans && typeof ans.additionalContext === "string" && ans.additionalContext.trim()) {
      return {
        systemPrompt: typeof event?.systemPrompt === "string"
          ? `${event.systemPrompt}\n\n[Flash Memory]\n${ans.additionalContext}`
          : `[Flash Memory]\n${ans.additionalContext}`,
      };
    }
  });

  pi.on("tool_call", async (event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    const cid = String(event?.toolCallId || "");
    const toolName = String(event?.toolName || "");
    const toolInput = (event && typeof event.input === "object" && event.input) || {};
    if (cid) {
      callInputsById.set(cid, toolInput);
      if (callInputsById.size > 256) {
        const firstKey = callInputsById.keys().next().value;
        if (firstKey !== undefined) callInputsById.delete(firstKey);
      }
    }
    const ans = callBridge(
      "PreToolUse",
      {
        session_id: sessionIdOf(ctx),
        tool_use_id: cid,
        tool_name: toolName,
        tool_input: toolInput,
        cwd,
      },
      cwd
    );
    if (ans && (ans.deny || ans.permission === "deny" || ans.permissionDecision === "deny")) {
      if (cid) callInputsById.delete(cid);
      return { block: true, reason: ans.reason || "Flash blocked this tool call." };
    }
    if (ans && typeof ans.additionalContext === "string" && ans.additionalContext.trim()) {
      ctx?.ui?.notify?.(ans.additionalContext.trim().slice(0, 240), "warning");
    }
  });

  pi.on("tool_result", async (event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    const cid = String(event?.toolCallId || "");
    const cachedInput = cid && callInputsById.has(cid) ? callInputsById.get(cid) : {};
    if (cid) callInputsById.delete(cid);
    const isErr = Boolean(event?.isError);
    const textOutput = Array.isArray(event?.content)
      ? event.content.map((c) => (typeof c?.text === "string" ? c.text : "")).join("\n")
      : typeof event?.output === "string"
        ? event.output
        : "";
    callBridge(
      isErr ? "PostToolUseFailure" : "PostToolUse",
      {
        session_id: sessionIdOf(ctx),
        tool_use_id: cid,
        tool_name: String(event?.toolName || ""),
        tool_input: event?.input || cachedInput,
        tool_response: {
          exit_code: isErr ? 1 : 0,
          stdout: isErr ? "" : textOutput,
          stderr: isErr ? textOutput : "",
        },
        cwd,
      },
      cwd
    );
  });

  pi.on("session_before_compact", async (_event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    callBridge("PreCompact", { session_id: sessionIdOf(ctx), cwd, trigger: "auto" }, cwd);
  });

  pi.on("agent_settled", async (_event, ctx) => {
    const cwd = ctx?.cwd || process.cwd();
    callBridge("Stop", { session_id: sessionIdOf(ctx), cwd }, cwd);
  });
}
