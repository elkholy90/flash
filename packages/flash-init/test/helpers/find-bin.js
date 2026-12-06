'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');

const REPO_ROOT = path.resolve(__dirname, '..', '..', '..', '..');

function exeName(name) {
  return process.platform === 'win32' ? `${name}.exe` : name;
}

function findBinary(name, envVars = []) {
  const binName = exeName(name);
  const home = process.env.USERPROFILE || process.env.HOME || os.homedir();
  const candidates = [
    ...envVars.map((k) => process.env[k]),
    path.join(REPO_ROOT, 'target', 'release', binName),
    path.join(REPO_ROOT, 'target', 'debug', binName),
    path.join(home, '.flash', 'bin', binName),
    path.join(home, '.local', 'bin', binName),
    path.join(home, '.cargo', 'bin', binName),
  ].filter(Boolean);
  return candidates.find((p) => fs.existsSync(p)) || null;
}

module.exports = {
  REPO_ROOT,
  exeName,
  findBinary,
  findMcpBin: () => findBinary('flash-mcp', ['FLASH_TEST_MCP_BIN', 'FLASH_MCP_BIN']),
  findFlashBin: () => findBinary('flash', ['FLASH_BIN']),
};
