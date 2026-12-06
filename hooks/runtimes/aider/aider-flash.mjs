#!/usr/bin/env node
'use strict';
/**
 * Flash Lifecycle Wrapper for Aider.
 * Fires SessionStart -> UserPromptSubmit (optional --message) -> aider -> post-commit receipt + Stop.
 *
 * Usage:
 *   node aider-flash.mjs [any aider flags]
 */
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

const bridge = [
  process.env.FLASH_BRIDGE_PATH,
  path.join(os.homedir(), '.flash', 'memory', 'hooks', 'flash-bridge.cjs'),
  path.resolve(__dirname, '../../../packages/flash-init/hooks/flash-bridge.cjs'),
].find(p => p && fs.existsSync(p));

const sessionId = `aider-${crypto.randomUUID().slice(0, 12)}`;
const cwd = process.cwd();

function hook(event, extra = {}) {
  if (!bridge) return {};
  const r = spawnSync(process.execPath, [bridge, '--runtime', 'aider', '--event', event], {
    cwd,
    input: JSON.stringify({ session_id: sessionId, cwd, ...extra }),
    encoding: 'utf8',
    timeout: 10000,
    windowsHide: true,
  });
  try { return JSON.parse(String(r.stdout || '{}').trim().split(/\r?\n/).pop() || '{}'); } catch { return {}; }
}

const args = process.argv.slice(2);
const startCtx = hook('SessionStart');
if (startCtx.additionalContext) {
  process.stderr.write(`[Flash SessionStart]\n${startCtx.additionalContext}\n`);
}
const msgIdx = args.findIndex(a => a === '--message' || a === '-m');
if (msgIdx >= 0 && args[msgIdx + 1]) {
  const promptCtx = hook('UserPromptSubmit', { prompt: args[msgIdx + 1] });
  if (promptCtx.additionalContext) {
    process.stderr.write(`[Flash Recall]\n${promptCtx.additionalContext}\n`);
  }
}

function gitHead() {
  const r = spawnSync('git', ['rev-parse', 'HEAD'], { cwd, encoding: 'utf8' });
  return r.status === 0 ? String(r.stdout || '').trim() : '';
}

const headBefore = gitHead();
const aiderBin = process.env.AIDER_BIN || 'aider';
const run = spawnSync(aiderBin, args, { stdio: 'inherit', cwd });
const headAfter = gitHead();
if ((run.status ?? 1) === 0 && headAfter && headAfter !== headBefore) {
  hook('PostToolUse', {
    tool_name: 'Bash',
    tool_input: { command: `git commit # ${headAfter.slice(0, 12)}` },
    tool_response: { exit_code: 0 },
  });
}
hook('Stop', { prompt: msgIdx >= 0 ? args[msgIdx + 1] : '' });
process.exit(run.status ?? 0);
